use earkeep_framework::prelude::*;
use earkeep_framework_native::{
    Banner, Button, Dialog, IconButton, Kind as ButtonKind, Tone, dialog_actions, floating,
};

use crate::{
    disk::Disk,
    icons::{FILE, FOLDER, REST, WARNING, cross, open, shut},
    model::{DiskModel, Outcome, State},
    removal::How,
    theme::token,
    tree::{Id, Kind, Taken, Tree},
    words,
};

/// Something that goes: what is selected, and what is in it.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// Nothing for what is too small to be named.
    pub id: Option<Id>,
    /// The folder it is in, among these lines. Nothing for what is selected itself.
    pub within: Option<Id>,
    pub depth: usize,
    /// Of what is selected, the path from the place that was scanned.
    pub name: String,
    pub kind: Kind,
    pub size: u64,
    pub is_unfolded: bool,
}

/// More of one folder help nobody.
const MOST_IN_A_FOLDER: usize = 50;

/// The largest first, and below each folder what is in it, if it is unfolded.
pub fn lines(tree: &Tree, selected: &[Id], unfolded: &[Id]) -> Vec<Line> {
    let mut selected = selected.to_vec();
    selected.sort_by_key(|id| std::cmp::Reverse(tree.size(*id)));
    let mut all = vec![];
    for id in selected {
        let is_unfolded = unfolded.contains(&id);
        let kind = if tree.is_folder(id) { Kind::Folder } else { Kind::File };
        let name = tree.path(id).to_string_lossy().into_owned();
        all.push(Line { id: Some(id), within: None, depth: 0, name, kind, size: tree.size(id), is_unfolded });
        if is_unfolded {
            unfold(tree, id, 1, unfolded, &mut all);
        }
    }
    all
}
fn unfold(tree: &Tree, id: Id, depth: usize, unfolded: &[Id], to: &mut Vec<Line>) {
    for part in tree.parts(id, MOST_IN_A_FOLDER) {
        let open = part.id.filter(|id| unfolded.contains(id));
        let (name, kind, size, is_unfolded) = (part.name, part.kind, part.size, open.is_some());
        to.push(Line { id: part.id, within: Some(id), depth, name, kind, size, is_unfolded });
        if let Some(id) = open {
            unfold(tree, id, depth + 1, unfolded, to);
        }
    }
}

#[view_model]
pub trait BasketViewModel {
    /// How many things are selected.
    fn count(&self) -> usize;
    fn lines(&self) -> Vec<Line>;
    /// Shows what is in a folder, or not any more.
    fn unfold(&self, id: Id);
    fn taken(&self) -> Taken;
    fn state(&self) -> State;
    fn has_trash(&self) -> bool;
    fn unchoose(&self, id: Id);
    fn clear(&self);
    /// Whether the question is open.
    fn is_asking(&self) -> bool;
    fn ask(&self, is_asking: bool);
    /// Closes the question too.
    fn remove(&self, how: How);
    /// How the last removal went.
    fn outcome(&self) -> Option<Outcome>;
    fn dismiss(&self);
}

pub struct BasketVm {
    model: Rc<DiskModel>,
    disk: Rc<dyn Disk>,
    is_asking: Value<bool>,
    unfolded: Value<Vec<Id>>,
}
#[service]
impl BasketVm {
    pub fn new(model: Rc<DiskModel>, disk: Rc<dyn Disk>) -> Self {
        Self { model, disk, is_asking: Value::default(), unfolded: Value::default() }
    }
}
impl BasketViewModel for BasketVm {
    fn count(&self) -> usize {
        self.model.selected.get().len()
    }
    #[computed]
    fn lines(&self) -> Vec<Line> {
        lines(&self.model.scan().tree(), &self.model.selected.get(), &self.unfolded.get())
    }
    fn unfold(&self, id: Id) {
        self.unfolded.update(|all| match all.iter().position(|other| *other == id) {
            Some(at) => _ = all.remove(at),
            None => all.push(id),
        });
    }
    #[computed]
    fn taken(&self) -> Taken {
        let scan = self.model.scan();
        let tree = scan.tree();
        self.model.selected.get().iter().fold(Taken::default(), |mut all, id| {
            all += tree.taken(*id);
            all
        })
    }
    fn state(&self) -> State {
        self.model.state.get()
    }
    fn has_trash(&self) -> bool {
        self.disk.has_trash()
    }
    fn unchoose(&self, id: Id) {
        self.model.select(id);
    }
    fn clear(&self) {
        self.model.selected.set(vec![]);
    }
    fn is_asking(&self) -> bool {
        self.is_asking.get() && !self.model.selected.get().is_empty()
    }
    fn ask(&self, is_asking: bool) {
        self.unfolded.set(vec![]);
        self.is_asking.set(is_asking);
    }
    fn remove(&self, how: How) {
        self.is_asking.set(false);
        self.model.remove(how);
    }
    fn outcome(&self) -> Option<Outcome> {
        self.model.outcome.get()
    }
    fn dismiss(&self) {
        self.model.outcome.set(None);
    }
}

