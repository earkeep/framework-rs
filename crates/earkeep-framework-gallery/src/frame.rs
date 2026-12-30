use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    panic::{AssertUnwindSafe, catch_unwind},
};

use earkeep_framework::{
    container::Store,
    lifecycle::clock,
    prelude::*,
    scene::{Point, Rect},
    stories::{self, After, WholeWindow},
    style::Color,
    tree::{Button, Tree},
    view::{Root, dynamic},
};

use crate::{
    card::CommentCard,
    comments::{Comment, Spot, Target},
    page::ANCHOR,
    phone,
    stage::{EDGE, StageViewModel},
    theme::token,
    vm::{GalleryViewModel, Platform, StoryRef},
};

#[derive(Props)]
pub struct StoryFrameProps {
    pub story: StoryRef,
    /// In the world, its border included.
    pub place: Rect,
}

/// One story, in a window within the window: its size, theme, focus and dialogs are its own.
#[derive(Default)]
pub struct StoryFrame {
    tree: Tree,
    story: Value<Option<StoryRef>>,
    shown: RefCell<Option<Root>>,
    /// What it says of itself, if it is a whole window.
    window: Cell<Option<WholeWindow>>,
    /// The system whose controls lie over it.
    platform: Value<Option<Platform>>,
    /// The bars and the keyboard of a phone, which are a page of their own over that of the story.
    device: Tree,
    drawn: RefCell<Option<Root>>,
    is_dark: Value<bool>,
    /// By how much the keyboard makes the page of the story lower.
    lower: Value<f32>,
    text_scale: Cell<Option<f32>>,
    after: RefCell<Steps>,
    failed: Value<Option<String>>,
    surface: ElementRef,
    scale: Cell<f32>,
    pointer: Cell<Option<Point>>,
    /// The element under the pointer in comment mode, and its name.
    under: Value<Option<(Rect, String)>>,
    pins: Value<Vec<Pin>>,
    /// Where the open card points to.
    card: Value<Option<Point>>,
}

#[derive(Clone, Debug, PartialEq)]
struct Pin {
    id: String,
    number: usize,
    text: String,
    at: Point,
}

/// What is still to be done on the page of the story.
#[derive(Default)]
struct Steps {
    left: VecDeque<After>,
    done: usize,
    /// Not before.
    next: Duration,
    /// When the one that fails is given up.
    end: Option<Duration>,
}
const STEP_EVERY: Duration = Duration::from_millis(50);

/// Stories move and scroll on their own, and tell nobody.
const FOLLOW_EVERY: Duration = Duration::from_millis(200);

impl StoryFrame {
    /// A story that panics is shown as such, and the others stay.
    fn show(&self, story: StoryRef) {
        let made = catch_unwind(AssertUnwindSafe(|| {
            let story = (story.0.make)();
            let store = Store::root("story", |_| ());
            self.window.set(story.window);
            let (platform, window) = (self.platform.clone(), story.window.unwrap_or_default());
            self.text_scale.set(story.text_scale);
            *self.after.borrow_mut() = Steps { left: story.after.into(), ..Steps::default() };
            let (on, is_dark) = (platform.clone(), self.is_dark.clone());
            let drawn = dynamic(move || {
                let phone = on.get().filter(|p| p.is_phone());
                phone.map_or(Template::Empty, |p| phone::screen(p, window, is_dark.get()))
            });
            *self.drawn.borrow_mut() = Some(Root::new(&self.device, &store, drawn));
            let controls = dynamic(move || {
                platform.get().and_then(|platform| platform.buttons(window)).unwrap_or(Template::Empty)
            });
            Root::new(&self.tree, &store, Template::Fragment(vec![story.template, controls]))
        }));
        match made {
            Ok(root) => *self.shown.borrow_mut() = Some(root),
            Err(panic) => {
                let text = panic.downcast_ref::<String>().cloned();
                let text = text.or_else(|| panic.downcast_ref::<&str>().map(|s| (*s).to_owned()));
                self.failed.set(Some(text.unwrap_or_else(|| "The story panicked.".into())));
            }
        }
    }
}

