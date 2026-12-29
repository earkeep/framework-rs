//! Selecting text with a finger: what one takes hold of at the ends of a selection, and a lens above the finger.
//!
//! An input moves its own selection. A `text` whose selection the app keeps hears a pointer that is pressed at one end and
//! dragged to where the finger is, as from a mouse, with [`Event::clicks`](crate::Event::clicks) at 0.

use earkeep_framework_lifecycle::clock;
use earkeep_framework_scene::{Affine, Clip, Fill, Point, Prim, Rect, Scene, Shape};
use earkeep_framework_style::{Color, Cursor, token};

use crate::{Button, EventKind, Modifiers, NodeId, Tag, Tree, node::Node, tree::Inner};

/// How the ends of a selection look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GripLook {
    /// Drops that hang below the text, one also at a caret, as on Android.
    #[default]
    Drops,
    /// Bars with a dot, as on iOS, where a caret has none.
    Pins,
}

/// Something at the text that a finger moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grip {
    Caret,
    Start,
    End,
}

#[derive(Clone, Copy, Debug)]
enum Moves {
    /// The finger that selected a word is still there, and takes more words.
    Words { from: Point, has_left: bool },
    /// By how much the finger is beside what it holds.
    Grip { grip: Grip, beside: Point },
}

/// They are there while text is selected with fingers.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Grips {
    moves: Option<Moves>,
}

/// What is selected with fingers, for a menu beside it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gripped {
    /// In the window.
    pub area: Rect,
    /// Whether anything is selected that may be copied.
    pub copies: bool,
    pub writes: bool,
}

/// A press that is not one of a mouse.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Aim {
    pub clicks: u32,
    /// What it is on, whatever covers that.
    pub on: Option<NodeId>,
}

/// How far from a grip a finger still takes hold of it.
const REACH: f32 = 26.0;
const DROP: f32 = 10.0;
const PIN: f32 = 5.0;
/// A finger that has moved less is still where it was.
const SLOP: f32 = 8.0;
const LENS: (f32, f32) = (132.0, 48.0);
const ZOOM: f32 = 1.3;

/// An end of what is selected.
#[derive(Clone, Copy, Debug)]
struct End {
    /// The input or the `text` that it is in.
    text: NodeId,
    /// The caret there, in the window.
    at: Rect,
    /// Nothing covers it, and it is not scrolled away.
    is_seen: bool,
}
impl End {
    fn seen(self) -> Option<Rect> {
        self.is_seen.then_some(self.at)
    }
}

/// What is selected in the window, or the caret alone.
#[derive(Clone, Copy, Debug)]
struct Ends {
    is_caret: bool,
    /// The app's caret is at the end, and not at the start.
    is_forward: bool,
    start: End,
    end: End,
}

/// Before the first and after the last of what is behind a selection. A line that is broken there is on neither side.
fn outer(parts: &[Rect]) -> Option<(Rect, Rect)> {
    let (first, last) = (parts.first()?, parts.last()?);
    Some((Rect::new(first.x, first.y, 0.0, first.h), Rect::new(last.right(), last.y, 0.0, last.h)))
}

impl Inner {
    /// `inward` is towards what is selected.
    fn end_at(&self, focused: NodeId, text: NodeId, at: Rect, inward: f32) -> End {
        let node = &self.nodes[text];
        let middle = at.center().moved(inward, 0.0);
        let own = if node.editor.is_some() {
            node.placed.transform.bounds(node.content_rect().grow(3.0)).intersect(node.placed.clip.rect)
        } else {
            node.placed.clip.rect
        };
        let is_free = || self.hit(middle).is_some_and(|hit| self.path(hit).contains(&focused));
        End { text, at, is_seen: node.placed.visible && own.contains(middle) && is_free() }
    }