/// What is selected, with the way to remove all of it at once. Nothing is removed without a question.
#[derive(Default)]
pub struct Basket;

#[view]
impl View for Basket {
    type Vm = dyn BasketViewModel;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        template! {
            <box style={ALL}>
                {vm.outcome().map(|o| template! {
                    <box style={RESULT}>
                        <Banner
                            title={result(&o)} text={still_there(&o)}
                            tone={if o.failed.is_empty() { Tone::Success } else { Tone::Danger }} on:close={vm.dismiss}
                        />
                    </box>
                })}
                {(vm.count() > 0).then(|| template! {
                    <box style={BAR.then(&floating())} role="group" label="Selected">
                        <text style={[TEXT, WORDS]}>{format!("{} selected, {}", vm.count(), words::size(vm.taken().size))}</text>
                        <Button kind={ButtonKind::Plain} disabled={is_removing(vm.state())} on:click={vm.clear}>"Clear"</Button>
                        <Button
                            kind={ButtonKind::Danger} disabled={is_removing(vm.state()) || vm.state() == State::Scanning}
                            on:click={|_| vm.ask(true)}
                        >{match vm.state() {
                            State::Scanning => "Remove after the scan",
                            State::Removing { .. } => "Removing…",
                            _ => "Remove…",
                        }}</Button>
                    </box>
                })}
                {vm.is_asking().then(|| template! {
                    <Dialog
                        title={format!("Remove {}?", words::things(vm.count()))} open={Value::new(true)}
                        on:dismiss={|_| vm.ask(false)} style={PANEL} actions={actions(&vm)}
                    >
                        <box style={QUESTION}>
                            <box style={LIST} role="list" label="To be removed">
                                {repeat(vm.lines(), |l| (l.id, l.within), |l| template! { {line(&vm, &l)} })}
                            </box>
                            <text style={ABOUT}>{space(vm.taken())}</text>
                            <box style={CARE}>
                                <icon path={WARNING} stroke={2.0} style={CARE_ICON} />
                                <text style={[ABOUT, WORDS]}>{if vm.has_trash() {
                                    "In the Trash it takes its space until you empty it. What is deleted now cannot be brought back."
                                } else {
                                    "What is deleted cannot be brought back."
                                }}</text>
                            </box>
                        </box>
                    </Dialog>
                })}
            </box>
        }
    }
}

/// Nothing is removed by Enter or Escape alone: Cancel has the least to lose.
fn actions(vm: &Rc<dyn BasketViewModel>) -> Children {
    let vm = vm.clone();
    Children::new(move || {
        let (cancel, delete, trash) = (vm.clone(), vm.clone(), vm.clone());
        dialog_actions([
            template! { <Button on:click={|_| cancel.ask(false)}>"Cancel"</Button> },
            template! { <Button kind={ButtonKind::Danger} on:click={|_| delete.remove(How::ForGood)}>"Delete now"</Button> },
            template! {
                {trash.has_trash().then(|| template! {
                    <Button kind={ButtonKind::Primary} on:click={|_| trash.remove(How::Trash)}>"Move to Trash"</Button>
                })}
            },
        ])
    })
}

fn still_there(o: &Outcome) -> String {
    let lines: Vec<_> = o.failed.iter().map(|(path, why)| format!("{path} is still there: {why}")).collect();
    lines.join("\n")
}

fn line(vm: &Rc<dyn BasketViewModel>, l: &Line) -> Template {
    let (vm, l) = (vm.clone(), l.clone());
    let icon = match l.kind {
        Kind::Folder => FOLDER,
        Kind::File => FILE,
        Kind::Rest => REST,
    };
    template! {
        <box style={[LINE, css! { padding-left: {4.0 + 20.0 * l.depth as f32}px; }]} role="listitem" label={l.name.clone()}>
            {match l.id.filter(|_| l.kind == Kind::Folder) {
                Some(id) => template! {
                    <IconButton
                        style={SMALL} label={format!("{} what is in {}", if l.is_unfolded { "Hide" } else { "Show" }, l.name)}
                        icon={if l.is_unfolded { open() } else { shut() }} on:click={|_| vm.unfold(id)}
                    />
                },
                None => template! { <box style={NO_BUTTON} /> },
            }}
            <icon path={icon} stroke={2.0} style={KIND} />
            <text style={PATH}>{l.name.clone()}</text>
            <text style={SIZE}>{words::size(l.size)}</text>
            // Only what is selected itself: the rest goes with it.
            {match l.id.filter(|_| l.within.is_none()) {
                Some(id) => template! {
                    <IconButton style={SMALL} icon={cross()} label={format!("Keep {}", l.name)} on:click={|_| vm.unchoose(id)} />
                },
                None => template! { <box style={NO_BUTTON} /> },
            }}
        </box>
    }
}

