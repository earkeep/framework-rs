//! WebView2, on Windows.
//!
//! It draws into a visual of DirectComposition. The picture of the window goes into another one above it, from when the
//! first page is seen in the window. The page has no window of its own there, so the pointer is sent to it. The keys
//! come to it from the system while it has the focus, and it asks about those that the app may want.

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    ffi::c_void,
    path::PathBuf,
    rc::{Rc, Weak},
};

use earkeep_framework_scene::{Image, Point, Scene};
use earkeep_framework_style::Cursor;
use earkeep_framework_tree::{Button, Content, Heard, KeyPress, Modifiers, Order, Tree, WebPage};
use webview2_com::{
    AcceleratorKeyPressedEventHandler, CreateCoreWebView2CompositionControllerCompletedHandler,
    CreateCoreWebView2EnvironmentCompletedHandler, CursorChangedEventHandler, DocumentTitleChangedEventHandler,
    HistoryChangedEventHandler, Microsoft::Web::WebView2::Win32::*, MoveFocusRequestedEventHandler,
    NavigationCompletedEventHandler, NavigationStartingEventHandler, NewWindowRequestedEventHandler,
    ProcessFailedEventHandler, SourceChangedEventHandler, WebMessageReceivedEventHandler, take_pwstr,
};
use windows::{
    Win32::{
        Foundation::{HWND, POINT, RECT},
        Graphics::DirectComposition::{
            DCompositionCreateDevice2, IDCompositionDevice, IDCompositionTarget, IDCompositionVisual,
        },
        UI::{
            Input::KeyboardAndMouse::{
                GetKeyState, MAPVK_VK_TO_CHAR, MapVirtualKeyW, SetFocus, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN,
                VK_SHIFT,
            },
            WindowsAndMessaging::IsWindow,
        },
    },
    core::{BOOL, HSTRING, IUnknown, Interface, PCWSTR, PWSTR, Result},
};
use winit::{
    raw_window_handle::{HasWindowHandle, RawWindowHandle},
    window::{Window, WindowId},
};

use super::{Input, Place, Said, say, seen};

/// Frames in the page get none of it.
const SEND: &str = "if (window === window.top) window.earkeep = Object.freeze({
    send: (text) => window.chrome.webview.postMessage(String(text)),
});";

/// A window that has pages, or had some.
struct Host {
    window: HWND,
    /// Shows what is under `root` in the window, for as long as it is kept.
    _target: IDCompositionTarget,
    root: IDCompositionVisual,
    /// The picture of the window.
    picture: IDCompositionVisual,
}

/// The browser that all pages share.
enum Browser {
    Unasked,
    Asked(Vec<Weak<State>>),
    There(ICoreWebView2Environment),
    Missing(String),
}

thread_local! {
    static DEVICE: RefCell<Option<IDCompositionDevice>> = const { RefCell::new(None) };
    /// None for a window that cannot have pages.
    static HOSTS: RefCell<HashMap<WindowId, Option<Host>>> = RefCell::default();
    static BROWSER: RefCell<Browser> = const { RefCell::new(Browser::Unasked) };
}

fn handle(window: &Window) -> HWND {
    match window.window_handle().map(|h| h.as_raw()) {
        Ok(RawWindowHandle::Win32(handle)) => HWND(handle.hwnd.get() as *mut c_void),
        _ => HWND::default(),
    }
}

fn device() -> Result<IDCompositionDevice> {
    DEVICE.with_borrow_mut(|device| {
        if device.is_none() {
            // SAFETY: it needs no device to draw with, as others draw into its visuals.
            *device = Some(unsafe { DCompositionCreateDevice2(None::<&IUnknown>) }?);
        }
        Ok(device.clone().expect("made above"))
    })
}

fn host(window: HWND) -> Result<Host> {
    let device = device()?;
    // SAFETY: the window is there, and has no other target above its content.
    unsafe {
        let target = device.CreateTargetForHwnd(window, true)?;
        let (root, picture) = (device.CreateVisual()?, device.CreateVisual()?);
        target.SetRoot(&root)?;
        root.AddVisual(&picture, true, None)?;
        Ok(Host { window, _target: target, root, picture })
    }
}