    fn ends(&mut self) -> Option<Ends> {
        let focused = self.focused?;
        if self.nodes[focused].editor.is_some() {
            let node = &mut self.nodes[focused];
            let (content, transform, scroll) = (node.content_rect(), node.placed.transform, node.scroll);
            let is_line = node.tag == Tag::Input;
            let editor = node.editor.as_mut()?;
            let above = if is_line { ((content.h - editor.size().1) / 2.0).max(0.0) } else { 0.0 };
            let (anchor, focus) = editor.caret_chars();
            let [first, last] = editor.ends();
            let (first, last) = outer(&editor.selection(f32::MIN..f32::MAX)).unwrap_or((first, last));
            let place = |r: Rect| {
                transform.bounds(Rect::new(r.x + content.x - scroll.x, r.y + content.y + above - scroll.y, r.w, r.h))
            };
            let inward = if anchor == focus { 0.0 } else { 1.0 };
            return Some(Ends {
                is_caret: anchor == focus,
                is_forward: anchor <= focus,
                start: self.end_at(focused, focused, place(first), inward),
                end: self.end_at(focused, focused, place(last), -inward),
            });
        }
        let selected = |(id, node): (NodeId, &Node)| {
            let range = node.attrs.selected.clone().filter(|r| !r.is_empty())?;
            node.placed.visible.then_some((id, range))
        };
        let parts: Vec<_> = self.nodes.iter().filter_map(selected).collect();
        let mut places: Vec<(NodeId, Rect, Rect)> = Vec::new();
        for (id, range) in parts.into_iter().filter(|(id, _)| self.path(*id).contains(&focused)).collect::<Vec<_>>() {
            let transform = self.nodes[id].placed.transform;
            let around = self.in_paragraph(id, |paragraph, at, _| {
                let place = |r: Rect| transform.bounds(Rect::new(r.x + at.x, r.y + at.y, r.w, r.h));
                let (a, b) = (paragraph.caret(range.start), paragraph.caret(range.end));
                let (first, last) = outer(&paragraph.selection(range)).unwrap_or((a, b));
                (place(first), place(last))
            });
            places.extend(around.map(|(first, last)| (id, first, last)));
        }
        let caret = self.shown_caret().and_then(|(id, offset)| Some((id, self.text_caret(id, offset)?)));
        let reads = |a: &Rect, b: &Rect| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x));
        let first = places.iter().min_by(|a, b| reads(&a.1, &b.1)).map(|(id, first, _)| (*id, *first));
        let last = places.iter().max_by(|a, b| reads(&a.2, &b.2)).map(|(id, _, last)| (*id, *last));
        let (Some(first), Some(last)) = (first, last) else {
            let (id, at) = caret?;
            let end = self.end_at(focused, id, at, 0.0);
            return Some(Ends { is_caret: true, is_forward: true, start: end, end });
        };
        // Where a line is broken the caret may be shown after the break.
        let is_start = caret.is_some_and(|(id, at)| id == first.0 && at.center().distance(first.1.center()) < 2.0);
        Some(Ends {
            is_caret: false,
            is_forward: !is_start,
            start: self.end_at(focused, first.0, first.1, 1.0),
            end: self.end_at(focused, last.0, last.1, -1.0),
        })
    }

    /// Where the finger takes hold of them.
    fn grips_at(&self, ends: &Ends) -> Vec<(Grip, Point)> {
        let below = |r: Rect| Point::new(r.x + r.w / 2.0, r.bottom());
        let drops = self.grip_look == GripLook::Drops;
        if ends.is_caret {
            let at = ends.end.seen().filter(|_| drops).map(|r| (Grip::Caret, below(r).moved(0.0, DROP)));
            return at.into_iter().collect();
        }
        let start = ends.start.seen().map(|r| match drops {
            true => below(r).moved(-DROP, DROP),
            false => Point::new(r.center().x, r.y - PIN),
        });
        let end = ends.end.seen().map(|r| if drops { below(r).moved(DROP, DROP) } else { below(r).moved(0.0, PIN) });
        let all = [(Grip::Start, start), (Grip::End, end)];
        all.into_iter().filter_map(|(grip, at)| Some((grip, at?))).collect()
    }

    pub fn paint_grips(&mut self, scene: &mut Scene) {
        let Some(grips) = self.grips else { return };
        let Some(ends) = self.ends() else { return };
        let color = self.theme.color(&token::accent);
        let round = |rect: Rect, radii: [f32; 4], transform: Affine| Prim {
            shape: Shape::Quad { rect, radii, fill: Fill::Solid(color), border: [0.0; 4], border_colors: [color; 4] },
            transform,
            clip: Clip::new(Rect::new(0.0, 0.0, self.size.0, self.size.1)),
            opacity: 1.0,
            moving: false,
        };
        let mut own = Vec::new();
        for (grip, at) in self.grips_at(&ends) {
            let line = if grip == Grip::Start { ends.start.at } else { ends.end.at };
            if self.grip_look == GripLook::Pins {
                let bar = Rect::new(line.center().x - 1.0, line.y, 2.0, line.h);
                own.push(round(bar, [0.0; 4], Affine::IDENTITY));
                let dot = Rect::new(at.x - PIN, at.y - PIN, PIN * 2.0, PIN * 2.0);
                own.push(round(dot, [PIN; 4], Affine::IDENTITY));
                continue;
            }
            let drop = Rect::new(-DROP, -DROP, DROP * 2.0, DROP * 2.0);
            // The corner that is not round points at the text.
            let (radii, turn, down) = match grip {
                Grip::Start => ([DROP, 0.0, DROP, DROP], 0.0, 0.0),
                Grip::End => ([0.0, DROP, DROP, DROP], 0.0, 0.0),
                Grip::Caret => ([0.0, DROP, DROP, DROP], std::f32::consts::FRAC_PI_4, DROP * 0.42),
            };
            let place = Affine::translate(at.x, at.y + down).then_inner(&Affine::rotate(turn));
            own.push(round(drop, radii, place));
        }
        // The end that moves is the one with the caret, also after it has passed the other.
        let moves = matches!(grips.moves, Some(Moves::Grip { .. } | Moves::Words { has_left: true, .. }));
        let held = moves.then_some(if ends.is_forward { ends.end } else { ends.start });
        if let Some(line) = held.and_then(End::seen) {
            self.paint_lens(scene, line);
        }
        scene.prims.extend(own);
    }

    /// What is around the caret once more above it, larger, since the finger is on it.
    fn paint_lens(&self, scene: &mut Scene, line: Rect) {
        let from = line.center();
        let left = (from.x - LENS.0 / 2.0).clamp(4.0, (self.size.0 - LENS.0 - 4.0).max(4.0));
        let above = line.y - LENS.1 - 14.0;
        // Near the top there is no room above. The finger covers less beside it than below.
        let top = if above < self.covered.top + 4.0 { line.bottom() + 60.0 } else { above };
        let lens = Rect::new(left, top, LENS.0, LENS.1);
        let radii = [LENS.1 / 2.0; 4];
        let to = lens.center();
        let zoom = Affine::translate(to.x, to.y)
            .then_inner(&Affine::scale(ZOOM, ZOOM))
            .then_inner(&Affine::translate(-from.x, -from.y));
        let round = Clip { rect: lens, radii };
        let quad = |fill: Fill, border: f32, color: Color| Shape::Quad {
            rect: lens,
            radii,
            fill,
            border: [border; 4],
            border_colors: [color; 4],
        };
        let whole = Clip::new(Rect::new(0.0, 0.0, self.size.0, self.size.1));
        let own = |shape| Prim { shape, transform: Affine::IDENTITY, clip: whole, opacity: 1.0, moving: false };
        let page = scene.prims.len();
        let shadow = Shape::Shadow {
            rect: Rect::new(lens.x, lens.y + 3.0, lens.w, lens.h),
            radii,
            blur: 12.0,
            color: Color { r: 0, g: 0, b: 0, a: 70 },
        };
        scene.prims.push(own(shadow));
        scene.prims.push(own(quad(Fill::Solid(scene.background), 0.0, Color::TRANSPARENT)));
        for i in 0..page {
            let prim = &scene.prims[i];
            let clip = prim.clip.through(&zoom).and(round);
            if clip.rect.is_empty() || matches!(prim.shape, Shape::Backdrop { .. } | Shape::Web { .. }) {
                continue;
            }
            let copy = Prim { transform: zoom.then_inner(&prim.transform), clip, ..prim.clone() };
            scene.prims.push(copy);
        }
        scene.prims.push(own(quad(Fill::None, 1.0, self.theme.color(&token::text_3).fade(0.5))));
    }
}