impl StoryFrame {
    /// Does the next step once the page rests, which it never does before it was seen. Returns whether there are more.
    fn step(&self) -> bool {
        let now = clock::now();
        let step = {
            let steps = self.after.borrow();
            let Some(step) = steps.left.front() else { return false };
            if self.tree.needs_frame() || now < steps.next {
                return true;
            }
            step.clone()
        };
        let went = catch_unwind(AssertUnwindSafe(|| step(&stories::Page::new(&self.tree))));
        let went = went.unwrap_or_else(|_| Err("it panicked".into()));
        let steps = &mut *self.after.borrow_mut();
        match went {
            Ok(()) => {
                steps.left.pop_front();
                (steps.done, steps.next, steps.end) = (steps.done + 1, now + stories::PAUSE, None);
            }
            Err(why) if now >= *steps.end.get_or_insert(now + stories::PATIENCE) => {
                steps.left.clear();
                self.failed.set(Some(format!("Step {} after the story is shown: {why}", steps.done + 1)));
            }
            Err(_) => {}
        }
        !steps.left.is_empty()
    }

    fn is_mine(&self, comment: &Comment, title: &str) -> bool {
        self.story.get().is_some_and(|s| comment.story == s.0.name && comment.canvas == title)
    }

    /// Puts the pins and the card to where their elements are now.
    fn follow(&self, vm: &dyn GalleryViewModel) {
        let title = vm.title();
        let (width, height) = self.tree.size();
        // One that is scrolled away would float over the neighbours.
        let is_seen = |at: &Point| at.x >= 0.0 && at.y >= 0.0 && at.x <= width && at.y <= height;
        let comments = vm.comments().into_iter().filter(|c| self.is_mine(&c.comment, &title));
        let pins = comments.map(|c| Pin {
            at: c.comment.spot(&self.tree),
            id: c.comment.id,
            number: c.number,
            text: c.comment.comment,
        });
        let pins: Vec<_> = pins.filter(|p| is_seen(&p.at)).collect();
        if self.pins.get() != pins {
            self.pins.set(pins);
        }
        let card = vm.card().filter(|c| self.is_mine(&c.comment, &title)).map(|c| {
            let at = c.comment.spot(&self.tree);
            Point::new(at.x.clamp(0.0, width), at.y.clamp(0.0, height))
        });
        if self.card.get() != card {
            self.card.set(card);
        }
    }

    /// The page ends where the keyboard begins. The border is that of the phone then.
    fn above_keyboard(&self) -> Style {
        match self.lower.get() {
            0.0 => Style::NONE,
            lower => css! { bottom: {lower}px; border-color: transparent; border-radius: 12px 12px 0 0; },
        }
    }

    /// A point of the gallery's window in the story's.
    fn within(&self, p: Point) -> Point {
        let (r, scale) = (self.surface.bounds().unwrap_or_default(), self.scale.get());
        Point::new((p.x - r.x) / scale - EDGE, (p.y - r.y) / scale - EDGE)
    }
    fn target(&self, p: Point) -> Option<Target> {
        let id = self.tree.hit_test(p).filter(|id| *id != self.tree.root())?;
        Some(Target::of(&self.tree, id, p))
    }

    /// Lies over the story in comment mode, so that a click comments and does not press.
    fn glass(self: &Rc<Self>, vm: &Rc<dyn GalleryViewModel>) -> Template {
        let (this, vm) = (self.clone(), vm.clone());
        template! {
            <box
                style={GLASS}
                on:pointermove={|e| { this.pointer.set(Some(e.position)); this.look_under(e.position) }}
                on:pointerleave={|_| { this.pointer.set(None); this.under.set(None) }}
                on:pointerdown={|e| {
                    // Another button pans.
                    if e.button == Button::Left {
                        e.stop();
                    }
                    let at = this.within(e.position);
                    let Some(target) = this.target(at).filter(|_| e.button == Button::Left) else { return };
                    let Some(story) = this.story.get() else { return };
                    // The card's field takes the focus, and the press must not take it back.
                    e.prevent_default();
                    vm.begin(Comment {
                        story: story.0.name.to_owned(),
                        file: Some(story.0.file.to_owned()),
                        point: Spot { x: at.x, y: at.y },
                        target,
                        shown_as: this.platform.get().map(|p| p.name().to_owned()).into_iter().collect(),
                        ..Comment::default()
                    });
                }}
            />
        }
    }
    fn look_under(&self, p: Point) {
        let target = self.target(self.within(p));
        let found = target.and_then(|t| Some((self.tree.bounds(t.find(&self.tree)?)?, t.name())));
        if self.under.get() != found {
            self.under.set(found);
        }
    }
}