/// The visual that the picture of the window has to go into from now on, when the first page is seen there.
pub fn under(window: &Window, scene: &Scene) -> Option<*mut c_void> {
    HOSTS.with_borrow_mut(|hosts| {
        if hosts.contains_key(&window.id()) {
            return None;
        }
        let pages = seen(scene);
        if pages.is_empty() {
            return None;
        }
        // SAFETY: any handle may be asked about.
        hosts.retain(|_, host| host.as_ref().is_some_and(|h| unsafe { IsWindow(Some(h.window)) }.as_bool()));
        let host = host(handle(window)).inspect_err(|error| {
            for (page, _) in pages {
                say(Said::Heard(page, Heard::Failed(error.message())));
            }
        });
        let visual = host.as_ref().ok().map(|host| host.picture.as_raw());
        hosts.insert(window.id(), host.ok());
        visual
    })
}

/// What a page and its callbacks share.
struct State {
    /// Not the page itself, which would then never go.
    id: u64,
    takes_messages: bool,
    /// There once the browser has made it, which takes a while.
    view: RefCell<Option<View>>,
    visual: IDCompositionVisual,
    /// What the visual is in.
    root: RefCell<Option<IDCompositionVisual>>,
    window: Cell<HWND>,
    place: Cell<Option<Place>>,
    /// What to do when the view is there.
    waiting: RefCell<Vec<Order>>,
    /// The view is there, and knows its script.
    is_ready: Cell<bool>,
    is_loading: Cell<bool>,
    has_focus: Cell<bool>,
    held: Cell<i32>,
    /// What the app wrote itself, if that is what is shown.
    html: RefCell<Option<HSTRING>>,
    /// The next that it goes to is `html`, about which nobody is asked.
    is_own: Cell<bool>,
    keys: RefCell<Option<Rc<dyn Fn(KeyPress) -> bool>>>,
}
struct View {
    composition: ICoreWebView2CompositionController,
    controller: ICoreWebView2Controller,
    web: ICoreWebView2,
}

/// Reads a text that the browser gives away.
fn text(read: impl FnOnce(*mut PWSTR) -> Result<()>) -> String {
    let mut text = PWSTR::null();
    if read(&mut text).is_ok() { take_pwstr(text) } else { String::new() }
}
fn flag(read: impl FnOnce(*mut BOOL) -> Result<()>) -> bool {
    let mut is = BOOL(0);
    read(&mut is).is_ok() && is.as_bool()
}
/// The page that the app wrote has no address.
fn address(url: String) -> String {
    if url == "about:blank" || url.starts_with("data:") { String::new() } else { url }
}
/// A folder that can be written, which the one with the program often cannot.
fn folder() -> Option<PathBuf> {
    let program = std::env::current_exe().ok()?;
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join(program.file_stem()?).join("WebView2"))
}

/// Has the browser make a view for the page, once there is one.
fn want(state: &Rc<State>) {
    let there = BROWSER.with_borrow_mut(|browser| match browser {
        Browser::There(there) => Some(Ok(there.clone())),
        Browser::Missing(error) => Some(Err(error.clone())),
        Browser::Asked(all) => {
            all.push(Rc::downgrade(state));
            None
        }
        Browser::Unasked => {
            *browser = Browser::Asked(vec![Rc::downgrade(state)]);
            None
        }
    });
    match there {
        Some(Ok(there)) => state.make(&there),
        Some(Err(error)) => state.fail(error),
        None if BROWSER.with_borrow(|b| matches!(b, Browser::Asked(all) if all.len() == 1)) => ask(),
        None => {}
    }
}
fn ask() {
    let done = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(|result, there| {
        came(result.and_then(|()| there.ok_or_else(windows::core::Error::empty)));
        Ok(())
    }));
    let folder = folder().map(|folder| HSTRING::from(folder.as_path())).unwrap_or_default();
    let folder = if folder.is_empty() { PCWSTR::null() } else { PCWSTR(folder.as_ptr()) };
    // SAFETY: the text is there for the call.
    if let Err(error) = unsafe { CreateCoreWebView2EnvironmentWithOptions(PCWSTR::null(), folder, None, &done) } {
        came(Err(error));
    }
}
fn came(there: Result<ICoreWebView2Environment>) {
    let there = there.map_err(|e| format!("Pages of the web need the WebView2 Runtime: {}", e.message()));
    let now = match &there {
        Ok(there) => Browser::There(there.clone()),
        Err(error) => Browser::Missing(error.clone()),
    };
    if let Browser::Asked(all) = BROWSER.replace(now) {
        for state in all.iter().filter_map(Weak::upgrade) {
            match &there {
                Ok(there) => state.make(there),
                Err(error) => state.fail(error.clone()),
            }
        }
    }
}

