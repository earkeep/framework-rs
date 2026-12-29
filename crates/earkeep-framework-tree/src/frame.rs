use std::time::Duration;

use earkeep_framework_lifecycle::clock;
use earkeep_framework_scene::{Affine, Clip, Point, Rect, Scene};
use earkeep_framework_style::{ContainerType, Overflow, PointerEvents, WillChange};

use crate::{
    Event, EventKind, NodeId, Tag, Tree,
    event::dispatch,
    node::{Node, Placed},
    tree::Inner,
};

/// When the picture changes next if nothing else happens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Next {
    /// Not by itself.
    Idle,
    /// An animation is running: draw again for the display's next refresh.
    Now,
    /// At this time of [`clock::now`], as for a blinking caret.
    At(Duration),
}

impl Next {
    pub(crate) fn sooner(self, other: Next) -> Next {
        match (self, other) {
            (Next::Now, _) | (_, Next::Now) => Next::Now,
            (Next::At(a), Next::At(b)) => Next::At(a.min(b)),
            (Next::Idle, next) | (next, Next::Idle) => next,
        }
    }
}

pub struct Frame {
    pub scene: Scene,
    pub next: Next,
}

pub(crate) const BLINK: f64 = 0.53;

impl Tree {
    /// Brings everything up to date and paints it.
    pub fn frame(&self) -> Frame {
        self.frame_started();
        self.open_layers();
        let now = clock::now();
        let seconds = now.as_secs_f64();
        self.lay_out(seconds);
        let scene = self.0.state.borrow_mut().paint(seconds);
        self.tell_resized();
        self.tell_ended();
        // What is under the pointer may be something else now, without the pointer moving.
        self.refresh_hover();
        let next = self.read(|s| {
            let next = s.embedded_next.iter().copied().fold(s.next_move(seconds), Next::sooner);
            let blinks = s.focused.is_some_and(|id| s.nodes[id].editor.is_some()) || s.shown_caret().is_some();
            if !blinks {
                return next;
            }
            let since = (now - s.caret_since.min(now)).as_secs_f64();
            next.sooner(Next::At(s.caret_since + Duration::from_secs_f64(((since / BLINK).floor() + 1.0) * BLINK)))
        });
        Frame { scene, next: if self.needs_frame() { Next::Now } else { next } }
    }

    fn tell_resized(&self) {
        let resized: Vec<_> = {
            let inner = &mut *self.0.state.borrow_mut();
            let nodes = &mut inner.nodes;
            let changed = |id: &NodeId| {
                let node = &mut nodes[*id];
                let size = Some((node.placed.rect.w, node.placed.rect.h));
                node.placed.visible && std::mem::replace(&mut node.size_was, size) != size
            };
            inner.resize_listeners.iter().copied().filter(changed).collect()
        };
        for id in resized.into_iter().filter(|id| self.exists(*id)) {
            dispatch(self, &Event::new(self, EventKind::Resize, id));
        }
    }

    /// Brings styles and layout up to date without painting, for code that needs [`Tree::bounds`].
    pub fn update(&self) {
        self.lay_out(clock::now().as_secs_f64());
    }

    fn lay_out(&self, now: f64) {
        self.0.state.borrow_mut().update(now);
        // New rows may be lower than thought, so that there is room for more. The rest comes with the next frame.
        for _ in 0..6 {
            if !self.ask_watches() {
                break;
            }
            self.0.state.borrow_mut().update(now);
        }
    }
}

impl Inner {
    fn update(&mut self, now: f64) {
        // Again when `@container` conditions have another answer in the new layout. CSS forbids
        // the styles that could make this go on forever; here it ends after a few rounds.
        for _ in 0..4 {
            self.restyle_dirty(now);
            self.measure_ends();
            self.tick(now);
            // Spans follow the font of their text.
            self.restyle_dirty(now);
            if self.reflow {
                self.run_layout();
            }
            self.place_all();
            if !self.containers_changed() {
                break;
            }
            self.check_containers();
        }
        if std::mem::take(&mut self.show_caret) && self.scroll_to_caret() {
            self.place_all();
        }
    }

