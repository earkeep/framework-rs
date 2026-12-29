//! iOS: how an app starts there, and what winit does not know of UIKit.
//!
//! Touches, text and the window come through winit. What the system's bars and the keyboard cover, dark mode, the
//! clipboard and the browser are asked for here. All of it is for the main thread, on which the event loop runs.

use std::{
    cell::{Cell, RefCell},
    path::PathBuf,
    ptr::NonNull,
    rc::Rc,
};

use block2::RcBlock;
use earkeep_framework_scene::Rect;
use earkeep_framework_tree::{NodeId, Written};
use objc2::{ClassType, MainThreadMarker, MainThreadOnly, define_class, rc::Retained, runtime::NSObjectProtocol};
use objc2_core_foundation::CGRect;
use objc2_foundation::{NSDictionary, NSNotification, NSNotificationCenter, NSString, NSURL, NSValue};
use objc2_ui_kit::{
    NSValueUIGeometryExtensions, UIAccessibilityIsReduceMotionEnabled, UIAccessibilityIsReduceTransparencyEnabled,
    UIApplication, UIKeyboardFrameEndUserInfoKey, UIKeyboardWillChangeFrameNotification, UIPasteboard, UIResponder,
    UISceneDelegate, UISceneDidActivateNotification, UITraitEnvironment, UIUserInterfaceStyle, UIView, UIWindowScene,
    UIWindowSceneDelegate,
};
use winit::{
    raw_window_handle::{HasWindowHandle, RawWindowHandle},
    window::Window,
};

use crate::{
    field::{self, Field},
    typed::Typed,
};

thread_local! {
    /// Where the keyboard is or is going to, on the screen. It is below the screen when it is not shown.
    static KEYBOARD: Cell<CGRect> = const { Cell::new(CGRect::ZERO) };
    static LISTENER: RefCell<Option<Rc<dyn Fn(Said)>>> = const { RefCell::new(None) };
}

define_class!(
    /// `Info.plist` names it. iOS 27 starts no app without one, though there is nothing for it to do: [`show`] finds the
    /// scene, and winit hears of the app's life in the older way.
    // SAFETY: UIResponder asks nothing of what is made from it, and this does not implement `Drop`.
    #[unsafe(super(UIResponder))]
    #[name = "EarkeepScene"]
    #[thread_kind = MainThreadOnly]
    struct SceneDelegate;

    unsafe impl NSObjectProtocol for SceneDelegate {}
    unsafe impl UISceneDelegate for SceneDelegate {}
    unsafe impl UIWindowSceneDelegate for SceneDelegate {}
);

/// Runs `main` as the app. For [`ios_main!`](../../earkeep_framework/macro.ios_main.html).
pub fn start(main: fn()) {
    if let Some(own) = std::env::var_os("HOME").map(PathBuf::from) {
        let files = own.join("Library/Application Support");
        if let Err(error) = std::fs::create_dir_all(&files).and_then(|()| std::env::set_current_dir(&files)) {
            eprintln!("{} cannot be used: {error}", files.display());
        }
        // SAFETY: the app has not started, and there is no other thread that could read these.
        unsafe {
            // The folder above belongs to the system, which lets nobody write into it.
            std::env::set_var("HOME", &files);
            std::env::set_var("XDG_CACHE_HOME", own.join("Library/Caches"));
        }
    }
    // The system looks for it by its name, which is known from now on.
    SceneDelegate::class();
    main();
}

