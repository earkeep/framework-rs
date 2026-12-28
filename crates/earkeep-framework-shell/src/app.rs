#[cfg(not(target_os = "android"))]
use std::cell::RefCell;
use std::{
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

use earkeep_framework_container::{Boundary, MountIn, Store};
use earkeep_framework_lifecycle::{clock, executor};
use earkeep_framework_reactive as reactive;
use earkeep_framework_render::{Gpu, WindowSurface};
use earkeep_framework_scene::{Point, Rect, Scene, Svg};
use earkeep_framework_style::{AnyToken, Cursor, Theme, token};
use earkeep_framework_tree::{Button, Covered, Host, Modifiers, Next, NodeId, Tag, Tree};
use earkeep_framework_view::{Root, Template, View, component};
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalPosition, LogicalSize},
    event::{ElementState, Ime, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy},
    window::{ResizeDirection, WindowId},
};

use crate::{
    access,
    desktop::{self, Ask, Desktop, Wanted},
    film::{Recorder, Shot},
    hotkeys::Hotkey,
    keys, line,
    live::LiveStyles,
    main_menu::MainMenu,
    menus, pilot, restart,
    titlebar::{self, Control, Shown, Titlebar},
    touch::{Act, Touch},
    tray::Tray,
};

/// The first window of an app.
#[derive(Clone, Debug)]
pub struct Window {
    title: String,
    size: (f32, f32),
    min_size: Option<(f32, f32)>,
    titlebar: Titlebar,
    is_under_keyboard: bool,
    icon: Option<Svg>,
    hides_when_closed: bool,
    starts_hidden: bool,
}
impl Window {
    pub fn titled(title: &str) -> Self {
        Self {
            title: title.into(),
            size: (800.0, 600.0),
            min_size: None,
            titlebar: Titlebar::System,
            is_under_keyboard: false,
            icon: None,
            hides_when_closed: false,
            starts_hidden: false,
        }
    }
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width, height);
        self
    }
    pub fn min_size(mut self, width: f32, height: f32) -> Self {
        self.min_size = Some((width, height));
        self
    }
    /// For the Dock and the taskbar, while the app is not in a bundle that brings its own.
    pub fn icon(mut self, icon: Svg) -> Self {
        self.icon = Some(icon);
        self
    }
    /// Closing the window only hides it, and the app goes on until [`quit`](crate::quit). Something has to bring the
    /// window back: a [`Tray`], a [`Hotkey`], or on macOS the Dock.
    pub fn hides_when_closed(mut self) -> Self {
        self.hides_when_closed = true;
        self
    }
    /// The window is not there until [`show_window`](crate::show_window).
    pub fn starts_hidden(mut self) -> Self {
        self.starts_hidden = true;
        self
    }
    /// Gives the page the whole window, up to its top edge. The buttons to close it and so on lie
    /// over the page: the system's on macOS, the framework's on Windows and Linux.
    ///
    /// In styles, `env(titlebar-height)`, `env(titlebar-inset-left)` and `env(titlebar-inset-right)`
    /// say what they take, and `app-region: drag` makes a part of the page move the window. Without
    /// one, the window cannot be moved with the pointer.
    ///
    /// On Android the page goes on under the system's bars and the cutout, which
    /// `env(safe-area-inset-top)`, `-right`, `-bottom` and `-left` leave room for. They are 0 elsewhere.
    pub fn without_titlebar(mut self) -> Self {
        self.titlebar = Titlebar::Page(None);
        self
    }
    /// [`without_titlebar`](Self::without_titlebar), with the buttons in the middle of a strip of
    /// this height, such as that of the app's own toolbar.
    pub fn titlebar_height(mut self, height: f32) -> Self {
        self.titlebar = Titlebar::Page(Some(height));
        self
    }
    /// The keyboard on the screen lies over the page, as over a bar at its bottom. Otherwise the page gets lower,
    /// and all of it stays in sight.
    ///
    /// `env(keyboard-inset-height)` is what it covers, for the end of what scrolls. It is for a page with the whole
    /// window: see [`without_titlebar`](Self::without_titlebar).
    pub fn under_keyboard(mut self) -> Self {
        self.is_under_keyboard = true;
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
    desktop: Wanted,
}

impl<B: Boundary> App<B> {
    pub fn new(boundary: B) -> Self {
        let themes = Rc::new(|dark| if dark { Theme::dark() } else { Theme::light() });
        Self { boundary, window: Window::titled("App"), themes, tokens: token::find, desktop: Wanted::default() }
    }
    pub fn window(mut self, window: Window) -> Self {
        self.window = window;
        self
    }
    /// The app's own tokens: `.themes(token::light, token::dark)`. The system says which of the
    /// two; if they read a [`Value`](earkeep_framework_reactive::Value), changing it changes the theme.
    pub fn themes(mut self, light: impl Fn() -> Theme + 'static, dark: impl Fn() -> Theme + 'static) -> Self {
        self.themes = Rc::new(move |is_dark| if is_dark { dark() } else { light() });
        self
    }
    /// For styles edited while the app runs: `.tokens(token::find)`.
    pub fn tokens(mut self, find: fn(&str) -> Option<AnyToken>) -> Self {
        self.tokens = find;
        self
    }

