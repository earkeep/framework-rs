//! What is on the canvas, and from where it is seen.
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    panic::catch_unwind,
    rc::Weak,
};

use earkeep_framework::{
    lifecycle::clock,
    prelude::*,
    scene::{Point, Rect},
    stories::{Titled, phone},
};

use crate::{
    camera::{Camera, Sight},
    grid::{self, Gaps, Layout, Row},
    memory::{Memory, remember},
    search::{Entry, matching},
    vm::{GalleryViewModel, StoryRef, Target},
};

/// In the world, as all of these.
pub const MARGIN: f32 = 160.0;
/// The canvas's title above the grid, when it is largest.
const TITLE: f32 = 360.0;
const GAPS: Gaps = Gaps { frame: 48.0, row: 120.0, label: 640.0 };
/// Names of rows and the title grow when the camera goes away, up to so many times.
const MOST_GROWN: f32 = 3.0;
/// So wide, the name of a row that has grown fills the room it has.
pub const ROW_LABEL: f32 = (GAPS.label - GAPS.frame) / MOST_GROWN;
/// Around a story and its variants.
pub const SET_PADDING: f32 = 24.0;
/// The border of a frame, around the story's own size.
pub const EDGE: f32 = 1.0;
const UNSIZED: (f32, f32) = (420.0, 300.0);
/// A part of a window on a phone. A whole one has the screen.
const NARROW: f32 = 320.0;

const FLIGHT: Duration = Duration::from_millis(250);
const TICK: Duration = Duration::from_millis(8);
/// The camera rests when it has not moved for so long.
const REST: Duration = Duration::from_millis(150);

#[derive(Clone, Debug, PartialEq)]
pub struct FrameRow {
    pub story: StoryRef,
    pub rect: Rect,
    /// `↳`, and what it is a variant of.
    pub variant: bool,
}

/// A choice in a picker.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Choice {
    pub value: String,
    pub label: String,
}

#[view_model]
pub trait StageViewModel {
    /// Which canvas it is, and what is said about it.
    fn gallery(&self) -> Rc<dyn GalleryViewModel>;

    fn frames(&self) -> Vec<FrameRow>;
    /// Names of rows, with their places.
    fn rows(&self) -> Vec<(String, Point)>;
    /// Around each story with variants.
    fn sets(&self) -> Vec<(String, Rect)>;
    /// The stories of the canvas, for the picker.
    fn choices(&self) -> Vec<Choice>;

    fn camera(&self) -> Camera;
    fn scale(&self) -> f32;
    /// How many times larger what keeps its size on the screen is in the world.
    fn unscaled(&self) -> f32;
    /// And what only grows up to a limit.
    fn grown(&self) -> f32;
    /// It zooms right now.
    fn zooming(&self) -> bool;
    /// The canvas is this large, and the bar covers this much of its top.
    fn seen(&self, sight: Sight);
    /// By so much on the screen.
    fn pan(&self, by: Point);
    fn move_to(&self, x: f32, y: f32);
    fn zoom_at(&self, at: Point, factor: f32);
    /// Around the middle.
    fn zoom(&self, factor: f32);
    fn zoom_to_100(&self);
    fn fit(&self);
    fn fly_to_selected(&self);
    /// Pans as little as it takes to have a part of the screen in view.
    fn reveal(&self, part: Rect);

    fn story_at(&self, p: Point) -> Option<StoryRef>;
    fn selected(&self) -> Option<StoryRef>;
    fn select(&self, story: Option<StoryRef>);
    /// The story that is used, and not moved around.
    fn entered(&self) -> Option<StoryRef>;
    fn enter(&self, story: StoryRef);
    fn leave(&self);

    /// Those that the search finds.
    fn found(&self, query: &str) -> Vec<Entry>;
    /// Goes to a story, on whichever canvas it is.
    fn show(&self, title: String, name: &str);
    /// A pick from `choices`.
    fn pick(&self, name: &str);
}

/// What to look at when a canvas opens.
#[derive(Clone, Copy, PartialEq)]
enum First {
    All,
    WhereItWas,
    Story(StoryRef),
}

