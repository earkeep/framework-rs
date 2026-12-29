//! WebKitGTK, on Linux.
//!
//! Wayland lets no app put a window of GTK into one of winit's, and what lies over a window cannot have ours over it. So
//! a page is drawn into a window that nobody sees, on a thread that GTK has for itself, and each picture of it goes to
//! the thread of the app. What is done to the page goes the other way, as events of GTK.
//!
//! The libraries are only opened when there is a page to show. An app without one does not need them, nor does it take
//! their headers to build one.

use std::{
    cell::Cell,
    collections::HashMap,
    ffi::{CStr, CString, c_char, c_double, c_int, c_uint, c_void},
    path::PathBuf,
    ptr::{null, null_mut},
    sync::{
        Mutex, OnceLock, PoisonError,
        atomic::{AtomicPtr, Ordering},
        mpsc,
    },
    time::Instant,
};

use earkeep_framework_scene::{Image, Point, Rect};
use earkeep_framework_style::Cursor;
use earkeep_framework_tree::{Button, Content, Heard, KeyPress, Modifiers, Order, Tree, WebPage};
use winit::{
    keyboard::PhysicalKey,
    platform::scancode::PhysicalKeyExtScancode,
    raw_window_handle::{HasDisplayHandle, RawDisplayHandle, XlibDisplayHandle},
    window::Window,
};

use super::{APP, Input, Place, Said, say};

const SEND: &str = "window.earkeep = Object.freeze({
    send: (text) => window.webkit.messageHandlers.earkeep.postMessage(String(text)),
});";

/// Something of GTK's. Only its thread looks into it.
type Ptr = *mut c_void;

/// The functions that are used, by their names, each from the first of the libraries that has it.
macro_rules! functions {
    ($($name:ident($($argument:ty),*) $(-> $result:ty)?;)*) => {
        #[allow(non_snake_case)]
        struct Gtk {
            $($name: unsafe extern "C" fn($($argument),*) $(-> $result)?,)*
        }
        impl Gtk {
            fn open() -> Result<Self, String> {
                let open = |name: &str| {
                    // SAFETY: these are the system's own, made to be loaded.
                    unsafe { libloading::Library::new(name) }.map_err(|e| e.to_string())
                };
                let webkit = open("libwebkit2gtk-4.1.so.0")
                    .or_else(|_| open("libwebkit2gtk-4.0.so.37"))
                    .map_err(|_| "Pages of the web need WebKitGTK (libwebkit2gtk-4.1), which is not installed")?;
                let mut all = vec![webkit];
                let others = [
                    "libgtk-3.so.0",
                    "libgdk-3.so.0",
                    "libgobject-2.0.so.0",
                    "libglib-2.0.so.0",
                    "libcairo.so.2",
                    "libjavascriptcoregtk-4.1.so.0",
                    "libjavascriptcoregtk-4.0.so.18",
                ];
                all.extend(others.iter().filter_map(|name| open(name).ok()));
                // They stay for as long as the app runs: GTK cannot be taken out again.
                let all: &'static [libloading::Library] = Vec::leak(all);
                Ok(Self {
                    $($name: {
                        let name = concat!(stringify!($name), "\0");
                        // SAFETY: the types are those of the headers of GTK 3 and WebKitGTK.
                        let found = all.iter().find_map(|library| unsafe { library.get(name.as_bytes()) }.ok());
                        *found.ok_or(concat!("This WebKitGTK is too old: it has no ", stringify!($name)))?
                    },)*
                })
            }
        }
    };
}

