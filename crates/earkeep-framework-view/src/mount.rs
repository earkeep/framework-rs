use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};

use earkeep_framework_container::Store;
use earkeep_framework_lifecycle::Life;
use earkeep_framework_reactive::{Effect, effect, untracked};
use earkeep_framework_tree::{Attr, AttrKind, ElementRef, NodeId, Origin, Tag, Tree};

use crate::{El, Key, Template, View, builder::AttrPart, component, near::NearList, view::MountedView};

/// What a template is mounted with.
#[derive(Clone)]
pub struct Cx {
    pub tree: Tree,
    pub store: Rc<Store>,
    pub life: Life,
    /// The view that is being drawn.
    pub view: &'static str,
}

/// An element whose children come from templates.
pub struct Host {
    tree: Tree,
    id: NodeId,
    children: RefCell<Vec<Mounted>>,
    /// Parts of it are being changed right now; the elements are put in place at the end.
    busy: Cell<u32>,
    stale: Cell<bool>,
}

impl Host {
    fn new(tree: &Tree, id: NodeId) -> Rc<Self> {
        Rc::new(Self {
            tree: tree.clone(),
            id,
            children: RefCell::default(),
            busy: Cell::new(0),
            stale: Cell::new(false),
        })
    }

    pub fn id(&self) -> NodeId {
        self.id
    }

    pub fn change<R>(&self, f: impl FnOnce() -> R) -> R {
        self.busy.set(self.busy.get() + 1);
        let result = f();
        self.busy.set(self.busy.get() - 1);
        self.stale.set(true);
        if self.busy.get() == 0 && self.stale.take() && self.tree.exists(self.id) {
            let mut ids = Vec::new();
            self.children.borrow().iter().for_each(|c| c.collect(&mut ids));
            self.tree.set_children(self.id, ids);
        }
        result
    }
}

pub enum Mounted {
    Empty,
    Text(NodeId),
    Element(Box<Element>),
    Fragment(Vec<Mounted>),
    Dynamic(Rc<Part>),
    Keyed(Vec<(Key, Mounted)>),
    Near(Rc<NearList>),
    View(Box<dyn MountedView>),
}

pub struct Element {
    tag: Tag,
    id: NodeId,
    host: Rc<Host>,
    kinds: Vec<AttrKind>,
    effects: Vec<Effect>,
    reference: Option<ElementRef>,
}

/// A hole: what it drew last, and the effect that draws it again.
pub struct Part {
    cx: Cx,
    host: Rc<Host>,
    slot: RefCell<Mounted>,
    effect: RefCell<Option<Effect>>,
}

impl Part {
    pub fn mount(cx: &Cx, host: &Rc<Host>, f: Rc<dyn Fn() -> Template>) -> Rc<Self> {
        let part = Rc::new(Self {
            cx: cx.clone(),
            host: host.clone(),
            slot: RefCell::new(Mounted::Empty),
            effect: RefCell::new(None),
        });
        part.run(f);
        part
    }

    fn run(self: &Rc<Self>, f: Rc<dyn Fn() -> Template>) {
        // First the old one: it must not run again with what it captured.
        drop(self.effect.take());
        let weak = Rc::downgrade(self);
        let made = effect(move || {
            let template = f();
            let Some(part) = weak.upgrade() else { return };
            untracked(|| part.host.change(|| part.patch(template)));
        });
        *self.effect.borrow_mut() = Some(made);
    }

    fn patch(&self, template: Template) {
        let old = self.slot.replace(Mounted::Empty);
        let new = old.patch(template, &self.cx, &self.host);
        *self.slot.borrow_mut() = new;
    }
}

