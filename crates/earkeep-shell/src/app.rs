use std::{
    cell::RefCell,
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

use earkeep_container::{Boundary, MountIn, Store};
use earkeep_lifecycle::{clock, executor};
use earkeep_reactive as reactive;
use earkeep_render::{Gpu, WindowSurface};
use earkeep_scene::Point;
use earkeep_style::{AnyToken, Cursor, Theme, token};
use earkeep_tree::{Button, Host, Modifiers, Next, Tree};
use earkeep_view::{Root, Template, View, component};
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalPosition, LogicalSize},
    event::{ElementState, Ime, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy},
    window::WindowId,
};

use crate::{access, keys, live::LiveStyles};

/// The first window of an app.
#[derive(Clone, Debug)]
pub struct Window {
    title: String,
    size: (f32, f32),
    min_size: Option<(f32, f32)>,
}
impl Window {
    pub fn titled(title: &str) -> Self {
        Self { title: title.into(), size: (800.0, 600.0), min_size: None }
    }
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width, height);
        self
    }
    pub fn min_size(mut self, width: f32, height: f32) -> Self {
        self.min_size = Some((width, height));
        self
    }
}

type Themes = Rc<dyn Fn(bool) -> Theme>;

/// An app and what it gets from outside, `B`: everything its containers need from above.
pub struct App<B> {
    boundary: B,
    window: Window,
    themes: Themes,
    tokens: fn(&str) -> Option<AnyToken>,
}

impl<B: Boundary> App<B> {
    pub fn new(boundary: B) -> Self {
        let themes = Rc::new(|dark| if dark { Theme::dark() } else { Theme::light() });
        Self { boundary, window: Window::titled("App"), themes, tokens: token::find }
    }
    pub fn window(mut self, window: Window) -> Self {
        self.window = window;
        self
    }
    /// The app's own tokens: `.themes(token::light, token::dark)`. The system says which of the
    /// two; if they read a [`Value`](earkeep_reactive::Value), changing it changes the theme.
    pub fn themes(mut self, light: impl Fn() -> Theme + 'static, dark: impl Fn() -> Theme + 'static) -> Self {
        self.themes = Rc::new(move |is_dark| if is_dark { dark() } else { light() });
        self
    }
    /// For styles edited while the app runs: `.tokens(token::find)`.
    pub fn tokens(mut self, find: fn(&str) -> Option<AnyToken>) -> Self {
        self.tokens = find;
        self
    }

    /// Opens the window with the view `V`, and returns when it is closed.
    pub fn run<V: View<Props = ()> + MountIn<B>>(self) {
        self.run_template(|| component::<V>(()));
    }

    #[doc(hidden)]
    pub fn run_template(self, template: impl FnOnce() -> Template + 'static) {
        let events = EventLoop::<Wake>::with_user_event().build().expect("this system can show windows");
        let proxy = events.create_proxy();
        {
            // The proxy cannot be shared between threads everywhere, but it can be sent.
            let proxy = std::sync::Mutex::new(proxy.clone());
            executor::set_host_waker(move || {
                if let Ok(proxy) = proxy.lock() {
                    drop(proxy.send_event(Wake::Work));
                }
            });
        }
        let mut running = Running {
            store: self.boundary.into_store(),
            window: self.window,
            themes: self.themes,
            template: Some(Box::new(template)),
            proxy,
            gpu: None,
            open: None,
            live: LiveStyles::new(self.tokens),
        };
        events.run_app(&mut running).expect("the event loop runs");
    }
}

#[derive(Debug)]
pub enum Wake {
    /// A background task has finished, or something else needs a turn.
    Work,
    Access(accesskit_winit::Event),
}
impl From<accesskit_winit::Event> for Wake {
    fn from(event: accesskit_winit::Event) -> Self {
        Wake::Access(event)
    }
}

struct Running {
    store: Rc<Store>,
    window: Window,
    themes: Themes,
    template: Option<Box<dyn FnOnce() -> Template>>,
    proxy: EventLoopProxy<Wake>,
    gpu: Option<Gpu>,
    open: Option<Open>,
    live: LiveStyles,
}

struct Open {
    window: Arc<winit::window::Window>,
    surface: WindowSurface,
    access: accesskit_winit::Adapter,
    tree: Tree,
    dark: reactive::Value<bool>,
    _theme: reactive::Effect,
    _root: Root,
    modifiers: Modifiers,
    pointer: Point,
    next: Next,
    cursor: Cursor,
    editing: bool,
}

