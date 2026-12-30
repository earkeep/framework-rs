//! Tests of views: real layout, real events and real services, without a window.
//!
//! Time is virtual. It stands still until [`Ui::advance`], so a test of a thirty second timeout
//! takes no longer than any other.

mod check;
mod snapshot;

pub use check::{Problem, check, check_all_stories, check_stories};
pub use snapshot::{assert_screenshot, assert_text};

use std::{
    any::Any,
    cell::RefCell,
    rc::Rc,
    time::{Duration, Instant},
};

use earkeep_framework_container::{Container, MountIn, PropSet, Store};
use earkeep_framework_lifecycle::{clock, executor};
use earkeep_framework_reactive as reactive;
use earkeep_framework_scene::{Image, Point, Scene};
use earkeep_framework_stories::{After, AnyStory, PATIENCE, PAUSE, Page, phone};
use earkeep_framework_style::Theme;
use earkeep_framework_tree::{Button, Covered, KeyPress, Modifiers, NodeId, Role, Semantics, TitlebarArea, Tree};
use earkeep_framework_view::{Root, Template, View, component};

/// A page under test.
pub struct Ui {
    tree: Tree,
    store: Rc<Store>,
    root: RefCell<Option<Root>>,
    stub: Option<Rc<dyn Any>>,
}

/// Draws the view `V` with the services of the container `C`.
pub fn mount<V: View + MountIn<C>, C: Container>(props: V::Props) -> Ui {
    let store = Store::root("test", C::entries);
    Ui::new(store, component::<V>(props), None, (480.0, 640.0))
}

/// Draws a view that needs no services.
pub fn mount_plain<V: View<Vm = ()>>(props: V::Props) -> Ui
where
    V::Props: PropSet,
{
    Ui::new(Store::root("test", |_| ()), component::<V>(props), None, (480.0, 640.0))
}

pub fn mount_story(story: AnyStory) -> Ui {
    let typing = story.window.filter(|w| w.has_keyboard);
    let (w, h) = story.size.unwrap_or(if typing.is_some() { phone::SCREEN } else { (480.0, 640.0) });
    let (lower, covered) = typing.map(|w| w.on(phone::IOS)).unwrap_or_default();
    let ui = Ui::new(Store::root("story", |_| ()), story.template, story.stub, (w, h - lower));
    ui.set_covered(covered);
    // An app is told of it, whatever it does to the page.
    earkeep_framework_view::set_keyboard_height(lower + covered.keyboard);
    ui.settle();
    if let Some(scale) = story.text_scale {
        ui.set_text_scale(scale);
    }
    for (i, step) in story.after.iter().enumerate() {
        ui.take(i + 1, step);
    }
    ui
}

#[doc(hidden)]
pub fn run_story(story: AnyStory, test: impl FnOnce(Ui)) {
    test(mount_story(story));
}

impl Ui {
    pub fn new(store: Rc<Store>, template: Template, stub: Option<Rc<dyn Any>>, size: (f32, f32)) -> Self {
        clock::make_virtual();
        let tree = Tree::new(size, 1.0);
        let root = Root::new(&tree, &store, template);
        let ui = Self { tree, store, root: RefCell::new(Some(root)), stub };
        ui.settle();
        ui
    }

    /// Lets everything finish that does not wait for time to pass. Every action here does it.
    pub fn settle(&self) {
        let started = Instant::now();
        for round in 0.. {
            let mut busy = executor::turn();
            busy |= clock::fire_due();
            if reactive::is_pending() {
                reactive::flush();
                busy = true;
            }
            if self.tree.needs_frame() {
                self.tree.frame();
                busy = true;
            }
            if !busy && executor::in_background() == 0 {
                return;
            }
            if !busy {
                std::thread::sleep(Duration::from_millis(1));
            }
            assert!(round < 100_000 && started.elapsed() < Duration::from_secs(20), "the page never comes to rest");
        }
    }