pub struct StageVm {
    gallery: Rc<dyn GalleryViewModel>,
    memory: Rc<dyn Memory>,
    /// Of each story, and whether it is a whole window.
    sizes: RefCell<HashMap<*const u8, ((f32, f32), bool)>>,
    camera: Value<Camera>,
    zooming: Value<bool>,
    sight: Cell<Sight>,
    first: Cell<Option<First>>,
    selected: Value<Option<StoryRef>>,
    entered: Value<Option<StoryRef>>,
    itself: RefCell<Weak<Self>>,
    life: RefCell<Option<Life>>,
    flight: RefCell<Option<Life>>,
    rest: RefCell<Option<Life>>,
}

#[service]
impl StageVm {
    pub fn new(gallery: Rc<dyn GalleryViewModel>, memory: Rc<dyn Memory>) -> Self {
        Self {
            gallery,
            memory,
            sizes: RefCell::default(),
            camera: Value::default(),
            zooming: Value::default(),
            sight: Cell::default(),
            first: Cell::new(Some(First::WhereItWas)),
            selected: Value::default(),
            entered: Value::default(),
            itself: RefCell::default(),
            life: RefCell::default(),
            flight: RefCell::default(),
            rest: RefCell::default(),
        }
    }
    fn start(self: Rc<Self>, life: Life) {
        self.life.replace(Some(life.clone()));
        self.itself.replace(Rc::downgrade(&self));
        if self.gallery.canvas().is_none() {
            self.first.set(None);
        }
        let (gallery, this) = (self.gallery.clone(), self.clone());
        life.watch(
            move || (gallery.title(), gallery.kit()),
            move |(title, kit), (_, old_kit)| {
                if kit != old_kit && !title.is_empty() && this.first.get().is_none() {
                    // The same stories in the same places, so that one can compare them.
                    let same = |old: StoryRef| this.gallery.canvas()?.stories.iter().find(|s| s.name == old.0.name);
                    let selected = this.selected.get().and_then(same).map(|s| StoryRef(s));
                    this.entered.set(None);
                    this.selected.set(selected);
                    return;
                }
                this.selected.set(None);
                this.entered.set(None);
                if this.first.get().is_none() {
                    this.first.set(Some(First::All));
                }
                this.look_first();
            },
        );
        let gallery = self.gallery.clone();
        life.watch(
            move || gallery.commenting(),
            move |on, _| {
                if *on {
                    self.entered.set(None)
                }
            },
        );
    }
}

impl StageVm {
    /// Making a story draws nothing yet, so its size costs little to ask for.
    fn size(&self, story: StoryRef) -> (f32, f32) {
        let key = std::ptr::from_ref(story.0).cast();
        let ask = || {
            let made = catch_unwind(|| (story.0.make)()).ok();
            (made.as_ref().and_then(|s| s.size).unwrap_or(UNSIZED), made.is_some_and(|s| s.window.is_some()))
        };
        let ((w, h), is_window) = *self.sizes.borrow_mut().entry(key).or_insert_with(ask);
        let (w, h) = match self.gallery.target() {
            Target::Desktop => (w, h),
            Target::Phone if is_window => phone::SCREEN,
            // What an app for phones alone has its stories in is already the width of a phone.
            Target::Phone if self.gallery.targets() == [Target::Phone] => (w.min(phone::SCREEN.0), h),
            Target::Phone => (w.min(NARROW), h),
        };
        (w + 2.0 * EDGE, h + 2.0 * EDGE)
    }
    fn grid(&self) -> Vec<Row> {
        self.gallery.canvas().map(|t| grid::rows(&t.stories, &t.rows).0).unwrap_or_default()
    }
    fn layout(&self) -> Layout {
        grid::layout(&self.grid(), |s| self.size(s), GAPS)
    }
    fn place_of(&self, story: StoryRef) -> Option<Rect> {
        self.frames().into_iter().find(|f| f.story == story).map(|f| f.rect)
    }
    fn whole(&self) -> Rect {
        let (w, h) = self.layout().size;
        Rect::new(0.0, 0.0, w + 2.0 * MARGIN, h + TITLE + 2.0 * MARGIN)
    }