impl State {
    fn fail(&self, error: String) {
        say(Said::Heard(self.id, Heard::Failed(error)));
    }

    fn make(self: &Rc<Self>, there: &ICoreWebView2Environment) {
        let weak = Rc::downgrade(self);
        let done = CreateCoreWebView2CompositionControllerCompletedHandler::create(Box::new(move |result, made| {
            let made = result.and_then(|()| made.ok_or_else(windows::core::Error::empty));
            let Some(state) = weak.upgrade() else {
                // The page is gone by now.
                // SAFETY: nobody else has it.
                return made.and_then(|m| unsafe { m.cast::<ICoreWebView2Controller>()?.Close() });
            };
            if let Err(error) = made.and_then(|made| state.begin(made)) {
                state.fail(error.message());
            }
            Ok(())
        }));
        let made = there.cast::<ICoreWebView2Environment3>().and_then(|there| {
            // SAFETY: the window is there, or the call says that it is not.
            unsafe { there.CreateCoreWebView2CompositionController(self.window.get(), &done) }
        });
        if let Err(error) = made {
            self.fail(error.message());
        }
    }

    /// The view is there.
    fn begin(self: &Rc<Self>, composition: ICoreWebView2CompositionController) -> Result<()> {
        // SAFETY: all of this is on the thread that the view belongs to.
        unsafe {
            let controller: ICoreWebView2Controller = composition.cast()?;
            let web = controller.CoreWebView2()?;
            composition.SetRootVisualTarget(&self.visual)?;
            // The address of a link would lie over the page.
            web.Settings()?.SetIsStatusBarEnabled(false)?;
            self.listen(&composition, &controller, &web)?;
            *self.view.borrow_mut() = Some(View { composition, controller, web: web.clone() });
            self.put();
            if self.has_focus.get() {
                self.focus();
            }
            if self.takes_messages {
                // Nothing may be loaded before it is known.
                let weak = Rc::downgrade(self);
                let known = webview2_com::AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(
                    move |result, _| {
                        weak.upgrade().inspect(|state| state.start());
                        result
                    },
                ));
                web.AddScriptToExecuteOnDocumentCreated(&HSTRING::from(SEND), &known)?;
            } else {
                self.start();
            }
        }
        self.commit();
        Ok(())
    }
    /// Does what was asked while there was no view, and from now on at once.
    fn start(&self) {
        let waiting = self.waiting.take();
        self.is_ready.set(true);
        waiting.into_iter().for_each(|order| self.obey(order));
    }

    /// SAFETY: only on the thread of the view.
    unsafe fn listen(
        self: &Rc<Self>,
        composition: &ICoreWebView2CompositionController,
        controller: &ICoreWebView2Controller,
        web: &ICoreWebView2,
    ) -> Result<()> {
        // Nothing is taken off again: the view goes with its callbacks.
        let mut token = 0_i64;
        let to = &raw mut token;
        let weak = || Rc::downgrade(self);
        // SAFETY: as above. What comes with an event is there for the call.
        unsafe {
            let state = weak();
            let changed = move || {
                state.upgrade().inspect(|state| state.note(None));
                Ok(())
            };
            let c = changed.clone();
            web.add_SourceChanged(&SourceChangedEventHandler::create(Box::new(move |_, _| c())), to)?;
            let c = changed.clone();
            web.add_HistoryChanged(&HistoryChangedEventHandler::create(Box::new(move |_, _| c())), to)?;
            web.add_DocumentTitleChanged(
                &DocumentTitleChangedEventHandler::create(Box::new(move |_, _| changed())),
                to,
            )?;

            let state = weak();
            let starts = NavigationStartingEventHandler::create(Box::new(move |_, event| {
                let (Some(state), Some(event)) = (state.upgrade(), event) else { return Ok(()) };
                let url = text(|to| event.Uri(to));
                let is_own = state.is_own.take();
                if url.get(..7).is_some_and(|s| s.eq_ignore_ascii_case("mailto:")) {
                    say(Said::Open(url));
                    return event.SetCancel(true);
                }
                if !is_own && !WebPage::find(state.id).is_some_and(|page| page.allows(&url)) {
                    return event.SetCancel(true);
                }
                state.note(Some(true));
                Ok(())
            }));
            web.add_NavigationStarting(&starts, to)?;

            let state = weak();
            let ends = NavigationCompletedEventHandler::create(Box::new(move |_, event| {
                let (Some(state), Some(event)) = (state.upgrade(), event) else { return Ok(()) };
                state.note(Some(false));
                let mut error = COREWEBVIEW2_WEB_ERROR_STATUS::default();
                event.WebErrorStatus(&mut error)?;
                // A page that says "not found" is there, and one that was stopped is not wrong.
                if !flag(|to| event.IsSuccess(to))
                    && !matches!(
                        error,
                        COREWEBVIEW2_WEB_ERROR_STATUS_UNKNOWN | COREWEBVIEW2_WEB_ERROR_STATUS_OPERATION_CANCELED
                    )
                {
                    state.fail(describe(error).into());
                }
                Ok(())
            }));
            web.add_NavigationCompleted(&ends, to)?;

            let opens = NewWindowRequestedEventHandler::create(Box::new(move |_, event| {
                let Some(event) = event else { return Ok(()) };
                event.SetHandled(true)?;
                // A script may not open the browser by itself.
                if flag(|to| event.IsUserInitiated(to)) {
                    say(Said::Open(text(|to| event.Uri(to))));
                }
                Ok(())
            }));
            web.add_NewWindowRequested(&opens, to)?;

            if self.takes_messages {
                let id = self.id;
                let sent = WebMessageReceivedEventHandler::create(Box::new(move |_, event| {
                    let mut message = PWSTR::null();
                    // Others than texts can only come from a page that does not use ours.
                    if event.is_some_and(|event| event.TryGetWebMessageAsString(&mut message).is_ok()) {
                        say(Said::Heard(id, Heard::Message(take_pwstr(message))));
                    }
                    Ok(())
                }));
                web.add_WebMessageReceived(&sent, to)?;
            }

            let state = weak();
            let fails = ProcessFailedEventHandler::create(Box::new(move |_, event| {
                let (Some(state), Some(event)) = (state.upgrade(), event) else { return Ok(()) };
                let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
                event.ProcessFailedKind(&mut kind)?;
                match kind {
                    COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED => state.obey(Order::Reload),
                    // It cannot be used any more, and neither can the others.
                    COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED => {
                        state.fail("The browser has ended".into())
                    }
                    _ => {}
                }
                Ok(())
            }));
            web.add_ProcessFailed(&fails, to)?;

            let id = self.id;
            let looks = CursorChangedEventHandler::create(Box::new(move |composition, _| {
                let mut number = 0;
                if composition.is_some_and(|c| c.SystemCursorId(&mut number).is_ok()) {
                    say(Said::Cursor(id, cursor(number)));
                }
                Ok(())
            }));
            composition.add_CursorChanged(&looks, to)?;

            let state = weak();
            let keys = AcceleratorKeyPressedEventHandler::create(Box::new(move |_, event| {
                let (Some(state), Some(event)) = (state.upgrade(), event) else { return Ok(()) };
                let (mut kind, mut code) = (COREWEBVIEW2_KEY_EVENT_KIND::default(), 0);
                event.KeyEventKind(&mut kind)?;
                event.VirtualKey(&mut code)?;
                let is_down =
                    matches!(kind, COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN | COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN);
                if let Some(press) = press(code).filter(|_| is_down)
                    && state.press(press)
                {
                    event.SetHandled(true)?;
                }
                Ok(())
            }));
            controller.add_AcceleratorKeyPressed(&keys, to)?;

            // Tab went past the last thing in the page, or before the first.
            let state = weak();
            let leaves = MoveFocusRequestedEventHandler::create(Box::new(move |_, event| {
                let (Some(state), Some(event)) = (state.upgrade(), event) else { return Ok(()) };
                let mut reason = COREWEBVIEW2_MOVE_FOCUS_REASON::default();
                event.Reason(&mut reason)?;
                let modifiers =
                    Modifiers { shift: reason == COREWEBVIEW2_MOVE_FOCUS_REASON_PREVIOUS, ..Modifiers::NONE };
                if state.press(KeyPress { key: "Tab".into(), modifiers, ..KeyPress::default() }) {
                    event.SetHandled(true)?;
                }
                Ok(())
            }));
            controller.add_MoveFocusRequested(&leaves, to)
        }
    }

    /// Asks the page of the window about a key.
    fn press(&self, press: KeyPress) -> bool {
        // Taken out first: the app may do anything with it.
        let keys = self.keys.borrow().clone();
        let has_taken = keys.is_some_and(|keys| keys(press));
        // The app has to look at what came of it.
        say(Said::Painted(self.id));
        has_taken
    }

    /// Tells the app how the page is. `is_loading` is None if that is as before.
    fn note(&self, is_loading: Option<bool>) {
        if let Some(is_loading) = is_loading {
            self.is_loading.set(is_loading);
        }
        let view = self.view.borrow();
        let Some(View { web, .. }) = &*view else { return };
        // SAFETY: on the thread of the view.
        let is = unsafe {
            Heard::Is {
                address: address(text(|to| web.Source(to))),
                title: text(|to| web.DocumentTitle(to)),
                is_loading: self.is_loading.get(),
                can_go_back: flag(|to| web.CanGoBack(to)),
                can_go_forward: flag(|to| web.CanGoForward(to)),
            }
        };
        say(Said::Heard(self.id, is));
    }

    fn obey(&self, order: Order) {
        if !self.is_ready.get() {
            return self.waiting.borrow_mut().push(order);
        }
        let Some(web) = self.view.borrow().as_ref().map(|view| view.web.clone()) else { return };
        // SAFETY: on the thread of the view, and the texts are there for the calls.
        let done = unsafe {
            match order {
                Order::Load(Content::Url(url)) => web.Navigate(&HSTRING::from(&*url)),
                Order::Load(Content::Html(html)) => self.write(&web, HSTRING::from(&*html)),
                Order::Back => web.GoBack(),
                Order::Forward => web.GoForward(),
                Order::Reload => {
                    // There is nowhere that it could get the app's own from again.
                    let is_own = address(text(|to| web.Source(to))).is_empty();
                    match self.html.borrow().clone().filter(|_| is_own) {
                        Some(html) => self.write(&web, html),
                        None => web.Reload(),
                    }
                }
                Order::Stop => web.Stop(),
                Order::Run(script) => web.ExecuteScript(&HSTRING::from(&*script), None),
            }
        };
        if let Err(error) = done {
            self.fail(error.message());
        }
    }
    /// SAFETY: only on the thread of the view.
    unsafe fn write(&self, web: &ICoreWebView2, html: HSTRING) -> Result<()> {
        self.is_own.set(true);
        // SAFETY: as whoever calls this says.
        let done = unsafe { web.NavigateToString(&html) };
        self.is_own.set(done.is_ok());
        *self.html.borrow_mut() = Some(html);
        done
    }

    /// Puts the view and its visual where they belong, or out of sight.
    fn put(&self) {
        let root = self.place.get().and_then(|_| {
            HOSTS.with_borrow(|hosts| {
                let host = hosts.values().flatten().find(|host| host.window == self.window.get())?;
                Some((host.root.clone(), host.picture.clone()))
            })
        });
        // SAFETY: the visuals are of one device, and `picture` is always in `root`.
        let done = unsafe {
            (|| {
                let before = self.root.replace(root.as_ref().map(|(root, _)| root.clone()));
                if before != root.as_ref().map(|(root, _)| root.clone()) {
                    if let Some(before) = before {
                        before.RemoveVisual(&self.visual)?;
                    }
                    if let Some((root, picture)) = &root {
                        // Not above: under the picture.
                        root.AddVisual(&self.visual, false, picture)?;
                    }
                }
                let bounds = self.place.get().map(bounds);
                if let Some(bounds) = bounds {
                    self.visual.SetOffsetX2(bounds.left as f32)?;
                    self.visual.SetOffsetY2(bounds.top as f32)?;
                }
                let view = self.view.borrow();
                let Some(View { controller, .. }) = &*view else { return Ok(()) };
                controller.SetIsVisible(root.is_some())?;
                if let (Some(bounds), Some(place)) = (bounds, self.place.get()) {
                    controller.SetParentWindow(self.window.get())?;
                    // Also where it is, though that is up to the visual: menus of the page open by it.
                    controller.SetBounds(bounds)?;
                    controller.SetZoomFactor(place.zoom.into())?;
                }
                Ok(())
            })()
        };
        if let Err(error) = done {
            self.fail(windows::core::Error::message(&error));
        }
    }
    fn commit(&self) {
        // SAFETY: on the thread of the device.
        _ = device().and_then(|device| unsafe { device.Commit() });
    }

    fn focus(&self) {
        if let Some(View { controller, .. }) = &*self.view.borrow() {
            // SAFETY: on the thread of the view. It fails while the view is not seen, and is asked again then.
            _ = unsafe { controller.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC) };
        }
    }
}

