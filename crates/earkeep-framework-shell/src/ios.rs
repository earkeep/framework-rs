//! iOS: how an app starts there, and what winit does not know of UIKit.
//!
//! Touches, text and the window come through winit. What the system's bars and the keyboard cover, dark mode, the
//! clipboard and the browser are asked for here. All of it is for the main thread, on which the event loop runs.

use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    path::PathBuf,
    ptr::NonNull,
    rc::Rc,
    time::{Duration, Instant},
};

use block2::RcBlock;
use earkeep_framework_scene::Rect;
use earkeep_framework_tree::{AroundCaret, NodeId, Typing, Written};
use objc2::{
    ClassType, MainThreadMarker, MainThreadOnly, define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, NSObjectProtocol},
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSDictionary, NSNotification, NSNotificationCenter, NSNumber, NSString, NSURL, NSValue};
use objc2_ui_kit::{
    NSValueUIGeometryExtensions, UIAccessibilityIsReduceMotionEnabled, UIAccessibilityIsReduceTransparencyEnabled,
    UIApplication, UIFontMetrics, UIKeyboardAnimationCurveUserInfoKey, UIKeyboardAnimationDurationUserInfoKey,
    UIKeyboardFrameEndUserInfoKey, UIKeyboardWillChangeFrameNotification, UIPasteboard, UIResponder, UISceneDelegate,
    UISceneDidActivateNotification, UITraitEnvironment, UIUserInterfaceStyle, UIView, UIViewAnimationOptions,
    UIWindowScene, UIWindowSceneDelegate,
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
    /// Goes along with the keyboard, unseen, and until when.
    static ALONG: RefCell<Option<(Retained<UIView>, Instant)>> = const { RefCell::new(None) };
    static LISTENER: RefCell<Option<Rc<dyn Fn()>>> = const { RefCell::new(None) };
    /// What nobody has heard yet, the oldest first.
    static WAITING: RefCell<VecDeque<Said>> = const { RefCell::new(VecDeque::new()) };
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
    /// So many characters before the caret and after it go away, and others come, in what is no input.
    Written(usize, usize, String),
    /// A key of the keyboard on the screen that the page decides about.
    Key(&'static str),
    /// What was chosen in the menu for a text that is no input, as the key that does it with Command.
    Command(&'static str),
}

pub fn say(said: Said) {
    WAITING.with_borrow_mut(|waiting| waiting.push_back(said));
    if let Some(listener) = LISTENER.with_borrow(Clone::clone) {
        listener();
    }
}

/// The oldest that nobody has heard yet.
pub fn next_said() -> Option<Said> {
    WAITING.with_borrow_mut(VecDeque::pop_front)
}

/// Calls `listener` when there is something for [`next_said`], for as long as the app runs.
pub fn listen(listener: impl Fn() + 'static) {
    LISTENER.set(Some(Rc::new(listener)));
    let active = RcBlock::new(move |_: NonNull<NSNotification>| say(Said::Scene));
    let moved = RcBlock::new(move |notification: NonNull<NSNotification>| {
        // SAFETY: the system lends it for the call.
        let info = unsafe { notification.as_ref() }.userInfo();
        // SAFETY: the key is a constant of UIKit.
        let frame = info.as_ref().and_then(|info| info.objectForKey(unsafe { UIKeyboardFrameEndUserInfoKey }));
        if let (Some(frame), Some(info)) = (frame.and_then(|f| f.downcast::<NSValue>().ok()), info) {
            // SAFETY: UIKit documents that this one is a rectangle.
            let to = unsafe { frame.CGRectValue() };
            slide(KEYBOARD.replace(to), to, &info);
            say(Said::Cover);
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

/// Has a view move as the keyboard is about to. iOS says how long it takes and by which curve, and that curve has no name.
fn slide(from: CGRect, to: CGRect, info: &NSDictionary) {
    let number = |key: &NSString| info.objectForKey(key).and_then(|n| n.downcast::<NSNumber>().ok());
    // SAFETY: the keys are constants of UIKit.
    let (duration, curve) = unsafe {
        let duration = number(UIKeyboardAnimationDurationUserInfoKey).map_or(0.0, |n| n.doubleValue());
        (duration, number(UIKeyboardAnimationCurveUserInfoKey).map_or(0, |n| n.unsignedIntegerValue()))
    };
    let above = scene().and_then(|scene| scene.windows().firstObject());
    let (Some(main), Some(above)) = (MainThreadMarker::new(), above) else { return };
    let now = sliding();
    if let Some((before, _)) = ALONG.take() {
        before.removeFromSuperview();
    }
    // It has not been anywhere before it comes for the first time.
    let below = above.bounds().size.height;
    let start = now.unwrap_or(if from.size.height > 0.0 { from.origin.y } else { below });
    if duration <= 0.0 || start == to.origin.y {
        return;
    }
    let at = |y| CGRect::new(CGPoint::new(0.0, y), CGSize::new(1.0, 1.0));
    let along = UIView::initWithFrame(UIView::alloc(main), at(start));
    along.setUserInteractionEnabled(false);
    above.addSubview(&along);
    let moves = {
        let along = along.clone();
        RcBlock::new(move || along.setFrame(at(to.origin.y)))
    };
    // Where the options have the curve.
    let options = UIViewAnimationOptions(curve << 16);
    UIView::animateWithDuration_delay_options_animations_completion(duration, 0.0, options, &moves, None, main);
    ALONG.set(Some((along, Instant::now() + Duration::from_secs_f64(duration))));
}

/// How far down the screen the keyboard is while it moves.
fn sliding() -> Option<f64> {
    ALONG.with_borrow(|along| {
        let (view, _) = along.as_ref().filter(|(_, until)| Instant::now() < *until)?;
        // SAFETY: every view has a layer, and what is shown of a layer is one too. Both are asked on the main thread.
        let seen: Option<Retained<AnyObject>> = unsafe {
            let layer: Retained<AnyObject> = msg_send![&**view, layer];
            msg_send![&*layer, presentationLayer]
        };
        // SAFETY: a layer has a frame.
        let frame: CGRect = unsafe { msg_send![&*seen?, frame] };
        Some(frame.origin.y)
    })
}
/// Whether the keyboard comes or goes right now.
pub fn is_sliding() -> bool {
    let is_sliding = sliding().is_some();
    if !is_sliding && let Some((view, _)) = ALONG.take() {
        view.removeFromSuperview();
    }
    is_sliding
}

/// How many times larger than usual the person wants text, going by the size for reading.
pub fn text_scale() -> f32 {
    const USUAL: f64 = 17.0;
    let traits = scene().map(|scene| scene.traitCollection());
    let scaled =
        UIFontMetrics::defaultMetrics().scaledValueForValue_compatibleWithTraitCollection(USUAL, traits.as_deref());
    (scaled / USUAL) as f32
}

/// Has iOS write in the input with the focus, which is `written`, as `typing` asks.
pub fn follow(
    window: &Window,
    typing: Typing,
    written: Option<Written>,
    around: Option<AroundCaret>,
    caret: Rect,
    places: impl Fn((usize, usize)) -> Option<Rect> + 'static,
) {
    if let Some(view) = view(window) {
        field::follow(&view, typing, written, around, caret, places);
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
    let view = view(window);
    // It is there from the start, since it also hears where the bars are.
    let _ = view.as_deref().and_then(field::of);
    let window = view.and_then(|view| view.window());
    let (Some(window), scene) = (window, scene()) else { return };
    if scene.is_some() && window.windowScene() != scene {
        window.setWindowScene(scene.as_deref());
        // winit has made it without a scene, and what the bars cover would stay as it is upright, however the phone is
        // turned. It follows the phone if it gets its content once the scene is there.
        let content = window.rootViewController();
        window.setRootViewController(None);
        window.setRootViewController(content.as_deref());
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
    // The window has the whole screen where the keyboard is docked.
    let top_edge = sliding().unwrap_or(keyboard.origin.y);
    let keyboard = if is_docked { (below - top_edge).max(0.0) as f32 } else { 0.0 };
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