    /// An icon beside the clock, or `None` for none now. As the other three below, it is asked again when a
    /// [`Value`](earkeep_framework_reactive::Value) that it read has changed.
    pub fn tray<T: Into<Option<Tray>>>(mut self, tray: impl Fn() -> T + 'static) -> Self {
        self.desktop.tray = Some(Box::new(move || tray().into()));
        self
    }
    /// Keys that work while another app is in front. On Linux only with X11.
    pub fn hotkeys<T: IntoIterator<Item = Hotkey>>(mut self, hotkeys: impl Fn() -> T + 'static) -> Self {
        self.desktop.hotkeys = Some(Box::new(move || hotkeys().into_iter().collect()));
        self
    }
    /// The menus at the top of the screen on macOS. Elsewhere there is no such place, and a menu bar is part of the
    /// page.
    pub fn main_menu(mut self, menus: impl Fn() -> MainMenu + 'static) -> Self {
        self.desktop.main_menu = Some(Box::new(menus));
        self
    }
    /// Whether the app is in the Dock and in the switcher of macOS. One that is not has no menus at the top of the screen
    /// either. Elsewhere this does nothing.
    pub fn dock(mut self, is_in_dock: impl Fn() -> bool + 'static) -> Self {
        self.desktop.dock = Some(Box::new(is_in_dock));
        self
    }

    /// Opens the window with the view `V`, and returns when it is closed.
    pub fn run<V: View<Props = ()> + MountIn<B>>(self) {
        self.run_template(|| component::<V>(()));
    }

    #[doc(hidden)]
    pub fn run_template(self, template: impl FnOnce() -> Template + 'static) {
        let left = restart::Place::left();
        let mut events = EventLoop::<Wake>::with_user_event();
        #[cfg(target_os = "android")]
        winit::platform::android::EventLoopBuilderExtAndroid::with_android_app(&mut events, crate::android::app());
        #[cfg(target_os = "macos")]
        if line::is_launched() || left.is_some_and(|l| !l.has_focus) {
            // An app that an agent starts stays behind what the user is doing.
            winit::platform::macos::EventLoopBuilderExtMacOS::with_activate_ignoring_other_apps(&mut events, false);
        }
        #[cfg(target_os = "macos")]
        if self.window.starts_hidden {
            winit::platform::macos::EventLoopBuilderExtMacOS::with_activate_ignoring_other_apps(&mut events, false);
        }
        #[cfg(target_os = "macos")]
        if self.desktop.main_menu.is_some() {
            winit::platform::macos::EventLoopBuilderExtMacOS::with_default_menu(&mut events, false);
        }
        let desktop = Desktop::new(self.desktop);
        #[cfg(target_os = "macos")]
        if let Some(is_in_dock) = desktop.first_dock() {
            use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
            let policy = if is_in_dock { ActivationPolicy::Regular } else { ActivationPolicy::Accessory };
            events.with_activation_policy(policy);
        }
        let events = events.build().expect("this system can show windows");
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
        listen(&proxy);
        let mut running = Running {
            desktop,
            store: self.boundary.into_store(),
            window: self.window,
            themes: self.themes,
            template: Some(Box::new(template)),
            proxy,
            gpu: None,
            open: None,
            live: LiveStyles::new(self.tokens),
            asked: None,
            left,
            next: None,
        };
        events.run_app(&mut running).expect("the event loop runs");
        if let Some((program, place)) = running.next.take() {
            restart::exchange(&program, place);
        }
    }
}

#[derive(Debug)]
#[cfg_attr(target_os = "android", allow(dead_code))]
pub enum Wake {
    /// A background task has finished, or something else needs a turn.
    Work,
    Access(accesskit_winit::Event),
    /// The app's own close button.
    Close,
    Quit,
    /// An entry of a menu that the system draws.
    Menu(String),
    Tray,
    Hotkey(u32),
    Pilot(pilot::Request),
    #[cfg(target_os = "android")]
    Android(crate::android::Said),
}
impl From<accesskit_winit::Event> for Wake {
    fn from(event: accesskit_winit::Event) -> Self {
        Wake::Access(event)
    }
}

/// The system calls these from wherever it likes, so they only wake the loop.
fn listen(proxy: &EventLoopProxy<Wake>) {
    let sender = || {
        let proxy = std::sync::Mutex::new(proxy.clone());
        move |wake| {
            if let Ok(proxy) = proxy.lock() {
                drop(proxy.send_event(wake));
            }
        }
    };
    #[cfg(target_os = "android")]
    {
        let android = sender();
        crate::android::listen(move |said| android(Wake::Android(said)));
    }
    #[cfg(not(target_os = "android"))]
    {
        use global_hotkey::{GlobalHotKeyEvent, HotKeyState};
        use tray_icon::{MouseButton, MouseButtonState, TrayIconEvent, menu::MenuEvent};

        let (menu, tray, hotkey) = (sender(), sender(), sender());
        MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| menu(Wake::Menu(event.id.0)))));
        TrayIconEvent::set_event_handler(Some(move |event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                tray(Wake::Tray);
            }
        }));
        GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
            if event.state == HotKeyState::Pressed {
                hotkey(Wake::Hotkey(event.id));
            }
        }));
    }
}