/// In physical pixels. Both edges are rounded, so that there is no gap at the end.
fn bounds(Place { rect, scale, .. }: Place) -> RECT {
    let pixel = |v: f32| (v * scale).round() as i32;
    RECT { left: pixel(rect.x), top: pixel(rect.y), right: pixel(rect.right()), bottom: pixel(rect.bottom()) }
}

impl Drop for State {
    fn drop(&mut self) {
        // SAFETY: on the thread of the view and of the visual.
        unsafe {
            if let Some(root) = self.root.take() {
                _ = root.RemoveVisual(&self.visual);
            }
            if let Some(View { controller, .. }) = self.view.take() {
                _ = controller.Close();
            }
        }
        self.commit();
    }
}

pub struct Web(Rc<State>);

impl Web {
    pub fn new(page: &WebPage, window: &Window) -> Option<Self> {
        // Without a host it was said already that there is nothing to see.
        HOSTS.with_borrow(|hosts| hosts.get(&window.id())?.as_ref().map(drop))?;
        // SAFETY: on the thread of the device.
        let visual = device().and_then(|device| unsafe { device.CreateVisual() }).ok()?;
        let state = Rc::new(State {
            id: page.id(),
            takes_messages: page.takes_messages(),
            view: RefCell::default(),
            visual,
            root: RefCell::default(),
            window: Cell::new(handle(window)),
            place: Cell::new(None),
            waiting: RefCell::default(),
            is_ready: Cell::new(false),
            is_loading: Cell::new(false),
            has_focus: Cell::new(false),
            held: Cell::new(0),
            html: RefCell::default(),
            is_own: Cell::new(false),
            keys: RefCell::default(),
        });
        want(&state);
        Some(Self(state))
    }
    pub fn follow(&self, tree: &Tree, _: Point) {
        let mut keys = self.0.keys.borrow_mut();
        if keys.is_none() {
            *keys = Some(Rc::new(tree.key_taker()));
        }
    }
    pub fn put(&self, window: &Window, place: Place) {
        if self.0.window.replace(handle(window)) != handle(window) {
            // It is another page of a window that has it now.
            self.0.keys.take();
        }
        self.0.place.set(Some(place));
        self.0.put();
    }
    pub fn hide(&self) {
        self.0.place.set(None);
        self.0.put();
    }
    pub fn obey(&self, order: Order) {
        self.0.obey(order);
    }
    /// It is asked while the browser waits.
    pub fn answer(&self, _: &str, _: u64, _: bool) {}

