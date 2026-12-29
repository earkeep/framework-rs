//! WebKit, on macOS and iOS.
//!
//! For the pointer and fingers its view is on top: the system asks the views first, and [`Frame`] says no where
//! something of our own page is over it.
//!
//! The classes of WebKit are called by their names, as the bindings that there are have them for macOS only.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use super::{APP, Input, Place, Said, say};
use block2::DynBlock;
use earkeep_framework_scene::{Image, Point};
use earkeep_framework_tree::{Content, Heard, Order, Tree, WebPage};
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, class, define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, NSObject, NSObjectProtocol},
    sel,
};
use objc2_foundation::{NSError, NSString, NSURL, NSURLRequest};
use winit::{
    raw_window_handle::{HasWindowHandle, RawWindowHandle},
    window::Window,
};

#[cfg(target_os = "macos")]
use objc2::AnyThread;
#[cfg(target_os = "macos")]
use objc2_app_kit::{
    NSApplication, NSEvent, NSEventModifierFlags, NSEventType, NSTrackingArea, NSTrackingAreaOptions, NSView,
};
#[cfg(target_os = "macos")]
use objc2_foundation::{NSPoint as CGPoint, NSRect as CGRect, NSSize as CGSize};
#[cfg(target_os = "ios")]
use {
    objc2_core_foundation::{CGPoint, CGRect, CGSize},
    objc2_ui_kit::{UIEvent, UIView as NSView},
};

#[link(name = "WebKit", kind = "framework")]
unsafe extern "C" {}

/// `WKNavigationActionPolicyCancel` and `Allow`.
const CANCEL: isize = 0;
const ALLOW: isize = 1;
/// `NSURLErrorCancelled`, and `WebKitErrorFrameLoadInterruptedByPolicyChange`: something else was opened meanwhile.
const NOT_WRONG: [isize; 2] = [-999, 102];
/// What is watched of a page.
const WATCHED: [&str; 5] = ["title", "URL", "loading", "canGoBack", "canGoForward"];
const SEND: &str = "window.earkeep = Object.freeze({
    send: (text) => window.webkit.messageHandlers.earkeep.postMessage(String(text)),
});";

type Finder = Rc<dyn Fn(Point) -> Option<u64>>;

/// A page as WebKit has it.
pub struct Web {
    /// A `WKWebView`.
    view: Retained<NSView>,
    frame: Retained<Frame>,
    listener: Retained<Listener>,
}

struct FrameState {
    page: u64,
    /// Which page is on top at a point of the window's page.
    finder: RefCell<Option<Finder>>,
    /// Where the window's page starts in its view.
    origin: Cell<Point>,
    /// The last press that was said, since the system asks several times for each.
    pressed: Cell<f64>,
}

impl FrameState {
    fn is_on_top(&self, at: Point) -> bool {
        let finder = self.finder.borrow().clone();
        let origin = self.origin.get();
        finder.is_some_and(|find| find(at - origin) == Some(self.page))
    }
    fn press(&self, at: Point, time: f64) {
        if self.pressed.replace(time) != time {
            say(Said::Pressed(self.page, at));
        }
    }
}

#[cfg(target_os = "macos")]
define_class!(
    // SAFETY: a view may be subclassed, and this has no `Drop`.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "EarkeepWebFrame"]
    #[ivars = FrameState]
    struct Frame;

    unsafe impl NSObjectProtocol for Frame {}

    impl Frame {
        /// The point is one of the window's view, which counts from the top as the page does.
        #[unsafe(method(hitTest:))]
        fn hit_test(&self, at: CGPoint) -> *mut NSView {
            let point = Point::new(at.x as f32, at.y as f32);
            if !self.ivars().is_on_top(point) {
                return std::ptr::null_mut();
            }
            // SAFETY: as the view has it.
            let hit: *mut NSView = unsafe { msg_send![super(self), hitTest: at] };
            let event = NSApplication::sharedApplication(self.mtm()).currentEvent();
            let presses = [NSEventType::LeftMouseDown, NSEventType::RightMouseDown, NSEventType::OtherMouseDown];
            if let Some(event) = event.filter(|e| !hit.is_null() && presses.contains(&e.r#type())) {
                self.ivars().press(point, event.timestamp());
            }
            hit
        }
        /// WebKit would take every key with Cmd, and neither menus nor the shortcuts of our page would hear of them. The
        /// ones for editing come from a menu elsewhere, which an app need not have.
        #[unsafe(method(performKeyEquivalent:))]
        fn key_equivalent(&self, event: &NSEvent) -> bool {
            self.edit(event)
        }
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }
    }
);