impl Mounted {
    fn new(template: Template, cx: &Cx, host: &Rc<Host>) -> Self {
        match template {
            Template::Empty => Mounted::Empty,
            Template::Text(text) => Mounted::Text(cx.tree.create_chars(&text)),
            Template::Element(el) => {
                let id = cx.tree.create(el.tag);
                let mut element = Element {
                    tag: el.tag,
                    id,
                    host: Host::new(&cx.tree, id),
                    kinds: vec![],
                    effects: vec![],
                    reference: None,
                };
                element.apply(*el, cx);
                Mounted::Element(Box::new(element))
            }
            Template::Fragment(parts) => {
                Mounted::Fragment(parts.into_iter().map(|p| Mounted::new(p, cx, host)).collect())
            }
            Template::Dynamic(f) => Mounted::Dynamic(Part::mount(cx, host, f)),
            Template::Keyed(items) => patch_keyed(vec![], items, cx, host),
            Template::Near(near) => Mounted::Near(NearList::mount(cx, host, near)),
            Template::View(view) => Mounted::View(view.mount(cx, host)),
        }
    }

    /// Turns this into what `template` says, keeping what is alike.
    fn patch(self, template: Template, cx: &Cx, host: &Rc<Host>) -> Self {
        match (self, template) {
            (Mounted::Empty, Template::Empty) => Mounted::Empty,
            (Mounted::Text(id), Template::Text(text)) => {
                cx.tree.set_chars(id, &text);
                Mounted::Text(id)
            }
            (Mounted::Element(mut old), Template::Element(el)) if old.tag == el.tag => {
                old.apply(*el, cx);
                Mounted::Element(old)
            }
            (Mounted::Fragment(old), Template::Fragment(new)) => Mounted::Fragment(patch_list(old, new, cx, host)),
            (Mounted::Dynamic(part), Template::Dynamic(f)) => {
                part.run(f);
                Mounted::Dynamic(part)
            }
            (Mounted::Keyed(old), Template::Keyed(new)) => patch_keyed(old, new, cx, host),
            (Mounted::Near(list), Template::Near(near)) => {
                list.update(near);
                Mounted::Near(list)
            }
            (Mounted::View(old), Template::View(new)) if old.type_id() == new.type_id() => {
                old.update(new);
                Mounted::View(old)
            }
            (old, new) => {
                old.unmount(&cx.tree, true);
                Mounted::new(new, cx, host)
            }
        }
    }

    pub fn collect(&self, out: &mut Vec<NodeId>) {
        match self {
            Mounted::Empty => {}
            Mounted::Text(id) => out.push(*id),
            Mounted::Element(element) => out.push(element.id),
            Mounted::Fragment(parts) => parts.iter().for_each(|p| p.collect(out)),
            Mounted::Dynamic(part) => part.slot.borrow().collect(out),
            Mounted::Keyed(items) => items.iter().for_each(|(_, item)| item.collect(out)),
            Mounted::Near(list) => list.collect(out),
            Mounted::View(view) => view.content().slot.borrow().collect(out),
        }
    }

    /// `remove` is false for what goes away with an element around it.
    pub fn unmount(self, tree: &Tree, remove: bool) {
        match self {
            Mounted::Empty => {}
            Mounted::Text(id) => {
                if remove {
                    tree.remove(id);
                }
            }
            Mounted::Element(mut element) => {
                element.effects.clear();
                if let Some(reference) = &element.reference {
                    reference.unset(element.id);
                }
                element.host.children.take().into_iter().for_each(|c| c.unmount(tree, false));
                if remove {
                    tree.remove(element.id);
                }
            }
            Mounted::Fragment(parts) => parts.into_iter().for_each(|p| p.unmount(tree, remove)),
            Mounted::Dynamic(part) => part.unmount(tree, remove),
            Mounted::Keyed(items) => items.into_iter().for_each(|(_, item)| item.unmount(tree, remove)),
            Mounted::Near(list) => list.unmount(tree, remove),
            Mounted::View(view) => {
                view.content().unmount(tree, remove);
                untracked(|| view.end());
            }
        }
    }
}

impl Part {
    fn unmount(&self, tree: &Tree, remove: bool) {
        drop(self.effect.take());
        self.slot.replace(Mounted::Empty).unmount(tree, remove);
    }
}

