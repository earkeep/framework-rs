use std::{
    cell::RefCell,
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
#[cfg(not(target_os = "ios"))]
use earkeep_framework_tree::Typing;
use earkeep_framework_tree::{Button, Covered, Grip, Host, Modifiers, Next, NodeId, Tag, Tree, WebPage};
use earkeep_framework_view::{Root, Template, View};
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalPosition, LogicalSize, PhysicalPosition},
    event::{ElementState, Ime, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy},
    window::{ResizeDirection, WindowId},
};

#[cfg(target_os = "android")]
use crate::typed::Typed;
use crate::{
    access,
    desktop::{self, Ask, Desktop, Wanted},
    film::{Recorder, Shot},
    hotkeys::Hotkey,
    keys, line,
    live::LiveStyles,
    main_menu::MainMenu,
    menus,
    phase::Phase,
    pilot, restart,
    titlebar::{self, Control, Shown, Titlebar},
    touch::{Act, Touch},
    tray::Tray,
    web,
    windows::{Pages, Wanted as WantedWindows, Windows},
};

/// A window of an app.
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
    /// window back: a [`Tray`], a [`Hotkey`], or on macOS the Dock. Of several windows only the last one stays so.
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
type Phases = Box<dyn Fn(Phase)>;
type GoesOn = Box<dyn Fn() -> bool>;

/// An app and what it gets from outside, `B`: everything its containers need from above.
pub struct App<B> {
    boundary: B,
    window: Window,
    themes: Themes,
    tokens: fn(&str) -> Option<AnyToken>,
    desktop: Wanted,
    phases: Option<Phases>,
    goes_on: Option<GoesOn>,
}

impl<B: Boundary> App<B> {
    pub fn new(boundary: B) -> Self {
        let themes = Rc::new(|dark| if dark { Theme::dark() } else { Theme::light() });
        Self {
            boundary,
            window: Window::titled("App"),
            themes,
            tokens: token::find,
            desktop: Wanted::default(),
            phases: None,
            goes_on: None,
        }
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

    /// Hears when a phone hides the app, shows it again, and ends it. The system waits a moment for what is done in it, so
    /// it is the place to save what was typed. On a computer there is only [`Phase::Ending`].
    pub fn on_phase(mut self, hears: impl Fn(Phase) + 'static) -> Self {
        self.phases = Some(Box::new(hears));
        self
    }
    /// Whether the app goes on without a window on Android, when the person swipes it away or the system takes its activity
    /// back: while it records or plays something. The page stays as it is, and is there again when the person returns.
    ///
    /// It is asked at that moment. Android ends the process soon anyway, unless a foreground service of the app runs, and
    /// the manifest has to name `Earkeep_onCreate`: see `docs/android.md`. Elsewhere this does nothing.
    pub fn goes_on(mut self, goes_on: impl Fn() -> bool + 'static) -> Self {
        self.goes_on = Some(Box::new(goes_on));
        self
    }

    /// Opens the window with the view `V`, and returns when it is closed.
    pub fn run<V: View<Props = ()> + MountIn<B>>(self) {
        let window = self.window.clone();
        self.run_windows::<V, ()>(Windows::new([()]), move |()| (window.clone(), ()));
    }

    /// Opens a window with the view `V` for each of `windows`, and follows as they come and go. Returns when the last one
    /// is closed.
    ///
    /// `each` says how the window is and what its view gets. When a [`Value`](earkeep_framework_reactive::Value) that it
    /// read has changed, it is asked again for the title; the rest stays as it was when the window opened. What
    /// [`window`](Self::window) says is not used.
    ///
    /// All windows share what the app gets from outside. A container of the view is made for each window anew.
    ///
    /// Android shows one at a time, the one opened last.
    pub fn run_windows<V: View + MountIn<B>, T: Clone + PartialEq + 'static>(
        self,
        windows: Windows<T>,
        each: impl Fn(&T) -> (Window, V::Props) + 'static,
    ) {
        let windows: Rc<dyn WantedWindows> = Rc::new(Pages::<V, T>::new(windows, each));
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
        if windows.all().first().and_then(|id| windows.window(*id)).is_some_and(|w| w.starts_hidden) {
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
            windows,
            themes: self.themes,
            proxy,
            gpu: None,
            open: Vec::new(),
            front: None,
            led: None,
            has_started: false,
            is_over: false,
            is_resumed: false,
            live: LiveStyles::new(self.tokens),
            asked: None,
            left,
            next: None,
            phases: self.phases,
            phase: Phase::Shown,
            #[cfg(target_os = "android")]
            goes_on: self.goes_on,
        };
        #[cfg(not(target_os = "android"))]
        drop(self.goes_on);
        events.run_app(&mut running).expect("the event loop runs");
        if let Some((program, place)) = running.next.take() {
            restart::exchange(&program, place);
        }
    }
}

#[derive(Debug)]
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
pub enum Wake {
    /// A background task has finished, or something else needs a turn.
    Work,
    Access(accesskit_winit::Event),
    /// The app's own close button.
    Close(WindowId),
    Quit,
    /// An entry of a menu that the system draws.
    Menu(String),
    Tray,
    Hotkey(u32),
    Pilot(pilot::Request),
    Web(web::Said),
    #[cfg(target_os = "android")]
    Android(crate::android::Said),
    #[cfg(target_os = "ios")]
    Ios,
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
    {
        let pages = sender();
        web::listen(move |said| pages(Wake::Web(said)));
    }
    #[cfg(target_os = "android")]
    {
        let android = sender();
        crate::android::listen(move |said| android(Wake::Android(said)));
    }
    #[cfg(target_os = "ios")]
    {
        let ios = sender();
        crate::ios::listen(move || ios(Wake::Ios));
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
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
    windows: Rc<dyn WantedWindows>,
    themes: Themes,
    proxy: EventLoopProxy<Wake>,
    gpu: Option<Gpu>,
    open: Vec<Open>,
    /// The window that had the focus last.
    front: Option<u64>,
    /// The window that an agent uses.
    led: Option<u64>,
    /// Whether there has been a window.
    has_started: bool,
    /// Whether the system has said that the app is resumed, and not that it is suspended since.
    is_resumed: bool,
    is_over: bool,
    live: LiveStyles,
    asked: Option<Asked>,
    /// Where the window of the program before this one was.
    left: Option<restart::Place>,
    /// The program that takes over.
    next: Option<(std::path::PathBuf, restart::Place)>,
    phases: Option<Phases>,
    phase: Phase,
    #[cfg(target_os = "android")]
    goes_on: Option<GoesOn>,
}

/// What an agent did, to be answered once the page has followed.
struct Asked {
    window: u64,
    reply: std::sync::mpsc::Sender<pilot::Answer>,
    before: String,
    deadline: Duration,
}

struct Open {
    /// Its number among the windows of the app.
    id: u64,
    window: Arc<winit::window::Window>,
    /// Android takes it away while the app is not seen.
    surface: Option<WindowSurface>,
    access: accesskit_winit::Adapter,
    tree: Tree,
    dark: reactive::Value<bool>,
    _theme: reactive::Effect,
    _title: reactive::Effect,
    _root: Root,
    modifiers: Modifiers,
    pointer: Point,
    next: Next,
    cursor: Cursor,
    editing: bool,
    /// What has the focus, and the input in it, when the keyboard was last told.
    #[cfg(not(target_os = "ios"))]
    typing_in: Option<(Option<NodeId>, Option<(NodeId, bool)>, Typing)>,
    /// What the keyboard has as the text of the input, and how much it has told.
    #[cfg(target_os = "android")]
    held: (Typed, i32),
    /// The input method is composing a word, as far as it knows.
    #[cfg(not(target_os = "ios"))]
    composes: bool,
    /// What was composed is gone, unless the finished text comes next.
    #[cfg(not(target_os = "ios"))]
    unmarks: bool,
    titlebar: Titlebar,
    is_under_keyboard: bool,
    shown: reactive::Value<Shown>,
    /// The last press on a part that moves the window.
    last_drag: Option<(Duration, Point)>,
    /// The edge under the pointer.
    edge: Option<ResizeDirection>,
    hides_when_closed: bool,
    is_hidden: bool,
    recording: Option<Recording>,
    touch: Touch,
    /// Android shows its menu for the text that is selected.
    #[cfg(target_os = "android")]
    has_text_menu: bool,
    /// The page of the web that has the keys.
    web: Option<u64>,
    /// The one under the pointer, and the one in which a button or a finger is down.
    web_under: Option<u64>,
    web_held: Option<u64>,
    /// The list of a `<select>` that is open.
    #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
    choice: reactive::Value<Option<web::Choice>>,
    /// How many fingers are on that one.
    #[cfg(target_os = "android")]
    web_fingers: usize,
    /// Whether the page was light when the system's bars were last told.
    #[cfg(any(target_os = "android", target_os = "ios"))]
    is_light: Option<bool>,
    /// The keyboard of iOS comes or goes, and the page follows it.
    #[cfg(target_os = "ios")]
    slides: bool,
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
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    clipboard: RefCell<Option<arboard::Clipboard>>,
}
#[cfg(not(any(target_os = "android", target_os = "ios")))]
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
        #[cfg(target_os = "ios")]
        crate::ios::copy(text);
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        self.clipboard(|c| c.set_text(text));
    }
    fn open(&self, url: &str) {
        #[cfg(target_os = "android")]
        crate::android::open(url);
        #[cfg(target_os = "ios")]
        crate::ios::open(url);
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        browse(url);
    }
    fn paste(&self) -> Option<String> {
        #[cfg(target_os = "android")]
        return crate::android::paste();
        #[cfg(target_os = "ios")]
        return crate::ios::paste();
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        self.clipboard(|c| c.get_text())
    }
}

