//! A long list of which only the rows near the view are made.
//!
//! Two empty boxes stand for the rows above and below the ones that are made, as high as those were when they were last
//! seen, or as the caller guesses. After each layout the list looks whether other rows are near now, before anything
//! is painted.

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    ops::Range,
    rc::Rc,
};

use earkeep_framework_reactive::untracked;
use earkeep_framework_style::Style;
use earkeep_framework_tree::{Attr, NodeId, PlaceWatch, Tag, Tree};

use crate::{
    Key, Template,
    mount::{Cx, Host, Mounted, patch_keyed},
};

/// What [`repeat_near`](crate::repeat_near) describes.
pub struct Near {
    pub height: f32,
    pub keys: Vec<Key>,
    pub row: Rc<dyn Fn(usize) -> Template>,
}

struct State {
    near: Near,
    /// How far it is from the top of each row to the next, for all of them.
    heights: Vec<f32>,
    /// The same of rows that were made once, also of those that are not in the list now.
    known: HashMap<Key, f32>,
    made: Range<usize>,
    rows: Mounted,
}

pub struct NearList {
    cx: Cx,
    host: Rc<Host>,
    above: NodeId,
    below: NodeId,
    /// How high the two are.
    rooms: Cell<(f32, f32)>,
    /// Between the rows, as of the last layout.
    gap: Cell<f32>,
    state: RefCell<State>,
    watch: RefCell<Option<PlaceWatch>>,
}

/// An empty box for rows that are not made. Without any there is no box, since a `gap` would be around it.
fn set_room(tree: &Tree, id: NodeId, height: f32) {
    let css = if height > 0.0 { format!("height: {height}px; flex-shrink: 0") } else { "display: none".to_owned() };
    tree.set(id, Attr::Styles(vec![Style::parse(&css).expect("valid")]));
}

impl NearList {
    pub fn mount(cx: &Cx, host: &Rc<Host>, near: Near) -> Rc<Self> {
        let room = || {
            let id = cx.tree.create(Tag::Box);
            // It is never what is read.
            cx.tree.set(id, Attr::KeepsPlace(false));
            set_room(&cx.tree, id, 0.0);
            id
        };
        let state = State {
            near: Near { height: near.height, keys: vec![], row: near.row.clone() },
            heights: vec![],
            known: HashMap::new(),
            made: 0..0,
            rows: Mounted::Keyed(vec![]),
        };
        let list = Rc::new(Self {
            cx: cx.clone(),
            host: host.clone(),
            above: room(),
            below: room(),
            rooms: Cell::default(),
            gap: Cell::default(),
            state: RefCell::new(state),
            watch: RefCell::default(),
        });
        list.update(near);
        let weak = Rc::downgrade(&list);
        let look = move || weak.upgrade().is_some_and(|list| untracked(|| list.look()));
        *list.watch.borrow_mut() = Some(cx.tree.watch_places(look));
        list
    }

    /// Shows other items. The rows that are made stay made, wherever they are now.
    pub fn update(&self, near: Near) {
        let made = {
            let state = &mut *self.state.borrow_mut();
            let height = |key: &Key| state.known.get(key).copied().unwrap_or(near.height);
            state.heights = near.keys.iter().map(height).collect();
            let old = state.near.keys.get(state.made.clone()).unwrap_or_default();
            let first = if old.is_empty() {
                0
            } else {
                let places: HashMap<_, _> = near.keys.iter().enumerate().map(|(i, key)| (key, i)).collect();
                let stays = old.iter().enumerate().find_map(|(i, key)| Some(places.get(key)?.saturating_sub(i)));
                stays.unwrap_or(state.made.start)
            };
            // Until there is a layout nobody knows what is seen: as much as fills the window.
            let fill = (self.cx.tree.size().1 / near.height).ceil() as usize + 1;
            let end = (first + old.len().max(fill)).min(near.keys.len());
            let first = first.min(end.saturating_sub(fill));
            state.near = near;
            first..end
        };
        self.make(made.clone());
        // At once, and not only after the next layout: it finds what is read by how far down it is.
        let rooms = self.rooms_around(&made);
        self.set_rooms(rooms);
    }