    fn containers_changed(&mut self) -> bool {
        let mut changed = false;
        for node in self.nodes.values_mut().filter(|n| n.sheet.container_type != ContainerType::Normal) {
            let r = node.content_rect();
            changed |= std::mem::replace(&mut node.container_was, (r.w, r.h)) != (r.w, r.h);
        }
        changed
    }

    fn place_all(&mut self) {
        let window = Rect::new(0.0, 0.0, self.size.0, self.size.1);
        let top = Placed { clip: Clip::new(window), visible: true, ..Placed::default() };
        self.place(self.root, Point::default(), Clip::new(window), &top);
        for layer in self.layers.clone() {
            let around = self.nodes[layer].parent.map(|p| &self.nodes[p].placed);
            let (visible, hidden) = around.map_or((true, false), |p| (p.visible, p.hidden));
            self.place(layer, Point::default(), Clip::new(window), &Placed { visible, hidden, ..top.clone() });
        }
    }

    /// `origin` is where the box that positions the element starts, not yet on whole pixels:
    /// rounding as late as here keeps errors from adding up.
    fn place(&mut self, id: NodeId, origin: Point, clip: Clip, parent: &Placed) {
        let (scale, window) = (self.scale, self.size);
        let node = &mut self.nodes[id];
        let at = node.layout.location;
        let origin = Point::new(origin.x + at.x, origin.y + at.y);
        let exact = Rect::new(origin.x, origin.y, node.layout.size.width, node.layout.size.height);
        let rect = exact.snap(scale);
        let look = node.shown().clone();
        let shown = parent.visible && node.taffy.display != taffy::Display::None;
        let mut placed = Placed {
            rect,
            transform: parent.transform,
            clip,
            opacity: parent.opacity * look.opacity,
            visible: shown,
            hidden: look.hidden.unwrap_or(parent.hidden),
            moving: parent.moving || node.sheet.will_change == WillChange::Transform,
        };
        if let Some(own) = look.transform(rect) {
            placed.transform = placed.transform.then_inner(&own);
        }
        node.placed = placed.clone();
        if !shown {
            for child in node.children.clone() {
                if self.nodes[child].tag != Tag::Layer {
                    self.place(child, origin, clip, &placed);
                }
            }
            return;
        }

        if node.editor.is_some() {
            let insets = node.insets();
            let width = (exact.w - insets[1] - insets[3]).max(0.0);
            let (w, h) = self.fit_editor(id, width);
            let node = &mut self.nodes[id];
            // Room for the caret behind the last letter.
            let w = if node.tag == Tag::Input { w + 2.0 } else { 0.0 };
            node.content = (
                w + node.layout.padding.left + node.layout.padding.right,
                h + node.layout.padding.top + node.layout.padding.bottom,
            );
        } else {
            let borders = node.borders();
            let inner = exact.inset(borders);
            node.content = (inner.w + node.layout.scroll_width(), inner.h + node.layout.scroll_height());
        }
        let moved = self.moved_since_seen(id);
        let node = &mut self.nodes[id];
        // Moved by a whole number of pixels, so that text does not shimmer.
        let whole = |v: f32| (v * scale).round() / scale;
        let start = |node: &Node| whole(origin.y - node.scroll.y - node.off_pixels) + node.off_pixels;
        if moved != 0.0 {
            // From where it is drawn, not from how far it scrolled: that may be a part of a pixel further.
            let start = if node.scroll == Point::default() { origin.y } else { start(node) } - moved;
            node.scroll.y = origin.y - start;
            node.off_pixels = start - whole(start);
        }
        let limit = node.scroll_limit();
        node.scroll = Point::new(node.scroll.x.clamp(0.0, limit.x), node.scroll.y.clamp(0.0, limit.y));
        self.look_at_seen(id);
        let node = &mut self.nodes[id];

        let inner = rect.inset(node.borders());
        let mut inside = clip;
        let (cut_x, cut_y) = (node.sheet.overflow_x != Overflow::Visible, node.sheet.overflow_y != Overflow::Visible);
        if cut_x || cut_y {
            let mut own = inner;
            let far = window.0.max(window.1) * 4.0;
            if !cut_x {
                (own.x, own.w) = (own.x - far, own.w + far * 2.0);
            }
            if !cut_y {
                (own.y, own.h) = (own.y - far, own.h + far * 2.0);
            }
            let corners = look.corners(rect);
            let widths = node.borders();
            let radii = std::array::from_fn(|i| (corners[i] - widths[i].max(widths[(i + 3) % 4])).max(0.0));
            let own = Clip { rect: own, radii: if cut_x && cut_y { radii } else { [0.0; 4] } };
            inside = clip.and(own.through(&placed.transform));
        }
        node.inside = inside;

        let from = Point::new(whole(origin.x - node.scroll.x), start(node));
        let from = if node.scroll == Point::default() { origin } else { from };
        let (boxes, hoisted) = (node.boxes.clone(), node.hoisted.clone());
        for child in boxes {
            if !self.nodes[child].taffy.position.is_out_of_flow()
                || self.nodes[child].taffy.display == taffy::Display::None
            {
                self.place(child, from, inside, &placed);
            }
        }
        for child in hoisted {
            if !self.nodes.contains_key(child) {
                continue;
            }
            // Positioned by this element, but it fades and moves with the one it is in.
            let around = self.nodes[child].parent.map_or(placed.clone(), |p| self.nodes[p].placed.clone());
            self.place(child, from, inside, &around);
        }
    }