#[cfg(target_os = "macos")]
impl Frame {
    fn edit(&self, event: &NSEvent) -> bool {
        if !self.has_focus() {
            return false;
        }
        let all = NSEventModifierFlags::Command
            | NSEventModifierFlags::Shift
            | NSEventModifierFlags::Option
            | NSEventModifierFlags::Control;
        let held = event.modifierFlags() & all;
        let key = event.charactersIgnoringModifiers().map(|k| k.to_string().to_lowercase());
        let shifted = NSEventModifierFlags::Command | NSEventModifierFlags::Shift;
        let action = match key.as_deref() {
            Some("z") if held == shifted => sel!(redo:),
            _ if held != NSEventModifierFlags::Command => return false,
            Some("x") => sel!(cut:),
            Some("c") => sel!(copy:),
            Some("v") => sel!(paste:),
            Some("a") => sel!(selectAll:),
            Some("z") => sel!(undo:),
            _ => return false,
        };
        // SAFETY: each of these takes who sent it, or nobody.
        unsafe { NSApplication::sharedApplication(self.mtm()).sendAction_to_from(action, None, None) }
    }
    /// Whether the keys go to something in it.
    fn has_focus(&self) -> bool {
        let first = self.window().and_then(|window| window.firstResponder());
        first.and_then(|first| first.downcast::<NSView>().ok()).is_some_and(|view| view.isDescendantOf(self))
    }
}

#[cfg(target_os = "ios")]
define_class!(
    // SAFETY: a view may be subclassed, and this has no `Drop`.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "EarkeepWebFrame"]
    #[ivars = FrameState]
    struct Frame;

    unsafe impl NSObjectProtocol for Frame {}

    impl Frame {
        /// The point is one of this view.
        #[unsafe(method(hitTest:withEvent:))]
        fn hit_test(&self, at: CGPoint, event: Option<&UIEvent>) -> *mut NSView {
            let start = self.frame().origin;
            let point = Point::new((at.x + start.x) as f32, (at.y + start.y) as f32);
            if !self.ivars().is_on_top(point) {
                return std::ptr::null_mut();
            }
            // SAFETY: as the view has it.
            let hit: *mut NSView = unsafe { msg_send![super(self), hitTest: at, withEvent: event] };
            if let Some(event) = event.filter(|_| !hit.is_null()) {
                self.ivars().press(point, event.timestamp());
            }
            hit
        }
    }
);