/// What the system says beside what winit hears.
#[derive(Clone, Debug)]
pub enum Said {
    /// There is a scene that windows can be shown in. It may come after winit has said that the app is active.
    Scene,
    /// The keyboard comes, goes or changes its size.
    Cover,
    /// What became of the text of an input.
    Typed(NodeId, Typed),
    /// So many characters before the caret go away, and others come, in what is no input.
    Written(usize, String),
    /// A key of the keyboard on the screen that the page decides about.
    Key(&'static str),
}

pub fn say(said: Said) {
    if let Some(listener) = LISTENER.with_borrow(Clone::clone) {
        listener(said);
    }
}

/// Calls `listener` with what the system says, for as long as the app runs.
pub fn listen(listener: impl Fn(Said) + 'static) {
    let listener: Rc<dyn Fn(Said)> = Rc::new(listener);
    LISTENER.set(Some(listener.clone()));
    let hears = listener.clone();
    let active = RcBlock::new(move |_: NonNull<NSNotification>| hears(Said::Scene));
    let moved = RcBlock::new(move |notification: NonNull<NSNotification>| {
        // SAFETY: the system lends it for the call.
        let info = unsafe { notification.as_ref() }.userInfo();
        // SAFETY: the key is a constant of UIKit.
        let frame = info.and_then(|info| info.objectForKey(unsafe { UIKeyboardFrameEndUserInfoKey }));
        if let Some(frame) = frame.and_then(|f| f.downcast::<NSValue>().ok()) {
            // SAFETY: UIKit documents that this one is a rectangle.
            KEYBOARD.set(unsafe { frame.CGRectValue() });
            listener(Said::Cover);
        }
    });
    let center = NSNotificationCenter::defaultCenter();
    // SAFETY: the blocks take what these notifications come with, and UIKit posts them on the main thread. The centre keeps
    // the blocks for as long as the app runs.
    unsafe {
        center.addObserverForName_object_queue_usingBlock(Some(UISceneDidActivateNotification), None, None, &active);
        center.addObserverForName_object_queue_usingBlock(
            Some(UIKeyboardWillChangeFrameNotification),
            None,
            None,
            &moved,
        );
    }
}

/// Has iOS write in the input with the focus, which is `written`.
pub fn follow(
    window: &Window,
    written: Option<Written>,
    caret: Rect,
    places: impl Fn((usize, usize)) -> Option<Rect> + 'static,
) {
    if let Some(view) = view(window) {
        field::follow(&view, written, caret, places);
    }
}
/// What iOS writes in.
pub fn field(window: &Window) -> Option<Retained<Field>> {
    field::of(&*view(window)?)
}

fn view(window: &Window) -> Option<Retained<UIView>> {
    let RawWindowHandle::UiKit(handle) = window.window_handle().ok()?.as_raw() else { return None };
    // SAFETY: winit gives the window's own view, and only on the main thread.
    unsafe { Retained::retain(handle.ui_view.as_ptr().cast()) }
}

/// Puts the window into the scene that iOS has made for the app, if there is one by now. winit does not know scenes, and
/// without one a window is not shown. iOS may also take the scene of an app in the background, and make another.
pub fn show(window: &Window) {
    let window = view(window).and_then(|view| view.window());
    let (Some(window), scene) = (window, scene()) else { return };
    if scene.is_some() && window.windowScene() != scene {
        window.setWindowScene(scene.as_deref());
        window.makeKeyAndVisible();
    }
}

/// What the bars cover at the top, right, bottom and left, and the keyboard from the bottom, in logical pixels.
pub fn covered(window: &Window) -> [f32; 5] {
    let Some(view) = view(window) else { return [0.0; 5] };
    let bars = view.safeAreaInsets();
    let [top, right, bottom, left] = [bars.top, bars.right, bars.bottom, bars.left].map(|side| side as f32);
    let (all, on_screen) = (view.bounds(), KEYBOARD.get());
    let keyboard = view.window().map_or(CGRect::ZERO, |window| window.convertRect_fromWindow(on_screen, None));
    let below = all.origin.y + all.size.height;
    // One that floats over the page, as on an iPad, leaves the page as it is.
    let is_docked = keyboard.size.height > 0.0 && keyboard.origin.y + keyboard.size.height >= below - 1.0;
    let keyboard = if is_docked { (below - keyboard.origin.y).max(0.0) as f32 } else { 0.0 };
    [top, right, bottom, left, keyboard]
}

/// The scene that iOS has made for the app.
fn scene() -> Option<Retained<UIWindowScene>> {
    let scenes = UIApplication::sharedApplication(MainThreadMarker::new()?).connectedScenes();
    scenes.iter().find_map(|scene| scene.downcast::<UIWindowScene>().ok())
}

/// What the person has chosen for the system. The window may have been told otherwise, by [`set_light`], and only knows
/// that.
pub fn is_dark(window: &Window) -> bool {
    // SAFETY: they only read a setting.
    let style = unsafe {
        match scene() {
            Some(scene) => Some(scene.traitCollection().userInterfaceStyle()),
            None => view(window).map(|view| view.traitCollection().userInterfaceStyle()),
        }
    };
    style == Some(UIUserInterfaceStyle::Dark)
}
/// Whether the page is light, whatever the system is. The status bar has dark text then, and the keyboard is light.
pub fn set_light(window: &Window, is_light: bool) {
    let Some(window) = view(window).and_then(|view| view.window()) else { return };
    let style = if is_light { UIUserInterfaceStyle::Light } else { UIUserInterfaceStyle::Dark };
    window.setOverrideUserInterfaceStyle(style);
}
/// Whether the person wants less motion.
pub fn is_still() -> bool {
    UIAccessibilityIsReduceMotionEnabled()
}
/// Whether the person wants nothing to shine through.
pub fn is_opaque() -> bool {
    UIAccessibilityIsReduceTransparencyEnabled()
}

pub fn copy(text: &str) {
    // SAFETY: on the main thread.
    unsafe { UIPasteboard::generalPasteboard().setString(Some(&NSString::from_str(text))) };
}
pub fn paste() -> Option<String> {
    // SAFETY: on the main thread.
    unsafe { UIPasteboard::generalPasteboard().string() }.map(|text| text.to_string())
}
/// Shows a page of the web in the browser.
pub fn open(url: &str) {
    let address = NSURL::URLWithString(&NSString::from_str(url));
    let (Some(address), Some(main)) = (address, MainThreadMarker::new()) else {
        // What it has in it may be private, and others can read the log.
        return eprintln!("an address cannot be opened");
    };
    // SAFETY: there are no options whose types could be wrong.
    unsafe {
        UIApplication::sharedApplication(main).openURL_options_completionHandler(&address, &NSDictionary::new(), None);
    }
}