functions! {
    g_main_context_iteration(Ptr, c_int) -> c_int;
    g_main_context_wakeup(Ptr);
    g_object_ref(Ptr) -> Ptr;
    g_object_unref(Ptr);
    g_signal_connect_data(Ptr, *const c_char, Ptr, Ptr, Ptr, c_int) -> u64;
    g_free(Ptr);
    gtk_disable_setlocale();
    gtk_init_check(Ptr, Ptr) -> c_int;
    gtk_settings_get_default() -> Ptr;
    gtk_settings_set_string_property(Ptr, *const c_char, *const c_char, *const c_char);
    gtk_offscreen_window_new() -> Ptr;
    gtk_offscreen_window_get_surface(Ptr) -> Ptr;
    gtk_container_add(Ptr, Ptr);
    gtk_widget_show_all(Ptr);
    gtk_widget_set_size_request(Ptr, c_int, c_int);
    gtk_widget_destroy(Ptr);
    gtk_widget_get_window(Ptr) -> Ptr;
    gtk_widget_get_scale_factor(Ptr) -> c_int;
    gtk_widget_grab_focus(Ptr);
    gtk_window_resize(Ptr, c_int, c_int);
    gtk_main_do_event(*mut c_void);
    gdk_event_new(c_int) -> *mut c_void;
    gdk_event_free(*mut c_void);
    gdk_event_set_device(*mut c_void, Ptr);
    gdk_display_get_default() -> Ptr;
    gdk_display_get_default_seat(Ptr) -> Ptr;
    gdk_seat_get_pointer(Ptr) -> Ptr;
    gdk_seat_get_keyboard(Ptr) -> Ptr;
    gdk_unicode_to_keyval(u32) -> c_uint;
    gdk_keyval_from_name(*const c_char) -> c_uint;
    cairo_image_surface_create(c_int, c_int, c_int) -> Ptr;
    cairo_image_surface_get_data(Ptr) -> *mut u8;
    cairo_image_surface_get_stride(Ptr) -> c_int;
    cairo_surface_set_device_scale(Ptr, c_double, c_double);
    cairo_surface_flush(Ptr);
    cairo_surface_destroy(Ptr);
    cairo_create(Ptr) -> Ptr;
    cairo_set_source_surface(Ptr, Ptr, c_double, c_double);
    cairo_paint(Ptr);
    cairo_destroy(Ptr);
    webkit_web_context_get_default() -> Ptr;
    webkit_web_context_get_cookie_manager(Ptr) -> Ptr;
    webkit_cookie_manager_set_persistent_storage(Ptr, *const c_char, c_int);
    webkit_web_view_new() -> Ptr;
    webkit_web_view_get_settings(Ptr) -> Ptr;
    webkit_settings_set_javascript_can_open_windows_automatically(Ptr, c_int);
    webkit_web_view_get_user_content_manager(Ptr) -> Ptr;
    webkit_user_content_manager_add_script(Ptr, Ptr);
    webkit_user_content_manager_register_script_message_handler(Ptr, *const c_char) -> c_int;
    webkit_user_script_new(*const c_char, c_int, c_int, Ptr, Ptr) -> Ptr;
    webkit_user_script_unref(Ptr);
    webkit_javascript_result_get_js_value(Ptr) -> Ptr;
    jsc_value_to_string(Ptr) -> *mut c_char;
    webkit_web_view_load_uri(Ptr, *const c_char);
    webkit_web_view_load_html(Ptr, *const c_char, *const c_char);
    webkit_web_view_go_back(Ptr);
    webkit_web_view_go_forward(Ptr);
    webkit_web_view_reload(Ptr);
    webkit_web_view_stop_loading(Ptr);
    webkit_web_view_evaluate_javascript(Ptr, *const c_char, isize, *const c_char, *const c_char, Ptr, Ptr, Ptr);
    webkit_web_view_set_zoom_level(Ptr, c_double);
    webkit_web_view_get_uri(Ptr) -> *const c_char;
    webkit_web_view_get_title(Ptr) -> *const c_char;
    webkit_web_view_is_loading(Ptr) -> c_int;
    webkit_web_view_can_go_back(Ptr) -> c_int;
    webkit_web_view_can_go_forward(Ptr) -> c_int;
    webkit_navigation_policy_decision_get_navigation_action(Ptr) -> Ptr;
    webkit_navigation_action_get_request(Ptr) -> Ptr;
    webkit_response_policy_decision_get_request(Ptr) -> Ptr;
    webkit_response_policy_decision_is_main_frame_main_resource(Ptr) -> c_int;
    webkit_uri_request_get_uri(Ptr) -> *const c_char;
    webkit_policy_decision_use(Ptr);
    webkit_policy_decision_ignore(Ptr);
    webkit_hit_test_result_context_is_link(Ptr) -> c_int;
    webkit_hit_test_result_context_is_editable(Ptr) -> c_int;
    webkit_hit_test_result_context_is_selection(Ptr) -> c_int;
    webkit_option_menu_get_n_items(Ptr) -> c_uint;
    webkit_option_menu_get_item(Ptr, c_uint) -> Ptr;
    webkit_option_menu_activate_item(Ptr, c_uint);
    webkit_option_menu_close(Ptr);
    webkit_option_menu_item_get_label(Ptr) -> *const c_char;
    webkit_option_menu_item_is_group_label(Ptr) -> c_int;
    webkit_option_menu_item_is_enabled(Ptr) -> c_int;
    webkit_option_menu_item_is_selected(Ptr) -> c_int;
}

// The events of GDK 3, as its headers have them.
#[repr(C)]
struct Motion {
    kind: c_int,
    window: Ptr,
    is_sent: i8,
    time: u32,
    x: f64,
    y: f64,
    axes: Ptr,
    state: c_uint,
    is_hint: i16,
    device: Ptr,
    x_root: f64,
    y_root: f64,
}
#[repr(C)]
struct Press {
    kind: c_int,
    window: Ptr,
    is_sent: i8,
    time: u32,
    x: f64,
    y: f64,
    axes: Ptr,
    state: c_uint,
    button: c_uint,
    device: Ptr,
    x_root: f64,
    y_root: f64,
}
#[repr(C)]
struct Scroll {
    kind: c_int,
    window: Ptr,
    is_sent: i8,
    time: u32,
    x: f64,
    y: f64,
    state: c_uint,
    direction: c_int,
    device: Ptr,
    x_root: f64,
    y_root: f64,
    delta_x: f64,
    delta_y: f64,
    is_stop: c_uint,
}
#[repr(C)]
struct Key {
    kind: c_int,
    window: Ptr,
    is_sent: i8,
    time: u32,
    state: c_uint,
    keyval: c_uint,
    length: c_int,
    string: *mut c_char,
    code: u16,
    group: u8,
    is_modifier: c_uint,
}
#[repr(C)]
struct Crossing {
    kind: c_int,
    window: Ptr,
    is_sent: i8,
    subwindow: Ptr,
    time: u32,
    x: f64,
    y: f64,
    x_root: f64,
    y_root: f64,
    mode: c_int,
    detail: c_int,
    focus: c_int,
    state: c_uint,
}
#[repr(C)]
struct Focus {
    kind: c_int,
    window: Ptr,
    is_sent: i8,
    is_in: i16,
}
#[repr(C)]
struct Rectangle {
    x: c_int,
    y: c_int,
    width: c_int,
    height: c_int,
}
#[repr(C)]
struct Error {
    domain: u32,
    code: c_int,
    message: *const c_char,
}
const MOTION: c_int = 3;
const PRESS: c_int = 4;
const RELEASE: c_int = 7;
const KEY_PRESS: c_int = 8;
const KEY_RELEASE: c_int = 9;
const LEAVE: c_int = 11;
const FOCUS: c_int = 12;
const SCROLL: c_int = 31;
const SMOOTH: c_int = 4;
const SHIFT: c_uint = 1;
const CONTROL: c_uint = 1 << 2;
const ALT: c_uint = 1 << 3;
const META: c_uint = 1 << 28;
/// The first button; the others follow.
const HELD: c_uint = 1 << 8;