impl Tree {
    /// How the ends of a selection look that was made with fingers.
    pub fn set_grip_look(&self, look: GripLook) {
        self.edit(|s| s.grip_look = look);
    }

    /// Whether a finger selects text here: in an input, and in what has `cursor: text` and follows the pointer.
    pub fn is_text_at(&self, p: Point) -> bool {
        let Some(hit) = self.hit_test(p) else { return false };
        self.read(|s| {
            let path: Vec<_> = s.path(hit).into_iter().map(|id| &s.nodes[id]).collect();
            let hears = |kind| path.iter().any(|n| n.handlers.iter().any(|h| !h.on.window && h.on.kind == kind));
            if hears(EventKind::ContextMenu) {
                return false;
            }
            path.iter().any(|n| n.editor.is_some() && !n.attrs.disabled)
                || path.iter().find(|n| n.sheet.cursor != Cursor::Auto).is_some_and(|n| n.sheet.cursor == Cursor::Text)
                    && hears(EventKind::PointerDown)
                    && hears(EventKind::PointerMove)
        })
    }

    fn holds_input(&self) -> Option<NodeId> {
        self.focused().filter(|id| self.read(|s| s.nodes[*id].editor.is_some()))
    }

    fn hold(&self, moves: Option<Moves>) {
        self.edit(|s| {
            s.grips = Some(Grips { moves });
            // The caret is seen while it moves.
            s.caret_since = clock::now();
        });
    }