#[view]
impl View for StoryFrame {
    type Vm = dyn StageViewModel;

    fn connected(self: Rc<Self>, stage: Rc<Self::Vm>, life: Life) {
        let vm = stage.gallery();
        let tree = self.tree.clone();
        let theme = vm.clone();
        let (device, is_dark) = (self.device.clone(), self.is_dark.clone());
        life.effect(move || {
            let theme = theme.theme();
            is_dark.set(theme.dark);
            // The story shows through what lies over it.
            let paper = earkeep_framework::style::token::paper;
            let behind = theme.color(&paper);
            device.set_theme(theme.clone().with_color(paper, Color::TRANSPARENT).with_color(token::behind, behind));
            tree.set_theme(theme);
        });
        let (this, size) = (self.clone(), vm.clone());
        life.effect(move || {
            let of_all = size.text_scale();
            this.tree.set_text_scale(this.text_scale.get().unwrap_or(of_all));
        });
        let (this, steps) = (self.clone(), life.child());
        let all = steps.clone();
        steps.every(STEP_EVERY, move || {
            if !this.step() {
                all.end();
            }
        });
        let (this, on) = (self.clone(), vm.clone());
        life.effect(move || {
            let shown = this.window.get().zip(on.platform());
            let (area, (lower, covered)) = shown.map(|(window, platform)| platform.takes(window)).unwrap_or_default();
            this.tree.set_titlebar(area);
            this.tree.set_covered(covered);
            this.lower.set(lower);
            this.platform.set(shown.map(|(_, platform)| platform));
        });
        let (this, all, seen) = (self.clone(), life.clone(), vm.clone());
        life.effect(move || {
            drop((seen.comments(), seen.card(), seen.target()));
            if !seen.commenting() {
                this.under.set(None);
            }
            // Once the frame shows it.
            let (this, seen) = (this.clone(), seen.clone());
            all.after(Duration::ZERO, move || this.follow(&*seen));
        });
        let (this, all, camera) = (self.clone(), life.clone(), stage.clone());
        life.effect(move || {
            this.scale.set(camera.camera().scale);
            // The canvas moves under a pointer that rests.
            if this.pointer.get().is_some() {
                let this = this.clone();
                all.after(Duration::ZERO, move || {
                    if let Some(p) = this.pointer.get() {
                        this.look_under(p);
                    }
                });
            }
        });
        let (this, all) = (self.clone(), life.clone());
        life.effect(move || {
            if stage.entered().is_some() && stage.entered() == this.story.get() {
                let surface = this.surface.clone();
                all.after(Duration::ZERO, move || surface.focus());
            }
        });
        life.every(FOLLOW_EVERY, move || self.follow(&*vm));
    }