/// `WEBKIT_POLICY_ERROR_FRAME_LOAD_INTERRUPTED_BY_POLICY_CHANGE` and `WEBKIT_NETWORK_ERROR_CANCELLED`.
const NOT_WRONG: [c_int; 2] = [102, 302];

/// What there is to do on the thread of GTK, for one page.
type Task = Box<dyn FnOnce(&'static Gtk, &mut Pages) + Send>;

/// The pages, on the thread of GTK.
#[derive(Default)]
struct Pages {
    all: HashMap<u64, Page>,
    /// What waits for the app to say whether a page may go there.
    decisions: HashMap<u64, Ptr>,
}

struct Page {
    /// Has the view in it, and is seen by nobody.
    window: Ptr,
    view: Ptr,
    /// In pixels.
    size: (i32, i32),
    zoom: f64,
    /// The buttons that are down.
    held: c_uint,
    menu: Ptr,
}

/// What the callbacks of a page get. It is never let go of: GTK may still call when the page is gone.
struct Known {
    gtk: &'static Gtk,
    id: u64,
    is_choosy: bool,
}

thread_local! {
    /// Pages of which there is another picture.
    static CHANGED: Cell<Vec<u64>> = const { Cell::new(Vec::new()) };
    /// What the callbacks have kept for [`Pages`].
    static KEPT: Cell<Vec<Kept>> = const { Cell::new(Vec::new()) };
    static NUMBER: Cell<u64> = const { Cell::new(1) };
}
enum Kept {
    Decision(u64, Ptr),
    Menu(u64, Ptr),
}

static TASKS: OnceLock<Mutex<mpsc::Sender<(u64, Task)>>> = OnceLock::new();
static GTK: OnceLock<Gtk> = OnceLock::new();
/// The last picture of each page.
static PICTURES: Mutex<Option<HashMap<u64, Image>>> = Mutex::new(None);

fn pictures<R>(f: impl FnOnce(&mut HashMap<u64, Image>) -> R) -> R {
    f(PICTURES.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert_default())
}

/// Has the thread of GTK do something, and does not wait for it.
fn ask(id: u64, task: impl FnOnce(&'static Gtk, &mut Pages) + Send + 'static) {
    let tasks = TASKS.get_or_init(|| {
        let (send, receive) = mpsc::channel();
        let run = move || work(&receive);
        if let Err(error) = std::thread::Builder::new().name("web".into()).spawn(run) {
            eprintln!("pages of the web cannot be shown: {error}");
        }
        Mutex::new(send)
    });
    drop(tasks.lock().unwrap_or_else(PoisonError::into_inner).send((id, Box::new(task))));
    if let Some(gtk) = GTK.get() {
        // SAFETY: any thread may call it. `null` is the loop that `work` runs.
        unsafe { (gtk.g_main_context_wakeup)(null_mut()) }
    }
}

/// The thread of GTK.
fn work(tasks: &mpsc::Receiver<(u64, Task)>) {
    let gtk = match start() {
        Ok(gtk) => gtk,
        Err(error) => {
            // Every page says why it is not there.
            for (id, _) in tasks {
                say(Said::Heard(id, Heard::Failed(error.clone())));
            }
            return;
        }
    };
    let mut pages = Pages::default();
    loop {
        loop {
            match tasks.try_recv() {
                Ok((_, task)) => task(gtk, &mut pages),
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => return,
            }
        }
        for kept in KEPT.take() {
            match kept {
                Kept::Decision(number, decision) => _ = pages.decisions.insert(number, decision),
                Kept::Menu(id, menu) => {
                    if let Some(page) = pages.all.get_mut(&id) {
                        page.close_menu(gtk);
                        page.menu = menu;
                    }
                }
            }
        }
        let mut changed = CHANGED.take();
        changed.sort_unstable();
        changed.dedup();
        for id in changed {
            if let Some(picture) = pages.all.get(&id).and_then(|page| page.picture(gtk)) {
                pictures(|all| all.insert(id, picture));
                say(Said::Painted(id));
            }
        }
        // SAFETY: this is the thread that GTK was started on.
        unsafe { (gtk.g_main_context_iteration)(null_mut(), 1) };
    }
}

fn start() -> Result<&'static Gtk, String> {
    let gtk = Gtk::open()?;
    // SAFETY: nothing else in the app uses GTK, and all that does so is on this thread from now on.
    unsafe {
        // The rest of the app writes numbers with a point.
        (gtk.gtk_disable_setlocale)();
        let before = x11_errors(None);
        x11_errors(before);
        let has_started = (gtk.gtk_init_check)(null_mut(), null_mut()) != 0;
        if let Some(before) = before {
            _ = BEFORE.set(before);
            x11_errors(Some(x11_failed));
        }
        if !has_started {
            return Err("GTK finds no display to draw pages of the web for".into());
        }
        // The others want a window that is seen.
        (gtk.gtk_settings_set_string_property)(
            (gtk.gtk_settings_get_default)(),
            c"gtk-im-module".as_ptr(),
            c"gtk-im-context-simple".as_ptr(),
            c"earkeep".as_ptr(),
        );
        // WebKit lets go of this when the app ends, on the thread of `main`, and would fall over what belongs to this
        // one. So it is kept.
        let context = (gtk.g_object_ref)((gtk.webkit_web_context_get_default)());
        // Everything else that a site keeps has a place already.
        if let Some(file) = cookies() {
            let manager = (gtk.webkit_web_context_get_cookie_manager)(context);
            // 1 is `WEBKIT_COOKIE_PERSISTENT_STORAGE_SQLITE`.
            (gtk.webkit_cookie_manager_set_persistent_storage)(manager, c(&file).as_ptr(), 1);
        }
    }
    Ok(GTK.get_or_init(|| gtk))
}

/// The file for them, in a folder of the app that is there.
fn cookies() -> Option<String> {
    let folder = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).filter(|folder| folder.is_absolute());
    let folder = folder.or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".local/share")))?;
    let folder = folder.join(std::env::current_exe().ok()?.file_stem()?);
    std::fs::create_dir_all(&folder).ok()?;
    folder.join("cookies.sqlite").into_os_string().into_string().ok()
}