    /// A finger rests on text: selects the word there, and more of them until [`Tree::grip_dropped`]. What is selected
    /// already stays.
    pub fn finger_rests(&self, p: Point) {
        self.settle();
        let ends = self.edit(Inner::ends).filter(|ends| !ends.is_caret);
        let is_selected = ends.is_some_and(|ends| {
            // Only where both are on the same line can this be said without asking the app.
            let (a, b) = (ends.start.at, ends.end.at);
            (a.y - b.y).abs() < 1.0 && Rect::new(a.x, a.y, b.x - a.x, a.h).contains(p)
        });
        if is_selected {
            return self.hold(None);
        }
        self.press_as(p, Modifiers::NONE, 2, None);
        self.hold(Some(Moves::Words { from: p, has_left: false }));
    }

    /// A finger was lifted at once. Where it wrote a caret or selected something, that can now be moved.
    pub fn finger_tapped(&self, p: Point) {
        let shows = self.is_text_at(p) && self.edit(Inner::ends).is_some_and(|ends| ends.end.is_seen);
        let is_empty = self
            .holds_input()
            .is_some_and(|id| self.read(|s| s.nodes[id].editor.as_ref().is_some_and(|e| e.is_blank())));
        if shows && !is_empty {
            self.hold(None);
        }
    }

    /// What a finger that is put down here takes hold of.
    pub fn grip_at(&self, p: Point) -> Option<Grip> {
        self.read(|s| s.grips)?;
        let near = self.edit(|s| {
            let ends = s.ends()?;
            // A drop hangs below the text, and a finger that rests on the text selects there.
            let least = if s.grip_look == GripLook::Drops { DROP * 1.4 } else { REACH };
            let all = s.grips_at(&ends).into_iter().filter(|(_, at)| p.y > at.y - least);
            let all = all.map(|(grip, at)| (grip, at.distance(p)));
            all.min_by(|a, b| a.1.total_cmp(&b.1))
        });
        near.filter(|(_, away)| *away < REACH).map(|(grip, _)| grip)
    }

    pub fn grip_held(&self, grip: Grip, p: Point) {
        self.settle();
        let Some(ends) = self.edit(Inner::ends) else { return };
        let (own, other) = if grip == Grip::Start { (ends.start, ends.end) } else { (ends.end, ends.start) };
        let place = own.at.center();
        self.hold(Some(Moves::Grip { grip, beside: Point::new(p.x - place.x, p.y - place.y) }));
        if let Some(id) = self.holds_input() {
            if !ends.is_caret && ends.is_forward != (grip == Grip::End) {
                self.edit(|s| s.nodes[id].editor.as_mut().expect("asked above").turn());
            }
        } else if ends.is_caret {
            // Each move puts it there anew.
        } else {
            self.press_as(other.at.center(), Modifiers::NONE, 0, Some(other.text));
            self.pointer_moved(place, Modifiers::NONE);
        }
        self.keep_grips();
    }