    /// Lets time pass, with everything that is due in it happening in order.
    pub fn advance(&self, by: Duration) {
        let end = clock::now() + by;
        while let Some(next) = clock::next_deadline().filter(|next| *next <= end) {
            clock::advance_to(next.max(clock::now()));
            self.settle();
        }
        clock::advance_to(end);
        // What moves is where it is at this time, and what ended says so.
        clock::run_frame();
        self.settle();
        self.tree.frame();
        self.settle();
    }

    pub fn tree(&self) -> &Tree {
        &self.tree
    }
    /// A service, to look at what a click did: one that the page is using, or one of the
    /// container that it was mounted in.
    pub fn get<T: ?Sized + 'static>(&self) -> Rc<T> {
        self.store.in_use().unwrap_or_else(|| self.store.get())
    }
    /// The stub the story was made with.
    pub fn stub<S: 'static>(&self) -> Rc<S> {
        let stub = self.stub.clone().expect("this story has real services, not a stub");
        stub.downcast().unwrap_or_else(|_| panic!("the stub is not a `{}`", std::any::type_name::<S>()))
    }

    pub fn resize(&self, width: f32, height: f32) {
        self.tree.resize((width, height), 1.0);
        self.settle();
    }
    /// As in a window without a title bar: how high the buttons' strip is, and what they take on
    /// the left and on the right.
    pub fn set_titlebar(&self, height: f32, left: f32, right: f32) {
        self.tree.set_titlebar(TitlebarArea { height, left, right });
        self.settle();
    }
    /// As on a phone, whose bars and keyboard lie over the page.
    pub fn set_covered(&self, covered: Covered) {
        earkeep_framework_view::set_keyboard_height(covered.keyboard);
        self.tree.set_covered(covered);
        self.settle();
    }
    /// How many times larger than usual the person wants text, as set in the system.
    pub fn set_text_scale(&self, scale: f32) {
        self.tree.set_text_scale(scale);
        self.settle();
    }
    /// One step of a story, which may have to wait for something.
    fn take(&self, number: usize, step: &After) {
        const AGAIN: Duration = Duration::from_millis(50);
        self.advance(PAUSE);
        let end = clock::now() + PATIENCE;
        while let Err(why) = step(&Page::new(&self.tree)) {
            assert!(clock::now() < end, "step {number} after the story is shown: {why}");
            self.advance(AGAIN);
        }
        self.settle();
        self.advance(PAUSE);
    }
    pub fn set_theme(&self, theme: Theme) {
        self.tree.set_theme(theme);
        self.settle();
    }
    /// Takes the page away, as closing its window does.
    pub fn close(&self) {
        drop(self.root.take());
        self.store.end();
        self.settle();
    }

    /// What a screen reader finds.
    pub fn semantics(&self) -> Semantics {
        self.tree.semantics()
    }

    fn find(&self, what: &str, fits: impl Fn(&Semantics) -> bool) -> Vec<Semantics> {
        let _ = what;
        let mut found = Vec::new();
        self.semantics().walk(&mut |s| {
            if fits(s) {
                found.push(Semantics { children: vec![], ..s.clone() });
            }
        });
        found
    }
    fn one(&self, what: String, mut found: Vec<Semantics>) -> Found<'_> {
        match found.len() {
            1 => Found { ui: self, at: found.remove(0) },
            0 => panic!("there is no {what} on the page:\n{}", self.semantics().to_text()),
            n => panic!("there are {n} of {what} on the page:\n{}", self.semantics().to_text()),
        }
    }

    /// The one element with this role and name.
    #[track_caller]
    pub fn by_role(&self, role: Role, name: &str) -> Found<'_> {
        let found = self.find("", |s| s.role == role && s.name == name);
        self.one(format!("{} {name:?}", role.name()), found)
    }
    pub fn all_by_role(&self, role: Role) -> Vec<Found<'_>> {
        self.find("", |s| s.role == role).into_iter().map(|at| Found { ui: self, at }).collect()
    }
    #[track_caller]
    pub fn by_text(&self, text: &str) -> Found<'_> {
        let found = self.find("", |s| s.role == Role::Text && s.name == text);
        self.one(format!("text {text:?}"), found)
    }
    pub fn has_text(&self, text: &str) -> bool {
        !self.find("", |s| s.name.contains(text)).is_empty()
    }
    pub fn has_role(&self, role: Role, name: &str) -> bool {
        !self.find("", |s| s.role == role && s.name == name).is_empty()
    }

    /// Presses a key wherever the focus is: `Enter`, `a`, `cmd+z`.
    pub fn press(&self, keys: &str) {
        let press = KeyPress::parse(keys).unwrap_or_else(|e| panic!("{e}"));
        self.tree.key_pressed(press.clone());
        self.settle();
        self.tree.key_released(press);
        self.settle();
    }

    pub fn move_pointer(&self, x: f32, y: f32) {
        self.tree.pointer_moved(Point::new(x, y), Modifiers::NONE);
        self.settle();
    }

    pub fn scene(&self) -> Scene {
        self.tree.frame().scene
    }

    /// Draws the page on the GPU, with two pixels per point.
    pub fn screenshot(&self) -> Image {
        self.tree.resize(self.tree.size(), 2.0);
        self.settle();
        let scene = self.scene();
        self.tree.resize(self.tree.size(), 1.0);
        self.settle();
        earkeep_framework_render::screenshot(&scene).unwrap_or_else(|e| panic!("{e}"))
    }
}