type X11Handler = unsafe extern "C" fn(Ptr, Ptr) -> c_int;
/// The connection of winit to X11, if there is one.
static X11: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
/// Hears what goes wrong with it.
static BEFORE: OnceLock<X11Handler> = OnceLock::new();

/// X11 has one place for the whole app where errors go. winit ends when it finds one that is not its own, and GTK would
/// end the app at any. So winit gets its own, and those of GTK, such as of a window that is gone already, are let go.
unsafe extern "C" fn x11_failed(display: Ptr, error: Ptr) -> c_int {
    match BEFORE.get().filter(|_| display == X11.load(Ordering::Relaxed)) {
        // SAFETY: as it was called.
        Some(before) => unsafe { before(display, error) },
        None => 0,
    }
}
/// Puts another handler in the place of the one that is there, and returns that.
fn x11_errors(handler: Option<X11Handler>) -> Option<X11Handler> {
    if X11.load(Ordering::Relaxed).is_null() {
        return None;
    }
    type Set = unsafe extern "C" fn(Option<X11Handler>) -> Option<X11Handler>;
    // SAFETY: winit has it open already, and the type is that of the header.
    unsafe {
        let x11 = libloading::Library::new("libX11.so.6").ok()?;
        let before = x11.get::<Set>(b"XSetErrorHandler\0").ok()?(handler);
        std::mem::forget(x11);
        before
    }
}

fn c(text: &str) -> CString {
    CString::new(text.replace('\0', "")).expect("there is no end in it")
}
/// SAFETY: `text` is a text of C, or null.
unsafe fn read(text: *const c_char) -> String {
    // SAFETY: as whoever calls this says.
    if text.is_null() { String::new() } else { unsafe { CStr::from_ptr(text) }.to_string_lossy().into_owned() }
}
fn now() -> u32 {
    static START: OnceLock<Instant> = OnceLock::new();
    // 0 would mean that it is not known.
    START.get_or_init(Instant::now).elapsed().as_millis() as u32 + 1
}
fn is_web(url: &str) -> bool {
    ["http:", "https:", "about:", "data:", "blob:"]
        .iter()
        .any(|scheme| url.get(..scheme.len()).is_some_and(|s| s.eq_ignore_ascii_case(scheme)))
}
fn state(by: Modifiers, held: c_uint) -> c_uint {
    [(by.shift, SHIFT), (by.ctrl, CONTROL), (by.alt, ALT), (by.meta, META)]
        .into_iter()
        .filter(|(is_held, _)| *is_held)
        .fold(held, |all, (_, bit)| all | bit)
}

// What GTK calls, on its thread. `known` is the `Known` that was given with each.