    /// The finger that selects a word or holds a grip moves.
    pub fn grip_moved(&self, p: Point) {
        let Some(Grips { moves: Some(moves) }) = self.read(|s| s.grips) else { return };
        match moves {
            Moves::Words { from, has_left } => {
                if has_left || from.distance(p) > SLOP {
                    self.pointer_moved(p, Modifiers::NONE);
                    self.hold(Some(Moves::Words { from, has_left: true }));
                }
            }
            Moves::Grip { grip, beside } => {
                let to = Point::new(p.x - beside.x, p.y - beside.y);
                if let Some(id) = self.holds_input() {
                    self.edit(|s| {
                        let at = s.in_text(id, to);
                        let is_input = s.nodes[id].tag == Tag::Input;
                        let editor = s.nodes[id].editor.as_mut().expect("asked above");
                        // One line has nothing above it.
                        let y = if is_input { editor.size().1 / 2.0 } else { at.y };
                        editor.lead(at.x, y, grip != Grip::Caret);
                        s.show_caret = true;
                    });
                } else if grip == Grip::Caret {
                    self.press_as(to, Modifiers::NONE, 0, self.edit(Inner::ends).map(|ends| ends.end.text));
                    self.release_quietly(to);
                } else {
                    self.pointer_moved(to, Modifiers::NONE);
                }
                self.hold(Some(moves));
            }
        }
    }

    pub fn grip_dropped(&self, p: Point) {
        self.release_quietly(p);
        self.pointer_left();
        self.keep_grips();
        self.edit(|s| {
            if let Some(grips) = &mut s.grips {
                grips.moves = None;
            }
        });
    }

    pub fn gripped(&self) -> Option<Gripped> {
        self.read(|s| s.grips)?;
        let ends = self.edit(Inner::ends)?;
        let (a, b) = (ends.start.seen().or(ends.end.seen())?, ends.end.seen().or(ends.start.seen())?);
        let (x, y) = (a.x.min(b.x), a.y.min(b.y));
        let area = Rect::new(x, y, a.right().max(b.right()) - x, a.bottom().max(b.bottom()) - y);
        self.read(|s| {
            let node = &s.nodes[s.focused?];
            let is_input = node.editor.is_some();
            let hears = node.handlers.iter().any(|h| h.on.kind == EventKind::Commit);
            let writes = if is_input { !node.attrs.read_only } else { hears };
            Some(Gripped { area, copies: !ends.is_caret && !node.attrs.masked, writes })
        })
    }

    /// All of it was selected from a menu for fingers.
    pub fn grip_all(&self) {
        // What the app selects comes with the next picture.
        self.update();
        self.keep_grips();
    }

    pub fn is_gripped(&self) -> bool {
        self.read(|s| s.grips.is_some())
    }

    /// Takes the grips away, as when something is typed.
    pub fn let_go(&self) {
        if self.is_gripped() {
            self.edit(|s| s.grips = None);
        }
    }

    /// The press of a mouse takes them away, and this one was none.
    fn keep_grips(&self) {
        self.edit(|s| s.grips = s.grips.or(Some(Grips::default())));
    }

    fn press_as(&self, p: Point, modifiers: Modifiers, clicks: u32, on: Option<NodeId>) {
        let grips = self.read(|s| s.grips);
        self.press(p, Button::Left, modifiers, false, Some(Aim { clicks, on }));
        self.edit(|s| s.grips = grips);
    }

    /// Without a click: the finger did something else.
    fn release_quietly(&self, p: Point) {
        self.edit(|s| {
            s.pointer.last_press = s.pointer.last_press.map(|(then, at, _)| (then, at, 0));
        });
        self.pointer_released(p, Button::Left, Modifiers::NONE);
        self.edit(|s| s.pointer.last_press = None);
    }
}
