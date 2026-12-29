//! Pages of the web, each drawn by what the system has for it.
//!
//! On macOS, iOS, Windows and Android the system's page lies under the picture of the window, which has a hole where the
//! page is seen. On Linux nothing can lie under a window everywhere, so there the page is drawn out of sight, and is a
//! picture in ours. Either way menus and dialogs lie over it, and it is cut and rounded as anything else.
//!
//! Here is what they have in common. A platform has a `Web`, which is one page, and says whether the pointer and the keys
//! have to be [sent](SENDS) to it.

use std::{cell::RefCell, collections::HashMap};

use earkeep_framework_scene::{Point, Rect, Scene, Shape};
use earkeep_framework_style::Cursor;
use earkeep_framework_tree::{Button, Heard, KeyPress, Modifiers, Order, Tree, WebPage};
use winit::window::Window;

#[cfg(target_os = "android")]
mod android;
#[cfg(target_vendor = "apple")]
mod apple;
#[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
mod choices;
#[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
mod linux;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "windows")]
use self::windows as system;
#[cfg(target_os = "android")]
use android as system;
#[cfg(target_vendor = "apple")]
use apple as system;
#[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
use linux as system;

#[cfg(target_os = "windows")]
pub use self::windows::under;
#[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
pub use choices::{Choice, choices};

use system::Web;

/// Whether the system leaves it to the window to tell a page of the pointer. Otherwise it asks the page first.
pub const SENDS: bool = !cfg!(any(target_os = "macos", target_os = "ios"));
/// Whether a page is a picture in that of the window.
pub const PAINTS: bool = cfg!(all(unix, not(any(target_vendor = "apple", target_os = "android"))));

/// What the system says of a page, and what a person does to it.
#[derive(Clone, Debug)]
#[allow(dead_code)]
pub enum Said {
    Heard(u64, Heard),
    /// It was pressed, at this point of the window's view.
    Pressed(u64, Point),
    /// A link that wants a window of its own.
    Open(String),
    /// Whether it may go to an address. The number is the system's, for [`answer`].
    May(u64, String, u64),
    /// How the pointer looks over it.
    Cursor(u64, Cursor),
    /// There is another picture of it.
    Painted(u64),
    /// The list of a `<select>` opens there, in physical pixels of the page.
    Choose(u64, Rect, Vec<Entry>),
}

/// One of a `<select>`.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub label: String,
    pub is_enabled: bool,
    pub is_chosen: bool,
}

/// What the window sends to a page. Points are in the page, in logical pixels.
#[derive(Clone, Debug)]
#[allow(dead_code)]
pub enum Input {
    Move {
        at: Point,
        modifiers: Modifiers,
    },
    Press {
        at: Point,
        button: Button,
        modifiers: Modifiers,
    },
    Release {
        at: Point,
        button: Button,
        modifiers: Modifiers,
    },
    /// `is_exact` is a touchpad, whose fingers the page has to follow, and not a wheel with steps.
    Wheel {
        at: Point,
        by: Point,
        is_exact: bool,
        modifiers: Modifiers,
    },
    Leave,
    Touch {
        id: u64,
        phase: winit::event::TouchPhase,
        at: Point,
    },
    Key {
        press: KeyPress,
        key: winit::keyboard::PhysicalKey,
        is_down: bool,
    },
}

/// Where a page is in the window's view, in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    rect: Rect,
    /// How much larger it is drawn, by a transform.
    zoom: f32,
    /// Physical pixels in a logical one.
    scale: f32,
}

/// The name under which a page finds the app.
#[allow(dead_code)]
const APP: &str = "earkeep";

struct Known {
    web: Web,
    window: winit::window::WindowId,
    place: Option<Place>,
    cursor: Cursor,
}

thread_local! {
    static WEBS: RefCell<HashMap<u64, Known>> = RefCell::default();
}

static LISTENER: std::sync::Mutex<Option<Box<dyn Fn(Said) + Send>>> = std::sync::Mutex::new(None);

/// Calls `listener` with what the system says, for as long as the app runs. It may say so on any thread.
pub fn listen(listener: impl Fn(Said) + Send + 'static) {
    *LISTENER.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(Box::new(listener));
}
fn say(said: Said) {
    if let Some(listener) = &*LISTENER.lock().unwrap_or_else(std::sync::PoisonError::into_inner) {
        listener(said);
    }
}

/// The pages of the web that are seen in a scene.
fn seen(scene: &Scene) -> Vec<(u64, Place)> {
    let mut all: Vec<(u64, Place)> = Vec::new();
    for prim in &scene.prims {
        if let Shape::Web { page, rect, .. } = prim.shape {
            let place = Place { rect: prim.transform.bounds(rect), zoom: prim.transform.zoom(), scale: scene.scale };
            let is_seen = !place.rect.intersect(prim.clip.rect).is_empty() && prim.opacity > 0.0;
            // One page is in one place.
            if is_seen && all.iter().all(|(other, _)| *other != page) {
                all.push((page, place));
            }
        }
    }
    all
}