    pub fn input(&self, input: Input, place: Place) {
        let state = &self.0;
        let point = |at: Point| POINT { x: (at.x * place.scale) as i32, y: (at.y * place.scale) as i32 };
        let keys = |by: Modifiers| {
            let held = [
                (by.shift, COREWEBVIEW2_MOUSE_EVENT_VIRTUAL_KEYS_SHIFT),
                (by.ctrl, COREWEBVIEW2_MOUSE_EVENT_VIRTUAL_KEYS_CONTROL),
            ];
            held.iter().filter(|(is, _)| *is).fold(state.held.get(), |all, (_, key)| all | key.0)
        };
        let button = |button| match button {
            Button::Left => (
                COREWEBVIEW2_MOUSE_EVENT_KIND_LEFT_BUTTON_DOWN,
                COREWEBVIEW2_MOUSE_EVENT_KIND_LEFT_BUTTON_UP,
                COREWEBVIEW2_MOUSE_EVENT_VIRTUAL_KEYS_LEFT_BUTTON.0,
            ),
            Button::Middle => (
                COREWEBVIEW2_MOUSE_EVENT_KIND_MIDDLE_BUTTON_DOWN,
                COREWEBVIEW2_MOUSE_EVENT_KIND_MIDDLE_BUTTON_UP,
                COREWEBVIEW2_MOUSE_EVENT_VIRTUAL_KEYS_MIDDLE_BUTTON.0,
            ),
            Button::Right => (
                COREWEBVIEW2_MOUSE_EVENT_KIND_RIGHT_BUTTON_DOWN,
                COREWEBVIEW2_MOUSE_EVENT_KIND_RIGHT_BUTTON_UP,
                COREWEBVIEW2_MOUSE_EVENT_VIRTUAL_KEYS_RIGHT_BUTTON.0,
            ),
        };
        let send = |kind, keys, data: i32, at| {
            if let Some(View { composition, .. }) = &*state.view.borrow() {
                let keys = COREWEBVIEW2_MOUSE_EVENT_VIRTUAL_KEYS(keys);
                // SAFETY: on the thread of the view.
                _ = unsafe { composition.SendMouseInput(kind, keys, data as u32, at) };
            }
        };
        match input {
            Input::Move { at, modifiers } => send(COREWEBVIEW2_MOUSE_EVENT_KIND_MOVE, keys(modifiers), 0, point(at)),
            Input::Press { at, button: which, modifiers } => {
                let (kind, _, bit) = button(which);
                state.held.set(state.held.get() | bit);
                send(kind, keys(modifiers), 0, point(at));
            }
            Input::Release { at, button: which, modifiers } => {
                let (_, kind, bit) = button(which);
                state.held.set(state.held.get() & !bit);
                send(kind, keys(modifiers), 0, point(at));
            }
            Input::Wheel { at, by, modifiers, .. } => {
                // A step is 120 there, and 40 pixels here. Up is more there, and less here.
                let steps = |by: f32| (by * 3.0).round() as i32;
                let (keys, at) = (keys(modifiers), point(at));
                if by.y != 0.0 {
                    send(COREWEBVIEW2_MOUSE_EVENT_KIND_WHEEL, keys, -steps(by.y), at);
                }
                if by.x != 0.0 {
                    send(COREWEBVIEW2_MOUSE_EVENT_KIND_HORIZONTAL_WHEEL, keys, steps(by.x), at);
                }
            }
            Input::Leave => {
                let none = COREWEBVIEW2_MOUSE_EVENT_VIRTUAL_KEYS_NONE.0;
                send(COREWEBVIEW2_MOUSE_EVENT_KIND_LEAVE, none, 0, POINT::default());
            }
            // The system gives it the keys. Touch comes as the pointer.
            Input::Key { .. } | Input::Touch { .. } => {}
        }
    }