struct Running {
    desktop: Desktop,
    store: Rc<Store>,
    window: Window,
    themes: Themes,
    template: Option<Box<dyn FnOnce() -> Template>>,
    proxy: EventLoopProxy<Wake>,
    gpu: Option<Gpu>,
    open: Option<Open>,
    live: LiveStyles,
    asked: Option<Asked>,
    /// Where the window of the program before this one was.
    left: Option<restart::Place>,
    /// The program that takes over.
    next: Option<(std::path::PathBuf, restart::Place)>,
}

/// What an agent did, to be answered once the page has followed.
struct Asked {
    reply: std::sync::mpsc::Sender<pilot::Answer>,
    before: String,
    deadline: Duration,
}

struct Open {
    window: Arc<winit::window::Window>,
    /// Android takes it away while the app is not seen.
    surface: Option<WindowSurface>,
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
    titlebar: Titlebar,
    is_under_keyboard: bool,
    shown: reactive::Value<Shown>,
    /// The last press on a part that moves the window.
    last_drag: Option<(Duration, Point)>,
    /// The edge under the pointer.
    edge: Option<ResizeDirection>,
    is_hidden: bool,
    recording: Option<Recording>,
    touch: Touch,
    /// Whether the page was light when the system's bars were last told.
    #[cfg(target_os = "android")]
    is_light: Option<bool>,
}

/// A video for an agent.
struct Recording {
    recorder: Recorder,
    /// Only this element, and where it was last.
    of: Option<NodeId>,
    part: Rect,
    /// An agent does something right now.
    is_led: bool,
}

struct System {
    window: Arc<winit::window::Window>,
    #[cfg(not(target_os = "android"))]
    clipboard: RefCell<Option<arboard::Clipboard>>,
}
#[cfg(not(target_os = "android"))]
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
        #[cfg(target_os = "android")]
        crate::android::copy(text);
        #[cfg(not(target_os = "android"))]
        self.clipboard(|c| c.set_text(text));
    }
    fn open(&self, url: &str) {
        #[cfg(target_os = "android")]
        crate::android::open(url);
        #[cfg(not(target_os = "android"))]
        browse(url);
    }
    fn paste(&self) -> Option<String> {
        #[cfg(target_os = "android")]
        return crate::android::paste();
        #[cfg(not(target_os = "android"))]
        self.clipboard(|c| c.get_text())
    }
}