/// Asks the system for its browser. No shell reads the address.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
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
        // What an address has in it may be private, and others can read the log.
        // It has to be waited for, or it stays as a zombie.
        Ok(mut child) => drop(std::thread::spawn(move || child.wait())),
        Err(error) => eprintln!("an address cannot be opened: {error}"),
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

/// The system's setting. Only macOS and iOS are asked.
fn reduced_transparency() -> bool {
    #[cfg(target_os = "macos")]
    return objc2_app_kit::NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceTransparency();
    #[cfg(target_os = "ios")]
    return crate::ios::is_opaque();
    #[cfg(not(any(target_os = "macos", target_os = "ios")))]
    false
}

/// The system's setting. Only macOS, iOS and Android are asked.
fn reduced_motion() -> bool {
    #[cfg(target_os = "macos")]
    return objc2_app_kit::NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion();
    #[cfg(target_os = "android")]
    return crate::android::is_still();
    #[cfg(target_os = "ios")]
    return crate::ios::is_still();
    #[cfg(not(any(target_os = "macos", target_os = "android", target_os = "ios")))]
    false
}

/// The keyboard only knows where a selection starts and ends.
#[cfg(target_os = "android")]
fn held(written: earkeep_framework_tree::Written) -> Typed {
    let (a, b) = written.caret;
    Typed { text: written.text, caret: (a.min(b), a.max(b)), composed: None }
}

/// winit does not know it on Android and iOS.
fn is_dark(window: &winit::window::Window) -> bool {
    #[cfg(target_os = "android")]
    let is_dark = crate::android::is_dark();
    #[cfg(target_os = "ios")]
    let is_dark = crate::ios::is_dark(window);
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    let is_dark = false;
    is_dark || window.theme() == Some(winit::window::Theme::Dark)
}

/// A little below and to the right of another window, so that both are seen. `None` leaves it to the system.
fn beside(window: &winit::window::Window) -> Option<PhysicalPosition<i32>> {
    const STEP: f64 = 28.0;
    if window.is_maximized() || window.fullscreen().is_some() {
        return None;
    }
    let (at, size, screen) = (window.outer_position().ok()?, window.outer_size(), window.current_monitor()?);
    let by = (STEP * window.scale_factor()).round() as i32;
    let at = PhysicalPosition::new(at.x + by, at.y + by);
    let end = |start: i32, length: u32| i64::from(start) + i64::from(length);
    let fits = end(at.x, size.width) <= end(screen.position().x, screen.size().width)
        && end(at.y, size.height) <= end(screen.position().y, screen.size().height);
    fits.then_some(at)
}

/// The whole window, in physical pixels. On iOS winit calls only what the bars leave free the inner size.
fn size_of(window: &winit::window::Window) -> winit::dpi::PhysicalSize<u32> {
    if cfg!(target_os = "ios") { window.outer_size() } else { window.inner_size() }
}

/// Where the page is in the window, in logical pixels, and what of it is covered.
fn page_of(window: &winit::window::Window, titlebar: Titlebar, is_under_keyboard: bool) -> (Rect, Covered) {
    let (size, scale) = (size_of(window), window.scale_factor() as f32);
    let all = Rect::new(0.0, 0.0, size.width as f32 / scale, size.height as f32 / scale);
    #[cfg(target_os = "android")]
    let [top, right, bottom, left, keyboard] = crate::android::covered().map(|side| side as f32 / scale);
    #[cfg(target_os = "ios")]
    let [top, right, bottom, left, keyboard] = crate::ios::covered(window);
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    let [top, right, bottom, left, keyboard] = [0.0; 5];
    #[cfg(any(target_os = "android", target_os = "ios"))]
    earkeep_framework_view::set_keyboard_height(keyboard);
    laid_out(all, Covered { top, right, bottom, left, keyboard }, titlebar, is_under_keyboard)
}

