use std::path::Path;

use earkeep_framework::prelude::*;

use crate::{
    basket::{Basket, BasketStub, BasketViewModel, BasketVm, lines},
    disk::{Disk, FakeDisk, Volume, made_up, made_up_places},
    list::{PartList, PartsStub, PartsViewModel, PartsVm},
    map::Map,
    model::{DiskModel, Outcome, State, partly},
    removal::How,
    start::{Start, StartStub, StartViewModel, StartVm},
    top::{Counted, Top, TopStub, TopViewModel, TopVm, way},
    tree::{Found, Id, ROOT, Taken, Tree},
};

container! {
    pub DiskAppContainer {
        needs: [dyn Disk],
        provides: [
            DiskModel, StartVm => dyn StartViewModel, TopVm => dyn TopViewModel, PartsVm => dyn PartsViewModel,
            BasketVm => dyn BasketViewModel,
        ],
    }
}

/// What the app gets from outside.
#[derive(Boundary)]
pub struct Outside {
    pub disk: Rc<dyn Disk>,
}

container! {
    /// The same for stories and tests.
    pub TestOutside { provides: [FakeDisk => dyn Disk] }
}

#[derive(Default)]
pub struct DiskApp;

#[view(container = DiskAppContainer)]
impl View for DiskApp {
    type Vm = ();

    fn render(self: Rc<Self>, _: Rc<()>) -> Template {
        template! { <Page /> }
    }
}

/// All of the window. The app only adds what it needs, so stories can show it in any state.
#[derive(Default)]
pub struct Page;

#[view(needs(dyn StartViewModel, dyn PartsViewModel, dyn BasketViewModel))]
impl View for Page {
    type Vm = dyn TopViewModel;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        template! {
            <box style={SHELL} on:keydown$window={|e| if &*e.key.key == "Backspace" { vm.up() }}>
                {if vm.has_place() {
                    template! {
                        <Top />
                        <box style={BODY}>
                            <PartList />
                            <Map />
                        </box>
                        <Basket />
                    }
                } else {
                    template! { <Start /> }
                }}
            </box>
        }
    }
}

const SHELL: Style = css! { display: flex; flex-direction: column; height: 100%; };
const BODY: Style = css! {
    flex: 1; min-height: 0; display: grid; grid-template-columns: 320px minmax(0, 1fr); grid-template-rows: minmax(0, 1fr);
    @media (max-width: 640px) {
        grid-template-columns: minmax(0, 1fr); grid-template-rows: minmax(0, 2fr) minmax(0, 3fr);
    }
};

stories! {
    title: "Screens/Disk",
    rows: {
        "Choosing what to scan": [nothing_chosen],
        "Looking around": [whole_app, in_a_folder, in_an_empty_folder, almost_full],
        "Scanning": [scan_has_just_started, scanning],
        "Removing": [some_selected, in_a_selected_folder, asks_before_it_removes, removing, removed_but_for_one],
    },
}

const GB: u64 = 1_000_000_000;