    fn look_first(&self) {
        let sight = self.sight.get();
        if sight.width <= 0.0 || self.gallery.canvas().is_none() {
            return;
        }
        let Some(first) = self.first.take() else { return };
        let all = Camera::fitting(self.whole(), sight);
        let to = match first {
            First::All => all,
            First::WhereItWas => {
                let old = self.memory.read().cameras.get(&self.gallery.title()).copied();
                old.filter(Camera::is_sound).unwrap_or(all)
            }
            First::Story(story) => {
                self.selected.set(Some(story));
                self.place_of(story).map_or(all, |r| Camera::on_story(r, sight))
            }
        };
        self.stop();
        self.look_from(to);
    }

    fn look_from(&self, camera: Camera) {
        if camera == self.camera.get() || !camera.is_sound() {
            return;
        }
        if camera.scale != self.camera.get().scale {
            self.zooming.set(true);
        }
        self.camera.set(camera);
        let Some(life) = self.life.borrow().as_ref().map(Life::child) else { return };
        let (zooming, memory, title) = (self.zooming.clone(), self.memory.clone(), self.gallery.title());
        life.after(REST, move || {
            zooming.set(false);
            remember(&*memory, |p| _ = p.cameras.insert(title.clone(), camera));
        });
        if let Some(old) = self.rest.replace(Some(life)) {
            old.end();
        }
    }

    fn stop(&self) {
        if let Some(flight) = self.flight.take() {
            flight.end();
        }
    }
    fn fly(&self, to: Camera) {
        self.stop();
        let Some(life) = self.life.borrow().as_ref().map(Life::child) else { return };
        let (from, start) = (self.camera.get(), clock::now());
        let this = self.itself.borrow().clone();
        life.every(TICK, move || {
            let Some(this) = this.upgrade() else { return };
            let part = (clock::now() - start).as_secs_f32() / FLIGHT.as_secs_f32();
            this.look_from(from.towards(to, part));
            if part >= 1.0 {
                this.stop();
            }
        });
        self.flight.replace(Some(life));
    }
    fn middle(&self) -> Point {
        Point::new(self.sight.get().width / 2.0, self.sight.get().height / 2.0)
    }
}

impl StageViewModel for StageVm {
    fn gallery(&self) -> Rc<dyn GalleryViewModel> {
        self.gallery.clone()
    }
    #[computed]
    fn frames(&self) -> Vec<FrameRow> {
        let in_world = |(story, r): (StoryRef, Rect)| FrameRow {
            story,
            rect: Rect::new(r.x + MARGIN, r.y + MARGIN + TITLE, r.w, r.h),
            variant: story.0.variant_of.is_some(),
        };
        self.layout().frames.into_iter().map(in_world).collect()
    }
    #[computed]
    fn rows(&self) -> Vec<(String, Point)> {
        let row = |(name, x, y): (&str, f32, f32)| (name.to_owned(), Point::new(x + MARGIN, y + MARGIN + TITLE));
        self.layout().labels.into_iter().map(row).collect()
    }
    #[computed]
    fn sets(&self) -> Vec<(String, Rect)> {
        let set = |(name, r): (&str, Rect)| {
            (name.to_owned(), Rect::new(r.x + MARGIN, r.y + MARGIN + TITLE, r.w, r.h).grow(SET_PADDING))
        };
        self.layout().sets.into_iter().map(set).collect()
    }
    fn choices(&self) -> Vec<Choice> {
        let Some(canvas) = self.gallery.canvas() else { return vec![] };
        let choice = |e: Entry| Choice {
            value: e.name.to_owned(),
            label: e.row.map_or_else(|| e.label.clone(), |row| format!("{row} · {}", e.label)),
        };
        let whole = Choice { value: String::new(), label: "Whole canvas".into() };
        std::iter::once(whole).chain(entries(canvas).into_iter().map(choice)).collect()
    }