    /// How much further down the first is that was seen in a box that keeps its place, and is still there.
    fn moved_since_seen(&self, id: NodeId) -> f32 {
        let place = |of: NodeId| {
            let (mut at, mut y) = (of, 0.0);
            while at != id {
                let node = self.nodes.get(at)?;
                if node.taffy.display == taffy::Display::None {
                    return None;
                }
                y += node.layout.location.y;
                at = node.parent?;
            }
            Some(y)
        };
        self.nodes[id].seen.iter().find_map(|(of, was)| Some(place(*of)? - was)).unwrap_or(0.0)
    }

    fn look_at_seen(&mut self, id: NodeId) {
        let node = &self.nodes[id];
        if node.attrs.keeps_place != Some(true) {
            if !node.seen.is_empty() {
                self.nodes[id].seen.clear();
            }
            return;
        }
        let [top, _, bottom, _] = node.borders();
        let view = node.scroll.y + top..node.scroll.y + node.layout.size.height - bottom;
        let mut seen = std::mem::take(&mut self.nodes[id].seen);
        seen.clear();
        let mut around = vec![];
        self.find_seen(id, 0.0, &view, &mut seen, &mut around);
        // Boxes that are cut off only count when nothing of what is seen is left.
        seen.append(&mut around);
        self.nodes[id].seen = seen;
    }

    /// `around` gets the boxes that are cut off, for what is seen in them.
    fn find_seen(
        &self,
        id: NodeId,
        top: f32,
        view: &std::ops::Range<f32>,
        seen: &mut Vec<(NodeId, f32)>,
        around: &mut Vec<(NodeId, f32)>,
    ) {
        for &child in &self.nodes[id].boxes {
            let node = &self.nodes[child];
            let y = top + node.layout.location.y;
            let is_seen = node.layout.size.height > 0.0 && y < view.end && y + node.layout.size.height > view.start;
            let is_hidden = node.taffy.display == taffy::Display::None || node.taffy.position.is_out_of_flow();
            if !is_seen || is_hidden || node.gone || node.attrs.keeps_place == Some(false) {
                continue;
            }
            // Of what is cut off, what is in it counts, as in browsers: something may come above that as well.
            let before = seen.len();
            if y < view.start || y + node.layout.size.height > view.end {
                self.find_seen(child, y, view, seen, around);
            }
            if seen.len() > before { around.push((child, y)) } else { seen.push((child, y)) }
        }
    }