/// Asks the system for its browser. No shell reads the address.
#[cfg(not(target_os = "android"))]
fn browse(url: &str) {
    use std::process::Command;
    #[cfg(target_os = "macos")]
    let mut command = Command::new("/usr/bin/open");
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut command = Command::new("rundll32");
        command.arg("url.dll,FileProtocolHandler");
        command
    };
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let mut command = Command::new("xdg-open");
    match command.arg(url).spawn() {
        // It has to be waited for, or it stays as a zombie.
        Ok(mut child) => drop(std::thread::spawn(move || child.wait())),
        Err(error) => eprintln!("{url} cannot be opened: {error}"),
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

/// A pinch as the wheel with Ctrl, as browsers have it.
fn zooming(by: f32) -> Point {
    Point::new(0.0, -100.0 * by.max(0.1).ln())
}

/// What of the window is in a video: all of it, or an element with a little around it. Not around a story of the
/// gallery, where the gallery marks it.
fn part_of(tree: &Tree, element: Option<NodeId>) -> Option<Rect> {
    let (width, height) = tree.size();
    let window = Rect::new(0.0, 0.0, width, height);
    let part = match element {
        Some(id) => {
            let around = if tree.tag(id) == Tag::Embed { 0.0 } else { 8.0 };
            tree.bounds(id)?.grow(around).intersect(window)
        }
        None => window,
    };
    (!part.is_empty()).then_some(part)
}

/// The system's setting. Only macOS is asked.
fn reduced_transparency() -> bool {
    #[cfg(target_os = "macos")]
    return objc2_app_kit::NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceTransparency();
    #[cfg(not(target_os = "macos"))]
    false
}

/// The system's setting. Only macOS and Android are asked.
fn reduced_motion() -> bool {
    #[cfg(target_os = "macos")]
    return objc2_app_kit::NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion();
    #[cfg(target_os = "android")]
    return crate::android::is_still();
    #[cfg(not(any(target_os = "macos", target_os = "android")))]
    false
}

/// winit does not know it on Android.
fn is_dark(window: &winit::window::Window) -> bool {
    #[cfg(target_os = "android")]
    let is_dark = crate::android::is_dark();
    #[cfg(not(target_os = "android"))]
    let is_dark = false;
    is_dark || window.theme() == Some(winit::window::Theme::Dark)
}

/// Where the page is in the window, in logical pixels, and what of it is covered.
fn page_of(window: &winit::window::Window, titlebar: Titlebar, is_under_keyboard: bool) -> (Rect, Covered) {
    let (size, scale) = (window.inner_size(), window.scale_factor() as f32);
    let all = Rect::new(0.0, 0.0, size.width as f32 / scale, size.height as f32 / scale);
    #[cfg(target_os = "android")]
    let [top, right, bottom, left, keyboard] = crate::android::covered().map(|side| side as f32 / scale);
    #[cfg(not(target_os = "android"))]
    let [top, right, bottom, left, keyboard] = [0.0; 5];
    laid_out(all, Covered { top, right, bottom, left, keyboard }, titlebar, is_under_keyboard)
}

/// A page with the whole window goes on under the bars, and is told of them. Another is where they leave room. The
/// keyboard makes both lower, unless it is to lie over the page.
fn laid_out(all: Rect, by: Covered, titlebar: Titlebar, is_under_keyboard: bool) -> (Rect, Covered) {
    if titlebar == Titlebar::System {
        return (all.inset([by.top, by.right, by.bottom.max(by.keyboard), by.left]), Covered::default());
    }
    if is_under_keyboard {
        return (all, by);
    }
    let bottom = if by.keyboard > 0.0 { 0.0 } else { by.bottom };
    (all.inset([0.0, 0.0, by.keyboard, 0.0]), Covered { bottom, keyboard: 0.0, ..by })
}

impl Running {
    fn open(&mut self, events: &ActiveEventLoop) -> Result<Open, Box<dyn std::error::Error>> {
        let size = |(w, h): (f32, f32)| LogicalSize::new(w as f64, h as f64);
        let mut attributes = winit::window::Window::default_attributes()
            .with_title(&self.window.title)
            .with_inner_size(size(self.window.size))
            // Accessibility has to be there before anyone sees the window.
            .with_visible(false)
            .with_active(!line::is_launched());
        if let Some(left) = self.left {
            attributes =
                attributes.with_active(left.has_focus).with_maximized(left.is_maximized).with_inner_size(left.size);
            if let Some(at) = left.at {
                attributes = attributes.with_position(at);
            }
        }
        if let Some(min) = self.window.min_size {
            attributes = attributes.with_min_inner_size(size(min));
        }
        if let Some(icon) = &self.window.icon {
            attributes = crate::icon::set(icon, attributes);
        }
        let titlebar = self.window.titlebar;
        let window = Arc::new(events.create_window(titlebar.prepare(attributes))?);
        let access = accesskit_winit::Adapter::with_event_loop_proxy(events, &window, self.proxy.clone());
        let physical = window.inner_size();
        let surface = WindowSurface::new(&mut self.gpu, window.clone(), (physical.width, physical.height))?;

        let scale = window.scale_factor() as f32;
        let (page, covered) = page_of(&window, titlebar, self.window.is_under_keyboard);
        let tree = Tree::new((page.w, page.h), scale);
        tree.set_covered(covered);
        let dark = reactive::Value::new(is_dark(&window));
        let theme = {
            let (tree, dark, themes) = (tree.clone(), dark.clone(), self.themes.clone());
            reactive::effect(move || tree.set_theme(themes(dark.get())))
        };
        let system = System {
            window: window.clone(),
            #[cfg(not(target_os = "android"))]
            clipboard: RefCell::new(None),
        };
        tree.set_host(Rc::new(system));
        let template = self.template.take().ok_or("the window was closed")?;
        let (area, now) = titlebar.arrange(&window);
        tree.set_titlebar(area);
        tree.set_reduced_transparency(reduced_transparency());
        tree.set_reduced_motion(reduced_motion());
        earkeep_framework_view::set_reduced_motion(reduced_motion());
        let shown = reactive::Value::new(now);
        let mut template = template();
        if titlebar::DRAWN && titlebar != Titlebar::System {
            let (window, proxy) = (window.clone(), self.proxy.clone());
            let act = move |control| match control {
                Control::Minimize => window.set_minimized(true),
                Control::Maximize => window.set_maximized(!window.is_maximized()),
                Control::Close => drop(proxy.send_event(Wake::Close)),
            };
            template = Template::Fragment(vec![template, titlebar::controls(shown.clone(), Rc::new(act))]);
        }
        let root = Root::new(&tree, &self.store, template);
        work();
        let mut open = Open {
            window,
            surface: Some(surface),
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
            titlebar,
            is_under_keyboard: self.window.is_under_keyboard,
            shown,
            last_drag: None,
            edge: None,
            // A phone has nothing else to show it from.
            is_hidden: self.window.starts_hidden && !cfg!(target_os = "android"),
            recording: None,
            touch: Touch::default(),
            #[cfg(target_os = "android")]
            is_light: None,
        };
        // The first picture is there when the window appears.
        open.draw(self.gpu.as_ref().expect("made with the surface"));
        #[cfg(target_os = "macos")]
        if open.is_hidden {
            // The app is hidden and not the window, so that a click in the Dock shows it.
            desktop::hide_app();
            open.is_hidden = false;
        }
        if !open.is_hidden {
            open.window.set_visible(true);
        }
        // Both only fail when the event loop has ended.
        let (ask, end) = (self.proxy.clone(), self.proxy.clone());
        let ask = move |request| ask.send_event(Wake::Pilot(request)).is_ok();
        line::start(ask, move || drop(end.send_event(Wake::Quit)));
        Ok(open)
    }

    fn asked(&mut self, request: pilot::Request) {
        let pilot::Request { mut body, reply } = request;
        let (Some(open), Some(gpu)) = (&mut self.open, &self.gpu) else { return };
        let tree = open.tree.clone();
        work();
        open.draw(gpu);
        match body["do"].as_str() {
            Some("record") => return drop(reply.send(open.record(gpu, &body))),
            Some("stop_recording") => {
                return match open.recording.take() {
                    Some(recording) => recording.recorder.end(clock::now(), reply),
                    None => drop(reply.send(Err("nothing is being recorded".into()))),
                };
            }
            _ => {}
        }
        body["is_filmed"] = open.recording.is_some().into();
        let mut turn = || {
            work();
            open.draw(gpu);
        };
        let before = pilot::outline(&tree, false, false);
        let done = match body["do"].as_str() {
            Some("snapshot") => {
                let page = pilot::outline(&tree, body["source"] == true, body["bounds"] == true);
                return drop(reply.send(Ok(page.into())));
            }
            Some("screenshot") => return drop(reply.send(pilot::picture(&tree, &body, &mut turn))),
            Some("theme") => {
                open.dark.set(body["dark"] == true);
                Ok(())
            }
            Some("resize") => {
                let side = |key: &str| body[key].as_f64().filter(|n| (100.0..=10_000.0).contains(n));
                match side("width").zip(side("height")) {
                    Some((width, height)) => {
                        // `None` if the answer comes later, as a `Resized`.
                        if open.window.request_inner_size(LogicalSize::new(width, height)).is_some() {
                            open.resized();
                        }
                        Ok(())
                    }
                    None => Err("`width` and `height` go from 100 to 10000".into()),
                }
            }
            _ => {
                open.lead(true);
                let mut turn = || {
                    work();
                    open.draw(gpu);
                };
                let done = pilot::act(&tree, &body, &mut turn);
                if open.recording.is_some() {
                    open.draw(gpu);
                }
                open.lead(false);
                done
            }
        };
        match done {
            Ok(()) => self.asked = Some(Asked { reply, before, deadline: clock::now() + Duration::from_secs(2) }),
            Err(error) => drop(reply.send(Err(error))),
        }
    }

    /// Answers once nothing runs in the background, or after two seconds if something goes on.
    fn answer(&mut self) {
        let is_due = |a: &mut Asked| executor::in_background() == 0 || clock::now() >= a.deadline;
        let Some(asked) = self.asked.take_if(is_due) else { return };
        let (Some(open), Some(gpu)) = (&mut self.open, &self.gpu) else { return };
        open.draw(gpu);
        work();
        open.draw(gpu);
        let answer = pilot::difference(&asked.before, &pilot::outline(&open.tree, false, false));
        drop(asked.reply.send(Ok(answer.into())));
    }
}

impl Open {
    fn is_hidden(&self) -> bool {
        #[cfg(target_os = "macos")]
        if desktop::is_app_hidden() {
            return true;
        }
        self.is_hidden
    }
    fn show(&mut self, gpu: &Gpu) {
        self.is_hidden = false;
        // What changed meanwhile is there when the window appears.
        self.draw(gpu);
        #[cfg(target_os = "macos")]
        desktop::show_app();
        if self.window.is_minimized() == Some(true) {
            self.window.set_minimized(false);
        }
        self.window.set_visible(true);
        self.window.focus_window();
        self.window.request_redraw();
    }
    fn hide(&mut self) {
        #[cfg(target_os = "macos")]
        desktop::hide_app();
        #[cfg(not(target_os = "macos"))]
        {
            self.is_hidden = true;
            self.window.set_visible(false);
        }
    }

    fn record(&mut self, gpu: &Gpu, body: &serde_json::Value) -> pilot::Answer {
        if let Some(recording) = &self.recording {
            return Err(format!("{} is being recorded: `stop_recording` ends it", recording.recorder.path.display()));
        }
        let of = body["ref"].as_str().map(|name| pilot::find(&self.tree, name)).transpose()?;
        if let Some(id) = of {
            self.tree.scroll_into_view(id);
            work();
            self.draw(gpu);
        }
        let path = std::path::Path::new(body["file"].as_str().ok_or("`file` is missing")?);
        let part = part_of(&self.tree, of).ok_or("it is outside of the window")?;
        let scale = if body["sharp"] == true { 2.0 } else { 1.0 };
        let recorder = Recorder::start(path, part, scale, body["pauses"] == true)?;
        self.recording = Some(Recording { recorder, of, part, is_led: false });
        self.draw(gpu);
        Ok(format!("Recording to {}", path.display()).into())
    }
    fn lead(&mut self, is_led: bool) {
        if let Some(recording) = &mut self.recording {
            recording.is_led = is_led;
        }
    }
    fn film(&mut self, scene: Scene) {
        let Some(recording) = &mut self.recording else { return };
        // What is gone or scrolled away leaves its place.
        recording.part = part_of(&self.tree, recording.of).unwrap_or(recording.part);
        let (part, is_led) = (recording.part, recording.is_led);
        recording.recorder.take(Shot { at: clock::now(), scene, part, pointer: self.tree.pointer(), is_led });
    }

    fn draw(&mut self, gpu: &Gpu) {
        let Some(surface) = &mut self.surface else {
            // It is drawn when there is a window again.
            self.next = Next::Idle;
            return;
        };
        let mut frame = self.tree.frame();
        self.next = if clock::wants_frames() { Next::Now } else { frame.next };
        let (width, height) = frame.scene.size;
        let physical = |v: f32| (v * frame.scene.scale).round() as u32;
        let (mut width, mut height) = (physical(width), physical(height));
        if cfg!(target_os = "android") {
            let (all, scale) = (self.window.inner_size(), frame.scene.scale);
            (width, height) = (all.width, all.height);
            let (at, _) = page_of(&self.window, self.titlebar, self.is_under_keyboard);
            frame.scene = frame.scene.set_in(at.x, at.y, (width as f32 / scale, height as f32 / scale));
        }
        surface.resize(gpu, (width, height));
        if !surface.draw(gpu, &frame.scene) {
            // Covered by other windows, or busy: look again in a while.
            let soon = if self.recording.is_some() && self.next == Next::Now { 16 } else { 200 };
            self.next = Next::At(clock::now() + Duration::from_millis(soon));
        }
        #[cfg(target_os = "android")]
        {
            let paper = frame.scene.background;
            let is_light = paper.r as u32 + paper.g as u32 + paper.b as u32 > 3 * 128;
            if self.is_light.replace(is_light) != Some(is_light) {
                crate::android::set_light(is_light);
            }
        }
        self.film(frame.scene);
        let tree = &self.tree;
        self.access.update_if_active(|| access::describe(tree));
        self.update_ime();
        self.update_cursor();
    }

    fn update_ime(&mut self) {
        let area = self.tree.caret_area();
        if area.is_some() != self.editing {
            self.editing = area.is_some();
            #[cfg(target_os = "android")]
            self.show_keyboard();
            #[cfg(not(target_os = "android"))]
            self.window.set_ime_allowed(self.editing);
        }
        if let Some(area) = area {
            let at = LogicalPosition::new(area.x as f64, area.y as f64);
            self.window.set_ime_cursor_area(at, LogicalSize::new(area.w.max(1.0) as f64, area.h as f64));
        }
    }

    fn update_cursor(&mut self) {
        let cursor = self.tree.cursor();
        if self.edge.is_none() && cursor != self.cursor {
            self.cursor = cursor;
            self.window.set_cursor(keys::cursor(cursor));
        }
    }

    fn resized(&mut self) {
        let (page, covered) = page_of(&self.window, self.titlebar, self.is_under_keyboard);
        let scale = self.window.scale_factor() as f32;
        self.tree.set_covered(covered);
        if page.w > 0.0 && page.h > 0.0 {
            self.tree.resize((page.w, page.h), scale);
        }
        self.arrange();
    }

    /// Does what fingers do.
    fn act(&mut self, acts: Vec<Act>) {
        let (tree, none) = (self.tree.clone(), Modifiers::NONE);
        for act in acts {
            match act {
                Act::Press(at) => tree.pointer_pressed(at, Button::Left, none),
                Act::Move(at) => tree.pointer_moved(at, none),
                Act::Release(at) => {
                    tree.pointer_released(at, Button::Left, none);
                    // No finger stays above the page, so nothing stays as if it was pointed at.
                    tree.pointer_left();
                    #[cfg(target_os = "android")]
                    if self.editing && tree.caret_area().is_some() {
                        // The person may have closed the keyboard, and the field has kept the focus.
                        self.show_keyboard();
                    }
                }
                Act::Cancel => tree.pointer_cancelled(),
                Act::Scroll { at, by } => {
                    let has_scrolled = tree.wheel_scrolls(at, by, none);
                    if !has_scrolled && self.touch.is_flung() {
                        self.touch.stop();
                    }
                    tree.pointer_left();
                }
                Act::Zoom { at, by } => {
                    tree.wheel(at, zooming(by), Modifiers { ctrl: true, ..none });
                    tree.pointer_left();
                }
                Act::Menu(at) => {
                    tree.pointer_pressed(at, Button::Right, none);
                    tree.pointer_released(at, Button::Right, none);
                    tree.pointer_left();
                }
            }
        }
    }

    #[cfg(target_os = "android")]
    fn show_keyboard(&self) {
        let (mut is_secret, mut is_multiline) = (false, false);
        self.tree.semantics().walk(&mut |s| {
            if s.focused {
                (is_secret, is_multiline) = (s.masked, s.multiline);
            }
        });
        crate::android::type_text(self.editing, is_secret, is_multiline);
    }

    /// The system puts its buttons back when it lays the window out.
    fn arrange(&mut self) {
        if self.titlebar != Titlebar::System {
            let (area, shown) = self.titlebar.arrange(&self.window);
            self.tree.set_titlebar(area);
            self.shown.set(shown);
        }
    }

    /// A window without a frame is resized by the edges of its page.
    fn update_edge(&mut self) {
        let Shown { maximized, fullscreen, .. } = self.shown.get();
        let has = titlebar::DRAWN && self.titlebar != Titlebar::System && !maximized && !fullscreen;
        let edge = has.then(|| titlebar::edge(self.pointer, self.tree.size())).flatten();
        if edge != self.edge {
            self.edge = edge;
            self.window.set_cursor(match edge {
                Some(edge) => winit::window::CursorIcon::from(edge),
                None => keys::cursor(self.cursor),
            });
        }
    }

    /// Returns whether the press was for the window and not for the page.
    fn press_window(&mut self, button: Button) -> bool {
        const AGAIN: Duration = Duration::from_millis(400);
        if let (Some(edge), Button::Left) = (self.edge, button) {
            return self.window.drag_resize_window(edge).is_ok();
        }
        if self.titlebar == Titlebar::System || !self.tree.drags_window(self.pointer) {
            return false;
        }
        match button {
            Button::Left => {
                // Menus close, and fields lose the focus, as with any press beside them.
                self.tree.pointer_pressed(self.pointer, button, self.modifiers);
                self.tree.pointer_released(self.pointer, button, self.modifiers);
                let now = clock::now();
                let (last, at) = (self.last_drag.take(), self.pointer);
                if last.is_some_and(|(then, there)| now.saturating_sub(then) < AGAIN && there.distance(at) < 4.0) {
                    self.window.set_maximized(!self.window.is_maximized());
                } else {
                    self.last_drag = Some((now, at));
                    drop(self.window.drag_window());
                }
            }
            Button::Right => self.window.show_window_menu(LogicalPosition::new(self.pointer.x, self.pointer.y)),
            _ => return false,
        }
        true
    }
}

impl Running {
    /// What the button to close the window does.
    fn leave(&mut self, events: &ActiveEventLoop) {
        match &mut self.open {
            Some(open) if self.window.hides_when_closed => open.hide(),
            _ => self.close(events),
        }
    }
    /// Returns whether the app goes on.
    fn obey(&mut self, events: &ActiveEventLoop) -> bool {
        for ask in desktop::asked() {
            let (Some(open), Some(gpu)) = (&mut self.open, &self.gpu) else { return false };
            match ask {
                Ask::Show => open.show(gpu),
                Ask::Hide => open.hide(),
                Ask::Toggle if open.window.has_focus() && !open.is_hidden() => open.hide(),
                Ask::Toggle => open.show(gpu),
                Ask::Quit => {
                    self.close(events);
                    return false;
                }
            }
        }
        true
    }
    /// Lets the tray and the rest follow the values they read, and what they call change values again.
    fn follow(&mut self) {
        let is_dark = self.open.as_ref().is_some_and(|o| is_dark(&o.window));
        for _ in 0..10 {
            if !self.desktop.follow(is_dark) {
                break;
            }
            work();
        }
    }

    #[cfg(target_os = "android")]
    fn hear(&mut self, events: &ActiveEventLoop, said: crate::android::Said) {
        use crate::android::Said;
        let Some(open) = &mut self.open else {
            if said == Said::End {
                self.close(events);
            }
            return;
        };
        let press = |key: &str| {
            open.tree.key_pressed(earkeep_framework_tree::KeyPress { key: key.into(), ..Default::default() });
        };
        match said {
            Said::Commit(text) => open.tree.commit(&text),
            Said::Compose(text) => {
                let end = text.len();
                open.tree.compose(&text, Some((end, end)));
            }
            Said::Erase(before, after) => {
                (0..before).for_each(|_| press("Backspace"));
                (0..after).for_each(|_| press("Delete"));
            }
            Said::Cover => {
                open.resized();
                // The keyboard may have come up over the field.
                if let Some(id) = open.tree.focused().filter(|_| open.editing) {
                    open.tree.update();
                    open.tree.scroll_into_view(id);
                }
            }
            Said::End => self.close(events),
        }
    }

    fn close(&mut self, events: &ActiveEventLoop) {
        if let Some(recording) = self.open.as_mut().and_then(|o| o.recording.take()) {
            recording.recorder.finish(clock::now());
        }
        // Views first, then services: each may still use what is below it.
        self.open = None;
        self.desktop = Desktop::new(Wanted::default());
        self.store.end();
        events.exit();
    }
}

impl ApplicationHandler<Wake> for Running {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if let Some(open) = self.open.as_mut().filter(|o| o.surface.is_none()) {
            let size = open.window.inner_size();
            match WindowSurface::new(&mut self.gpu, open.window.clone(), (size.width, size.height)) {
                Ok(surface) => open.surface = Some(surface),
                Err(error) => {
                    eprintln!("the window cannot be opened again: {error}");
                    return self.close(events);
                }
            }
            open.resized();
            open.window.request_redraw();
        }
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

    /// Only Android does this: the window is gone, and the app and its page stay.
    fn suspended(&mut self, _: &ActiveEventLoop) {
        if let Some(open) = &mut self.open {
            let acts = open.touch.cancelled();
            open.act(acts);
            open.surface = None;
        }
    }

    fn user_event(&mut self, events: &ActiveEventLoop, wake: Wake) {
        let wake = match wake {
            #[cfg(target_os = "android")]
            Wake::Android(said) => return self.hear(events, said),
            Wake::Close => return self.leave(events),
            Wake::Quit => return self.close(events),
            Wake::Pilot(request) => return self.asked(request),
            Wake::Tray => return self.desktop.clicked().into_iter().for_each(|act| act()),
            Wake::Hotkey(id) => return self.desktop.pressed(id).into_iter().for_each(|act| act()),
            Wake::Menu(id) => {
                return match (self.desktop.chosen(&id), &self.open) {
                    (Some(menus::Act::Run(act)), _) => act(),
                    (Some(menus::Act::Press(keys)), Some(open)) => {
                        open.tree.key_pressed(keys.clone());
                        open.tree.key_released(keys);
                    }
                    _ => {}
                };
            }
            other => other,
        };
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
        if open.recording.is_some()
            && matches!(
                event,
                WindowEvent::CursorMoved { .. } | WindowEvent::CursorLeft { .. } | WindowEvent::MouseInput { .. }
            )
        {
            // The pointer is in the video, also where the page does not follow it.
            open.window.request_redraw();
        }
        match event {
            WindowEvent::CloseRequested => self.leave(events),
            WindowEvent::RedrawRequested => {
                clock::run_frame();
                if open.touch.is_flung() {
                    let acts = open.touch.pass(clock::now());
                    open.act(acts);
                }
                work();
                open.draw(gpu);
            }
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => open.resized(),
            WindowEvent::ThemeChanged(theme) => {
                open.dark.set(theme == winit::window::Theme::Dark);
                open.arrange();
            }
            // Shown again, also by the system: what waited for that goes on.
            WindowEvent::Occluded(false) => open.window.request_redraw(),
            WindowEvent::Focused(_) => {
                // Who changes the setting comes back to the window.
                open.tree.set_reduced_transparency(reduced_transparency());
                open.tree.set_reduced_motion(reduced_motion());
                earkeep_framework_view::set_reduced_motion(reduced_motion());
                open.arrange();
            }
            WindowEvent::ModifiersChanged(now) => {
                let state = now.state();
                open.modifiers = Modifiers {
                    shift: state.shift_key(),
                    ctrl: state.control_key(),
                    alt: state.alt_key(),
                    meta: state.super_key(),
                };
            }
            #[cfg(target_os = "android")]
            WindowEvent::KeyboardInput { event, .. } if keys::is_back(&event) => {
                if event.state == ElementState::Pressed && !tree.go_back() {
                    self.close(events);
                }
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
                open.update_edge();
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
                    ElementState::Pressed if open.press_window(button) => {}
                    ElementState::Pressed => tree.pointer_pressed(open.pointer, button, modifiers),
                    ElementState::Released => tree.pointer_released(open.pointer, button, modifiers),
                }
            }
            WindowEvent::PinchGesture { delta, .. } => {
                tree.wheel(open.pointer, zooming(1.0 + delta as f32), Modifiers { ctrl: true, ..modifiers });
            }
            WindowEvent::Touch(touch) => {
                let at = touch.location.to_logical::<f32>(open.window.scale_factor());
                let (page, _) = page_of(&open.window, open.titlebar, open.is_under_keyboard);
                let (at, now) = (Point::new(at.x - page.x, at.y - page.y), clock::now());
                let acts = match touch.phase {
                    TouchPhase::Started => open.touch.down(touch.id, at, now, || tree.scrolls_by_touch(at)),
                    TouchPhase::Moved => open.touch.moved(touch.id, at, now),
                    TouchPhase::Ended => open.touch.up(touch.id, at, now),
                    TouchPhase::Cancelled => open.touch.cancelled(),
                };
                open.act(acts);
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
        self.follow();
        if !self.obey(events) {
            return;
        }
        self.answer();
        if let (Some(program), Some(open)) = (restart::asked(), &self.open) {
            self.next = Some((program, restart::Place::of(&open.window)));
            return self.close(events);
        }
        let Some(open) = &mut self.open else { return };
        if self.live.poll() {
            open.tree.restyle_all();
        }
        #[cfg(target_os = "android")]
        open.dark.set(is_dark(&open.window));
        let now = clock::now();
        if open.touch.next().is_some_and(|at| at <= now) {
            let acts = open.touch.pass(now);
            open.act(acts);
        }
        if open.next == Next::Idle && (clock::wants_frames() || open.touch.is_flung()) {
            open.next = Next::Now;
        }
        let due = match open.next {
            // Nobody sees it, and there is nothing to draw on.
            _ if open.is_hidden() => None,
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
        let asked = self.asked.as_ref().map(|a| a.deadline);
        let wake = [due, clock::next_deadline(), live, asked, open.touch.next()].into_iter().flatten().min();
        events.set_control_flow(match wake {
            Some(time) => ControlFlow::WaitUntil(Instant::now() + time.saturating_sub(now)),
            None => ControlFlow::Wait,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_goes_under_the_bars_of_a_phone_if_it_has_the_whole_window() {
        let all = Rect::new(0.0, 0.0, 400.0, 900.0);
        let bars = Covered { top: 50.0, bottom: 24.0, ..Default::default() };
        let typing = Covered { keyboard: 330.0, ..bars };
        let whole = Titlebar::Page(None);
        assert_eq!(laid_out(all, bars, Titlebar::System, false).0, Rect::new(0.0, 50.0, 400.0, 826.0));
        assert_eq!(laid_out(all, typing, Titlebar::System, false).0, Rect::new(0.0, 50.0, 400.0, 520.0));
        assert_eq!(laid_out(all, bars, whole, false), (all, bars));
        let above = Covered { top: 50.0, ..Default::default() };
        assert_eq!(laid_out(all, typing, whole, false), (Rect::new(0.0, 0.0, 400.0, 570.0), above));
        assert_eq!(laid_out(all, typing, whole, true), (all, typing));
    }
}