fn is_removing(state: State) -> bool {
    matches!(state, State::Removing { .. })
}

/// What is shared with something that stays is not free afterwards, and nobody knows how much that is.
fn space(taken: Taken) -> String {
    let all = words::size(taken.size);
    // Not worth a word below a hundredth.
    if taken.own >= taken.size - taken.size / 100 {
        return format!("They take {all}.");
    }
    let own = words::size(taken.own);
    format!(
        "They take {all}. {own} of it is theirs alone. The rest is shared with copies, and free only when the last copy is gone."
    )
}

fn result(o: &Outcome) -> String {
    let (things, size) = (words::things(o.removed), words::size(o.taken.size));
    let copies = if o.taken.own < o.taken.size - o.taken.size / 100 {
        " Some of it was shared with copies: scan again to see where it is now."
    } else {
        ""
    };
    match o.how {
        _ if o.removed == 0 => "Nothing was removed.".into(),
        How::Trash => format!("Moved {things} to the Trash, {size}. Empty it to have the space.{copies}"),
        How::ForGood => format!("Deleted {things}, {size}.{copies}"),
    }
}

const ALL: Style = css! { display: flex; flex-direction: column; flex-shrink: 0; };
const BAR: Style = css! {
    display: flex; align-items: center; gap: 10px; padding: 10px 20px; border-top: 1px solid $border; background: $card;
};
const RESULT: Style = css! { display: flex; flex-direction: column; padding: 8px 12px; border-top: 1px solid $border; };
const WORDS: Style = css! { flex: 1; min-width: 0; };
const TEXT: Style = css! { font-family: $sans; font-size: $text-size; font-weight: 600; };
const SMALL: Style = css! { flex-shrink: 0; width: 28px; height: 28px; };

const PANEL: Style = css! { width: 560px; max-height: 100%; };
const QUESTION: Style = css! { display: flex; flex-direction: column; gap: 14px; margin-top: 8px; };
const LIST: Style = css! {
    display: flex; flex-direction: column; min-height: 40px; max-height: 300px; padding: 4px; overflow-y: auto;
    border: 1px solid $border; border-radius: $radius;
};
const LINE: Style = css! { display: flex; align-items: center; flex-shrink: 0; gap: 8px; padding: 2px; };
const NO_BUTTON: Style = css! { flex-shrink: 0; width: 28px; height: 28px; };
const KIND: Style = css! { flex-shrink: 0; width: 15px; height: 15px; color: $text-3; };
const PATH: Style = css! { flex: 1; min-width: 0; font-family: $sans; font-size: $text-size; };
const SIZE: Style = css! { font-family: $sans; font-size: $text-small; color: $text-2; white-space: nowrap; };
const ABOUT: Style = css! { font-family: $sans; font-size: $text-size; color: $text-2; };
const CARE: Style = css! { display: flex; align-items: flex-start; gap: 8px; };
const CARE_ICON: Style = css! { flex-shrink: 0; width: 16px; height: 16px; margin-top: 1px; color: $full; };

stories! { title: "Components/All", rows: { "What is selected": [selected, during_a_scan, some_are_still_there, the_question] } }

const GB: u64 = 1_000_000_000;

fn some() -> BasketStub {
    let line = |id, name: &str, kind, size| {
        let (name, size) = (name.into(), size * GB);
        Line { id: Some(id), within: None, depth: 0, name, kind, size, is_unfolded: false }
    };
    BasketStub {
        count: 3.into(),
        lines: vec![
            line(2, "Library/Caches", Kind::Folder, 24),
            line(1, "Projects/engine/target", Kind::Folder, 22),
            line(3, "Downloads/dataset.zip", Kind::File, 12),
        ]
        .into(),
        taken: Taken { size: 58 * GB, own: 31 * GB, files: 72_201 }.into(),
        state: State::Done { seconds: 3.0 }.into(),
        has_trash: true.into(),
        ..Default::default()
    }
}
fn story(stub: BasketStub) -> Story<Basket> {
    Story::of(stub).size(620.0, 120.0)
}
#[story]
fn selected() -> Story<Basket> {
    story(some())
}
#[story]
fn during_a_scan() -> Story<Basket> {
    story(BasketStub { state: State::Scanning.into(), ..some() })
}
#[story]
fn the_question() -> Story<Basket> {
    Story::of(BasketStub { is_asking: true.into(), ..some() }).size(620.0, 460.0)
}
#[story]
fn some_are_still_there() -> Story<Basket> {
    let failed = vec![("Library/Caches".to_owned(), "it may not be removed".to_owned())];
    let taken = Taken { size: 34 * GB, own: 34 * GB, files: 2 };
    story(BasketStub {
        outcome: Some(Outcome { how: How::Trash, removed: 2, taken, failed }).into(),
        ..Default::default()
    })
}