unsafe extern "C" fn damaged(_: Ptr, _: Ptr, known: &Known) -> c_int {
    let mut changed = CHANGED.take();
    changed.push(known.id);
    CHANGED.set(changed);
    0
}
unsafe extern "C" fn noted(view: Ptr, _: Ptr, known: &Known) {
    let gtk = known.gtk;
    // SAFETY: it is the view, alive for the call.
    let is = unsafe {
        let address = read((gtk.webkit_web_view_get_uri)(view));
        Heard::Is {
            address: if address == "about:blank" { String::new() } else { address },
            title: read((gtk.webkit_web_view_get_title)(view)),
            is_loading: (gtk.webkit_web_view_is_loading)(view) != 0,
            can_go_back: (gtk.webkit_web_view_can_go_back)(view) != 0,
            can_go_forward: (gtk.webkit_web_view_can_go_forward)(view) != 0,
        }
    };
    say(Said::Heard(known.id, is));
}
unsafe extern "C" fn loaded(view: Ptr, _: c_int, known: &Known) {
    // SAFETY: as it was called.
    unsafe { noted(view, null_mut(), known) }
}
unsafe extern "C" fn failed(_: Ptr, _: c_int, _: *const c_char, error: &Error, known: &Known) -> c_int {
    if !NOT_WRONG.contains(&error.code) {
        // SAFETY: an error has a text.
        say(Said::Heard(known.id, Heard::Failed(unsafe { read(error.message) })));
    }
    // The page stays as it was. WebKit would show one of its own.
    1
}
/// What a page wants is asked in two steps. At first it is not said which frame wants it, so all that is a page of the
/// web is asked for, and the app is asked before it is shown.
unsafe extern "C" fn decides(_: Ptr, decision: Ptr, kind: c_int, known: &Known) -> c_int {
    const LINK: c_int = 0;
    const WINDOW: c_int = 1;
    let gtk = known.gtk;
    // SAFETY: a decision of this kind has these.
    let (url, is_page) = unsafe {
        let request = if kind == LINK || kind == WINDOW {
            let action = (gtk.webkit_navigation_policy_decision_get_navigation_action)(decision);
            (gtk.webkit_navigation_action_get_request)(action)
        } else {
            (gtk.webkit_response_policy_decision_get_request)(decision)
        };
        let is_page = kind != LINK
            && kind != WINDOW
            && (gtk.webkit_response_policy_decision_is_main_frame_main_resource)(decision) != 0;
        (read((gtk.webkit_uri_request_get_uri)(request)), is_page)
    };
    let is_mail = url.get(..7).is_some_and(|s| s.eq_ignore_ascii_case("mailto:"));
    if kind == WINDOW || is_mail {
        say(Said::Open(url));
        // SAFETY: it is answered once.
        unsafe { (gtk.webkit_policy_decision_ignore)(decision) };
        return 1;
    }
    if !known.is_choosy || !(is_page || kind == LINK && !is_web(&url)) {
        return 0;
    }
    let number = NUMBER.replace(NUMBER.get() + 1);
    let mut kept = KEPT.take();
    // SAFETY: it is kept until the app has answered.
    kept.push(Kept::Decision(number, unsafe { (gtk.g_object_ref)(decision) }));
    KEPT.set(kept);
    say(Said::May(known.id, url, number));
    1
}
unsafe extern "C" fn sent(_: Ptr, result: Ptr, known: &Known) {
    let gtk = known.gtk;
    // SAFETY: a result has a value, and its text is ours.
    unsafe {
        let text = (gtk.jsc_value_to_string)((gtk.webkit_javascript_result_get_js_value)(result));
        say(Said::Heard(known.id, Heard::Message(read(text))));
        (gtk.g_free)(text.cast());
    }
}
unsafe extern "C" fn pointed(_: Ptr, hit: Ptr, _: c_uint, known: &Known) {
    let gtk = known.gtk;
    // SAFETY: a result of a hit test has these.
    let [is_link, is_field, is_selection] = unsafe {
        [
            gtk.webkit_hit_test_result_context_is_link,
            gtk.webkit_hit_test_result_context_is_editable,
            gtk.webkit_hit_test_result_context_is_selection,
        ]
        .map(|is| is(hit) != 0)
    };
    let cursor = match () {
        _ if is_link => Cursor::Pointer,
        _ if is_field || is_selection => Cursor::Text,
        _ => Cursor::Default,
    };
    say(Said::Cursor(known.id, cursor));
}
/// The list of a `<select>`. GTK would open it where the window that nobody sees is.
unsafe extern "C" fn chooses(view: Ptr, menu: Ptr, _: Ptr, at: &Rectangle, known: &Known) -> c_int {
    let gtk = known.gtk;
    // SAFETY: the menu has as many as it says, and is kept until it is closed.
    let entries = unsafe {
        (0..(gtk.webkit_option_menu_get_n_items)(menu))
            .map(|i| {
                let item = (gtk.webkit_option_menu_get_item)(menu, i);
                super::Entry {
                    label: read((gtk.webkit_option_menu_item_get_label)(item)),
                    is_enabled: (gtk.webkit_option_menu_item_is_enabled)(item) != 0
                        && (gtk.webkit_option_menu_item_is_group_label)(item) == 0,
                    is_chosen: (gtk.webkit_option_menu_item_is_selected)(item) != 0,
                }
            })
            .collect()
    };
    let mut kept = KEPT.take();
    // SAFETY: as above.
    kept.push(Kept::Menu(known.id, unsafe { (gtk.g_object_ref)(menu) }));
    KEPT.set(kept);
    // SAFETY: it is the view.
    let scale = unsafe { (gtk.gtk_widget_get_scale_factor)(view) };
    let [x, y, w, h] = [at.x, at.y, at.width, at.height].map(|v| (v * scale) as f32);
    say(Said::Choose(known.id, Rect::new(x, y, w, h), entries));
    1
}
/// For what GTK would open a window: a menu, a dialog of a script, a page to print, and the whole screen.
unsafe extern "C" fn refuses(_: Ptr, _: Ptr, _: Ptr, _: Ptr, _: Ptr) -> c_int {
    1
}
unsafe extern "C" fn crashed(view: Ptr, _: c_int, known: &Known) {
    // SAFETY: it is the view.
    unsafe { (known.gtk.webkit_web_view_reload)(view) };
}

