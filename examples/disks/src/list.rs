use earkeep_framework::prelude::*;

use crate::{
    icons::{FILE, FOLDER, REST, SHOW},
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
}

/// What is in the folder, largest first, each with a bar for its share.
#[derive(Default)]
pub struct PartList;

#[component]
impl View for PartList {
    type Vm = dyn PartsViewModel;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        view! {
            <box style={LIST} role="list" label="Contents" on:pointerleave={|_| vm.point(None)}>
                {repeat(vm.parts(), |p| p.id, |p| {
                    let (id, is_folder) = (p.id, p.kind == Kind::Folder);
                    let label = format!("{}, {}, {}", p.name, words::size(p.size), words::share(p.share));
                    view! {
                        <box
                            style={[ROW, if id.is_some() && vm.pointed() == id { POINTED } else { Style::NONE }]} role="listitem" label={p.name.clone()}
                            on:pointermove={|_| vm.point(id)}
                        >
                            <button
                                style={[MAIN, if is_folder { Style::NONE } else { STILL }]} label={label.clone()}
                                disabled={!is_folder} on:click={|_| if let Some(id) = id { vm.open(id) }}
                            >
                                <icon path={match p.kind { Kind::Folder => FOLDER, Kind::File => FILE, Kind::Rest => REST }} stroke={2.0} style={KIND} />
                                <box style={WORDS}>
                                    <box style={NAMES}>
                                        <text style={NAME}>{p.name.clone()}</text>
                                        <text style={SIZE}>{words::size(p.size)}</text>
                                    </box>
                                    <box style={TRACK}><box style={[FILL, css! { width: {p.share * 100.0}%; }]} /></box>
                                </box>
                            </button>
                            {match id {
                                Some(id) => view! {
                                    <button style={REVEAL} label={format!("Show {} in its folder", p.name)} on:click={|_| vm.reveal(id)}>
                                        <icon path={SHOW} stroke={2.0} style={REVEAL_ICON} />
                                    </button>
                                },
                                None => view! { <box style={NO_REVEAL} /> },
                            }}
                        </box>
                    }
                })}
                {vm.parts().is_empty().then(|| view! {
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
const ROW: Style = css! { display: flex; align-items: center; flex-shrink: 0; border-radius: 8px; };
const POINTED: Style = css! { background: $soft; };
const MAIN: Style = css! {
    flex: 1; min-width: 0; justify-content: flex-start; gap: 10px; padding: 7px 4px 8px 10px; border-radius: 8px; font-weight: 400;
};
const STILL: Style = css! { cursor: default; };
const KIND: Style = css! { width: 17px; height: 17px; color: $text-3; };
const WORDS: Style = css! { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 5px; };
const NAMES: Style = css! { display: flex; align-items: baseline; gap: 10px; };
const NAME: Style = css! {
    flex: 1; min-width: 0; font-size: 13px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
};
const SIZE: Style = css! { font-size: 12px; color: $text-2; white-space: nowrap; };
const TRACK: Style = css! { height: 4px; border-radius: 2px; background: $track; overflow: hidden; };
const FILL: Style = css! { height: 100%; border-radius: 2px; background: $accent; };
const REVEAL: Style = css! {
    flex-shrink: 0; width: 28px; height: 28px; margin-right: 4px; border-radius: 6px; opacity: 0.6;
    &:hover { background: $border; opacity: 1; }
};
const REVEAL_ICON: Style = css! { width: 14px; height: 14px; color: $text-2; };
const NO_REVEAL: Style = css! { flex-shrink: 0; width: 32px; };
const EMPTY: Style = css! { padding: 32px 0; font-size: 13px; color: $text-2; text-align: center; };

stories! { title: "Components/List" }

/// Those of the made-up disk.
pub fn some_parts() -> Vec<Part> {
    let mut tree = crate::tree::Tree::new("Home");
    crate::disk::made_up(&mut tree);
    tree.parts(crate::tree::ROOT, 100)
}
#[story]
fn a_home() -> Story<PartList> {
    let parts = some_parts();
    let pointed = parts[1].id;
    Story::of(PartsStub { parts: parts.into(), pointed: pointed.into(), ..Default::default() }).size(320.0, 400.0)
}
#[story]
fn reading() -> Story<PartList> {
    Story::of(PartsStub { is_scanning: true.into(), ..Default::default() }).size(320.0, 160.0)
}
#[story]
fn empty() -> Story<PartList> {
    Story::of(PartsStub::default()).size(320.0, 160.0)
}