define_class!(
    // SAFETY: it is a plain object, without a `Drop`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "EarkeepWebListener"]
    #[ivars = u64]
    struct Listener;

    unsafe impl NSObjectProtocol for Listener {}

    /// What a `WKNavigationDelegate`, a `WKScriptMessageHandler` and who watches values are asked. WebKit looks for the
    /// methods, not for the protocols.
    impl Listener {
        #[unsafe(method(observeValueForKeyPath:ofObject:change:context:))]
        fn changed(&self, _: *mut NSString, view: *mut AnyObject, _: *mut AnyObject, _: *mut std::ffi::c_void) {
            // SAFETY: it is the view that was asked to say so, alive for the call.
            if let Some(view) = unsafe { view.as_ref() } {
                say(Said::Heard(*self.ivars(), state(view)));
            }
        }
        #[unsafe(method(webView:decidePolicyForNavigationAction:decisionHandler:))]
        fn decide(&self, _: &AnyObject, action: &AnyObject, decide: &DynBlock<dyn Fn(isize)>) {
            // SAFETY: these are what a `WKNavigationAction` has, the frame being none for a new window.
            let (request, target): (Retained<NSURLRequest>, Option<Retained<AnyObject>>) =
                unsafe { (msg_send![action, request], msg_send![action, targetFrame]) };
            let url = request.URL().and_then(|url| url.absoluteString()).map(|url| url.to_string()).unwrap_or_default();
            let Some(target) = target else {
                say(Said::Open(url));
                return decide.call((CANCEL,));
            };
            // SAFETY: a `WKFrameInfo` has it.
            let is_page: bool = unsafe { msg_send![&*target, isMainFrame] };
            // A page written in the app is at `about:blank`.
            let may =
                !is_page || url == "about:blank" || WebPage::find(*self.ivars()).is_some_and(|page| page.allows(&url));
            decide.call((if may { ALLOW } else { CANCEL },));
        }
        #[unsafe(method(webView:didFailProvisionalNavigation:withError:))]
        fn failed_to_start(&self, _: &AnyObject, _: *mut AnyObject, error: &NSError) {
            self.failed(error);
        }
        #[unsafe(method(webView:didFailNavigation:withError:))]
        fn failed_to_end(&self, _: &AnyObject, _: *mut AnyObject, error: &NSError) {
            self.failed(error);
        }
        /// The process that draws it is gone, and the page would stay white.
        #[unsafe(method(webViewWebContentProcessDidTerminate:))]
        fn crashed(&self, view: &AnyObject) {
            // SAFETY: a `WKWebView` can do this.
            let _: *mut AnyObject = unsafe { msg_send![view, reload] };
        }
        #[unsafe(method(userContentController:didReceiveScriptMessage:))]
        fn sent(&self, _: &AnyObject, message: &AnyObject) {
            // SAFETY: a `WKScriptMessage` has both, and its frame says this.
            let (is_page, body): (bool, Retained<AnyObject>) = unsafe {
                let frame: Retained<AnyObject> = msg_send![message, frameInfo];
                (msg_send![&*frame, isMainFrame], msg_send![message, body])
            };
            if let Some(text) = body.downcast::<NSString>().ok().filter(|_| is_page) {
                say(Said::Heard(*self.ivars(), Heard::Message(text.to_string())));
            }
        }
    }
);

impl Listener {
    fn failed(&self, error: &NSError) {
        if !NOT_WRONG.contains(&error.code()) {
            say(Said::Heard(*self.ivars(), Heard::Failed(error.localizedDescription().to_string())));
        }
    }
}

/// `view` is a `WKWebView`.
fn state(view: &AnyObject) -> Heard {
    // SAFETY: a `WKWebView` has all of these, and either text may be missing.
    unsafe {
        let title: Option<Retained<NSString>> = msg_send![view, title];
        let url: Option<Retained<NSURL>> = msg_send![view, URL];
        let address = url.and_then(|url| url.absoluteString()).map(|url| url.to_string()).unwrap_or_default();
        Heard::Is {
            address: if address == "about:blank" { String::new() } else { address },
            title: title.map(|title| title.to_string()).unwrap_or_default(),
            is_loading: msg_send![view, isLoading],
            can_go_back: msg_send![view, canGoBack],
            can_go_forward: msg_send![view, canGoForward],
        }
    }
}

fn view_of(window: &Window) -> Option<Retained<NSView>> {
    let view = match window.window_handle().ok()?.as_raw() {
        #[cfg(target_os = "macos")]
        RawWindowHandle::AppKit(handle) => handle.ns_view,
        #[cfg(target_os = "ios")]
        RawWindowHandle::UiKit(handle) => handle.ui_view,
        _ => return None,
    };
    // SAFETY: winit gives the window's own view, and only on the main thread.
    unsafe { Retained::retain(view.as_ptr().cast()) }
}

