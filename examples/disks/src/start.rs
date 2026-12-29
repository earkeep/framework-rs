//! What one sees first: nothing is read before one has chosen what.
use earkeep_framework::prelude::*;
use earkeep_framework_native::Button;

use crate::{
    disk::{Disk, Place, PlaceKind, Volume, made_up_places},
    icons::{DRIVE, FOLDER, HOME},
    model::DiskModel,
    theme::token,
    top::ALMOST_FULL,
    words,
};

/// How often to look for drives that were plugged in or taken out.
const LOOK_EVERY: Duration = Duration::from_secs(2);

#[view_model]
pub trait StartViewModel {
    fn places(&self) -> Vec<Place>;
    fn choose(&self, place: Place);
    /// Asks for any other folder.
    fn pick(&self);
    fn is_picking(&self) -> bool;
}

pub struct StartVm {
    model: Rc<DiskModel>,
    disk: Rc<dyn Disk>,
    is_picking: Value<bool>,
    life: Life,
}
#[service]
impl StartVm {
    pub fn new(model: Rc<DiskModel>, disk: Rc<dyn Disk>) -> Self {
        Self { model, disk, is_picking: Value::default(), life: Life::new() }
    }
    fn start(self: Rc<Self>, life: Life) {
        life.every(LOOK_EVERY, move || self.model.look_for_places());
    }
}
impl StartViewModel for StartVm {
    fn places(&self) -> Vec<Place> {
        self.model.places.get()
    }
    fn choose(&self, place: Place) {
        self.model.choose(place);
    }
    fn pick(&self) {
        if self.is_picking.get() {
            return;
        }
        self.is_picking.set(true);
        let (answer, model, is_picking) = (self.disk.pick(), self.model.clone(), self.is_picking.clone());
        self.life.spawn(async move {
            let picked = answer.await;
            is_picking.set(false);
            // Meanwhile one may have chosen from the list.
            if let Some(place) = picked.filter(|_| model.place.get().is_none()) {
                model.choose(place);
            }
        });
    }
    fn is_picking(&self) -> bool {
        self.is_picking.get()
    }
}

#[derive(Default)]
pub struct Start;

#[view]
impl View for Start {
    type Vm = dyn StartViewModel;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        template! {
            <box style={PAGE}>
                <box style={COLUMN}>
                    <text role="heading" style={TITLE}>"What do you want to scan?"</text>
                    <text style={ABOUT}>"Choose your home folder, a drive or any other folder to see what takes its space. Nothing is removed unless you say so."</text>
                    <box style={LIST} role="list" label="Places">
                        {repeat(vm.places(), |p| p.path.clone(), |p| {
                            let place = p.clone();
                            template! {
                                <box style={ITEM} role="listitem" label={p.label.clone()}>
                                    <button style={PLACE} label={label(&p)} on:click={|_| vm.choose(place.clone())}>
                                        <icon path={picture(p.kind)} stroke={1.75} style={ICON} />
                                        <box style={WORDS}>
                                            <box style={NAMES}>
                                                <text style={NAME}>{p.label.clone()}</text>
                                                {p.volume.map(|v| template! { <text style={SPACE}>{space(v)}</text> })}
                                            </box>
                                            {match p.volume {
                                                Some(v) => template! { {bar(v)} },
                                                None => template! { <text style={WHERE}>{p.path.display().to_string()}</text> },
                                            }}
                                        </box>
                                    </button>
                                </box>
                            }
                        })}
                    </box>
                    <box style={OTHER}>
                        <Button shortcut="cmd+o" disabled={vm.is_picking()} on:click={vm.pick}>"Choose a folder…"</Button>
                    </box>
                </box>
            </box>
        }
    }
}