    fn rooms_around(&self, made: &Range<usize>) -> (f32, f32) {
        let state = self.state.borrow();
        let room = |heights: &[f32]| (heights.iter().sum::<f32>() - self.gap.get()).max(0.0);
        (room(&state.heights[..made.start]), room(&state.heights[made.end..]))
    }

    fn make(&self, made: Range<usize>) {
        let (old, new) = {
            let state = &mut *self.state.borrow_mut();
            state.made = made.clone();
            let new: Vec<_> = made.map(|i| (state.near.keys[i].clone(), (state.near.row)(i))).collect();
            (std::mem::replace(&mut state.rows, Mounted::Keyed(vec![])), new)
        };
        let Mounted::Keyed(old) = old else { unreachable!("rows have keys") };
        let rows = patch_keyed(old, new, &self.cx, &self.host);
        self.state.borrow_mut().rows = rows;
    }

    fn row_places(&self) -> Vec<Option<(f32, f32)>> {
        let state = self.state.borrow();
        let Mounted::Keyed(rows) = &state.rows else { return vec![] };
        let place = |row: &Mounted| {
            let mut ids = Vec::new();
            row.collect(&mut ids);
            let first = self.cx.tree.laid_out(*ids.first()?)?;
            let last = self.cx.tree.laid_out(*ids.last()?)?;
            Some((first.0, last.1))
        };
        rows.iter().map(|(_, row)| place(row)).collect()
    }

    /// Makes the rows that are near now, and says whether it changed anything.
    fn look(&self) -> bool {
        let Some(made) = self.plan() else { return false };
        let rooms = self.rooms_around(&made);
        let has_changed = self.state.borrow().made != made;
        if has_changed {
            self.host.change(|| self.make(made));
        }
        self.set_rooms(rooms) || has_changed
    }

    /// Which rows to make.
    fn plan(&self) -> Option<Range<usize>> {
        let tree = &self.cx.tree;
        let view = tree.view_inside(self.host.id())?;
        self.gap.set(view.gap);
        let places = self.row_places();
        let state = &mut *self.state.borrow_mut();
        let made = state.made.clone();
        for (i, place) in places.iter().enumerate() {
            let Some((top, bottom)) = *place else { continue };
            let next = places.get(i + 1).copied().flatten();
            let height = next.map_or(bottom - top + view.gap, |next| next.0 - top);
            state.heights[made.start + i] = height;
            state.known.insert(state.near.keys[made.start + i].clone(), height);
        }
        let above_top = (made.start > 0).then(|| tree.laid_out(self.above)).flatten().map(|place| place.0);
        let first_top = places.first().copied().flatten().map(|place| place.0);
        let Some(top) = above_top.or(first_top.filter(|_| made.start == 0)) else {
            // The boxes are not there yet, or there is nothing.
            return Some(made);
        };

        // A view more on each side, so that a finger finds rows; those that are further than two may go.
        let high = view.bottom - view.top;
        let within = |margin: f32| {
            let (from, to) = (view.top - margin, view.bottom + margin);
            let (mut y, mut start, mut end) = (top, state.heights.len(), 0);
            for (i, height) in state.heights.iter().enumerate() {
                if y + height > from && start > i {
                    start = i;
                }
                if y >= to {
                    break;
                }
                end = i + 1;
                y += height;
            }
            start.min(end)..end
        };
        let (wanted, kept) = (within(high), within(high * 2.0));
        Some(made.start.clamp(kept.start, wanted.start)..made.end.clamp(wanted.end, kept.end))
    }

    fn set_rooms(&self, rooms: (f32, f32)) -> bool {
        let old = self.rooms.replace(rooms);
        for (id, old, new) in [(self.above, old.0, rooms.0), (self.below, old.1, rooms.1)] {
            if old != new {
                set_room(&self.cx.tree, id, new);
            }
        }
        old != rooms
    }

    pub fn collect(&self, out: &mut Vec<NodeId>) {
        out.push(self.above);
        self.state.borrow().rows.collect(out);
        out.push(self.below);
    }

    pub fn unmount(&self, tree: &Tree, remove: bool) {
        drop(self.watch.take());
        let rows = std::mem::replace(&mut self.state.borrow_mut().rows, Mounted::Empty);
        rows.unmount(tree, remove);
        if remove {
            tree.remove(self.above);
            tree.remove(self.below);
        }
    }
}