/// The app over the made-up disk, in a state that one would have to wait or click for.
struct Screen {
    tree: Tree,
    here: Id,
    top: TopStub,
    selected: Vec<Id>,
    /// In the question.
    unfolded: Vec<Id>,
    basket: BasketStub,
}
impl Screen {
    /// A whole scan, looked at from `here`.
    fn at(here: &[&str]) -> Self {
        let mut tree = Tree::new("Home");
        made_up(&mut tree);
        let here = find(&tree, here);
        Self { tree, here, top: TopStub::default(), selected: vec![], unfolded: vec![], basket: BasketStub::default() }
            .state(State::Done { seconds: 14.2 })
    }
    fn state(self, state: State) -> Self {
        self.top.state.set(state);
        self.basket.state.set(state);
        self
    }
    fn select(mut self, paths: &[&[&str]]) -> Self {
        self.selected = paths.iter().map(|path| find(&self.tree, path)).collect();
        self
    }
    fn story(self) -> Story<Page> {
        let Self { tree, here, top, selected, unfolded, basket } = self;
        let last = tree.path(tree.last()).to_string_lossy().into_owned();
        top.has_place.set(true);
        if top.volume.get().is_none() {
            top.volume.set(Some(Volume { total: 500 * GB, available: 180 * GB }));
        }
        top.counted.set(Counted { size: tree.size(ROOT), files: tree.files(ROOT), closed: tree.closed, last });
        top.way.set(way(Path::new("/home/sam"), &tree, here));
        basket.count.set(selected.len());
        basket.lines.set(lines(&tree, &selected, &unfolded));
        basket.taken.set(selected.iter().fold(Taken::default(), |mut all, id| {
            all += tree.taken(*id);
            all
        }));
        basket.has_trash.set(true);
        let is_scanning = top.state.get() == State::Scanning;
        let is_covered = tree.way(here).iter().any(|id| selected.contains(id));
        let (parts, partly, basket) = (tree.parts(here, 100), partly(&tree, here, &selected), Rc::new(basket));
        let above = tree.way(here).iter().rev().nth(1).map(|id| tree.name(*id));
        Story::of(top)
            .nested::<PartList, _>(move |_| PartsStub {
                parts: parts.clone().into(),
                is_scanning: is_scanning.into(),
                selected: selected.clone().into(),
                is_covered: is_covered.into(),
                partly: partly.clone().into(),
                above: above.clone().into(),
                ..Default::default()
            })
            .nested::<Basket, _>(move |_| BasketStub {
                count: basket.count.get().into(),
                lines: basket.lines.get().into(),
                taken: basket.taken.get().into(),
                state: basket.state.get().into(),
                has_trash: basket.has_trash.get().into(),
                is_asking: basket.is_asking.get().into(),
                outcome: basket.outcome.get().into(),
                ..Default::default()
            })
            .size(980.0, 640.0)
            .without_titlebar()
    }
}
fn find(tree: &Tree, path: &[&str]) -> Id {
    path.iter().fold(ROOT, |at, name| {
        let parts = tree.parts(at, usize::MAX);
        parts.iter().find(|p| p.name == *name).and_then(|p| p.id).expect("it is on the made-up disk")
    })
}

#[story]
pub fn whole_app() -> Story<DiskApp> {
    Story::real::<TestOutside>().size(980.0, 640.0).without_titlebar()
}
#[story]
fn nothing_chosen() -> Story<Page> {
    Story::of(TopStub::default())
        .nested::<Start, _>(|_| StartStub { places: made_up_places().into(), ..Default::default() })
        .size(980.0, 640.0)
        .without_titlebar()
}
#[story]
fn scan_has_just_started() -> Story<Page> {
    let mut screen = Screen::at(&[]).state(State::Scanning);
    screen.tree = Tree::new("Home");
    screen.story()
}
#[story]
fn scanning() -> Story<Page> {
    Screen::at(&[]).state(State::Scanning).story()
}
#[story]
fn in_a_folder() -> Story<Page> {
    Screen::at(&["Library", "Caches"]).story()
}
#[story]
fn in_an_empty_folder() -> Story<Page> {
    let mut screen = Screen::at(&[]);
    screen.here = screen.tree.fill(ROOT, Found { folders: vec!["Music".into()], ..Default::default() })[0];
    screen.story()
}
/// With folders that it may not read.
#[story]
fn almost_full() -> Story<Page> {
    let mut screen = Screen::at(&[]);
    screen.tree.closed = 3;
    screen.top.volume.set(Some(Volume { total: 500 * GB, available: 21 * GB }));
    screen.story()
}
#[story]
fn some_selected() -> Story<Page> {
    Screen::at(&[]).select(&[&["Movies"], &["Downloads"], &["Library", "Caches"]]).story()
}
#[story]
fn in_a_selected_folder() -> Story<Page> {
    Screen::at(&["Library"]).select(&[&["Library"]]).story()
}
#[story]
fn asks_before_it_removes() -> Story<Page> {
    let mut screen = Screen::at(&["Projects"]).select(&[&["Projects", "engine"], &["Library", "Caches"]]);
    screen.unfolded = screen.selected[..1].to_vec();
    screen.basket.is_asking.set(true);
    screen.story()
}
#[story]
fn removing() -> Story<Page> {
    Screen::at(&[]).select(&[&["Movies"], &["Downloads"]]).state(State::Removing { done: 1, all: 2 }).story()
}
#[story]
fn removed_but_for_one() -> Story<Page> {
    let mut screen = Screen::at(&[]).select(&[&["Movies"]]);
    let gone = find(&screen.tree, &["Downloads"]);
    let failed = vec![("Movies".into(), "it may not be removed".into())];
    let outcome = Outcome { how: How::Trash, removed: 1, taken: screen.tree.taken(gone), failed };
    screen.tree.remove(gone);
    screen.basket.outcome.set(Some(outcome));
    screen.story()
}