/// Where screen readers find the page. iOS counts in physical pixels, from the corner of the screen.
fn accessible_at(window: &winit::window::Window, titlebar: Titlebar, is_under_keyboard: bool) -> accesskit::Affine {
    if !cfg!(target_os = "ios") {
        return accesskit::Affine::IDENTITY;
    }
    let ((page, _), scale) = (page_of(window, titlebar, is_under_keyboard), window.scale_factor());
    accesskit::Affine::new([scale, 0.0, 0.0, scale, f64::from(page.x) * scale, f64::from(page.y) * scale])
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
    fn index(&self, id: u64) -> Option<usize> {
        self.open.iter().position(|o| o.id == id)
    }
    fn index_of(&self, window: WindowId) -> Option<usize> {
        self.open.iter().position(|o| o.window.id() == window)
    }
    /// The window with the focus, or the one that had it last.
    fn front(&self) -> Option<usize> {
        self.front.and_then(|id| self.index(id)).or_else(|| self.open.len().checked_sub(1))
    }

    /// Opens and closes windows until there are those that the app wants. Without any it ends.
    fn arrange(&mut self, events: &ActiveEventLoop) {
        if self.is_over {
            return;
        }
        // There is nothing to draw on yet, or not now: `resumed` comes here when there is.
        #[cfg(target_os = "android")]
        if crate::android::app().native_window().is_none() {
            return;
        }
        // A page that opens or closes may ask for more. The limit keeps the app alive whatever it does.
        for _ in 0..100 {
            let mut wanted = self.windows.all();
            if cfg!(any(target_os = "android", target_os = "ios")) {
                wanted.drain(..wanted.len().saturating_sub(1));
            }
            if let Some(gone) = self.open.iter().position(|o| !wanted.contains(&o.id)) {
                self.open.remove(gone).end();
                work();
                continue;
            }
            let Some(new) = wanted.iter().copied().find(|id| self.index(*id).is_none()) else { break };
            // Android has no window to draw on before it says that the app is resumed, nor after it is suspended.
            if cfg!(target_os = "android") && !self.is_resumed {
                return;
            }
            match self.open(events, new) {
                Ok(open) => self.open.push(open),
                Err(error) => {
                    eprintln!("the window cannot be opened: {error}");
                    self.windows.closed(new);
                }
            }
        }
        if self.open.is_empty() {
            return self.close(events);
        }
        // A new window is in front by itself.
        let front = self.windows.front().and_then(|id| self.index(id));
        if let (Some(at), Some(gpu)) = (front, &self.gpu)
            && !self.open[at].window.has_focus()
        {
            self.open[at].show(gpu);
        }
    }

    fn open(&mut self, events: &ActiveEventLoop, id: u64) -> Result<Open, Box<dyn std::error::Error>> {
        let (wanted, template) = self.windows.page(id).ok_or("it was closed")?;
        let size = |(w, h): (f32, f32)| LogicalSize::new(w as f64, h as f64);
        let mut attributes = winit::window::Window::default_attributes()
            .with_title(&wanted.title)
            .with_inner_size(size(wanted.size))
            // Accessibility has to be there before anyone sees the window.
            .with_visible(false)
            .with_active(!line::is_launched());
        if let Some(beside) = self.front().and_then(|front| beside(&self.open[front].window)) {
            attributes = attributes.with_position(beside);
        }
        // Only the first window takes the place of the one before.
        if let Some(left) = self.left.take() {
            attributes =
                attributes.with_active(left.has_focus).with_maximized(left.is_maximized).with_inner_size(left.size);
            if let Some(at) = left.at {
                attributes = attributes.with_position(at);
            }
        }
        if let Some(min) = wanted.min_size {
            attributes = attributes.with_min_inner_size(size(min));
        }
        if let Some(icon) = &wanted.icon {
            attributes = crate::icon::set(icon, attributes);
        }
        if cfg!(target_os = "ios") {
            // It would be as large as was asked, and not as the screen.
            attributes.inner_size = None;
            attributes.min_inner_size = None;
        }
        let titlebar = wanted.titlebar;
        let window = Arc::new(events.create_window(titlebar.prepare(attributes))?);
        let access = accesskit_winit::Adapter::with_event_loop_proxy(events, &window, self.proxy.clone());
        let physical = size_of(&window);
        let surface = WindowSurface::new(&mut self.gpu, window.clone(), (physical.width, physical.height))?;

        let scale = window.scale_factor() as f32;
        let (page, covered) = page_of(&window, titlebar, wanted.is_under_keyboard);
        let tree = Tree::new((page.w, page.h), scale);
        tree.set_covered(covered);
        #[cfg(target_os = "ios")]
        tree.set_grip_look(earkeep_framework_tree::GripLook::Pins);
        let dark = reactive::Value::new(is_dark(&window));
        let theme = {
            let (tree, dark, themes) = (tree.clone(), dark.clone(), self.themes.clone());
            reactive::effect(move || tree.set_theme(themes(dark.get())))
        };
        let system = System {
            window: window.clone(),
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            clipboard: RefCell::new(None),
        };
        tree.set_host(Rc::new(system));
        let (area, now) = titlebar.arrange(&window);
        tree.set_titlebar(area);
        #[cfg(target_os = "android")]
        tree.set_text_scale(crate::android::text_scale());
        #[cfg(target_os = "ios")]
        tree.set_text_scale(crate::ios::text_scale());
        tree.set_reduced_transparency(reduced_transparency());
        tree.set_reduced_motion(reduced_motion());
        earkeep_framework_view::set_reduced_motion(reduced_motion());
        let shown = reactive::Value::new(now);
        let mut template = template;
        if titlebar::DRAWN && titlebar != Titlebar::System {
            let (window, proxy) = (window.clone(), self.proxy.clone());
            let act = move |control| match control {
                Control::Minimize => window.set_minimized(true),
                Control::Maximize => window.set_maximized(!window.is_maximized()),
                Control::Close => drop(proxy.send_event(Wake::Close(window.id()))),
            };
            template = Template::Fragment(vec![template, titlebar::controls(shown.clone(), Rc::new(act))]);
        }
        #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
        let choice = reactive::Value::new(None);
        #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
        {
            let (tree, shown) = (tree.clone(), choice.clone());
            let act = move |page, entry| {
                shown.set(None);
                web::choose(page, entry);
            };
            let list = web::choices(choice.clone(), move || tree.size().1, Rc::new(act));
            template = Template::Fragment(vec![template, list]);
        }
        let root = Root::new(&tree, &self.store, template);
        work();
        let title = {
            let (window, windows, last) = (window.clone(), self.windows.clone(), RefCell::new(wanted.title.clone()));
            reactive::effect(move || {
                let Some(wanted) = windows.window(id) else { return };
                if last.replace(wanted.title.clone()) != wanted.title {
                    window.set_title(&wanted.title);
                }
            })
        };
        let mut open = Open {
            id,
            window,
            surface: Some(surface),
            access,
            tree,
            dark,
            _theme: theme,
            _title: title,
            _root: root,
            modifiers: Modifiers::NONE,
            pointer: Point::default(),
            next: Next::Idle,
            cursor: Cursor::Default,
            editing: false,
            #[cfg(not(target_os = "ios"))]
            typing_in: None,
            #[cfg(target_os = "android")]
            held: Default::default(),
            #[cfg(not(target_os = "ios"))]
            composes: false,
            #[cfg(not(target_os = "ios"))]
            unmarks: false,
            titlebar,
            is_under_keyboard: wanted.is_under_keyboard,
            shown,
            last_drag: None,
            edge: None,
            hides_when_closed: wanted.hides_when_closed,
            // A phone has nothing else to show it from.
            is_hidden: wanted.starts_hidden && !cfg!(any(target_os = "android", target_os = "ios")),
            recording: None,
            touch: Touch::default(),
            #[cfg(target_os = "android")]
            has_text_menu: false,
            web: None,
            web_under: None,
            web_held: None,
            #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
            choice,
            #[cfg(target_os = "android")]
            web_fingers: 0,
            #[cfg(any(target_os = "android", target_os = "ios"))]
            is_light: None,
            #[cfg(target_os = "ios")]
            slides: false,
        };
        // The first picture is there when the window appears.
        open.draw(self.gpu.as_ref().expect("made with the surface"));
        #[cfg(target_os = "ios")]
        {
            crate::ios::show(&open.window);
            open.update_ime();
        }
        #[cfg(target_os = "macos")]
        if open.is_hidden {
            // The app is hidden and not the window, so that a click in the Dock shows it.
            desktop::hide_app();
            open.is_hidden = false;
        }
        if !open.is_hidden {
            open.window.set_visible(true);
        }
        if self.has_started {
            return Ok(open);
        }
        self.has_started = true;
        // Both only fail when the event loop has ended.
        let (ask, end) = (self.proxy.clone(), self.proxy.clone());
        let ask = move |request| ask.send_event(Wake::Pilot(request)).is_ok();
        line::start(ask, move || drop(end.send_event(Wake::Quit)));
        Ok(open)
    }

    fn asked(&mut self, request: pilot::Request) {
        let pilot::Request { mut body, reply } = request;
        let at = match body["window"].as_u64() {
            Some(id) => self.index(id),
            // The refs that an agent has are of this one.
            None => self.led.and_then(|id| self.index(id)).or_else(|| self.front()),
        };
        let Some(at) = at else {
            let all = self.list(None).unwrap_or_else(|| "there is only one".into());
            return drop(reply.send(Err(format!("no window {}. {all}", body["window"]))));
        };
        self.led = Some(self.open[at].id);
        let list = self.list(self.led);
        let (open, Some(gpu)) = (&mut self.open[at], &self.gpu) else { return };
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
                let page = list.map_or(page.clone(), |list| format!("{list}\n{page}"));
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
            Ok(()) => {
                self.asked = Some(Asked {
                    window: open.id,
                    reply,
                    before: before + &list.unwrap_or_default(),
                    deadline: clock::now() + Duration::from_secs(2),
                })
            }
            Err(error) => drop(reply.send(Err(error))),
        }
    }

    /// The windows, for an agent, if there are several.
    fn list(&self, used: Option<u64>) -> Option<String> {
        let one = |o: &Open| {
            let title = self.windows.window(o.id).map(|w| w.title).unwrap_or_default();
            format!("{} {title:?}{}", o.id, if used == Some(o.id) { " (this one)" } else { "" })
        };
        let all: Vec<_> = self.open.iter().map(one).collect();
        (all.len() > 1).then(|| format!("Windows: {}", all.join(", ")))
    }

    /// Answers once nothing runs in the background, or after two seconds if something goes on.
    fn answer(&mut self) {
        let is_due = |a: &mut Asked| executor::in_background() == 0 || clock::now() >= a.deadline;
        let Some(asked) = self.asked.take_if(is_due) else { return };
        let list = self.list(Some(asked.window)).unwrap_or_default();
        let Some(at) = self.index(asked.window) else {
            return drop(asked.reply.send(Ok(format!("Done. The window is closed. {list}").into())));
        };
        let (open, Some(gpu)) = (&mut self.open[at], &self.gpu) else { return };
        open.draw(gpu);
        work();
        open.draw(gpu);
        let after = pilot::outline(&open.tree, false, false) + &list;
        let answer = pilot::difference(&asked.before, &after);
        drop(asked.reply.send(Ok(answer.into())));
    }
}

