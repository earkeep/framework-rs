use earkeep_framework::prelude::*;
use earkeep_framework_native::{Checkbox, ControlSize, IconButton, Tooltip};

use crate::{
    icons::{FILE, FOLDER, REST, show, up},
    model::{DiskModel, State},
    theme::token,
    tree::{Id, Kind, Part},
    words,
};

/// The folder on show, for the list and the map.
#[view_model]
pub trait PartsViewModel {
    fn parts(&self) -> Vec<Part>;
    fn is_scanning(&self) -> bool;
    fn pointed(&self) -> Option<Id>;
    fn point(&self, id: Option<Id>);
    /// Goes into a folder. A file has nothing in it, so nothing happens.
    fn open(&self, id: Id);
    fn reveal(&self, id: Id);
    /// To be removed.
    fn selected(&self) -> Vec<Id>;
    /// Whether everything here goes, with a folder it is in.
    fn is_covered(&self) -> bool;
    fn select(&self, id: Id);
    /// Those with something selected somewhere in them, with how much that is.
    fn partly(&self) -> Vec<(Id, u64)>;
    /// The name of the folder that this one is in, unless the scan started here.
    fn above(&self) -> Option<String>;
    fn up(&self);
}

/// How much of it is selected, if it is not all.
pub fn part_of(partly: &[(Id, u64)], id: Option<Id>) -> Option<u64> {
    partly.iter().find(|(part, _)| Some(*part) == id).map(|(_, size)| *size)
}

/// The folder itself may be selected too.
fn covers(model: &DiskModel) -> bool {
    let here = model.here.get();
    model.selected.get().contains(&here) || model.is_covered(here)
}

pub struct PartsVm {
    model: Rc<DiskModel>,
}
#[service]
impl PartsVm {
    pub fn new(model: Rc<DiskModel>) -> Self {
        Self { model }
    }
}
impl PartsViewModel for PartsVm {
    #[computed]
    fn parts(&self) -> Vec<Part> {
        self.model.parts()
    }
    fn is_scanning(&self) -> bool {
        self.model.state.get() == State::Scanning
    }
    fn pointed(&self) -> Option<Id> {
        self.model.pointed.get()
    }
    fn point(&self, id: Option<Id>) {
        self.model.pointed.set(id);
    }
    fn open(&self, id: Id) {
        self.model.open(id);
    }
    fn reveal(&self, id: Id) {
        self.model.reveal(id);
    }
    fn selected(&self) -> Vec<Id> {
        self.model.selected.get()
    }
    #[computed]
    fn is_covered(&self) -> bool {
        covers(&self.model)
    }
    fn select(&self, id: Id) {
        self.model.select(id);
    }
    #[computed]
    fn partly(&self) -> Vec<(Id, u64)> {
        self.model.partly()
    }
    #[computed]
    fn above(&self) -> Option<String> {
        let scan = self.model.scan();
        let tree = scan.tree();
        match tree.way(self.model.here.get())[..] {
            [.., above, _] => Some(tree.name(above)),
            _ => None,
        }
    }
    fn up(&self) {
        self.model.up();
    }
}

/// What is in the folder, largest first, each with a bar for its share.
#[derive(Default)]
pub struct PartList;

#[view]
impl View for PartList {
    type Vm = dyn PartsViewModel;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        template! {
            <box style={LIST} role="list" label="Contents" on:pointerleave={|_| vm.point(None)}>
                {vm.above().map(|above| template! {
                    <box style={ROW} role="listitem" label="Up" on:pointermove={|_| vm.point(None)}>
                        // Built like the lines below it, so that its words are above theirs.
                        <button
                            style={[LINE, UP]} label={format!("Up to {above}")} shortcut="cmd+ArrowUp"
                            on:click={|_| vm.up()}
                        >
                            <icon src={up()} style={[KIND, UP_WORDS]} />
                            <text style={[NAME, UP_WORDS]}>{format!("Up to {above}")}</text>
                        </button>
                    </box>
                })}
                {repeat(vm.parts(), |p| p.id, |p| {
                    let (id, is_folder) = (p.id, p.kind == Kind::Folder);
                    let label = format!("{}, {}, {}", p.name, words::size(p.size), words::share(p.share));
                    template! {
                        <box
                            style={[
                                ROW,
                                if part_of(&vm.partly(), id).is_some() { PARTLY } else { Style::NONE },
                                if id.is_some() && vm.pointed() == id { POINTED } else { Style::NONE },
                            ]} role="listitem" label={p.name.clone()}
                            on:pointermove={|_| vm.point(id)}
                        >
                            <box style={MAIN}>
                                // Under everything else, as a button cannot be in a button.
                                <button
                                    style={[WHOLE, if is_folder { Style::NONE } else { STILL }]} label={label.clone()}
                                    disabled={!is_folder} on:click={|_| if let Some(id) = id { vm.open(id) }}
                                />
                                <box style={[LINE, OVER]}>
                                    <icon path={match p.kind { Kind::Folder => FOLDER, Kind::File => FILE, Kind::Rest => REST }} stroke={2.0} style={KIND} />
                                    <box style={WORDS}>
                                        <box style={NAMES}>
                                            <text style={NAME}>{p.name.clone()}</text>
                                            {id.map(|id| template! {
                                                <box style={SHOW}>
                                                    <Tooltip text="Show in its folder">
                                                        <IconButton
                                                            size={Some(ControlSize::ExtraSmall)} style={REVEAL} icon={show()} label={format!("Show {} in its folder", p.name)}
                                                            on:click={|_| vm.reveal(id)}
                                                        />
                                                    </Tooltip>
                                                </box>
                                            })}
                                            {match part_of(&vm.partly(), id) {
                                                // How much of it is selected.
                                                Some(part) => template! {
                                                    <text style={[SIZE, GOES]}>{format!("{} of {}", words::size(part), words::size(p.size))}</text>
                                                },
                                                None => template! { <text style={SIZE}>{words::size(p.size)}</text> },
                                            }}
                                        </box>
                                        <box style={TRACK}><box style={[FILL, css! { width: {p.share * 100.0}%; }]} /></box>
                                    </box>
                                </box>
                            </box>
                            <box style={CHECK}>
                                {id.map(|id| template! {
                                    <Checkbox
                                        label={format!("Select {}", p.name)} bare disabled={vm.is_covered()}
                                        bind={Value::new(vm.is_covered() || vm.selected().contains(&id))}
                                        // Neither all of it nor nothing.
                                        indeterminate={Value::new(part_of(&vm.partly(), Some(id)).is_some())}
                                        on:change={|_| vm.select(id)}
                                    />
                                })}
                            </box>
                        </box>
                    }
                })}
                {vm.parts().is_empty().then(|| template! {
                    <text style={EMPTY}>{if vm.is_scanning() { "Reading…" } else { "Nothing in here." }}</text>
                })}
            </box>
        }
    }
}