    fn camera(&self) -> Camera {
        self.camera.get()
    }
    #[computed]
    fn scale(&self) -> f32 {
        self.camera.get().scale
    }
    #[computed]
    fn unscaled(&self) -> f32 {
        (1.0 / self.camera.get().scale).min(6.0)
    }
    #[computed]
    fn grown(&self) -> f32 {
        (1.0 / self.camera.get().scale).clamp(1.0, MOST_GROWN)
    }
    fn zooming(&self) -> bool {
        self.zooming.get()
    }
    fn seen(&self, sight: Sight) {
        self.sight.set(sight);
        self.look_first();
    }
    fn pan(&self, by: Point) {
        let camera = self.camera.get();
        self.move_to(camera.x + by.x, camera.y + by.y);
    }
    fn move_to(&self, x: f32, y: f32) {
        self.stop();
        self.look_from(Camera { x, y, ..self.camera.get() });
    }
    fn zoom_at(&self, at: Point, factor: f32) {
        self.stop();
        self.look_from(self.camera.get().zoomed(at, factor));
    }
    fn zoom(&self, factor: f32) {
        self.zoom_at(self.middle(), factor);
    }
    fn zoom_to_100(&self) {
        let camera = self.camera.get();
        self.fly(camera.zoomed(self.middle(), 1.0 / camera.scale));
    }
    fn fit(&self) {
        self.fly(Camera::fitting(self.whole(), self.sight.get()));
    }
    fn fly_to_selected(&self) {
        if let Some(place) = self.selected.get().and_then(|s| self.place_of(s)) {
            self.fly(Camera::on_story(place, self.sight.get()));
        }
    }
    fn reveal(&self, part: Rect) {
        const ROOM: f32 = 12.0;
        let (sight, camera) = (self.sight.get(), self.camera.get());
        let nudge = |start: f32, end: f32, from: f32, to: f32| {
            if start < from || end - start > to - from { from - start } else { (to - end).min(0.0) }
        };
        let x = nudge(part.x, part.right(), ROOM, sight.width - ROOM);
        let y = nudge(part.y, part.bottom(), sight.top + ROOM, sight.height - ROOM);
        if (x, y) != (0.0, 0.0) {
            self.fly(Camera { x: camera.x + x, y: camera.y + y, ..camera });
        }
    }

    fn story_at(&self, p: Point) -> Option<StoryRef> {
        let p = self.camera.get().world(p);
        self.frames().into_iter().find(|f| f.rect.contains(p)).map(|f| f.story)
    }
    fn selected(&self) -> Option<StoryRef> {
        self.selected.get()
    }
    fn select(&self, story: Option<StoryRef>) {
        self.selected.set(story);
    }
    fn entered(&self) -> Option<StoryRef> {
        self.entered.get()
    }
    fn enter(&self, story: StoryRef) {
        self.gallery.set_commenting(false);
        self.selected.set(Some(story));
        self.entered.set(Some(story));
    }
    fn leave(&self) {
        self.entered.set(None);
    }

    fn found(&self, query: &str) -> Vec<Entry> {
        let titles = self.gallery.canvases().into_iter().map(|c| c.title);
        let all: Vec<_> = titles.filter_map(|t| self.gallery.canvas_named(&t)).flat_map(entries).collect();
        matching(&all, query)
    }
    fn show(&self, title: String, name: &str) {
        let story = self.gallery.canvas_named(&title).and_then(|t| t.stories.iter().find(|s| s.name == name));
        let Some(story) = story.map(|s| StoryRef(s)) else { return };
        if title == self.gallery.title() {
            self.entered.set(None);
            self.selected.set(Some(story));
            self.fly_to_selected();
        } else {
            self.first.set(Some(First::Story(story)));
            self.gallery.go(Some(title));
        }
    }
    fn pick(&self, name: &str) {
        if name.is_empty() {
            self.selected.set(None);
            self.fit();
        } else {
            self.show(self.gallery.title(), name);
        }
    }
}

/// The stories of a canvas as they lie on it, row by row.
fn entries(canvas: &'static Titled) -> Vec<Entry> {
    let label = |story: &StoryRef| match story.0.variant_of {
        Some(of) => {
            let base = canvas.stories.iter().find(|s| s.name == of).map_or(of, |s| s.label);
            format!("{base} ↳ {}", story.0.label)
        }
        None => story.0.label.to_owned(),
    };
    let entry = |row: &Row, story: &StoryRef| Entry {
        title: canvas.title.clone(),
        name: story.0.name,
        label: label(story),
        row: row.label,
    };
    let rows = grid::rows(&canvas.stories, &canvas.rows).0;
    rows.iter().flat_map(|row| row.units.iter().flatten().map(|s| entry(row, s)).collect::<Vec<_>>()).collect()
}