struct System {
    window: Arc<winit::window::Window>,
    clipboard: RefCell<Option<arboard::Clipboard>>,
}
impl System {
    fn clipboard<R>(&self, f: impl FnOnce(&mut arboard::Clipboard) -> Result<R, arboard::Error>) -> Option<R> {
        let mut slot = self.clipboard.borrow_mut();
        if slot.is_none() {
            *slot = arboard::Clipboard::new().ok();
        }
        f(slot.as_mut()?).ok()
    }
}
impl Host for System {
    fn request_frame(&self) {
        self.window.request_redraw();
    }
    fn copy(&self, text: &str) {
        self.clipboard(|c| c.set_text(text));
    }
    fn paste(&self) -> Option<String> {
        self.clipboard(|c| c.get_text())
    }
}

/// Runs everything that is ready: tasks, timers, and the parts of views that depend on them.
fn work() {
    // Each round may make more work; the limit keeps the window alive whatever a task does.
    for _ in 0..100 {
        let mut busy = executor::turn();
        busy |= clock::fire_due();
        if reactive::is_pending() {
            reactive::flush();
            busy = true;
        }
        if !busy {
            break;
        }
    }
}

impl Running {
    fn open(&mut self, events: &ActiveEventLoop) -> Result<Open, Box<dyn std::error::Error>> {
        let size = |(w, h): (f32, f32)| LogicalSize::new(w as f64, h as f64);
        let mut attributes = winit::window::Window::default_attributes()
            .with_title(&self.window.title)
            .with_inner_size(size(self.window.size))
            // Accessibility has to be there before anyone sees the window.
            .with_visible(false);
        if let Some(min) = self.window.min_size {
            attributes = attributes.with_min_inner_size(size(min));
        }
        let window = Arc::new(events.create_window(attributes)?);
        let access = accesskit_winit::Adapter::with_event_loop_proxy(events, &window, self.proxy.clone());
        let physical = window.inner_size();
        let surface = WindowSurface::new(&mut self.gpu, window.clone(), (physical.width, physical.height))?;

        let scale = window.scale_factor() as f32;
        let tree = Tree::new((physical.width as f32 / scale, physical.height as f32 / scale), scale);
        let dark = reactive::Value::new(window.theme() == Some(winit::window::Theme::Dark));
        let theme = {
            let (tree, dark, themes) = (tree.clone(), dark.clone(), self.themes.clone());
            reactive::effect(move || tree.set_theme(themes(dark.get())))
        };
        let system = System { window: window.clone(), clipboard: RefCell::new(None) };
        tree.set_host(Rc::new(system));
        let template = self.template.take().ok_or("the window was closed")?;
        let root = Root::new(&tree, &self.store, template());
        work();
        let mut open = Open {
            window,
            surface,
            access,
            tree,
            dark,
            _theme: theme,
            _root: root,
            modifiers: Modifiers::NONE,
            pointer: Point::default(),
            next: Next::Idle,
            cursor: Cursor::Default,
            editing: false,
        };
        // The first picture is there when the window appears.
        open.draw(self.gpu.as_ref().expect("made with the surface"));
        open.window.set_visible(true);
        Ok(open)
    }
}

impl Open {
    fn draw(&mut self, gpu: &Gpu) {
        let frame = self.tree.frame();
        self.next = frame.next;
        let (width, height) = frame.scene.size;
        let physical = |v: f32| (v * frame.scene.scale).round() as u32;
        self.surface.resize(gpu, (physical(width), physical(height)));
        if !self.surface.draw(gpu, &frame.scene) {
            // Covered by other windows, or busy: look again in a while.
            self.next = Next::At(clock::now() + Duration::from_millis(200));
        }
        let tree = &self.tree;
        self.access.update_if_active(|| access::describe(tree));
        self.update_ime();
        self.update_cursor();
    }

    fn update_ime(&mut self) {
        let area = self.tree.caret_area();
        if area.is_some() != self.editing {
            self.editing = area.is_some();
            self.window.set_ime_allowed(self.editing);
        }
        if let Some(area) = area {
            let at = LogicalPosition::new(area.x as f64, area.y as f64);
            self.window.set_ime_cursor_area(at, LogicalSize::new(area.w.max(1.0) as f64, area.h as f64));
        }
    }

    fn update_cursor(&mut self) {
        let cursor = self.tree.cursor();
        if cursor != self.cursor {
            self.cursor = cursor;
            self.window.set_cursor(keys::cursor(cursor));
        }
    }