const LIST: Style = css! {
    display: flex; flex-direction: column; min-height: 0; padding: 8px; overflow-y: auto; border-right: 1px solid $border;
    @media (max-width: 640px) { border-right: none; }
};
/// All are as high, with or without a bar.
const ROW: Style = css! { display: flex; align-items: center; flex-shrink: 0; height: 40px; border-radius: $radius; };
const PARTLY: Style = css! { background: $full-track; };
const POINTED: Style = css! { background: $soft; };
const MAIN: Style = css! { position: relative; align-self: stretch; flex: 1; min-width: 0; display: flex; };
const WHOLE: Style = css! { position: absolute; inset: 0; border-radius: $radius; };
const STILL: Style = css! { cursor: default; };
/// A picture and words beside it. Each of them lets the pointer through to the button under them.
const LINE: Style = css! {
    flex: 1; min-width: 0; display: flex; align-items: center; justify-content: flex-start; gap: 10px;
    padding: 0 4px 0 10px; border-radius: $radius; font-weight: 400;
};
const OVER: Style = css! { position: relative; pointer-events: none; };
const UP: Style = css! { height: 100%; &:hover { background: $soft; } };
const UP_WORDS: Style = css! { color: $accent; };
const KIND: Style = css! { pointer-events: none; width: 17px; height: 17px; flex-shrink: 0; color: $text-3; };
const WORDS: Style =
    css! { pointer-events: none; flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 5px; };
const NAMES: Style = css! { pointer-events: none; display: flex; align-items: center; };
const NAME: Style = css! { pointer-events: none;
    min-width: 0; font-family: $sans; font-size: $text-size; white-space: nowrap; overflow: hidden;
    text-overflow: ellipsis;
};
/// No higher than the name, so that lines with and without it are alike.
const SHOW: Style = css! { pointer-events: auto; flex-shrink: 0; margin: -4px 0 -4px 4px; };
const REVEAL: Style = css! { width: 24px; height: 24px; };
const SIZE: Style = css! { pointer-events: none;
    flex-shrink: 0; margin-left: auto; padding-left: 10px; font-family: $sans; font-size: $text-small; color: $text-2;
    white-space: nowrap;
};
const TRACK: Style =
    css! { pointer-events: none; height: 4px; border-radius: 2px; background: $track; overflow: hidden; };
const FILL: Style = css! { pointer-events: none; height: 100%; border-radius: 2px; background: $accent; };
const GOES: Style = css! { font-weight: 600; color: $full; };
/// As wide without a box to tick, so that all bars end at the same place.
const CHECK: Style = css! {
    display: flex; align-items: center; justify-content: center; flex-shrink: 0; width: 24px; margin: 0 6px 0 4px;
};
const EMPTY: Style =
    css! { padding: 32px 0; font-family: $sans; font-size: $text-size; color: $text-2; text-align: center; };

stories! { title: "Components/All", rows: { "List": [a_home, with_some_deeper, all_go, reading, empty] } }

/// Those of the made-up disk.
pub fn some_parts() -> Vec<Part> {
    let mut tree = crate::tree::Tree::new("Home");
    crate::disk::made_up(&mut tree);
    tree.parts(crate::tree::ROOT, 100)
}
#[story]
fn a_home() -> Story<PartList> {
    let parts = some_parts();
    let (pointed, selected) = (parts[1].id, parts[2].id.into_iter().collect::<Vec<_>>());
    let stub =
        PartsStub { parts: parts.into(), pointed: pointed.into(), selected: selected.into(), ..Default::default() };
    Story::of(stub).size(320.0, 400.0)
}
#[story]
fn with_some_deeper() -> Story<PartList> {
    let parts = some_parts();
    let partly: Vec<_> = parts[0].id.map(|id| (id, 24_000_000_000)).into_iter().collect();
    let stub = PartsStub {
        parts: parts.into(),
        partly: partly.into(),
        above: Some("Users".to_owned()).into(),
        ..Default::default()
    };
    Story::of(stub).size(320.0, 400.0)
}
#[story]
fn all_go() -> Story<PartList> {
    Story::of(PartsStub { parts: some_parts().into(), is_covered: true.into(), ..Default::default() })
        .size(320.0, 400.0)
}
#[story]
fn reading() -> Story<PartList> {
    Story::of(PartsStub { is_scanning: true.into(), ..Default::default() }).size(320.0, 160.0)
}
#[story]
fn empty() -> Story<PartList> {
    Story::of(PartsStub::default()).size(320.0, 160.0)
}