    pub fn window_changed(&self, window: &Window, is_focused: bool) {
        if let Some(View { controller, .. }) = &*self.0.view.borrow() {
            // SAFETY: on the thread of the view.
            _ = unsafe { controller.NotifyParentWindowPositionChanged() };
        }
        // The window has got the keys, which the page had when it lost them. While the page has them the window does not.
        if is_focused && window.has_focus() {
            self.0.focus();
        }
    }
    pub fn picture(&self) -> Option<Image> {
        None
    }
}

pub fn focus(window: &Window, before: Option<&Web>, now: Option<&Web>) {
    if let Some(Web(before)) = before {
        before.has_focus.set(false);
    }
    match now {
        Some(Web(now)) => {
            now.has_focus.set(true);
            now.focus();
        }
        // SAFETY: the window is there, and of this thread.
        None => _ = unsafe { SetFocus(Some(handle(window))) },
    }
}

/// What has changed in the visuals is seen from now on, together with the picture.
pub fn shown(_: &Window) {
    // SAFETY: on the thread of the device.
    DEVICE.with_borrow(|device| device.as_ref().map(|device| unsafe { device.Commit() }));
}
pub fn end() {
    HOSTS.take();
    BROWSER.replace(Browser::Unasked);
    DEVICE.take();
}

