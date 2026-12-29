use earkeep_framework_lifecycle::clock;
use earkeep_framework_scene::Rect;
use earkeep_framework_style::State;

use crate::{Event, EventKind, NodeId, Tag, Tree, event::dispatch, tree::Inner};

impl Inner {
    /// The topmost layer that keeps focus inside.
    pub fn modal(&self) -> Option<NodeId> {
        self.stacked_layers().into_iter().rev().find(|l| self.nodes[*l].attrs.modal)
    }

    /// The focused element and all that it is in. Said anew after each change of the focus.
    pub fn mark_focus_within(&mut self) {
        let now = self.focused.map(|id| self.path(id)).unwrap_or_default();
        let before = std::mem::replace(&mut self.focus_within, now.clone());
        for id in before.into_iter().filter(|id| !now.contains(id)) {
            self.set_state(id, State::FocusWithin, false);
        }
        for id in now {
            self.set_state(id, State::FocusWithin, true);
        }
    }

    fn collect_focusable(&self, id: NodeId, out: &mut Vec<NodeId>) {
        let node = &self.nodes[id];
        if node.gone || node.styled && node.taffy.display == taffy::Display::None {
            return;
        }
        if node.can_focus() && !self.is_hidden(id) {
            out.push(id);
        }
        node.children.iter().for_each(|c| self.collect_focusable(*c, out));
    }
    pub fn focusable(&self) -> Vec<NodeId> {
        let mut out = Vec::new();
        self.collect_focusable(self.modal().unwrap_or(self.root), &mut out);
        out
    }
}

impl Tree {
    pub fn focused(&self) -> Option<NodeId> {
        self.read(|s| s.focused)
    }

    /// Moves focus to an element, or away from all of them.
    pub fn focus(&self, id: Option<NodeId>) {
        let id = id.filter(|id| self.read(|s| s.nodes.get(*id).is_some_and(|n| n.can_focus())));
        if self.focused() == id {
            return;
        }
        self.let_go();
        // A word that is still being composed was written here, and not where the focus goes.
        self.settle();
        let old = self.focused();
        if old == id {
            return;
        }
        if let Some(old) = old {
            let changed = self.edit(|s| {
                s.focused = None;
                s.set_state(old, State::Focus, false);
                s.set_state(old, State::FocusVisible, false);
                s.mark_focus_within();
                s.nodes[old].editor.as_ref().is_some_and(|e| e.text() != s.value_at_focus)
            });
            if changed {
                dispatch(self, &Event::new(self, EventKind::Change, old));
            }
            dispatch(self, &Event::new(self, EventKind::Blur, old));
        }
        let Some(id) = id.filter(|id| self.exists(*id)) else { return };
        self.edit(|s| {
            s.focused = Some(id);
            s.caret_since = clock::now();
            s.set_state(id, State::Focus, true);
            let types = s.nodes[id].editor.is_some();
            let visible = s.by_keyboard || types;
            s.set_state(id, State::FocusVisible, visible);
            s.mark_focus_within();
            s.value_at_focus = s.nodes[id].editor.as_ref().map(|e| e.text()).unwrap_or_default();
            s.show_caret = types || s.shown_caret().is_some();
        });
        dispatch(self, &Event::new(self, EventKind::Focus, id));
    }

    /// What Tab does.
    pub fn focus_next(&self, backwards: bool) {
        let (list, focused) = self.read(|s| (s.focusable(), s.focused));
        if list.is_empty() {
            return;
        }
        let at = focused.and_then(|f| list.iter().position(|id| *id == f));
        let next = match (at, backwards) {
            (None, false) => 0,
            (None, true) => list.len() - 1,
            (Some(i), false) => (i + 1) % list.len(),
            (Some(i), true) => (i + list.len() - 1) % list.len(),
        };
        self.edit(|s| s.by_keyboard = true);
        self.focus(Some(list[next]));
        self.edit(|s| {
            if let Some(editor) = &mut s.nodes[list[next]].editor {
                editor.select_all();
            }
            s.scroll_into_view(list[next], crate::Spot::Nearest);
        });
    }

    /// Moves focus into a dialog that has just opened, and to elements with `autofocus`.
    pub(crate) fn open_layers(&self) {
        let (opened, wanted) = {
            let mut s = self.0.state.borrow_mut();
            let modals: Vec<_> = s.stacked_layers().into_iter().filter(|l| s.nodes[*l].attrs.modal).collect();
            let known = |s: &Inner, l: &NodeId| s.before_layer.iter().any(|(k, _)| k == l);
            let new: Vec<_> = modals.into_iter().filter(|l| !known(&s, l)).collect();
            for layer in &new {
                let before = s.focused;
                s.before_layer.push((*layer, before));
            }
            (!new.is_empty(), s.focus_next_frame.take())
        };
        if let Some(id) = wanted.filter(|id| self.exists(*id)) {
            self.focus(Some(id));
        } else if opened {
            self.focus(self.read(|s| s.focusable().first().copied()));
        }
    }

    /// Where the caret of the focused input is, for the window of an input method.
    pub fn caret_area(&self) -> Option<Rect> {
        self.0.state.borrow_mut().caret_rect()
    }

    pub fn is_modal_open(&self) -> bool {
        self.read(|s| s.modal().is_some())
    }

    pub(crate) fn top_layer(&self) -> Option<NodeId> {
        self.read(|s| s.stacked_layers().into_iter().rev().find(|l| s.nodes[*l].tag == Tag::Layer))
    }
}