impl Open {
    /// Closes it: the end of a video is kept, and the views say goodbye.
    fn end(mut self) {
        if let Some(recording) = self.recording.take() {
            recording.recorder.finish(clock::now());
        }
    }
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
        if cfg!(any(target_os = "android", target_os = "ios")) {
            let (all, scale) = (size_of(&self.window), frame.scene.scale);
            (width, height) = (all.width, all.height);
            let (at, _) = page_of(&self.window, self.titlebar, self.is_under_keyboard);
            frame.scene = frame.scene.set_in(at.x, at.y, (width as f32 / scale, height as f32 / scale));
        }
        web::paint(&mut frame.scene);
        #[cfg(target_os = "windows")]
        if let Some(visual) = web::under(&self.window, &frame.scene) {
            // SAFETY: it is a visual, and the surface keeps it.
            match unsafe { WindowSurface::in_visual(gpu, visual, (width, height)) } {
                Ok(new) => *surface = new,
                Err(error) => eprintln!("pages of the web cannot be shown: {error}"),
            }
        }
        surface.resize(gpu, (width, height));
        if !surface.draw(gpu, &frame.scene) {
            // Covered by other windows, or busy: look again in a while.
            let soon = if self.recording.is_some() && self.next == Next::Now { 16 } else { 200 };
            self.next = Next::At(clock::now() + Duration::from_millis(soon));
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let paper = frame.scene.background;
            let is_light = paper.r as u32 + paper.g as u32 + paper.b as u32 > 3 * 128;
            if self.is_light.replace(is_light) != Some(is_light) {
                #[cfg(target_os = "android")]
                crate::android::set_light(is_light);
                #[cfg(target_os = "ios")]
                crate::ios::set_light(&self.window, is_light);
            }
        }
        self.show_webs(&frame.scene);
        self.film(frame.scene);
        let tree = &self.tree;
        let place = accessible_at(&self.window, self.titlebar, self.is_under_keyboard);
        self.access.update_if_active(|| access::describe(tree, place));
        self.update_ime();
        #[cfg(target_os = "android")]
        self.hold_around();
        self.update_cursor();
    }

    fn show_webs(&mut self, scene: &Scene) {
        web::show(&self.window, &self.tree, scene, self.origin());
        let now = self.tree.focused_web();
        let before = std::mem::replace(&mut self.web, now);
        if before != now {
            web::focus(&self.window, before, now);
        }
    }
    /// Where the page starts in the window.
    fn origin(&self) -> Point {
        let (page, _) = page_of(&self.window, self.titlebar, self.is_under_keyboard);
        Point::new(page.x, page.y)
    }
    /// A page of the web was pressed and knows it. Here menus close and the focus moves, as with any press.
    fn press_web(&mut self, web: u64, at: Point) {
        let at = at - self.origin();
        if self.tree.web_at(at) == Some(web) {
            self.tree.pointer_pressed(at, Button::Left, Modifiers::NONE);
            self.tree.pointer_cancelled();
            #[cfg(target_os = "ios")]
            self.follow_field();
        }
    }
    /// Tells a page of the web of the pointer, where the system does not. One that a button was pressed in goes on to
    /// follow it, also beside it.
    fn point_web(&mut self) {
        if !web::SENDS {
            return;
        }
        let now = self.web_held.or_else(|| self.tree.web_at(self.pointer));
        let before = std::mem::replace(&mut self.web_under, now);
        if let Some(before) = before.filter(|_| before != now) {
            web::send(before, self.origin(), web::Input::Leave);
        }
        if let Some(now) = now {
            web::send(now, self.origin(), web::Input::Move { at: self.pointer, modifiers: self.modifiers });
        }
    }
    /// Returns whether a page of the web takes the press.
    fn press_in_web(&mut self, button: Button) -> bool {
        let Some(web) = self.tree.web_at(self.pointer).filter(|_| web::SENDS) else { return false };
        let (at, modifiers) = (self.pointer, self.modifiers);
        self.tree.pointer_pressed(at, button, modifiers);
        self.tree.pointer_cancelled();
        self.web_held = Some(web);
        self.point_web();
        web::send(web, self.origin(), web::Input::Press { at, button, modifiers });
        true
    }
    fn release_in_web(&mut self, button: Button) -> bool {
        let Some(web) = self.web_held.take() else { return false };
        web::send(web, self.origin(), web::Input::Release { at: self.pointer, button, modifiers: self.modifiers });
        self.point_web();
        true
    }
    /// Returns whether a page of the web takes the finger. All that come while one is on it are for it too.
    #[cfg(target_os = "android")]
    fn touch_web(&mut self, id: u64, phase: TouchPhase, at: Point) -> bool {
        if phase == TouchPhase::Started && self.web_fingers == 0 && !self.touch.is_down() {
            self.web_held = self.tree.web_at(at);
            if self.web_held.is_some() {
                self.tree.pointer_pressed(at, Button::Left, Modifiers::NONE);
                self.tree.pointer_cancelled();
                self.tree.pointer_left();
            }
        }
        let Some(web) = self.web_held else { return false };
        match phase {
            TouchPhase::Started => self.web_fingers += 1,
            TouchPhase::Ended => self.web_fingers = self.web_fingers.saturating_sub(1),
            // It comes for each finger.
            TouchPhase::Cancelled => self.web_fingers = 0,
            TouchPhase::Moved => {}
        }
        web::send(web, self.origin(), web::Input::Touch { id, phase, at });
        if self.web_fingers == 0 {
            self.web_held = None;
        }
        true
    }
    /// Returns whether a page of the web takes the key. Those with Ctrl and the like are first for the shortcuts of
    /// ours, and Escape for what lies over it.
    fn type_in_web(&mut self, event: &winit::event::KeyEvent) -> bool {
        use winit::keyboard::{Key, NamedKey};
        let Some(web) = self.tree.focused_web().filter(|_| web::SENDS) else { return false };
        let is_down = event.state == ElementState::Pressed;
        let press = keys::press(event, self.modifiers);
        #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
        if let Some(list) = reactive::untracked(|| self.choice.get()) {
            if is_down {
                let page = list.page;
                match list.key(&press.key) {
                    Ok(chosen) => {
                        self.choice.set(None);
                        web::choose(page, chosen);
                    }
                    Err(list) => self.choice.set(Some(list)),
                }
            }
            return true;
        }
        let is_ours = self.modifiers.ctrl
            || self.modifiers.alt
            || self.modifiers.meta
            || matches!(event.logical_key, Key::Named(NamedKey::Escape))
            || press.key.len() > 1 && press.key.starts_with('F') && press.key[1..].parse::<u8>().is_ok();
        if is_ours && is_down && self.tree.key_pressed(press.clone()) {
            return true;
        }
        web::send(web, self.origin(), web::Input::Key { press, key: event.physical_key, is_down });
        true
    }

    #[cfg(target_os = "ios")]
    fn update_ime(&mut self) {
        if self.editing || self.tree.caret_area().is_some() {
            self.follow_field();
        }
    }
    #[cfg(not(target_os = "ios"))]
    fn update_ime(&mut self) {
        let area = self.tree.caret_area();
        let typing_in = area.is_some().then(|| {
            let input = self.tree.written().map(|w| (w.id, w.is_masked));
            (self.tree.focused(), input, self.tree.typing())
        });
        // A word that it still composes for another input, or that the page has settled, would be written again.
        if typing_in != self.typing_in || self.composes && !self.tree.is_composing() {
            self.typing_in = typing_in;
            self.editing = area.is_some();
            self.composes = false;
            #[cfg(target_os = "android")]
            self.show_keyboard();
            #[cfg(not(target_os = "android"))]
            {
                self.window.set_ime_allowed(false);
                self.window.set_ime_allowed(self.editing);
            }
        }
        #[cfg(target_os = "android")]
        self.hold();
        if let Some(area) = area {
            let at = LogicalPosition::new(area.x as f64, area.y as f64);
            self.window.set_ime_cursor_area(at, LogicalSize::new(area.w.max(1.0) as f64, area.h as f64));
        }
    }

    /// Text that an input method is composing. The empty one often comes right before the finished text, and the page
    /// is not to see the input without the word in between.
    #[cfg(not(target_os = "ios"))]
    fn compose(&mut self, text: &str, caret: Option<(usize, usize)>) {
        self.composes = !text.is_empty() && self.tree.written().is_some();
        self.unmarks = text.is_empty();
        if !text.is_empty() {
            self.tree.compose(text, caret);
        }
    }
    #[cfg(not(target_os = "ios"))]
    fn commit(&mut self, text: &str) {
        (self.composes, self.unmarks) = (false, false);
        self.tree.commit(text);
    }
    /// Something else than the finished text has come.
    #[cfg(not(target_os = "ios"))]
    fn unmark(&mut self) {
        if std::mem::take(&mut self.unmarks) {
            self.tree.compose("", None);
        }
    }

    fn update_cursor(&mut self) {
        let over = self.web_under.filter(|_| web::SENDS).and_then(web::cursor);
        let cursor = over.unwrap_or_else(|| self.tree.cursor());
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

    /// The bars or the keyboard cover another part of the window. The keyboard may have come up over the field.
    #[cfg(any(target_os = "android", target_os = "ios"))]
    fn uncover(&mut self) {
        self.resized();
        if let Some(id) = self.tree.focused().filter(|_| self.editing) {
            self.tree.update();
            self.tree.scroll_into_view(id);
        }
    }

    /// Does what fingers do.
    fn act(&mut self, acts: Vec<Act>) {
        let (tree, none) = (self.tree.clone(), Modifiers::NONE);
        for act in acts {
            match act {
                Act::Press(at) => {
                    self.pointer = at;
                    if !self.press_in_web(Button::Left) {
                        tree.finger_pressed(at);
                    }
                }
                Act::Move(at) => {
                    self.pointer = at;
                    tree.pointer_moved(at, none);
                    self.point_web();
                }
                Act::Release(_) if self.release_in_web(Button::Left) => tree.pointer_left(),
                Act::Release(at) => {
                    tree.pointer_released(at, Button::Left, none);
                    // No finger stays above the page, so nothing stays as if it was pointed at.
                    tree.pointer_left();
                    #[cfg(target_os = "android")]
                    if self.editing && tree.caret_area().is_some() {
                        // The person may have closed the keyboard, and the field has kept the focus.
                        self.typing_in = None;
                        self.update_ime();
                    }
                    #[cfg(target_os = "ios")]
                    {
                        self.forget_written();
                        // The person may have closed the keyboard.
                        self.follow_field();
                    }
                    tree.finger_tapped(at);
                    if tree.gripped().is_some_and(|gripped| gripped.copies) {
                        self.show_text_menu();
                    }
                }
                Act::Cancel => tree.pointer_cancelled(),
                Act::Scroll { at, by } if web::SENDS && tree.web_at(at).is_some() => {
                    let web = tree.web_at(at).expect("asked above");
                    web::send(web, self.origin(), web::Input::Wheel { at, by, is_exact: true, modifiers: none });
                }
                Act::Scroll { at, by } => {
                    self.hide_text_menu();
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
                Act::Menu(at) if tree.is_text_at(at) => {
                    let is_input = tree.wants_text_menu(at);
                    if cfg!(target_os = "ios") && is_input && !tree.gripped().is_some_and(|gripped| gripped.copies) {
                        // There a finger that rests moves the caret, and two taps take a word.
                        tree.pointer_pressed(at, Button::Left, none);
                        tree.pointer_released(at, Button::Left, none);
                        tree.pointer_left();
                        tree.grip_held(Grip::Caret, at);
                    } else {
                        tree.finger_rests(at);
                    }
                    self.touch.select();
                    self.hide_text_menu();
                    #[cfg(target_os = "ios")]
                    {
                        self.forget_written();
                        self.follow_field();
                    }
                }
                Act::Lead(at) => {
                    self.hide_text_menu();
                    tree.grip_moved(at);
                }
                Act::Drop(at) => {
                    tree.grip_dropped(at);
                    #[cfg(target_os = "ios")]
                    {
                        self.forget_written();
                        self.follow_field();
                    }
                    self.show_text_menu();
                }
                Act::Menu(at) => {
                    tree.pointer_pressed(at, Button::Right, none);
                    tree.pointer_released(at, Button::Right, none);
                    tree.pointer_left();
                }
            }
        }
    }

    /// The caret of what is no input has gone elsewhere. iOS would else go on with the word that was written before, and
    /// what it corrects there would be taken away here.
    #[cfg(target_os = "ios")]
    fn forget_written(&self) {
        if let Some(field) = crate::ios::field(&self.window) {
            field.forget();
        }
    }
    /// Has the field of iOS hold what the input with the focus does.
    #[cfg(target_os = "ios")]
    fn follow_field(&mut self) {
        let Some(field) = crate::ios::field(&self.window) else { return };
        let area = self.tree.caret_area();
        self.editing = area.is_some();
        match area {
            Some(area) => {
                let (page, _) = page_of(&self.window, self.titlebar, self.is_under_keyboard);
                let area = Rect::new(page.x + area.x, page.y + area.y, area.w, area.h);
                let tree = self.tree.clone();
                let places = move |range| {
                    let at = tree.place_of_written(range)?;
                    Some(Rect::new(page.x + at.x, page.y + at.y, at.w, at.h))
                };
                let (typing, written) = (self.tree.typing(), self.tree.written());
                crate::ios::follow(&self.window, typing, written, self.tree.around_caret(), area, places);
            }
            None => field.leave(),
        }
    }
    /// The system's menu beside what is selected with fingers.
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    fn show_text_menu(&mut self) {}
    #[cfg(target_os = "ios")]
    fn show_text_menu(&mut self) {
        let Some(gripped) = self.tree.gripped() else { return };
        let (page, _) = page_of(&self.window, self.titlebar, self.is_under_keyboard);
        // As far as the dots at both ends go.
        const PIN: f32 = 12.0;
        if let Some(field) = crate::ios::field(&self.window) {
            let area = gripped.area.grow(PIN);
            field.show_menu(Rect { x: area.x + page.x, y: area.y + page.y, ..area }, gripped.copies, gripped.writes);
        }
    }
    #[cfg(target_os = "android")]
    fn show_text_menu(&mut self) {
        let Some(gripped) = self.tree.gripped() else { return };
        let (page, _) = page_of(&self.window, self.titlebar, self.is_under_keyboard);
        let (area, scale) = (gripped.area, self.window.scale_factor() as f32);
        // The grips below it stay free.
        let sides = [area.x + page.x, area.y + page.y, area.right() + page.x, area.bottom() + page.y + 24.0];
        crate::android::show_menu(sides.map(|side| (side * scale) as i32), gripped.copies, gripped.writes);
        self.has_text_menu = true;
    }
    #[cfg(not(target_os = "android"))]
    fn hide_text_menu(&mut self) {}
    #[cfg(target_os = "android")]
    fn hide_text_menu(&mut self) {
        if std::mem::take(&mut self.has_text_menu) {
            crate::android::hide_menu();
        }
    }
    #[cfg(target_os = "ios")]
    fn hear(&mut self, said: crate::ios::Said) {
        use crate::ios::Said;
        let tree = self.tree.clone();
        let press = |key: &str| {
            tree.key_pressed(earkeep_framework_tree::KeyPress { key: key.into(), ..Default::default() });
        };
        let is_key = matches!(said, Said::Key(_));
        match said {
            Said::Scene => {
                crate::ios::show(&self.window);
                self.window.request_redraw();
                return self.uncover();
            }
            Said::Cover => {
                self.slides = true;
                return self.uncover();
            }
            Said::Typed(id, typed) => {
                let composed = typed.composed.as_ref().map(|(text, caret)| (text.as_str(), *caret));
                tree.write(id, &typed.text, typed.caret, composed);
            }
            Said::Written(gone, gone_after, new) => {
                if gone + gone_after > 0 {
                    tree.take_around(gone, gone_after, work);
                }
                if !new.is_empty() {
                    tree.commit(&new);
                }
            }
            Said::Key(key) => {
                press(key);
                // A new line or another field: no word goes on there.
                if key != "Backspace" {
                    self.forget_written();
                }
            }
            Said::Command(key) => {
                let modifiers = Modifiers { meta: true, ..Modifiers::NONE };
                tree.key_pressed(earkeep_framework_tree::KeyPress { key: key.into(), modifiers, ..Default::default() });
                if key != "c" {
                    self.forget_written();
                }
                if key == "a" {
                    // The menu is for what the page has selected by then.
                    work();
                    tree.grip_all();
                    self.show_text_menu();
                }
                return;
            }
        }
        if let Some(field) = crate::ios::field(&self.window) {
            field.heard();
        }
        // The next letter may come before the next picture, and the keyboard is to be right for it.
        if is_key {
            work();
            tree.update();
            self.follow_field();
        }
    }

    #[cfg(target_os = "android")]
    fn show_keyboard(&mut self) {
        // The keyboard starts anew, and what it says of the word before is not heard.
        self.tree.settle();
        let written = self.tree.written();
        let around = self.tree.around_caret().unwrap_or_default();
        self.held = (written.clone().map_or_else(|| Typed::around(&around.before, &around.after), held), 0);
        crate::android::type_text(self.editing, self.tree.typing(), written.as_ref(), &self.held.0);
    }
    /// The same for what is no input, once it shows what it has made of what was written.
    #[cfg(target_os = "android")]
    fn hold_around(&mut self) {
        if !self.editing || self.tree.written().is_some() {
            return;
        }
        let Some(around) = self.tree.around_caret() else { return };
        let (last, told) = &self.held;
        if !last.is_near(&around) {
            let now = Typed::around(&around.before, &around.after);
            crate::android::hold(*told, &now.text, now.caret);
            self.held.0 = now;
        }
    }
    /// Tells the keyboard what the page has made of the text, unless it has the same.
    #[cfg(target_os = "android")]
    fn hold(&mut self) {
        let Some(written) = self.tree.written().filter(|_| self.editing) else { return };
        let (last, told) = &self.held;
        let is_composing = written.is_composing;
        let now = held(written);
        // While it composes, it knows better where its caret is.
        let is_same = last.text == now.text && last.composed.is_some() == is_composing;
        if !is_same || !is_composing && last.caret != now.caret {
            crate::android::hold(*told, &now.text, now.caret);
            self.held.0 = now;
        }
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

    /// Asks for the next picture if it is due, and says when to look again.
    fn wait(&mut self) -> [Option<Duration>; 2] {
        #[cfg(target_os = "ios")]
        if self.slides {
            self.next = Next::Now;
        }
        if !self.tree.is_gripped() {
            self.hide_text_menu();
        }
        let now = clock::now();
        if self.touch.next().is_some_and(|at| at <= now) {
            let acts = self.touch.pass(now);
            self.act(acts);
        }
        if self.next == Next::Idle && (clock::wants_frames() || self.touch.is_flung()) {
            self.next = Next::Now;
        }
        let due = match self.next {
            // Nobody sees it, and there is nothing to draw on.
            _ if self.is_hidden() => None,
            Next::At(time) if time > now => Some(time),
            Next::Idle => None,
            Next::Now | Next::At(_) => {
                self.next = Next::Idle;
                self.window.request_redraw();
                None
            }
        };
        [due, self.touch.next()]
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
    fn leave(&mut self, window: WindowId) {
        let Some(at) = self.index_of(window) else { return };
        if self.open[at].hides_when_closed && self.open.len() == 1 {
            self.open[at].hide();
        } else {
            self.windows.closed(self.open[at].id);
        }
    }
    /// Returns whether the app goes on.
    fn obey(&mut self, events: &ActiveEventLoop) -> bool {
        for ask in desktop::asked() {
            let (Some(front), Some(gpu)) = (self.front(), &self.gpu) else { return false };
            let is_seen = self.open[front].window.has_focus() && !self.open[front].is_hidden();
            match ask {
                Ask::Quit => {
                    self.close(events);
                    return false;
                }
                Ask::Hide => self.open.iter_mut().for_each(Open::hide),
                Ask::Toggle if is_seen => self.open.iter_mut().for_each(Open::hide),
                Ask::Show | Ask::Toggle => {
                    // The one that was in front comes last, and has the focus.
                    let hidden = (0..self.open.len()).filter(|at| *at != front && self.open[*at].is_hidden);
                    for at in hidden.chain([front]).collect::<Vec<_>>() {
                        self.open[at].show(gpu);
                    }
                }
            }
        }
        true
    }
    /// Lets the tray and the rest follow the values they read, and what they call change values again.
    fn follow(&mut self) {
        let is_dark = self.open.first().is_some_and(|o| is_dark(&o.window));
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
        match said {
            Said::Hidden => {
                self.enter(Phase::Hidden);
                return crate::android::answer();
            }
            Said::Shown => return self.enter(Phase::Shown),
            Said::End => {
                if !self.is_over && self.goes_on.as_ref().is_some_and(|goes_on| goes_on()) {
                    if crate::activity::is_used() {
                        return crate::android::answer();
                    }
                    eprintln!("the app cannot go on: its manifest does not name `Earkeep_onCreate`");
                }
                return self.close(events);
            }
            // Another activity than before. It knows nothing yet, and what the last one had is gone.
            Said::Begin => {
                web::forget();
                for open in &mut self.open {
                    (open.typing_in, open.is_light, open.web) = (None, None, None);
                    open.window.request_redraw();
                }
                return;
            }
            _ => {}
        }
        let Some(open) = self.open.first_mut() else { return };
        let tree = open.tree.clone();
        let press = |key: &str| {
            tree.key_pressed(earkeep_framework_tree::KeyPress { key: key.into(), ..Default::default() });
        };
        // The page may have moved the focus since the last picture.
        if !matches!(said, Said::Cover | Said::Scale) {
            open.update_ime();
        }
        match said {
            Said::Typed(turn, ..) | Said::Key(turn, _) if turn != crate::android::typing_turn() => {}
            Said::Typed(_, told, typed, last) => {
                if let Some(written) = tree.written() {
                    let composed = typed.composed.as_ref().map(|(text, caret)| (text.as_str(), *caret));
                    tree.write(written.id, &typed.text, typed.caret, composed);
                    open.held = (typed, told);
                    return;
                }
                // The page writes by itself, and shows each letter at once.
                let typed = typed.whole();
                work();
                // The caret may have gone elsewhere since, as with a tap, and the keyboard not know of it yet.
                let elsewhere = tree.around_caret().filter(|around| !last.is_in_step(around));
                let edit = typed.edit_of(&last);
                let edit = if let Some(around) = elsewhere { edit.at(&last, &around) } else { edit };
                if edit.before + edit.after > 0 {
                    tree.take_around(edit.before, edit.after, work);
                }
                if !edit.new.is_empty() {
                    tree.commit(&edit.new);
                }
                let key = if edit.steps < 0 { "ArrowLeft" } else { "ArrowRight" };
                (0..edit.steps.abs()).for_each(|_| press(key));
                open.held = (typed, told);
                open.window.request_redraw();
            }
            Said::Key(_, key) => press(&key),
            Said::Menu(key) => {
                let modifiers = Modifiers { ctrl: true, ..Modifiers::NONE };
                tree.key_pressed(earkeep_framework_tree::KeyPress { key: key.into(), modifiers, ..Default::default() });
                open.has_text_menu = false;
                if key == "a" {
                    // The menu is for what the page has selected by then.
                    work();
                    tree.grip_all();
                    open.show_text_menu();
                }
            }
            // Looked at before the next picture.
            Said::Scale => open.window.request_redraw(),
            Said::Cover => open.uncover(),
            Said::Hidden | Said::Shown | Said::Begin | Said::End => {}
        }
    }

    /// Hears all that iOS has said until now.
    #[cfg(target_os = "ios")]
    fn hear(&mut self) {
        while let Some(said) = crate::ios::next_said() {
            self.open.iter_mut().for_each(|open| open.hear(said.clone()));
            work();
        }
    }

    fn hear_web(&mut self, said: web::Said) {
        use web::Said;
        match said {
            Said::Heard(page, heard) => {
                if let Some(page) = WebPage::find(page) {
                    page.heard(heard);
                }
            }
            // It is in one window, and the others have nothing there.
            Said::Pressed(page, at) => {
                let window = web::window_of(page);
                self.open
                    .iter_mut()
                    .filter(|open| Some(open.window.id()) == window)
                    .for_each(|open| open.press_web(page, at));
            }
            Said::Open(url) => {
                if let Some(open) = self.front().map(|at| &self.open[at]) {
                    open.tree.browse(&url);
                }
            }
            Said::May(page, url, number) => {
                let may = WebPage::find(page).is_some_and(|page| page.allows(&url));
                web::answer(page, &url, number, may);
            }
            Said::Cursor(page, cursor) => {
                web::set_cursor(page, cursor);
                self.open.iter_mut().filter(|open| open.web_under == Some(page)).for_each(Open::update_cursor);
            }
            #[cfg(not(all(unix, not(any(target_vendor = "apple", target_os = "android")))))]
            Said::Choose(..) => {}
            #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
            Said::Choose(page, at, entries) => {
                let window = web::window_of(page);
                if let Some(open) = self.open.iter().find(|open| Some(open.window.id()) == window) {
                    open.choice.set(web::choice(page, at, entries, open.origin()));
                }
            }
            Said::Painted(page) => {
                let window = web::window_of(page);
                self.open
                    .iter()
                    .filter(|open| Some(open.window.id()) == window)
                    .for_each(|open| open.window.request_redraw());
            }
        }
    }

    fn close(&mut self, events: &ActiveEventLoop) {
        self.is_over = true;
        self.end();
        events.exit();
        // The event loop goes on there whatever it is told.
        #[cfg(target_os = "ios")]
        std::process::exit(0);
    }
    /// Tells the app, and does what it starts then.
    fn enter(&mut self, phase: Phase) {
        if std::mem::replace(&mut self.phase, phase) != phase
            && let Some(hears) = &self.phases
        {
            hears(phase);
            work();
        }
    }
    fn end(&mut self) {
        self.enter(Phase::Ending);
        // Views first, then services: each may still use what is below it.
        self.open.drain(..).for_each(Open::end);
        web::end();
        self.desktop = Desktop::new(Wanted::default());
        self.store.end();
    }
}

impl ApplicationHandler<Wake> for Running {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        self.is_resumed = true;
        #[cfg(target_os = "macos")]
        {
            // The bar with the tabs would lie over a page that has the whole window.
            use winit::platform::macos::ActiveEventLoopExtMacOS;
            events.set_allows_automatic_window_tabbing(false);
        }
        for open in self.open.iter_mut().filter(|o| o.surface.is_none()) {
            let size = size_of(&open.window);
            match WindowSurface::new(&mut self.gpu, open.window.clone(), (size.width, size.height)) {
                Ok(surface) => (open.surface, open.is_hidden) = (Some(surface), false),
                Err(error) => {
                    eprintln!("the window cannot be opened again: {error}");
                    return self.close(events);
                }
            }
            open.resized();
            open.window.request_redraw();
        }
        self.arrange(events);
    }

    /// The system ends the app. Elsewhere it ends by itself.
    #[cfg(target_os = "ios")]
    fn exiting(&mut self, _: &ActiveEventLoop) {
        self.end();
    }

    /// Only phones do this. On Android the window is gone, and the app and its page stay. On iOS something of the system
    /// lies over it.
    fn suspended(&mut self, _: &ActiveEventLoop) {
        self.is_resumed = false;
        for open in &mut self.open {
            let acts = open.touch.cancelled();
            open.act(acts);
            if cfg!(target_os = "android") {
                open.surface = None;
                open.is_hidden = true;
            }
        }
    }

    fn user_event(&mut self, events: &ActiveEventLoop, wake: Wake) {
        let wake = match wake {
            #[cfg(target_os = "android")]
            Wake::Android(said) => return self.hear(events, said),
            Wake::Close(window) => return self.leave(window),
            #[cfg(target_os = "ios")]
            Wake::Ios => return self.hear(),
            Wake::Quit => return self.close(events),
            Wake::Pilot(request) => return self.asked(request),
            Wake::Web(said) => return self.hear_web(said),
            Wake::Tray => return self.desktop.clicked().into_iter().for_each(|act| act()),
            Wake::Hotkey(id) => return self.desktop.pressed(id).into_iter().for_each(|act| act()),
            Wake::Menu(id) => {
                return match (self.desktop.chosen(&id), self.front().map(|at| &self.open[at])) {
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
        if let Wake::Access(event) = wake
            && let Some(at) = self.index_of(event.window_id)
        {
            let open = &mut self.open[at];
            match event.window_event {
                accesskit_winit::WindowEvent::InitialTreeRequested => {
                    let tree = &open.tree;
                    let place = accessible_at(&open.window, open.titlebar, open.is_under_keyboard);
                    open.access.update_if_active(|| access::describe(tree, place));
                }
                accesskit_winit::WindowEvent::ActionRequested(request) => access::act(&open.tree, request),
                accesskit_winit::WindowEvent::AccessibilityDeactivated => {}
            }
        }
    }

    #[cfg_attr(not(target_os = "android"), allow(unused_variables))]
    fn window_event(&mut self, events: &ActiveEventLoop, window: WindowId, event: WindowEvent) {
        // winit says it for each window when iOS hides the app and shows it.
        #[cfg(target_os = "ios")]
        if let WindowEvent::Occluded(is_hidden) = event {
            self.enter(if is_hidden { Phase::Hidden } else { Phase::Shown });
        }
        // iOS corrects the last word when a finger comes down elsewhere. That is for the text it was typed in, so it goes
        // before the finger, which moves the focus.
        #[cfg(target_os = "ios")]
        self.hear();
        let Some(at) = self.index_of(window) else { return };
        if matches!(event, WindowEvent::Focused(true)) {
            self.front = Some(self.open[at].id);
        }
        let (open, Some(gpu)) = (&mut self.open[at], &self.gpu) else { return };
        open.access.process_event(&open.window, &event);
        #[cfg(not(target_os = "ios"))]
        if !matches!(event, WindowEvent::Ime(Ime::Commit(_))) {
            open.unmark();
        }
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
            WindowEvent::CloseRequested => self.leave(window),
            WindowEvent::RedrawRequested => {
                clock::run_frame();
                if open.touch.is_flung() {
                    let acts = open.touch.pass(clock::now());
                    open.act(acts);
                }
                #[cfg(target_os = "ios")]
                if open.slides {
                    open.slides = crate::ios::is_sliding();
                    open.uncover();
                }
                work();
                open.draw(gpu);
            }
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => open.resized(),
            WindowEvent::ThemeChanged(theme) => {
                open.dark.set(theme == winit::window::Theme::Dark);
                open.arrange();
            }
            // iOS lets no app draw in the background.
            #[cfg(target_os = "ios")]
            WindowEvent::Occluded(true) => open.is_hidden = true,
            // Shown again, also by the system: what waited for that goes on.
            WindowEvent::Occluded(false) => {
                #[cfg(target_os = "ios")]
                {
                    open.is_hidden = false;
                }
                open.window.request_redraw();
            }
            WindowEvent::Focused(_) => {
                // Who changes the setting comes back to the window.
                open.tree.set_reduced_transparency(reduced_transparency());
                open.tree.set_reduced_motion(reduced_motion());
                earkeep_framework_view::set_reduced_motion(reduced_motion());
                open.arrange();
                web::window_changed(&open.window, open.web);
            }
            WindowEvent::Moved(_) => web::window_changed(&open.window, open.web),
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
            WindowEvent::KeyboardInput { event, is_synthetic: false, .. } if open.type_in_web(&event) => {}
            WindowEvent::KeyboardInput { event, is_synthetic: false, .. } => {
                let press = keys::press(&event, modifiers);
                match event.state {
                    ElementState::Pressed => _ = tree.key_pressed(press),
                    ElementState::Released => tree.key_released(press),
                }
            }
            #[cfg(not(target_os = "ios"))]
            WindowEvent::Ime(Ime::Preedit(text, caret)) => open.compose(&text, caret),
            #[cfg(not(target_os = "ios"))]
            WindowEvent::Ime(Ime::Commit(text)) => open.commit(&text),
            #[cfg(target_os = "ios")]
            WindowEvent::Ime(Ime::Preedit(text, caret)) => tree.compose(&text, caret),
            #[cfg(target_os = "ios")]
            WindowEvent::Ime(Ime::Commit(text)) => tree.commit(&text),
            WindowEvent::CursorMoved { position, .. } => {
                let at = position.to_logical::<f32>(open.window.scale_factor());
                open.pointer = Point::new(at.x, at.y);
                tree.pointer_moved(open.pointer, modifiers);
                open.point_web();
                open.update_cursor();
                open.update_edge();
            }
            WindowEvent::CursorLeft { .. } => {
                tree.pointer_left();
                if let Some(web) = open.web_under.take() {
                    web::send(web, open.origin(), web::Input::Leave);
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let button = match button {
                    MouseButton::Left => Button::Left,
                    MouseButton::Right => Button::Right,
                    MouseButton::Middle => Button::Middle,
                    _ => return,
                };
                match state {
                    ElementState::Pressed if open.press_window(button) => {}
                    ElementState::Pressed if open.press_in_web(button) => {}
                    ElementState::Released if open.release_in_web(button) => {}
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
                #[cfg(target_os = "android")]
                if open.touch_web(touch.id, touch.phase, at) {
                    return;
                }
                let held = tree.grip_at(at).filter(|_| touch.phase == TouchPhase::Started && !open.touch.is_down());
                let acts = match touch.phase {
                    // A finger that rests on a text asks for its menu, also where nothing scrolls. One that takes hold of
                    // an end of the selection presses nothing: that end may hang out of the input.
                    TouchPhase::Started => open.touch.down(touch.id, at, now, || {
                        held.is_some()
                            || tree.scrolls_by_touch(at)
                            || web::SENDS && tree.web_at(at).is_some()
                            || tree.is_text_at(at)
                    }),
                    TouchPhase::Moved => open.touch.moved(touch.id, at, now),
                    TouchPhase::Ended => open.touch.up(touch.id, at, now),
                    TouchPhase::Cancelled => open.touch.cancelled(),
                };
                open.act(acts);
                if let Some(grip) = held {
                    open.touch.select();
                    tree.grip_held(grip, at);
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let is_exact = matches!(delta, MouseScrollDelta::PixelDelta(_));
                let delta = match delta {
                    MouseScrollDelta::LineDelta(x, y) => Point::new(-x * 40.0, -y * 40.0),
                    MouseScrollDelta::PixelDelta(by) => {
                        let by = by.to_logical::<f32>(open.window.scale_factor());
                        Point::new(-by.x, -by.y)
                    }
                };
                match tree.web_at(open.pointer).filter(|_| web::SENDS) {
                    Some(web) => {
                        let wheel = web::Input::Wheel { at: open.pointer, by: delta, is_exact, modifiers };
                        web::send(web, open.origin(), wheel);
                    }
                    None => tree.wheel(open.pointer, delta, modifiers),
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        #[cfg(not(target_os = "ios"))]
        self.open.iter_mut().for_each(Open::unmark);
        work();
        self.follow();
        if !self.obey(events) {
            return;
        }
        self.answer();
        if let (Some(program), Some(front)) = (restart::asked(), self.front()) {
            self.next = Some((program, restart::Place::of(&self.open[front].window)));
            return self.close(events);
        }
        self.arrange(events);
        web::tidy();
        let has_new_styles = self.live.poll();
        let mut wakes = vec![self.live.interval().map(|i| clock::now() + i), self.asked.as_ref().map(|a| a.deadline)];
        for open in &mut self.open {
            if has_new_styles {
                open.tree.restyle_all();
            }
            #[cfg(any(target_os = "android", target_os = "ios"))]
            {
                open.dark.set(is_dark(&open.window));
                #[cfg(target_os = "android")]
                open.tree.set_text_scale(crate::android::text_scale());
                #[cfg(target_os = "ios")]
                open.tree.set_text_scale(crate::ios::text_scale());
            }
            wakes.extend(open.wait());
        }
        wakes.push(clock::next_deadline());
        let now = clock::now();
        events.set_control_flow(match wakes.into_iter().flatten().min() {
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