/// The numbers are those of `IDC_ARROW` and the like.
fn cursor(number: u32) -> Cursor {
    match number {
        32513 => Cursor::Text,
        32514 => Cursor::Wait,
        32515 => Cursor::Crosshair,
        32644 => Cursor::EwResize,
        32645 => Cursor::NsResize,
        32646 => Cursor::Move,
        32648 => Cursor::NotAllowed,
        32649 => Cursor::Pointer,
        _ => Cursor::Default,
    }
}

/// A key that the app is asked about, as the page of the window knows it: with Ctrl, Alt or the Windows key, Escape, and
/// F1 and the like. The others are only for the page.
fn press(code: u32) -> Option<KeyPress> {
    // SAFETY: they only read what is held.
    let is_held =
        |key: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY| unsafe { GetKeyState(key.0.into()) } < 0;
    let modifiers = Modifiers {
        shift: is_held(VK_SHIFT),
        ctrl: is_held(VK_CONTROL),
        alt: is_held(VK_MENU),
        meta: is_held(VK_LWIN) || is_held(VK_RWIN),
    };
    let is_plain = !(modifiers.ctrl || modifiers.alt || modifiers.meta);
    // SAFETY: it only reads the layout of the keyboard.
    let key = key(code, |code| unsafe { MapVirtualKeyW(code, MAPVK_VK_TO_CHAR) })?;
    let is_function = key.len() > 1 && key.starts_with('F');
    if is_plain && key != "Escape" && !is_function {
        return None;
    }
    let key = if modifiers.shift { key } else { if key.chars().count() == 1 { key.to_lowercase() } else { key } };
    Some(KeyPress { key: key.into(), modifiers, ..KeyPress::default() })
}