/// An element that was found.
pub struct Found<'a> {
    ui: &'a Ui,
    at: Semantics,
}

impl Found<'_> {
    pub fn id(&self) -> NodeId {
        self.at.id
    }
    pub fn name(&self) -> &str {
        &self.at.name
    }
    pub fn value(&self) -> String {
        self.at.value.clone().unwrap_or_default()
    }
    pub fn is_checked(&self) -> bool {
        self.at.checked == Some(true)
    }
    pub fn is_mixed(&self) -> bool {
        self.at.mixed
    }
    pub fn is_selected(&self) -> bool {
        self.at.selected == Some(true)
    }
    pub fn is_expanded(&self) -> bool {
        self.at.expanded == Some(true)
    }
    pub fn is_disabled(&self) -> bool {
        self.at.disabled
    }
    pub fn is_focused(&self) -> bool {
        self.at.focused
    }
    pub fn semantics(&self) -> &Semantics {
        &self.at
    }

    fn middle(&self) -> Point {
        self.ui.tree.scroll_into_view(self.at.id);
        self.ui.settle();
        let bounds = self.ui.tree.bounds(self.at.id).expect("the element is still there");
        let middle = bounds.center();
        // As a person would have it: what something else covers cannot be clicked.
        let hit = self.ui.tree.hit_test(middle);
        let inside = std::iter::successors(hit, |id| self.ui.tree.parent(*id)).any(|id| id == self.at.id)
            || self.at.role == Role::Text;
        assert!(inside, "{} {:?} is covered by something, or outside of the window", self.at.role.name(), self.at.name);
        middle
    }

    pub fn click(&self) {
        self.clicks(1);
    }
    pub fn double_click(&self) {
        self.clicks(2);
    }
    fn clicks(&self, count: u32) {
        // Long enough after the last one not to count as a double click. What moves is then elsewhere.
        clock::advance_to(clock::now() + Duration::from_millis(500));
        self.ui.settle();
        self.ui.tree.frame();
        let at = self.middle();
        for _ in 0..count {
            self.ui.tree.pointer_pressed(at, Button::Left, Modifiers::NONE);
            self.ui.settle();
            self.ui.tree.pointer_released(at, Button::Left, Modifiers::NONE);
            self.ui.settle();
        }
    }
    pub fn hover(&self) {
        let at = self.middle();
        self.ui.move_pointer(at.x, at.y);
    }

    /// Clicks into the input and types at the end, key by key.
    pub fn type_text(&self, text: &str) {
        self.click();
        self.ui.tree.key_pressed(KeyPress { key: "End".into(), ..KeyPress::default() });
        for c in text.chars() {
            let key = KeyPress { key: c.to_string().into(), text: Some(c.to_string().into()), ..KeyPress::default() };
            self.ui.tree.key_pressed(key);
            self.ui.settle();
        }
    }
    /// Replaces what the input holds.
    pub fn fill(&self, text: &str) {
        self.ui.tree.enter_text(self.at.id, text);
        self.ui.settle();
    }
}