impl Element {
    fn apply(&mut self, el: El, cx: &Cx) {
        cx.tree.set_origin(self.id, Origin { view: cx.view, place: el.place });
        let (tree, id) = (&cx.tree, self.id);
        self.effects.clear();
        let kinds: Vec<_> = el.attrs.iter().map(|(kind, _)| *kind).collect();
        for gone in self.kinds.iter().filter(|k| !kinds.contains(k)) {
            tree.reset(id, *gone);
        }
        self.kinds = kinds;
        for (_, part) in el.attrs {
            match part {
                AttrPart::Fixed(attr) => tree.set(id, attr),
                AttrPart::Live(f) => {
                    let tree = tree.clone();
                    self.effects.push(effect(move || {
                        let attr: Attr = f();
                        untracked(|| tree.set(id, attr));
                    }));
                }
            }
        }
        tree.set_handlers(id, el.handlers);
        if let Some(old) = self.reference.take() {
            old.unset(id);
        }
        if let Some(new) = &el.reference {
            new.set(tree, id);
        }
        self.reference = el.reference;
        let host = self.host.clone();
        host.change(|| {
            let old = host.children.take();
            *host.children.borrow_mut() = patch_list(old, el.children, cx, &host);
        });
    }
}

fn patch_list(old: Vec<Mounted>, new: Vec<Template>, cx: &Cx, host: &Rc<Host>) -> Vec<Mounted> {
    let mut old = old.into_iter();
    let patched: Vec<_> = new
        .into_iter()
        .map(|template| match old.next() {
            Some(old) => old.patch(template, cx, host),
            None => Mounted::new(template, cx, host),
        })
        .collect();
    old.for_each(|gone| gone.unmount(&cx.tree, true));
    patched
}

pub fn patch_keyed(old: Vec<(Key, Mounted)>, new: Vec<(Key, Template)>, cx: &Cx, host: &Rc<Host>) -> Mounted {
    let mut kept: HashMap<Key, Mounted> = old.into_iter().collect();
    let mut seen = std::collections::HashSet::new();
    let mut work = Vec::new();
    for (key, template) in new {
        assert!(seen.insert(key.clone()), "two items of a `repeat` have the same key; each needs its own");
        let mounted = kept.remove(&key);
        work.push((key, mounted, template));
    }
    // What is gone ends before anything new starts.
    kept.into_values().for_each(|gone| gone.unmount(&cx.tree, true));
    let draw = |(key, mounted, template): (Key, Option<Mounted>, Template)| {
        let mounted = match mounted {
            Some(old) => old.patch(template, cx, host),
            None => Mounted::new(template, cx, host),
        };
        (key, mounted)
    };
    Mounted::Keyed(work.into_iter().map(draw).collect())
}

/// A view on the page. Dropping it takes it off again.
pub struct Root {
    host: Rc<Host>,
    life: Life,
}

/// Draws the view `V` into the window of `tree`, with the services of `store`.
pub fn mount<V: View>(tree: &Tree, store: &Rc<Store>, props: V::Props) -> Root {
    Root::new(tree, store, component::<V>(props))
}

impl Root {
    pub fn new(tree: &Tree, store: &Rc<Store>, template: Template) -> Self {
        let life = store.life().child();
        let cx = Cx { tree: tree.clone(), store: store.clone(), life: life.clone(), view: "" };
        let host = Host::new(tree, tree.root());
        untracked(|| {
            host.change(|| {
                let mounted = Mounted::new(template, &cx, &host);
                host.children.borrow_mut().push(mounted);
            });
        });
        Self { host, life }
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        // A test that failed leaves its page to the end of the thread.
        if !earkeep_framework_reactive::is_alive() {
            return;
        }
        let tree = self.host.tree.clone();
        self.host.children.take().into_iter().for_each(|c| c.unmount(&tree, true));
        tree.erase_leaving();
        self.life.end();
    }
}