    fn render(self: Rc<Self>, stage: Rc<Self::Vm>, props: Props<StoryFrameProps>) -> Template {
        let vm = stage.gallery();
        let story = props.story();
        self.scale.set(1.0);
        earkeep_framework::reactive::untracked(|| self.show(story));
        let entry = story.0;
        self.story.set(Some(story));
        let ring = {
            let stage = stage.clone();
            move || {
                let width = match (stage.entered() == Some(story), stage.selected() == Some(story)) {
                    (true, _) => 3.0,
                    (_, true) => 2.0,
                    _ => return Style::NONE,
                };
                css! { outline: {width * stage.unscaled()}px solid $accent; outline-offset: 4px; border-radius: 12px; }
            }
        };
        let place = move || {
            let r = props.place();
            css! { left: {r.x}px; top: {r.y}px; width: {r.w}px; height: {r.h}px; }
        };
        template! {
            <box
                style={[FRAME, place(), ring(), if self.card.get().is_some() { ABOVE } else { Style::NONE }]}
            >
                <box style={[ANCHOR, css! { left: 0; top: 0; transform: scale({stage.unscaled()}); }]}>
                    <box style={HEAD}>
                        <text style={LABEL}>{entry.label}</text>
                        {entry.variant_of.map(|of| template! { <text style={CHIP}>"instead of " {of.replace('_', " ")}</text> })}
                    </box>
                </box>
                {match self.failed.get() {
                    Some(text) => template! { <text style={FAILED}>{text}</text> },
                    None => template! {
                        <embed
                            style={[SURFACE, self.above_keyboard(), if stage.entered() == Some(story) { Style::NONE } else { INERT }]}
                            focusable={stage.entered() == Some(story)}
                            label={entry.label} tree={self.tree.clone()} ref={self.surface}
                        />
                        {self.platform.get().filter(|p| p.is_phone()).map(|_| template! {
                            <embed style={[SURFACE, INERT]} tree={self.device.clone()} />
                        })}
                    },
                }}
                {vm.commenting().then(|| self.glass(&vm))}
                {self.under.get().filter(|_| vm.card().is_none()).map(|(r, name)| template! {
                    <box style={[UNDER, css! {
                        left: {r.x + EDGE}px; top: {r.y + EDGE}px; width: {r.w}px; height: {r.h}px;
                        outline: {2.0 * stage.unscaled()}px solid $accent; outline-offset: {-stage.unscaled()}px;
                    }]}>
                        <box style={[ANCHOR, css! { left: 0; top: 0; transform: scale({stage.unscaled()}); }]}>
                            <text style={UNDER_NAME}>{name.clone()}</text>
                        </box>
                    </box>
                })}
                {repeat(self.pins.get(), |p| p.id.clone(), |p| template! {
                    <box style={[ANCHOR, PIN_AT, at(p.at, stage.unscaled())]}>
                        <button
                            style={PIN} label={format!("Comment {}: {}", p.number, p.text)}
                            on:pointerdown={|e| e.stop()} on:click={|_| vm.open(p.id.clone())}
                        >{p.number}</button>
                    </box>
                })}
                {self.card.get().map(|p| template! {
                    <box style={[ANCHOR, CARD_AT, at(p, stage.unscaled())]}>
                        <CommentCard />
                    </box>
                })}
            </box>
        }
    }
}

/// A point of the story, for what keeps its size on the screen.
fn at(p: Point, unscaled: f32) -> Style {
    css! { left: {p.x + EDGE}px; top: {p.y + EDGE}px; transform: scale({unscaled}); }
}

const FRAME: Style = css! { position: absolute; };
/// Its card may hang over its neighbours.
const ABOVE: Style = css! { z-index: 5; };
const HEAD: Style = css! {
    position: absolute; left: 0; bottom: 0; display: flex; gap: 8px; align-items: baseline; padding-bottom: 4px;
    white-space: nowrap;
};
const LABEL: Style = css! { font-size: 13px; font-weight: 500; color: $text-2; white-space: nowrap; };
const CHIP: Style = css! {
    padding: 0 8px; border-radius: 10px; font-size: 12px; font-weight: 600; color: $accent; background: $soft;
    white-space: nowrap;
};
const SURFACE: Style = css! {
    position: absolute; inset: 0; border: 1px solid $border; border-radius: 12px; overflow: hidden;
};
/// The canvas takes the pointer until the story is entered.
const INERT: Style = css! { pointer-events: none; };
const GLASS: Style = css! { position: absolute; inset: 0; cursor: crosshair; };
const UNDER: Style = css! { position: absolute; pointer-events: none; border-radius: 4px; background: #4a9eff14; };
const UNDER_NAME: Style = css! {
    position: absolute; left: -1px; bottom: 4px; padding: 0 4px; border-radius: 4px; background: $accent;
    color: $on-accent; font-size: 12px; font-family: $mono; white-space: nowrap;
};
const PIN_AT: Style = css! { z-index: 3; };
const CARD_AT: Style = css! { z-index: 4; };
/// Its square corner is on the point.
const PIN: Style = css! {
    position: absolute; left: 0; bottom: 0; min-width: 24px; height: 24px; padding: 0 4px; border-radius: 12px 12px 12px 0;
    border: 2px solid $paper; background: $accent; color: $on-accent; font-size: 12px; font-weight: 600;
    &:hover { background: $accent-strong; }
};
const FAILED: Style = css! {
    position: absolute; inset: 0; padding: 16px; border: 1px solid $danger; border-radius: 12px; background: $paper;
    color: $danger; font-family: $mono; font-size: 12px; overflow: auto;
};