impl Page {
    /// SAFETY: only on the thread of GTK, as all of these.
    unsafe fn new(gtk: &'static Gtk, id: u64, is_choosy: bool, takes_messages: bool) -> Self {
        let known: *mut Known = Box::into_raw(Box::new(Known { gtk, id, is_choosy }));
        // SAFETY: the callbacks have the arguments that each signal has, and `known` stays.
        unsafe {
            let connect = |to: Ptr, signal: &CStr, callback: Ptr| {
                (gtk.g_signal_connect_data)(to, signal.as_ptr(), callback, known.cast(), null_mut(), 0);
            };
            let window = (gtk.gtk_offscreen_window_new)();
            let view = (gtk.webkit_web_view_new)();
            let settings = (gtk.webkit_web_view_get_settings)(view);
            (gtk.webkit_settings_set_javascript_can_open_windows_automatically)(settings, 0);
            if takes_messages {
                let scripts = (gtk.webkit_web_view_get_user_content_manager)(view);
                // Only in the page itself, and before anything of it runs.
                let script = (gtk.webkit_user_script_new)(c(SEND).as_ptr(), 1, 0, null_mut(), null_mut());
                (gtk.webkit_user_content_manager_add_script)(scripts, script);
                (gtk.webkit_user_script_unref)(script);
                connect(scripts, c"script-message-received::earkeep", sent as Ptr);
                (gtk.webkit_user_content_manager_register_script_message_handler)(scripts, c(APP).as_ptr());
            }
            connect(window, c"damage-event", damaged as Ptr);
            for signal in [c"notify::title", c"notify::uri", c"notify::is-loading"] {
                connect(view, signal, noted as Ptr);
            }
            connect(view, c"load-changed", loaded as Ptr);
            connect(view, c"load-failed", failed as Ptr);
            connect(view, c"decide-policy", decides as Ptr);
            connect(view, c"mouse-target-changed", pointed as Ptr);
            connect(view, c"show-option-menu", chooses as Ptr);
            connect(view, c"web-process-terminated", crashed as Ptr);
            for signal in [c"context-menu", c"script-dialog", c"print", c"enter-fullscreen"] {
                connect(view, signal, refuses as Ptr);
            }
            (gtk.gtk_container_add)(window, view);
            Self { window, view, size: (0, 0), zoom: 0.0, held: 0, menu: null_mut() }
        }
    }

    /// GTK's own pixels in a physical one.
    fn scale(&self, gtk: &Gtk) -> f64 {
        // SAFETY: it is a widget.
        f64::from(unsafe { (gtk.gtk_widget_get_scale_factor)(self.window) }.max(1))
    }

    fn put(&mut self, gtk: &Gtk, size: (i32, i32), zoom: f64) {
        let is_first = self.size == (0, 0);
        let scale = self.scale(gtk);
        let part = |pixels: i32| ((f64::from(pixels) / scale).round() as c_int).max(1);
        // SAFETY: these are its window and its view.
        unsafe {
            if self.size != size {
                (gtk.gtk_widget_set_size_request)(self.view, part(size.0), part(size.1));
                (gtk.gtk_window_resize)(self.window, part(size.0), part(size.1));
            }
            if self.zoom != zoom {
                (gtk.webkit_web_view_set_zoom_level)(self.view, zoom / scale);
            }
            if is_first {
                (gtk.gtk_widget_show_all)(self.window);
            }
        }
        (self.size, self.zoom) = (size, zoom);
    }

    fn picture(&self, gtk: &Gtk) -> Option<Image> {
        let (width, height) = self.size;
        // SAFETY: the picture is as large as is said here, and is read before it goes.
        unsafe {
            let from = (gtk.gtk_offscreen_window_get_surface)(self.window);
            if from.is_null() || width <= 0 || height <= 0 {
                return None;
            }
            // 0 is `CAIRO_FORMAT_ARGB32`: blue, green, red and alpha.
            let to = (gtk.cairo_image_surface_create)(0, width, height);
            let scale = self.scale(gtk);
            (gtk.cairo_surface_set_device_scale)(to, scale, scale);
            let brush = (gtk.cairo_create)(to);
            (gtk.cairo_set_source_surface)(brush, from, 0.0, 0.0);
            (gtk.cairo_paint)(brush);
            (gtk.cairo_destroy)(brush);
            (gtk.cairo_surface_flush)(to);
            let (data, stride) =
                ((gtk.cairo_image_surface_get_data)(to), (gtk.cairo_image_surface_get_stride)(to) as usize);
            let picture = (!data.is_null()).then(|| {
                let rows = std::slice::from_raw_parts(data, stride * height as usize);
                let mut rgba = Vec::with_capacity(width as usize * height as usize * 4);
                for row in rows.chunks_exact(stride) {
                    // A page has a background, so nothing shines through.
                    rgba.extend(
                        row[..width as usize * 4].as_chunks::<4>().0.iter().flat_map(|[b, g, r, _]| [*r, *g, *b, 255]),
                    );
                }
                rgba
            });
            (gtk.cairo_surface_destroy)(to);
            Image::from_rgba(width as u32, height as u32, picture?).ok()
        }
    }