/// Gives the keys to a page, or takes them back from the one before.
pub fn focus(window: &Window, before: Option<&Web>, now: Option<&Web>) {
    #[cfg(target_os = "macos")]
    {
        let Some(around) = view_of(window) else { return };
        let to = match (now, before) {
            (Some(web), _) if !web.frame.has_focus() => &web.view,
            (None, Some(web)) if web.frame.has_focus() => &around,
            _ => return,
        };
        if let Some(window) = around.window() {
            window.makeFirstResponder(Some(to));
        }
    }
    // There a page takes the keyboard when one of its fields is touched, and not before.
    #[cfg(target_os = "ios")]
    if let (None, Some(web), _) = (now, before, window) {
        // SAFETY: every view has it.
        let _: bool = unsafe { msg_send![&*web.view, endEditing: true] };
    }
}
pub fn shown(_: &Window) {}
pub fn end() {}

/// WebKit's view does not tell the window's of the pointer, once it has the focus, and our page would not know where it
/// is.
#[cfg(target_os = "macos")]
fn follow_pointer(view: &NSView) {
    let what = NSTrackingAreaOptions::MouseMoved
        | NSTrackingAreaOptions::ActiveInKeyWindow
        | NSTrackingAreaOptions::InVisibleRect;
    if view.trackingAreas().iter().any(|area| area.options() == what) {
        return;
    }
    // SAFETY: the owner is the view that has the area, and hears of moves as any view does.
    let area = unsafe {
        NSTrackingArea::initWithRect_options_owner_userInfo(
            NSTrackingArea::alloc(),
            CGRect::ZERO,
            what,
            Some(view),
            None,
        )
    };
    view.addTrackingArea(&area);
}

impl Web {
    pub fn new(page: &WebPage, _: &Window) -> Option<Self> {
        let main = MainThreadMarker::new()?;
        let state = FrameState {
            page: page.id(),
            finder: RefCell::default(),
            origin: Cell::default(),
            pressed: Cell::new(-1.0),
        };
        let frame = Frame::alloc(main).set_ivars(state);
        // SAFETY: a view is made so.
        let frame: Retained<Frame> = unsafe { msg_send![super(frame), initWithFrame: CGRect::ZERO] };
        // SAFETY: a plain object is made so.
        let listener: Retained<Listener> =
            unsafe { msg_send![super(Listener::alloc(main).set_ivars(page.id())), init] };
        // SAFETY: the classes are WebKit's, and have these methods with these types.
        let view: Retained<NSView> = unsafe {
            let options: Retained<AnyObject> = msg_send![class!(WKWebViewConfiguration), new];
            let wishes: Retained<AnyObject> = msg_send![&*options, preferences];
            let _: () = msg_send![&*wishes, setJavaScriptCanOpenWindowsAutomatically: false];
            if page.takes_messages() {
                let scripts: Retained<AnyObject> = msg_send![&*options, userContentController];
                let source = NSString::from_str(SEND);
                let script = msg_send![class!(WKUserScript), alloc];
                // 0 is before anything of the page runs.
                let script: Retained<AnyObject> =
                    msg_send![script, initWithSource: &*source, injectionTime: 0isize, forMainFrameOnly: true];
                let _: () = msg_send![&*scripts, addUserScript: &*script];
                let name = NSString::from_str(APP);
                let _: () = msg_send![&*scripts, addScriptMessageHandler: &*listener, name: &*name];
            }
            let view = msg_send![class!(WKWebView), alloc];
            let view: Retained<NSView> = msg_send![view, initWithFrame: CGRect::ZERO, configuration: &*options];
            let _: () = msg_send![&*view, setNavigationDelegate: &*listener];
            let _: () = msg_send![&*view, setAllowsBackForwardNavigationGestures: true];
            // For the inspector of Safari. The oldest systems do not ask.
            if cfg!(debug_assertions) && msg_send![&*view, respondsToSelector: sel!(setInspectable:)] {
                let _: () = msg_send![&*view, setInspectable: true];
            }
            for key in WATCHED {
                let key = NSString::from_str(key);
                let none = std::ptr::null_mut::<std::ffi::c_void>();
                let _: () =
                    msg_send![&*view, addObserver: &*listener, forKeyPath: &*key, options: 0usize, context: none];
            }
            view
        };
        frame.addSubview(&view);
        #[cfg(target_os = "macos")]
        frame.setWantsLayer(true);
        // SAFETY: every layer has it. The picture of the window is at 0.
        unsafe {
            let layer: *mut AnyObject = msg_send![&*frame, layer];
            if let Some(layer) = layer.as_ref() {
                let _: () = msg_send![layer, setZPosition: -1.0f64];
            }
        }
        Some(Self { view, frame, listener })
    }