/// What a virtual key is called, or the letter that is on it.
fn key(code: u32, letter: impl FnOnce(u32) -> u32) -> Option<String> {
    let name = match code {
        0x08 => "Backspace",
        0x09 => "Tab",
        0x0d => "Enter",
        0x1b => "Escape",
        0x20 => " ",
        0x21 => "PageUp",
        0x22 => "PageDown",
        0x23 => "End",
        0x24 => "Home",
        0x25 => "ArrowLeft",
        0x26 => "ArrowUp",
        0x27 => "ArrowRight",
        0x28 => "ArrowDown",
        0x2d => "Insert",
        0x2e => "Delete",
        0x70..=0x87 => return Some(format!("F{}", code - 0x6f)),
        // The highest bit says that it is an accent, which waits for a letter.
        _ => return char::from_u32(letter(code) & 0x7fff_ffff).filter(|c| !c.is_control()).map(String::from),
    };
    Some(name.into())
}

fn describe(error: COREWEBVIEW2_WEB_ERROR_STATUS) -> &'static str {
    match error {
        COREWEBVIEW2_WEB_ERROR_STATUS_HOST_NAME_NOT_RESOLVED => "The server cannot be found",
        COREWEBVIEW2_WEB_ERROR_STATUS_SERVER_UNREACHABLE | COREWEBVIEW2_WEB_ERROR_STATUS_CANNOT_CONNECT => {
            "The server cannot be reached"
        }
        COREWEBVIEW2_WEB_ERROR_STATUS_TIMEOUT => "The server does not answer",
        COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_ABORTED | COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_RESET => {
            "The connection was lost"
        }
        COREWEBVIEW2_WEB_ERROR_STATUS_DISCONNECTED => "There is no connection to the internet",
        COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_COMMON_NAME_IS_INCORRECT
        | COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_EXPIRED
        | COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_REVOKED
        | COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_IS_INVALID => "The certificate of the server is not valid",
        _ => "The page cannot be loaded",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_have_the_names_of_the_dom() {
        let us = |code| if code == 0xbc { ',' as u32 } else { code };
        assert_eq!(key(0x4c, us).as_deref(), Some("L"));
        assert_eq!(key(0xbc, us).as_deref(), Some(","));
        assert_eq!(key(0x74, us).as_deref(), Some("F5"));
        assert_eq!(key(0x1b, us).as_deref(), Some("Escape"));
        assert_eq!(key(0x11, |_| 0), None, "Ctrl by itself");
    }
}