    /// What to paint in an element, back to front.
    pub fn stacked(&self, id: NodeId) -> Vec<NodeId> {
        let node = &self.nodes[id];
        let mut list: Vec<_> = node.boxes.iter().copied().filter(|c| self.nodes[*c].tag != Tag::Layer).collect();
        let level = |id: &NodeId| {
            let child: &Node = &self.nodes[*id];
            (child.sheet.z_index, child.taffy.position != taffy::Position::Static)
        };
        if list.windows(2).any(|pair| level(&pair[0]) > level(&pair[1])) {
            list.sort_by_key(level);
        }
        list
    }

    /// Layers from the lowest to the highest: later ones above earlier ones, and one inside
    /// another always above it. A `z-index` goes before all that.
    pub fn stacked_layers(&self) -> Vec<NodeId> {
        let mut layers = self.painted_layers();
        layers.retain(|l| !self.nodes[*l].gone);
        layers
    }
    /// With those that are leaving.
    pub fn painted_layers(&self) -> Vec<NodeId> {
        let depth = |id: &NodeId| self.path(*id).iter().filter(|p| self.nodes[**p].tag == Tag::Layer).count();
        let mut layers = self.layers.clone();
        layers.retain(|l| self.nodes[*l].parent.is_some());
        layers.sort_by_key(|l| (self.nodes[*l].sheet.z_index, depth(l)));
        layers
    }

    pub fn hit(&self, p: Point) -> Option<NodeId> {
        for layer in self.stacked_layers().into_iter().rev() {
            if let Some(hit) = self.hit_in(layer, p) {
                return Some(hit);
            }
        }
        self.hit_in(self.root, p)
    }

    fn hit_in(&self, id: NodeId, p: Point) -> Option<NodeId> {
        let node = &self.nodes[id];
        if node.gone || !node.placed.visible {
            return None;
        }
        if node.inside.rect.contains(p)
            && let Some(hit) = self.stacked(id).into_iter().rev().find_map(|c| self.hit_in(c, p))
        {
            return Some(hit);
        }
        // An open layer without content under the pointer lets it through, unless it is modal
        // or wants to know.
        let through = node.tag == Tag::Layer && !node.attrs.modal && node.handlers.is_empty();
        let off = node.sheet.pointer_events == PointerEvents::None || self.is_hidden(id);
        if through || off || !node.placed.clip.rect.contains(p) {
            return None;
        }
        let local =
            if node.placed.transform == Affine::IDENTITY { p } else { node.placed.transform.inverse()?.apply(p) };
        if !node.placed.rect.contains(local) {
            return None;
        }
        // Text is not an element: the hit is on what it is in.
        if node.tag == Tag::Chars { node.parent } else { Some(id) }
    }

    /// Returns whether it scrolled.
    fn scroll_to_caret(&mut self) -> bool {
        if let Some((id, offset)) = self.shown_caret() {
            let rect = self.in_paragraph(id, |p, at, _| {
                let r = p.caret(offset);
                Rect::new(r.x + at.x, r.y + at.y, r.w, r.h)
            });
            // With some of what is around it.
            return rect.is_some_and(|r| self.show_rect(id, r.grow(r.h / 2.0), crate::Spot::Nearest));
        }
        let Some(id) = self.focused else { return false };
        let node = &mut self.nodes[id];
        let content = node.content_rect();
        let Some(caret) = node.editor.as_mut().and_then(|e| e.caret()) else { return false };
        let old = node.scroll;
        let nudge = |scroll: f32, start: f32, end: f32, room: f32| {
            if start < scroll {
                start
            } else if end > scroll + room {
                end - room
            } else {
                scroll
            }
        };
        node.scroll.x = nudge(old.x, caret.x, caret.right(), content.w);
        node.scroll.y = nudge(old.y, caret.y, caret.bottom(), content.h);
        old != node.scroll
    }
}
