use std::{
    cell::RefCell,
    panic::{AssertUnwindSafe, catch_unwind},
};

use earkeep_framework::{
    container::Store,
    prelude::*,
    scene::{Point, Rect},
    tree::{Button, Tree},
    view::{Root, dynamic},
};

use crate::{
    card::CommentCard,
    comments::{Comment, Spot, Target},
    vm::{GalleryViewModel, StoryRef},
};

#[derive(Props)]
pub struct StoryFrameProps {
    pub story: StoryRef,
}

/// One story, in a window within the window: its size, theme, focus and dialogs are its own.
#[derive(Default)]
pub struct StoryFrame {
    tree: Tree,
    story: Value<Option<StoryRef>>,
    shown: RefCell<Option<Root>>,
    size: Value<(f32, f32)>,
    failed: Value<Option<String>>,
    surface: ElementRef,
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

/// The border around a story.
const EDGE: f32 = 1.0;
/// Stories move and scroll on their own, and tell nobody.
const FOLLOW_EVERY: Duration = Duration::from_millis(200);

impl StoryFrame {
    /// A story that panics is shown as such, and the others stay.
    fn show(&self, story: StoryRef) {
        let made = catch_unwind(AssertUnwindSafe(|| {
            let story = (story.0.make)();
            let store = Store::root("story", |_| ());
            (Root::new(&self.tree, &store, story.template), story.size)
        }));
        match made {
            Ok((root, size)) => {
                self.size.set(size.unwrap_or((420.0, 300.0)));
                *self.shown.borrow_mut() = Some(root);
            }
            Err(panic) => {
                let text = panic.downcast_ref::<String>().cloned();
                let text = text.or_else(|| panic.downcast_ref::<&str>().map(|s| (*s).to_owned()));
                self.failed.set(Some(text.unwrap_or_else(|| "The story panicked.".into())));
            }
        }
    }
}

impl StoryFrame {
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

    /// A point of the gallery's window in the story's.
    fn within(&self, p: Point) -> Point {
        let r = self.surface.bounds().unwrap_or_default();
        Point::new(p.x - r.x - EDGE, p.y - r.y - EDGE)
    }
    fn target(&self, p: Point) -> Option<Target> {
        let id = self.tree.hit_test(p).filter(|id| *id != self.tree.root())?;
        Some(Target::of(&self.tree, id, p))
    }