    /// Gives the view an event. `fill` writes what this kind of event has, for the view's window.
    ///
    /// SAFETY: `E` is what an event of this kind is.
    unsafe fn give<E>(&self, gtk: &Gtk, kind: c_int, window: Ptr, fill: impl FnOnce(&mut E)) {
        if window.is_null() {
            return;
        }
        // SAFETY: GDK makes room for the largest kind, and takes the reference to the window back with the event.
        unsafe {
            let event = (gtk.gdk_event_new)(kind);
            let seat = (gtk.gdk_display_get_default_seat)((gtk.gdk_display_get_default)());
            let fields = &mut *event.cast::<E>();
            fill(fields);
            // Every kind starts so.
            (*event.cast::<Focus>()).window = (gtk.g_object_ref)(window);
            (*event.cast::<Focus>()).is_sent = 1;
            if !seat.is_null() {
                let is_key = matches!(kind, KEY_PRESS | KEY_RELEASE | FOCUS);
                let device = if is_key { gtk.gdk_seat_get_keyboard } else { gtk.gdk_seat_get_pointer };
                (gtk.gdk_event_set_device)(event, device(seat));
            }
            (gtk.gtk_main_do_event)(event);
            (gtk.gdk_event_free)(event);
        }
    }

    fn focus(&self, gtk: &Gtk, is_in: bool) {
        // SAFETY: the types are those of the kinds.
        unsafe {
            if is_in {
                (gtk.gtk_widget_grab_focus)(self.view);
            }
            let window = (gtk.gtk_widget_get_window)(self.window);
            self.give::<Focus>(gtk, FOCUS, window, |e| e.is_in = is_in.into());
        }
    }

    fn input(&mut self, gtk: &Gtk, input: Input, scale: f64) {
        let scale = scale / self.scale(gtk);
        let place = |at: Point| (f64::from(at.x) * scale, f64::from(at.y) * scale);
        let number = |button| match button {
            Button::Left => 1,
            Button::Middle => 2,
            Button::Right => 3,
        };
        // SAFETY: the types are those of the kinds.
        unsafe {
            let window = (gtk.gtk_widget_get_window)(self.view);
            match input {
                Input::Move { at, modifiers } => {
                    let (x, y) = place(at);
                    self.give::<Motion>(gtk, MOTION, window, |e| {
                        (e.time, e.x, e.y, e.x_root, e.y_root) = (now(), x, y, x, y);
                        e.state = state(modifiers, self.held);
                    });
                }
                Input::Press { at, button, modifiers } | Input::Release { at, button, modifiers } => {
                    let (x, y) = place(at);
                    let bit = HELD << (number(button) - 1);
                    let is_down = matches!(input, Input::Press { .. });
                    self.close_menu(gtk);
                    // An event has what was held before it.
                    self.give::<Press>(gtk, if is_down { PRESS } else { RELEASE }, window, |e| {
                        (e.time, e.x, e.y, e.x_root, e.y_root) = (now(), x, y, x, y);
                        (e.state, e.button) = (state(modifiers, self.held), number(button));
                    });
                    self.held = if is_down { self.held | bit } else { self.held & !bit };
                }
                Input::Wheel { at, by, is_exact, modifiers } => {
                    let (x, y) = place(at);
                    // A step of a wheel is 40 here. WebKit goes further with it, by how high the page is.
                    let step = if is_exact {
                        2.0 * (f64::from(self.size.1) / self.scale(gtk)).powf(2.0 / 3.0) / scale
                    } else {
                        40.0
                    };
                    self.give::<Scroll>(gtk, SCROLL, window, |e| {
                        (e.time, e.x, e.y, e.x_root, e.y_root) = (now(), x, y, x, y);
                        (e.state, e.direction) = (state(modifiers, self.held), SMOOTH);
                        (e.delta_x, e.delta_y) = (f64::from(by.x) / step, f64::from(by.y) / step);
                    });
                }
                Input::Leave => {
                    self.give::<Crossing>(gtk, LEAVE, window, |e| {
                        (e.time, e.x, e.y) = (now(), -1.0, -1.0);
                    });
                }
                Input::Key { press, key, is_down } => self.key(gtk, window, &press, key, is_down),
                Input::Touch { .. } => {}
            }
        }
    }

    fn key(&self, gtk: &Gtk, window: Ptr, press: &KeyPress, key: PhysicalKey, is_down: bool) {
        // SAFETY: a name ends, and the type is that of the kind.
        unsafe {
            let mut letters = press.key.chars();
            let keyval = match (letters.next(), letters.next()) {
                (Some(letter), None) => (gtk.gdk_unicode_to_keyval)(letter as u32),
                _ => (gtk.gdk_keyval_from_name)(c(name(&press.key)).as_ptr()),
            };
            // X11 counts from 8.
            let code = key.to_scancode().map_or(0, |code| code as u16 + 8);
            self.give::<Key>(gtk, if is_down { KEY_PRESS } else { KEY_RELEASE }, window, |e| {
                (e.time, e.state, e.keyval, e.code) = (now(), state(press.modifiers, 0), keyval, code);
                e.is_modifier = matches!(&*press.key, "Shift" | "Control" | "Alt" | "Meta").into();
            });
        }
    }

    fn close_menu(&mut self, gtk: &Gtk) {
        let menu = std::mem::replace(&mut self.menu, null_mut());
        if !menu.is_null() {
            // SAFETY: it was kept for this.
            unsafe {
                (gtk.webkit_option_menu_close)(menu);
                (gtk.g_object_unref)(menu);
            }
        }
    }
}

