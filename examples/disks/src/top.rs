use std::{
    collections::BTreeMap,
    ops::Range,
    path::{MAIN_SEPARATOR, MAIN_SEPARATOR_STR, Path},
};

use earkeep_framework::prelude::*;
use earkeep_framework_native::{Button, Progress, Segmented, Tone};

use crate::{
    disk::Volume,
    model::{DiskModel, State},
    theme::token,
    tree::{Id, ROOT, Tree},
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
    /// From the root of the disk to the folder on show.
    fn way(&self) -> Vec<Step>;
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
        self.model.choose(place);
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
    fn way(&self) -> Vec<Step> {
        let scan = self.model.scan();
        let tree = scan.tree();
        way(&self.model.places[self.model.place.get()].path, &tree, self.model.here.get())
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

/// `place` is where the tree is on the disk.
pub fn way(place: &Path, tree: &Tree, here: Id) -> Vec<Step> {
    let mut way: Vec<Step> = vec![];
    for part in place.components() {
        let name = part.as_os_str().to_string_lossy();
        match way.last_mut() {
            // On Windows the root comes after the letter of the disk, and is one with it.
            Some(disk) if part == std::path::Component::RootDir => disk.name.push_str(&name),
            _ => way.push(Step { id: None, name: name.into_owned() }),
        }
    }
    if let Some(last) = way.last_mut() {
        last.id = Some(ROOT);
    }
    way.extend(tree.way(here)[1..].iter().map(|&id| Step { id: Some(id), name: tree.name(id) }));
    way
}

/// From here on there is little room left, and the bar is red.
const ALMOST_FULL: f32 = 0.9;

/// The disk as a whole, where one is, and how the scan goes.
#[derive(Default)]
pub struct Top {
    /// Of the whole line with the path, and of each step.
    room: Value<f32>,
    widths: Value<BTreeMap<usize, f32>>,
}

#[view]
impl View for Top {
    type Vm = dyn TopViewModel;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        template! {
            <box style={TOP} role="group" label="Disk">
                {vm.volume().map(|v| template! { {volume(v)} })}
                <box style={LINE}>
                    <Segmented
                        label="Place" style={PLACES} options={vm.places()} bind={Value::new(vm.place())}
                        disabled={matches!(vm.state(), State::Removing { .. })} on:change={|i| vm.choose(i)}
                    />
                    <text style={STATUS} role="status">{status(vm.state(), &vm.counted())}</text>
                    {if vm.state() == State::Scanning {
                        template! { <Button style={ACTION} on:click={vm.stop}>"Stop"</Button> }
                    } else {
                        template! {
                            <Button
                                style={ACTION} shortcut="cmd+r" disabled={matches!(vm.state(), State::Removing { .. })}
                                on:click={vm.rescan}
                            >"Scan again"</Button>
                        }
                    }}
                </box>
                <box style={WAY} role="navigation" label="Folder" on:resize={|e| self.room.set(e.bounds().w)}>
                    {repeat(self.shown(&vm.way()), |s| s.clone(), |s| template! {
                        {match s.clone() {
                            Shown::Hidden(names) => template! { <text style={[STEP, FIXED]} label={names.clone()}>"…"</text> },
                            Shown::Step(step, true) => template! { <text style={[STEP, HERE]}>{step.name.clone()}</text> },
                            Shown::Step(Step { id: Some(id), name }, _) => template! {
                                <button style={[STEP, FIXED, TO, room(&name)]} on:click={|_| vm.open(id)}>{name.clone()}</button>
                            },
                            Shown::Step(step, _) => template! { <text style={[STEP, FIXED, room(&step.name)]}>{step.name.clone()}</text> },
                        }}
                        {s.has_slash().then(|| template! { <text style={SLASH}>{MAIN_SEPARATOR_STR}</text> })}
                    })}
                    // Never seen: here each step has the width that it needs.
                    <box style={RULER}>
                        {repeat(measured(&vm.way()), |m| m.clone(), |(i, name, is_last)| template! {
                            <box style={MEASURED} on:resize={|e| { let w = e.bounds().w; self.widths.update(|all| _ = all.insert(i, w)) }}>
                                <text style={[STEP, FIXED, if is_last { HERE } else { room(&name) }]}>{name.clone()}</text>
                                {(!is_last && !is_root(&name)).then(|| template! { <text style={SLASH}>{MAIN_SEPARATOR_STR}</text> })}
                            </box>
                        })}
                    </box>
                </box>
            </box>
        }
    }
}

/// One folder of the whole path.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Step {
    /// Nothing above the place that was scanned: nobody knows what is in there.
    pub id: Option<Id>,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Shown {
    /// And whether it is the last one.
    Step(Step, bool),
    /// Those for which there is no room.
    Hidden(String),
}
impl Shown {
    fn has_slash(&self) -> bool {
        match self {
            Self::Step(step, is_last) => !is_last && !is_root(&step.name),
            Self::Hidden(_) => true,
        }
    }
}
/// The root of a disk brings its own slash.
fn is_root(name: &str) -> bool {
    name.ends_with(MAIN_SEPARATOR)
}
fn room(name: &str) -> Style {
    if is_root(name) { ROOT_STEP } else { Style::NONE }
}
fn measured(way: &[Step]) -> Vec<(usize, String, bool)> {
    way.iter().enumerate().map(|(i, s)| (i, s.name.clone(), i + 1 == way.len())).collect()
}

/// For the "…" and the slash after it.
const DOTS: f32 = 32.0;

impl Top {
    fn shown(&self, way: &[Step]) -> Vec<Shown> {
        let all = self.widths.get();
        let widths: Vec<_> = (0..way.len()).map(|i| all.get(&i).copied().unwrap_or(0.0)).collect();
        let hidden = hidden(&widths, self.room.get());
        let step = |i: usize| Shown::Step(way[i].clone(), i + 1 == way.len());
        let names: Vec<_> = way[hidden.clone()].iter().map(|s| &*s.name).collect();
        let dots = (!hidden.is_empty()).then(|| Shown::Hidden(names.join(MAIN_SEPARATOR_STR)));
        (0..hidden.start).map(step).chain(dots).chain((hidden.end..way.len()).map(step)).collect()
    }
}

/// Which steps have to go, so that the others have room. They are in the middle, and next to each other. The first and
/// the last one stay in any case.
fn hidden(widths: &[f32], room: f32) -> Range<usize> {
    let count = widths.len();
    if count < 3 || widths.iter().sum::<f32>() <= room {
        return 0..0;
    }
    let (mut start, mut end) = (1, count - 1);
    let mut left = room - DOTS - widths[0] - widths[end];
    // In turns, first at the end: what is near tells more.
    loop {
        let before = (start, end);
        if end - start > 1 && widths[end - 1] <= left {
            end -= 1;
            left -= widths[end];
        }
        if end - start > 1 && widths[start] <= left {
            left -= widths[start];
            start += 1;
        }
        if before == (start, end) {
            return start..end;
        }
    }
}

fn status(state: State, counted: &Counted) -> String {
    let found = format!("{} in {}", words::size(counted.size), words::files(counted.files));
    match state {
        State::Scanning if counted.last.is_empty() => format!("Scanning: {found}"),
        State::Scanning => format!("Scanning: {found}, now in {}", counted.last),
        State::Stopped => format!("Stopped: {found} until then"),
        State::Removing { done, all } => format!("Removing {} of {all}", (done + 1).min(all)),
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
    let tone = if is_full { Tone::Danger } else { Tone::Accent };
    template! {
        <box style={VOLUME} role="group" label={label.clone()}>
            <box style={FIGURES}>
                <text style={LEFT}>{left.clone()}</text>
                <text style={USED}>{text.clone()}</text>
            </box>
            <Progress label={label.clone()} value={Some(v.part())} tone={tone} />
        </box>
    }
}

const TOP: Style = css! {
    display: flex; flex-direction: column; gap: 12px; padding: 16px 20px 10px; border-bottom: 1px solid $border;
    padding-top: max(16px, env(titlebar-height)); app-region: drag;
};
const VOLUME: Style = css! { display: flex; flex-direction: column; gap: 8px; };
const FIGURES: Style = css! { display: flex; flex-wrap: wrap; align-items: baseline; gap: 2px 12px; };
const LEFT: Style = css! {
    font-family: $sans; font-size: 24px; font-weight: 700; letter-spacing: -0.2px; white-space: nowrap;
};
const USED: Style = css! {
    flex: 1; font-family: $sans; font-size: $text-size; color: $text-2; text-align: right; white-space: nowrap;
};

const LINE: Style = css! { display: flex; align-items: center; gap: 12px; min-width: 0; };
const PLACES: Style = css! { flex-shrink: 0; };
const STATUS: Style = css! {
    flex: 1; min-width: 0; font-family: $sans; font-size: $text-size; color: $text-2; white-space: nowrap;
    overflow: hidden; text-overflow: ellipsis;
};
const ACTION: Style = css! { flex-shrink: 0; };
const WAY: Style =
    css! { position: relative; display: flex; align-items: center; min-width: 0; height: 28px; margin: 0 -6px; };
const RULER: Style = css! {
    position: absolute; left: 0; top: 0; width: 0; height: 0; display: flex; overflow: hidden; visibility: hidden; pointer-events: none;
};
const MEASURED: Style = css! { display: flex; align-items: center; flex-shrink: 0; };
const STEP: Style = css! {
    display: block; min-width: 0; padding: 4px 6px; border-radius: $radius; font-family: $sans; font-size: $text-size;
    color: $text-2; font-weight: 400;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
};
const FIXED: Style = css! { flex-shrink: 0; };
const ROOT_STEP: Style = css! { padding-right: 0; };
const TO: Style = css! { &:hover { background: $soft; color: $ink; } };
const HERE: Style = css! { color: $ink; font-weight: 600; };
const SLASH: Style = css! { flex-shrink: 0; font-family: $sans; font-size: $text-size; color: $text-3; };

stories! { title: "Components/All", rows: { "The disk and the way": [scanning, almost_full, removing, a_long_way] } }

const GB: u64 = 1_000_000_000;

fn story(stub: TopStub) -> Story<Top> {
    Story::of(TopStub { places: vec!["Home".into(), "Whole disk".into()].into(), ..stub }).size(820.0, 160.0)
}
/// In the home folder.
fn within(names: &[&str]) -> Vec<Step> {
    let step = |(i, name): (usize, &&str)| Step { id: i.checked_sub(2).map(|i| i as Id), name: (*name).to_owned() };
    ["/", "home", "sam"].iter().chain(names).enumerate().map(step).collect()
}
#[story]
fn scanning() -> Story<Top> {
    let last = "Library/Caches/browser/entries".to_owned();
    story(TopStub {
        volume: Some(Volume { total: 500 * GB, available: 180 * GB }).into(),
        counted: Counted { size: 41 * GB, files: 182_340, closed: 0, last }.into(),
        way: within(&[]).into(),
        ..Default::default()
    })
}
#[story]
fn almost_full() -> Story<Top> {
    story(TopStub {
        volume: Some(Volume { total: 500 * GB, available: 21 * GB }).into(),
        state: State::Done { seconds: 14.2 }.into(),
        counted: Counted { size: 320 * GB, files: 1_204_511, closed: 3, last: String::new() }.into(),
        way: within(&["Library", "Caches"]).into(),
        ..Default::default()
    })
}
#[story]
fn removing() -> Story<Top> {
    story(TopStub {
        volume: Some(Volume { total: 500 * GB, available: 180 * GB }).into(),
        state: State::Removing { done: 1, all: 3 }.into(),
        way: within(&[]).into(),
        ..Default::default()
    })
}
#[story]
fn a_long_way() -> Story<Top> {
    story(TopStub {
        state: State::Stopped.into(),
        counted: Counted { size: 3 * GB, files: 1, ..Default::default() }.into(),
        way: within(&[
            "Projects",
            "engine",
            "target",
            "debug",
            "build",
            "a folder with quite a long name",
            "with another one in it",
            "and a third one of the same kind",
            "out",
        ])
        .into(),
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_has_no_room_goes_from_the_middle() {
        let widths = [10.0, 50.0, 50.0, 50.0, 50.0, 60.0];
        assert_eq!(hidden(&widths, 270.0), 0..0);
        // 32 for the dots, 70 for both ends, and two more.
        assert_eq!(hidden(&widths, 210.0), 2..4);
        assert_eq!(hidden(&widths, 160.0), 1..4);
        assert_eq!(hidden(&widths, 20.0), 1..5);
        assert_eq!((hidden(&widths[..2], 20.0), hidden(&[], 0.0)), (0..0, 0..0));
    }

    #[cfg(unix)]
    #[test]
    fn the_way_starts_at_the_root_of_the_disk() {
        let mut tree = Tree::new("Home");
        let found = crate::tree::Found { folders: vec!["Library".into()], ..Default::default() };
        let library = tree.fill(ROOT, found)[0];
        let names = |place: &str| -> Vec<_> {
            way(Path::new(place), &tree, library).into_iter().map(|s| (s.name, s.id)).collect()
        };
        let step = |name: &str, id| (name.to_owned(), id);
        let home = [step("/", None), step("home", None), step("sam", Some(ROOT)), step("Library", Some(library))];
        assert_eq!(names("/home/sam"), home);
        assert_eq!(names("/"), [step("/", Some(ROOT)), step("Library", Some(library))]);
    }
}
