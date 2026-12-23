use earkeep_framework::prelude::*;

use crate::{
    disk::Volume,
    icons::{UP, WARNING},
    model::{DiskModel, State},
    theme::token,
    tree::{Id, ROOT},
    words,
};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Counted {
    pub size: u64,
    pub files: u64,
    /// Folders that could not be read.
    pub closed: u64,
    /// The folder that was read last.
    pub last: String,
}

#[view_model]
pub trait TopViewModel {
    /// The names of the places, and which one is on show.
    fn places(&self) -> Vec<String>;
    fn place(&self) -> usize;
    fn choose(&self, place: usize);
    fn volume(&self) -> Option<Volume>;
    fn state(&self) -> State;
    fn counted(&self) -> Counted;
    /// From the place to the folder on show.
    fn way(&self) -> Vec<(Id, String)>;
    fn open(&self, id: Id);
    fn up(&self);
    fn rescan(&self);
    fn stop(&self);
}

pub struct TopVm {
    model: Rc<DiskModel>,
}
#[service]
impl TopVm {
    pub fn new(model: Rc<DiskModel>) -> Self {
        Self { model }
    }
}
impl TopViewModel for TopVm {
    fn places(&self) -> Vec<String> {
        self.model.places.iter().map(|p| p.label.clone()).collect()
    }
    fn place(&self) -> usize {
        self.model.place.get()
    }
    fn choose(&self, place: usize) {
        if place != self.model.place.get() {
            self.model.place.set(place);
            self.model.rescan();
        }
    }
    fn volume(&self) -> Option<Volume> {
        self.model.volume.get()
    }
    fn state(&self) -> State {
        self.model.state.get()
    }
    #[computed]
    fn counted(&self) -> Counted {
        let scan = self.model.scan();
        let tree = scan.tree();
        let last = tree.path(tree.last()).to_string_lossy().into_owned();
        Counted { size: tree.size(ROOT), files: tree.files(ROOT), closed: tree.closed, last }
    }
    #[computed]
    fn way(&self) -> Vec<(Id, String)> {
        let scan = self.model.scan();
        let tree = scan.tree();
        tree.way(self.model.here.get()).into_iter().map(|id| (id, tree.name(id))).collect()
    }
    fn open(&self, id: Id) {
        self.model.open(id);
    }
    fn up(&self) {
        self.model.up();
    }
    fn rescan(&self) {
        self.model.rescan();
    }
    fn stop(&self) {
        self.model.stop();
    }
}

/// From here on there is little room left, and the bar says so.
const ALMOST_FULL: f32 = 0.9;

/// The disk as a whole, where one is, and how the scan goes.
#[derive(Default)]
pub struct Top;

#[component]
impl View for Top {
    type Vm = dyn TopViewModel;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        view! {
            <box style={TOP} role="group" label="Disk">
                {vm.volume().map(|v| view! { {volume(v)} })}
                <box style={LINE}>
                    <box style={PLACES} role="group" label="Place">
                        {repeat(vm.places().into_iter().enumerate().collect::<Vec<_>>(), |p| p.0, |(i, name)| view! {
                            <button
                                style={[PLACE, if vm.place() == i { CHOSEN } else { Style::NONE }]} checked={vm.place() == i}
                                on:click={|_| vm.choose(i)}
                            >{name}</button>
                        })}
                    </box>
                    <text style={STATUS} role="status">{status(vm.state(), &vm.counted())}</text>
                    {if vm.state() == State::Scanning {
                        view! { <button style={ACTION} on:click={vm.stop}>"Stop"</button> }
                    } else {
                        view! { <button style={ACTION} shortcut="cmd+r" on:click={vm.rescan}>"Scan again"</button> }
                    }}
                </box>
                <box style={WAY} role="navigation" label="Folder">
                    <button style={BACK} label="Up" disabled={vm.way().len() < 2} shortcut="cmd+ArrowUp" on:click={vm.up}>
                        <icon path={UP} stroke={2.0} style={BACK_ICON} />
                    </button>
                    {repeat(steps(vm.way()), |s| s.0, |(id, name, is_last)| view! {
                        <button
                            style={[STEP, if is_last { HERE } else { Style::NONE }]} disabled={is_last}
                            on:click={|_| vm.open(id)}
                        >{name}</button>
                        {(!is_last).then(|| view! { <text style={SLASH}>"/"</text> })}
                    })}
                </box>
            </box>
        }
    }
}

/// With a mark for the last one. Of a long way only the ends are shown.
fn steps(way: Vec<(Id, String)>) -> Vec<(Id, String, bool)> {
    const MOST: usize = 5;
    let count = way.len();
    let is_shown = |i: usize| i == 0 || i + MOST > count;
    way.into_iter()
        .enumerate()
        .filter(|(i, _)| is_shown(*i))
        .map(|(i, (id, name))| (id, name, i + 1 == count))
        .collect()
}

fn status(state: State, counted: &Counted) -> String {
    let found = format!("{} in {}", words::size(counted.size), words::files(counted.files));
    match state {
        State::Scanning if counted.last.is_empty() => format!("Scanning: {found}"),
        State::Scanning => format!("Scanning: {found}, now in {}", counted.last),
        State::Stopped => format!("Stopped: {found} until then"),
        State::Done { seconds } => {
            let closed = match counted.closed {
                0 => String::new(),
                1 => ", 1 folder could not be read".into(),
                n => format!(", {} folders could not be read", words::count(n)),
            };
            format!("{found}, read in {} s{closed}", seconds.ceil().max(1.0))
        }
    }
}