    /// Lies over the story in comment mode, so that a click comments and does not press.
    fn glass(self: &Rc<Self>, vm: &Rc<dyn GalleryViewModel>) -> Template {
        let (this, vm) = (self.clone(), vm.clone());
        view! {
            <box
                style={GLASS}
                on:pointermove={|e| this.look_under(e.position)}
                on:pointerleave={|_| this.under.set(None)}
                on:wheel={|e| {
                    if this.tree.wheel_scrolls(this.within(e.position), e.delta, e.modifiers) {
                        e.prevent_default();
                        this.look_under(e.position);
                        this.follow(&*vm);
                    }
                }}
                on:pointerdown={|e| {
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

#[component(needs(dyn GalleryViewModel))]
impl View for StoryFrame {
    type Vm = dyn GalleryViewModel;

    fn connected(self: Rc<Self>, vm: Rc<Self::Vm>, life: Life) {
        let tree = self.tree.clone();
        let theme = vm.clone();
        life.effect(move || tree.set_theme(theme.theme()));
        let (this, all, seen) = (self.clone(), life.clone(), vm.clone());
        life.effect(move || {
            drop((seen.comments(), seen.card(), seen.narrow().get()));
            if !seen.commenting() {
                this.under.set(None);
            }
            // Once the frame shows it.
            let (this, seen) = (this.clone(), seen.clone());
            all.after(Duration::ZERO, move || this.follow(&*seen));
        });
        life.every(FOLLOW_EVERY, move || self.follow(&*vm));
    }

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>, props: Props<StoryFrameProps>) -> Template {
        let story = props.story();
        earkeep_framework::reactive::untracked(|| self.show(story));
        let entry = story.0;
        self.story.set(Some(story));
        view! {
            <box style={[CARD, if self.card.get().is_some() { ABOVE } else { Style::NONE }]} role="group" label={entry.label}>
                <box style={HEAD}>
                    <text style={LABEL}>{entry.label}</text>
                    {entry.variant_of.map(|of| view! { <text style={NOTE}>"instead of " {of.replace('_', " ")}</text> })}
                    <text style={PLACE}>{entry.file} ":" {entry.line}</text>
                </box>
                {match self.failed.get() {
                    Some(text) => view! { <text style={FAILED}>{text}</text> },
                    None => dynamic(move || {
                        let (width, height) = self.size.get();
                        let width = if vm.narrow().get() { width.min(320.0) } else { width };
                        let size = css! { width: {width}px; height: {height}px; max-width: 100%; };
                        view! {
                            <box style={[AROUND, size]}>
                                <embed style={SURFACE} label={entry.label} tree={self.tree.clone()} ref={self.surface} />
                                {vm.commenting().then(|| self.glass(&vm))}
                                {self.under.get().filter(|_| vm.card().is_none()).map(|(r, name)| view! {
                                    <box style={[UNDER, css! {
                                        left: {r.x + EDGE}px; top: {r.y + EDGE}px; width: {r.w}px; height: {r.h}px;
                                    }]}>
                                        <text style={UNDER_NAME}>{name.clone()}</text>
                                    </box>
                                })}
                                {repeat(self.pins.get(), |p| p.id.clone(), |p| view! {
                                    <button
                                        style={[PIN, css! { left: {p.at.x + EDGE - 11.0}px; top: {p.at.y + EDGE - 11.0}px; }]}
                                        label={format!("Comment {}: {}", p.number, p.text)}
                                        on:click={|_| vm.open(p.id.clone())}
                                    >{p.number}</button>
                                })}
                                {self.card.get().map(|at| view! {
                                    <CommentCard x={at.x + EDGE} y={at.y + EDGE} surface={self.surface.clone()} />
                                })}
                            </box>
                        }
                    }),
                }}
            </box>
        }
    }
}

const CARD: Style = css! { display: flex; flex-direction: column; gap: 8px; max-width: 100%; };
const HEAD: Style = css! { display: flex; gap: 10px; align-items: baseline; };
const LABEL: Style = css! { font-weight: 600; };
const NOTE: Style = css! { color: $text-2; font-size: 12px; };
const PLACE: Style = css! {
    flex: 1; min-width: 0; text-align: end; color: $text-3; font-size: 11px; font-family: $mono;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
};
/// Its card may hang over the stories after it.
const ABOVE: Style = css! { position: relative; z-index: 1; };
const AROUND: Style = css! { position: relative; };
const GLASS: Style = css! { position: absolute; inset: 0; cursor: crosshair; };
const UNDER: Style = css! {
    position: absolute; pointer-events: none; border: 1px solid $accent; border-radius: 3px; background: #1a66d61f;
};
const UNDER_NAME: Style = css! {
    position: absolute; left: -1px; bottom: 100%; padding: 1px 6px; border-radius: 4px; background: $accent;
    color: $on-accent; font-size: 11px; white-space: nowrap;
};
const PIN: Style = css! {
    position: absolute; width: 22px; height: 22px; padding: 0; justify-content: center; border-radius: 11px;
    border: 2px solid $on-accent; background: $accent; color: $on-accent; font-size: 11px; font-weight: 600;
    box-shadow: 0 1px 4px $shadow;
    &:hover { background: $accent-strong; }
};
const SURFACE: Style = css! {
    width: 100%; height: 100%;
    border: 1px solid $border; border-radius: 10px; overflow: hidden; box-shadow: 0 2px 8px $shadow;
    &:focus-visible { outline: none; border-color: $accent; }
};
const FAILED: Style = css! {
    padding: 16px; border: 1px solid $danger; border-radius: 10px; color: $danger; font-family: $mono; font-size: 12px;
};