/// What GDK calls a key that the DOM has a name for.
fn name(key: &str) -> &str {
    match key {
        "Enter" => "Return",
        "Backspace" => "BackSpace",
        "ArrowLeft" => "Left",
        "ArrowRight" => "Right",
        "ArrowUp" => "Up",
        "ArrowDown" => "Down",
        "PageUp" => "Page_Up",
        "PageDown" => "Page_Down",
        "Shift" => "Shift_L",
        "Control" => "Control_L",
        "Alt" => "Alt_L",
        "Meta" => "Super_L",
        "CapsLock" => "Caps_Lock",
        // Tab, Escape, Delete, Insert, Home, End, F1 and the rest are the same.
        key => key,
    }
}

pub struct Web {
    id: u64,
}

impl Web {
    pub fn new(page: &WebPage, window: &Window) -> Option<Self> {
        if let Ok(RawDisplayHandle::Xlib(XlibDisplayHandle { display: Some(display), .. })) =
            window.display_handle().map(|handle| handle.as_raw())
        {
            X11.store(display.as_ptr(), Ordering::Relaxed);
        }
        let (id, is_choosy, takes_messages) = (page.id(), page.is_choosy(), page.takes_messages());
        ask(id, move |gtk, pages| {
            // SAFETY: tasks run on the thread of GTK.
            pages.all.insert(id, unsafe { Page::new(gtk, id, is_choosy, takes_messages) });
        });
        Some(Self { id })
    }
    /// Does something with the page, if it is still there.
    fn with(&self, task: impl FnOnce(&'static Gtk, &mut Page) + Send + 'static) {
        let id = self.id;
        ask(id, move |gtk, pages| {
            if let Some(page) = pages.all.get_mut(&id) {
                task(gtk, page);
            }
        });
    }
    pub fn follow(&self, _: &Tree, _: Point) {}

    pub fn put(&self, _: &Window, Place { rect, zoom, scale }: Place) {
        let pixels = |v: f32| (v * scale).round() as i32;
        let (size, zoom) = ((pixels(rect.w), pixels(rect.h)), f64::from(zoom * scale));
        self.with(move |gtk, page| page.put(gtk, size, zoom));
    }
    /// It is only seen where the window has its picture.
    pub fn hide(&self) {}

    pub fn obey(&self, order: Order) {
        self.with(move |gtk, page| {
            let view = page.view;
            // SAFETY: it is the view, and the texts are there for the call.
            unsafe {
                match order {
                    Order::Load(Content::Url(url)) => (gtk.webkit_web_view_load_uri)(view, c(&url).as_ptr()),
                    Order::Load(Content::Html(html)) => {
                        (gtk.webkit_web_view_load_html)(view, c(&html).as_ptr(), null())
                    }
                    Order::Back => (gtk.webkit_web_view_go_back)(view),
                    Order::Forward => (gtk.webkit_web_view_go_forward)(view),
                    Order::Reload => (gtk.webkit_web_view_reload)(view),
                    Order::Stop => (gtk.webkit_web_view_stop_loading)(view),
                    Order::Run(script) => {
                        let none = null_mut();
                        let script = c(&script);
                        let run = gtk.webkit_web_view_evaluate_javascript;
                        run(view, script.as_ptr(), -1, null(), null(), none, none, none);
                    }
                }
            }
        });
    }
    pub fn answer(&self, _: &str, number: u64, may: bool) {
        ask(self.id, move |gtk, pages| {
            if let Some(decision) = pages.decisions.remove(&number) {
                // SAFETY: it was kept for this, and is answered once.
                unsafe {
                    if may {
                        (gtk.webkit_policy_decision_use)(decision);
                    } else {
                        (gtk.webkit_policy_decision_ignore)(decision);
                    }
                    (gtk.g_object_unref)(decision);
                }
            }
        });
    }
    /// What was chosen in the list of a `<select>`, if anything was.
    pub fn choose(&self, entry: Option<usize>) {
        self.with(move |gtk, page| {
            if let Some(entry) = entry.filter(|_| !page.menu.is_null()) {
                // SAFETY: the menu is kept until it is closed.
                unsafe { (gtk.webkit_option_menu_activate_item)(page.menu, entry as c_uint) };
            }
            page.close_menu(gtk);
        });
    }

    pub fn input(&self, input: Input, place: Place) {
        self.with(move |gtk, page| page.input(gtk, input, f64::from(place.scale)));
    }
    pub fn window_changed(&self, window: &Window, is_focused: bool) {
        let is_in = is_focused && window.has_focus();
        self.with(move |gtk, page| page.focus(gtk, is_in));
    }
    pub fn picture(&self) -> Option<Image> {
        pictures(|all| all.get(&self.id).cloned())
    }
}

impl Drop for Web {
    fn drop(&mut self) {
        let id = self.id;
        pictures(|all| all.remove(&id));
        ask(id, move |gtk, pages| {
            if let Some(mut page) = pages.all.remove(&id) {
                page.close_menu(gtk);
                // SAFETY: nobody else has the window.
                unsafe { (gtk.gtk_widget_destroy)(page.window) };
            }
            pictures(|all| all.remove(&id));
        });
    }
}

pub fn focus(_: &Window, before: Option<&Web>, now: Option<&Web>) {
    for (web, is_in) in before.map(|web| (web, false)).into_iter().chain(now.map(|web| (web, true))) {
        web.with(move |gtk, page| page.focus(gtk, is_in));
    }
}
pub fn shown(_: &Window) {}
pub fn end() {}