/// Puts the pages that `scene` has a place for there, takes the others out of sight, and does what the app asks of any.
/// `origin` is where the page of the window starts in it.
pub fn show(window: &Window, tree: &Tree, scene: &Scene, origin: Point) {
    let wanted = seen(scene);
    WEBS.with_borrow_mut(|webs| {
        if wanted.is_empty() && webs.is_empty() {
            return;
        }
        for (id, place) in &wanted {
            let Some(page) = WebPage::find(*id) else { continue };
            if !webs.contains_key(id) {
                let Some(web) = Web::new(&page, window) else { continue };
                // What was asked before there was anything to do it.
                page.orders();
                obey(&web, &page, Order::Load(page.content()));
                webs.insert(*id, Known { web, window: window.id(), place: None, cursor: Cursor::Default });
            }
            let known = webs.get_mut(id).expect("made above");
            known.web.follow(tree, origin);
            if known.window != window.id() || known.place != Some(*place) {
                known.web.put(window, *place);
                (known.window, known.place) = (window.id(), Some(*place));
            }
        }
        for (id, known) in webs.iter_mut() {
            if known.window == window.id()
                && wanted.iter().all(|(other, _)| other != id)
                && known.place.take().is_some()
            {
                known.web.hide();
            }
            if let Some(page) = WebPage::find(*id) {
                page.orders().into_iter().for_each(|order| obey(&known.web, &page, order));
            }
        }
        system::shown(window);
    });
}

fn obey(web: &Web, page: &WebPage, order: Order) {
    // Where the system does not ask about what the app itself opens, it is asked here.
    if let Order::Load(earkeep_framework_tree::Content::Url(url)) = &order
        && !page.allows(url)
    {
        return;
    }
    web.obey(order);
}

/// Lets go of the pages that the app has let go of.
pub fn tidy() {
    let gone: Vec<Known> = WEBS.with_borrow_mut(|webs| {
        let ids: Vec<u64> = webs.keys().copied().filter(|id| WebPage::find(*id).is_none()).collect();
        ids.iter().filter_map(|id| webs.remove(id)).collect()
    });
    // The system may call back while they go.
    drop(gone);
}
pub fn end() {
    drop(WEBS.take());
    system::end();
}

/// The pages are gone with what they were in. They are made anew when they are seen, where the app has them start.
#[cfg(target_os = "android")]
pub fn forget() {
    drop(WEBS.take());
}

/// Gives the keys to a page, or takes them back from `before`.
pub fn focus(window: &Window, before: Option<u64>, now: Option<u64>) {
    WEBS.with_borrow(|webs| {
        let web = |id: Option<u64>| id.and_then(|id| webs.get(&id)).filter(|known| known.window == window.id());
        system::focus(window, web(before).map(|k| &k.web), web(now).map(|k| &k.web));
    });
}

/// Tells a page what was done to it. Points are in the page of the window, which starts at `origin`.
pub fn send(id: u64, origin: Point, mut input: Input) {
    WEBS.with_borrow(|webs| {
        let Some((known, place)) = webs.get(&id).and_then(|known| Some((known, known.place?))) else { return };
        if let Input::Move { at, .. }
        | Input::Press { at, .. }
        | Input::Release { at, .. }
        | Input::Wheel { at, .. }
        | Input::Touch { at, .. } = &mut input
        {
            *at = Point::new(at.x + origin.x - place.rect.x, at.y + origin.y - place.rect.y);
        }
        known.web.input(input, place);
    });
}

/// The window has moved on the screen, or has got or lost the focus.
pub fn window_changed(window: &Window, focused: Option<u64>) {
    WEBS.with_borrow(|webs| {
        for (id, known) in webs.iter().filter(|(_, known)| known.window == window.id()) {
            known.web.window_changed(window, focused == Some(*id));
        }
    });
}

/// Answers what [`Said::May`] asked.
pub fn answer(id: u64, url: &str, number: u64, may: bool) {
    WEBS.with_borrow(|webs| {
        if let Some(known) = webs.get(&id) {
            known.web.answer(url, number, may);
        }
    });
}

pub fn set_cursor(id: u64, cursor: Cursor) {
    WEBS.with_borrow_mut(|webs| {
        if let Some(known) = webs.get_mut(&id) {
            known.cursor = cursor;
        }
    });
}
/// How the pointer looks over a page. Where the system draws the page and has the pointer, it knows itself.
pub fn cursor(id: u64) -> Option<Cursor> {
    WEBS.with_borrow(|webs| webs.get(&id).map(|known| known.cursor))
}
/// The window in which a page is seen.
pub fn window_of(id: u64) -> Option<winit::window::WindowId> {
    WEBS.with_borrow(|webs| webs.get(&id).filter(|known| known.place.is_some()).map(|known| known.window))
}

/// Puts the last picture of each page into a scene, where pages are pictures.
pub fn paint(scene: &mut Scene) {
    if !PAINTS {
        return;
    }
    WEBS.with_borrow(|webs| {
        for prim in &mut scene.prims {
            if let Shape::Web { page, picture, .. } = &mut prim.shape {
                *picture = webs.get(page).and_then(|known| known.web.picture());
            }
        }
    });
}

/// Where the list of a `<select>` belongs in the page of the window.
#[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
pub fn choice(id: u64, at: Rect, entries: Vec<Entry>, origin: Point) -> Option<Choice> {
    WEBS.with_borrow(|webs| {
        let place = webs.get(&id)?.place?;
        let (x, y) = (place.rect.x - origin.x + at.x / place.scale, place.rect.y - origin.y + at.y / place.scale);
        Some(Choice { page: id, at: Rect::new(x, y, at.w / place.scale, at.h / place.scale), entries })
    })
}
#[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
pub fn choose(id: u64, entry: Option<usize>) {
    WEBS.with_borrow(|webs| {
        if let Some(known) = webs.get(&id) {
            known.web.choose(entry);
        }
    });
}