    fn is_in(&self, around: &NSView) -> bool {
        // SAFETY: every view has it, and it is only compared.
        let over: Option<Retained<NSView>> = unsafe { msg_send![&*self.frame, superview] };
        over.is_some_and(|view| std::ptr::eq(&*view, around))
    }

    /// Where the page of the window is, and who knows what of it lies over this one.
    pub fn follow(&self, tree: &Tree, origin: Point) {
        self.frame.ivars().origin.set(origin);
        self.frame.ivars().finder.replace(Some(Rc::new(tree.web_finder())));
    }

    pub fn put(&self, window: &Window, Place { rect, zoom, .. }: Place) {
        let Some(around) = view_of(window) else { return };
        if !self.is_in(&around) {
            around.addSubview(&self.frame);
            #[cfg(target_os = "macos")]
            follow_pointer(&around);
        }
        let size = CGSize::new(rect.w.into(), rect.h.into());
        self.frame.setFrame(CGRect::new(CGPoint::new(rect.x.into(), rect.y.into()), size));
        self.view.setFrame(CGRect::new(CGPoint::new(0.0, 0.0), size));
        // SAFETY: a `WKWebView` has it.
        let _: () = unsafe { msg_send![&*self.view, setPageZoom: f64::from(zoom)] };
        self.frame.setHidden(false);
    }
    pub fn hide(&self) {
        self.frame.setHidden(true);
    }

    // The system does these by itself.
    pub fn input(&self, _: Input, _: Place) {}
    pub fn window_changed(&self, _: &Window, _: bool) {}
    pub fn answer(&self, _: &str, _: u64, _: bool) {}
    pub fn picture(&self) -> Option<Image> {
        None
    }

    pub fn obey(&self, order: Order) {
        let view = &*self.view;
        // SAFETY: a `WKWebView` can do all of these. What they return is of no use here.
        unsafe {
            let _: *mut AnyObject = match order {
                Order::Load(Content::Url(url)) => {
                    let Some(address) = NSURL::URLWithString(&NSString::from_str(&url)) else {
                        let error = Heard::Failed(format!("{url} is not an address"));
                        return say(Said::Heard(*self.listener.ivars(), error));
                    };
                    msg_send![view, loadRequest: &*NSURLRequest::requestWithURL(&address)]
                }
                Order::Load(Content::Html(html)) => {
                    let none: Option<&NSURL> = None;
                    msg_send![view, loadHTMLString: &*NSString::from_str(&html), baseURL: none]
                }
                Order::Back => msg_send![view, goBack],
                Order::Forward => msg_send![view, goForward],
                Order::Reload => msg_send![view, reload],
                Order::Stop => {
                    let _: () = msg_send![view, stopLoading];
                    return;
                }
                Order::Run(script) => {
                    let none: Option<&DynBlock<dyn Fn(*mut AnyObject, *mut NSError)>> = None;
                    let script = NSString::from_str(&script);
                    let _: () = msg_send![view, evaluateJavaScript: &*script, completionHandler: none];
                    return;
                }
            };
        }
    }
}

impl Drop for Web {
    fn drop(&mut self) {
        // SAFETY: they were all added in `new`, and the view is still there.
        unsafe {
            for key in WATCHED {
                let _: () =
                    msg_send![&*self.view, removeObserver: &*self.listener, forKeyPath: &*NSString::from_str(key)];
            }
            let none: Option<&AnyObject> = None;
            let _: () = msg_send![&*self.view, setNavigationDelegate: none];
            let _: () = msg_send![&*self.view, stopLoading];
        }
        self.frame.removeFromSuperview();
    }
}