fn volume(v: Volume) -> Template {
    let is_full = v.part() >= ALMOST_FULL;
    let text = format!("{} of {} used", words::size(v.used()), words::size(v.total));
    let left = format!("{} available", words::size(v.available));
    let label = format!("{text}, {left}");
    let (track, fill) = if is_full { (FULL_TRACK, FULL_FILL) } else { (Style::NONE, Style::NONE) };
    view! {
        <box style={VOLUME} role="group" label={label.clone()}>
            <box style={FIGURES}>
                <text style={LEFT}>{left.clone()}</text>
                {is_full.then(|| view! {
                    <box style={ALMOST}><icon path={WARNING} stroke={2.0} style={ALMOST_ICON} /><text style={ALMOST_TEXT}>"Almost full"</text></box>
                })}
                <text style={USED}>{text.clone()}</text>
            </box>
            <box style={[TRACK, track.clone()]}><box style={[FILL, fill.clone(), css! { width: {v.part() * 100.0}%; }]} /></box>
        </box>
    }
}

const TOP: Style = css! {
    display: flex; flex-direction: column; gap: 12px; padding: 16px 20px 10px; border-bottom: 1px solid $border;
    padding-top: max(16px, env(titlebar-height)); app-region: drag;
};
const VOLUME: Style = css! { display: flex; flex-direction: column; gap: 8px; };
const FIGURES: Style = css! { display: flex; flex-wrap: wrap; align-items: baseline; gap: 2px 12px; };
const LEFT: Style = css! { font-size: 24px; font-weight: 700; letter-spacing: -0.2px; white-space: nowrap; };
const USED: Style = css! { flex: 1; font-size: 13px; color: $text-2; text-align: right; white-space: nowrap; };
const ALMOST: Style = css! { display: flex; align-items: center; gap: 5px; };
const ALMOST_ICON: Style = css! { width: 15px; height: 15px; color: $full; };
const ALMOST_TEXT: Style = css! { font-size: 13px; font-weight: 600; color: $full; white-space: nowrap; };
const TRACK: Style = css! { height: 10px; border-radius: 5px; background: $track; overflow: hidden; };
const FULL_TRACK: Style = css! { background: $full-track; };
const FILL: Style = css! { height: 100%; border-radius: 5px; background: $accent; };
const FULL_FILL: Style = css! { background: $full; };

const LINE: Style = css! { display: flex; align-items: center; gap: 12px; min-width: 0; };
const PLACES: Style = css! {
    display: flex; flex-shrink: 0; gap: 2px; padding: 2px; border: 1px solid $border; border-radius: 8px; background: $soft;
};
const PLACE: Style = css! {
    padding: 4px 10px; border: 1px solid transparent; border-radius: 6px; font-size: 13px; color: $text-2;
    white-space: nowrap; &:hover { color: $ink; }
};
const CHOSEN: Style = css! { background: $card; border-color: $border; color: $ink; };
const STATUS: Style = css! {
    flex: 1; min-width: 0; font-size: 13px; color: $text-2; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
};
const ACTION: Style = css! {
    flex-shrink: 0; padding: 5px 12px; border: 1px solid $border; border-radius: 8px; font-size: 13px; background: $card;
    &:hover { border-color: $accent; }
};
const WAY: Style = css! { display: flex; align-items: center; min-width: 0; height: 28px; };
const BACK: Style = css! {
    flex-shrink: 0; width: 28px; height: 28px; margin-right: 4px; border-radius: 6px;
    &:hover { background: $soft; } &:disabled { opacity: 0.35; }
};
const BACK_ICON: Style = css! { color: $text-2; };
const STEP: Style = css! {
    display: block; min-width: 0; padding: 4px 6px; border-radius: 6px; font-size: 13px; color: $text-2; font-weight: 400;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
    &:hover { background: $soft; color: $ink; }
};
const HERE: Style = css! { color: $ink; font-weight: 600; &:hover { background: transparent; } };
const SLASH: Style = css! { flex-shrink: 0; font-size: 13px; color: $text-3; };

stories! { title: "Components/Top" }

const GB: u64 = 1_000_000_000;

fn story(stub: TopStub) -> Story<Top> {
    Story::of(TopStub { places: vec!["Home".into(), "Whole disk".into()].into(), ..stub }).size(820.0, 160.0)
}
fn way(names: &[&str]) -> Vec<(Id, String)> {
    names.iter().enumerate().map(|(i, name)| (i as Id, (*name).to_owned())).collect()
}
#[story]
fn scanning() -> Story<Top> {
    let last = "Library/Caches/browser/entries".to_owned();
    story(TopStub {
        volume: Some(Volume { total: 500 * GB, available: 180 * GB }).into(),
        counted: Counted { size: 41 * GB, files: 182_340, closed: 0, last }.into(),
        way: way(&["Home"]).into(),
        ..Default::default()
    })
}
#[story]
fn almost_full() -> Story<Top> {
    story(TopStub {
        volume: Some(Volume { total: 500 * GB, available: 21 * GB }).into(),
        state: State::Done { seconds: 14.2 }.into(),
        counted: Counted { size: 320 * GB, files: 1_204_511, closed: 3, last: String::new() }.into(),
        way: way(&["Home", "Library", "Caches"]).into(),
        ..Default::default()
    })
}
#[story]
fn a_long_way() -> Story<Top> {
    story(TopStub {
        state: State::Stopped.into(),
        counted: Counted { size: 3 * GB, files: 1, ..Default::default() }.into(),
        way: way(&["Home", "Projects", "engine", "target", "debug", "build", "a folder with quite a long name", "out"])
            .into(),
        ..Default::default()
    })
}