    fn resized(&mut self) {
        let (size, scale) = (self.window.inner_size(), self.window.scale_factor() as f32);
        if size.width > 0 && size.height > 0 {
            self.tree.resize((size.width as f32 / scale, size.height as f32 / scale), scale);
        }
    }
}

impl ApplicationHandler<Wake> for Running {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.open.is_none() {
            match self.open(events) {
                Ok(open) => self.open = Some(open),
                Err(error) => {
                    eprintln!("the window cannot be opened: {error}");
                    events.exit();
                }
            }
        }
    }

    fn user_event(&mut self, _: &ActiveEventLoop, wake: Wake) {
        if let (Wake::Access(event), Some(open)) = (wake, &mut self.open) {
            match event.window_event {
                accesskit_winit::WindowEvent::InitialTreeRequested => {
                    let tree = &open.tree;
                    open.access.update_if_active(|| access::describe(tree));
                }
                accesskit_winit::WindowEvent::ActionRequested(request) => access::act(&open.tree, request),
                accesskit_winit::WindowEvent::AccessibilityDeactivated => {}
            }
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let (Some(open), Some(gpu)) = (&mut self.open, &self.gpu) else { return };
        open.access.process_event(&open.window, &event);
        let (tree, modifiers) = (open.tree.clone(), open.modifiers);
        match event {
            WindowEvent::CloseRequested => {
                // Views first, then services: each may still use what is below it.
                self.open = None;
                self.store.end();
                events.exit();
            }
            WindowEvent::RedrawRequested => {
                work();
                open.draw(gpu);
            }
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => open.resized(),
            WindowEvent::ThemeChanged(theme) => open.dark.set(theme == winit::window::Theme::Dark),
            WindowEvent::ModifiersChanged(now) => {
                let state = now.state();
                open.modifiers = Modifiers {
                    shift: state.shift_key(),
                    ctrl: state.control_key(),
                    alt: state.alt_key(),
                    meta: state.super_key(),
                };
            }
            WindowEvent::KeyboardInput { event, is_synthetic: false, .. } => {
                let press = keys::press(&event, modifiers);
                match event.state {
                    ElementState::Pressed => _ = tree.key_pressed(press),
                    ElementState::Released => tree.key_released(press),
                }
            }
            WindowEvent::Ime(Ime::Preedit(text, caret)) => tree.compose(&text, caret),
            WindowEvent::Ime(Ime::Commit(text)) => tree.commit(&text),
            WindowEvent::CursorMoved { position, .. } => {
                let at = position.to_logical::<f32>(open.window.scale_factor());
                open.pointer = Point::new(at.x, at.y);
                tree.pointer_moved(open.pointer, modifiers);
                open.update_cursor();
            }
            WindowEvent::CursorLeft { .. } => tree.pointer_left(),
            WindowEvent::MouseInput { state, button, .. } => {
                let button = match button {
                    MouseButton::Left => Button::Left,
                    MouseButton::Right => Button::Right,
                    MouseButton::Middle => Button::Middle,
                    _ => return,
                };
                match state {
                    ElementState::Pressed => tree.pointer_pressed(open.pointer, button, modifiers),
                    ElementState::Released => tree.pointer_released(open.pointer, button, modifiers),
                }
            }
            WindowEvent::PinchGesture { delta, .. } => {
                let by = Point::new(0.0, -100.0 * (1.0 + delta as f32).max(0.1).ln());
                tree.wheel(open.pointer, by, Modifiers { ctrl: true, ..modifiers });
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let delta = match delta {
                    MouseScrollDelta::LineDelta(x, y) => Point::new(-x * 40.0, -y * 40.0),
                    MouseScrollDelta::PixelDelta(by) => {
                        let by = by.to_logical::<f32>(open.window.scale_factor());
                        Point::new(-by.x, -by.y)
                    }
                };
                tree.wheel(open.pointer, delta, modifiers);
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        work();
        let Some(open) = &mut self.open else { return };
        if self.live.poll() {
            open.tree.restyle_all();
        }
        let now = clock::now();
        let due = match open.next {
            Next::Now => {
                open.next = Next::Idle;
                open.window.request_redraw();
                None
            }
            Next::At(time) if time <= now => {
                open.next = Next::Idle;
                open.window.request_redraw();
                None
            }
            Next::At(time) => Some(time),
            Next::Idle => None,
        };
        let live = self.live.interval().map(|i| now + i);
        let wake = [due, clock::next_deadline(), live].into_iter().flatten().min();
        events.set_control_flow(match wake {
            Some(time) => ControlFlow::WaitUntil(Instant::now() + time.saturating_sub(now)),
            None => ControlFlow::Wait,
        });
    }
}