fn picture(kind: PlaceKind) -> &'static str {
    match kind {
        PlaceKind::Home => HOME,
        PlaceKind::Drive => DRIVE,
        PlaceKind::Folder => FOLDER,
    }
}
fn space(v: Volume) -> String {
    format!("{} of {} available", words::size(v.available), words::size(v.total))
}
fn label(p: &Place) -> String {
    match p.volume {
        Some(v) => format!("Scan {}, {}", p.label, space(v)),
        None => format!("Scan {}", p.label),
    }
}
fn bar(v: Volume) -> Template {
    let is_full = v.part() >= ALMOST_FULL;
    let (track, fill) = if is_full { (FULL_TRACK, FULL) } else { (Style::NONE, Style::NONE) };
    template! {
        <box style={[TRACK, track]}><box style={[FILL, fill, css! { width: {v.part() * 100.0}%; }]} /></box>
    }
}

const PAGE: Style = css! {
    display: flex; flex-direction: column; align-items: center; flex: 1; min-height: 0; padding: 72px 24px 24px;
    app-region: drag;
};
const COLUMN: Style = css! { display: flex; flex-direction: column; width: 100%; max-width: 480px; min-height: 0; };
const TITLE: Style =
    css! { font-family: $sans; font-size: 24px; font-weight: 700; letter-spacing: -0.2px; color: $ink; };
const ABOUT: Style = css! { margin-top: 6px; font-family: $sans; font-size: $text-size; color: $text-2; };
const LIST: Style = css! {
    display: flex; flex-direction: column; gap: 8px; min-height: 0; margin: 20px -2px 0; padding: 2px; overflow-y: auto;
    app-region: no-drag;
};
const ITEM: Style = css! { display: flex; flex-shrink: 0; };
const PLACE: Style = css! {
    flex: 1; min-width: 0; display: flex; align-items: center; justify-content: flex-start; gap: 14px; height: 64px;
    padding: 0 16px; border: 1px solid $border; border-radius: $radius; background: $card; font-weight: 400;
    &:hover { background: $soft; }
    &:focus-visible { outline: 2px solid $accent; outline-offset: -1px; }
};
const ICON: Style = css! { flex-shrink: 0; width: 24px; height: 24px; color: $text-2; };
const WORDS: Style = css! { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 6px; };
const NAMES: Style = css! { display: flex; align-items: baseline; gap: 12px; };
const NAME: Style = css! {
    flex: 1; min-width: 0; font-family: $sans; font-size: $text-size; font-weight: 600; color: $ink; text-align: left;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
};
const SPACE: Style = css! {
    flex-shrink: 0; font-family: $sans; font-size: $text-small; color: $text-2; white-space: nowrap;
};
const WHERE: Style = css! {
    font-family: $sans; font-size: $text-small; color: $text-2; text-align: left; white-space: nowrap; overflow: hidden;
    text-overflow: ellipsis;
};
const TRACK: Style = css! { height: 4px; border-radius: 2px; background: $track; overflow: hidden; };
const FILL: Style = css! { height: 100%; border-radius: 2px; background: $accent; };
const FULL_TRACK: Style = css! { background: $full-track; };
const FULL: Style = css! { background: $full; };
const OTHER: Style = css! { display: flex; flex-shrink: 0; margin-top: 16px; };

stories! { title: "Components/All", rows: { "What to scan": [home_and_drives, many_drives] } }

#[story]
fn home_and_drives() -> Story<Start> {
    Story::of(StartStub { places: made_up_places().into(), ..Default::default() }).size(620.0, 500.0)
}
/// The list scrolls, and the button below it stays.
#[story]
fn many_drives() -> Story<Start> {
    let mut places = made_up_places();
    let volume = places[1].volume;
    places.extend((1..8).map(|n| Place {
        volume,
        ..Place::new(PlaceKind::Drive, format!("Drive {n} with the films of a whole year"), format!("/media/{n}"))
    }));
    Story::of(StartStub { places: places.into(), is_picking: true.into(), ..Default::default() }).size(420.0, 500.0)
}
