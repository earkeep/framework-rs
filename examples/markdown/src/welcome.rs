//! What there is before a folder is open, and after the last one was closed.

use std::path::{Path, PathBuf};

use earkeep_framework::prelude::*;
use earkeep_framework_native::{Button, Kind};

use crate::{folders::name, icons::folder, theme::token, workbench::Workbench};

#[view_model]
pub trait WelcomeViewModel {
    fn recent(&self) -> Vec<PathBuf>;
    fn open(&self, path: PathBuf);
    fn pick(&self);
}
pub struct WelcomeVm {
    workbench: Rc<Workbench>,
}
#[service]
impl WelcomeVm {
    pub fn new(workbench: Rc<Workbench>) -> Self {
        Self { workbench }
    }
}
impl WelcomeViewModel for WelcomeVm {
    fn recent(&self) -> Vec<PathBuf> {
        self.workbench.recent.get()
    }
    fn open(&self, path: PathBuf) {
        self.workbench.open(path, None);
    }
    fn pick(&self) {
        self.workbench.pick();
    }
}

/// The folder that a path is in, with `~` for the person's own.
fn place(path: &Path) -> String {
    let parent = path.parent().unwrap_or(path);
    match std::env::home_dir().and_then(|home| parent.strip_prefix(home).ok().map(Path::to_owned)) {
        Some(rest) => Path::new("~").join(rest).display().to_string(),
        None => parent.display().to_string(),
    }
}

#[derive(Default)]
pub struct Welcome;

#[view]
impl View for Welcome {
    type Vm = dyn WelcomeViewModel;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        let for_rows = vm.clone();
        let one = move |path: PathBuf| {
            let (vm, to) = (for_rows.clone(), path.clone());
            template! {
                <button style={RECENT} on:click={|_| vm.open(to.clone())}>
                    <icon src={folder()} style={ICON} />
                    <box style={WORDS}>
                        <text style={NAME}>{name(&path)}</text>
                        <text style={WHERE}>{place(&path)}</text>
                    </box>
                </button>
            }
        };
        template! {
            <box style={PAGE}>
                <box style={COLUMN}>
                    <text role="heading" style={TITLE}>"Open a folder"</text>
                    <text style={ABOUT}>"Its markdown files are listed beside the page. Each folder has its own window."</text>
                    <box style={ACTION}>
                        <Button kind={Kind::Primary} shortcut="cmd+o" on:click={vm.pick}>"Open folder…"</Button>
                    </box>
                    {(!vm.recent().is_empty()).then(|| template! { <text role="heading" style={HEAD}>"Recent"</text> })}
                    <box style={LIST}>{repeat(vm.recent(), |p| p.clone(), one.clone())}</box>
                </box>
            </box>
        }
    }
}

const PAGE: Style = css! {
    display: flex; flex-direction: column; align-items: center; height: 100%; min-height: 0; padding: 72px 24px 24px;
    app-region: drag;
};
const COLUMN: Style = css! { display: flex; flex-direction: column; width: 100%; max-width: 440px; min-height: 0; };
const TITLE: Style = css! { font-family: $sans; font-size: $title-size; font-weight: 600; color: $ink; };
const ABOUT: Style = css! { margin-top: 6px; font-family: $sans; font-size: $text-size; color: $text-2; };
const ACTION: Style = css! { display: flex; margin-top: 16px; };
const HEAD: Style = css! {
    margin-top: 28px; padding-bottom: 6px; font-family: $sans; font-size: $text-small; font-weight: 600; color: $text-2;
};
const LIST: Style = css! {
    display: flex; flex-direction: column; min-height: 0; margin: 0 -10px; padding: 2px; overflow-y: auto; app-region: no-drag;
};
const RECENT: Style = css! {
    display: flex; align-items: center; justify-content: flex-start; flex-shrink: 0; gap: 12px; padding: 7px 8px;
    border-radius: 8px; background: transparent; cursor: default;
    &:hover { background: color-mix(in srgb, $ink 6%, transparent); }
    &:focus-visible { outline: 2px solid $accent; outline-offset: -2px; }
};
const ICON: Style = css! { width: 20px; height: 20px; flex-shrink: 0; color: $text-2; };
const WORDS: Style = css! { display: flex; flex-direction: column; min-width: 0; };
const NAME: Style = css! {
    font-family: $sans; font-size: $text-size; color: $ink; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
};
const WHERE: Style = css! {
    font-family: $sans; font-size: $text-small; color: $text-2; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
};

stories! { title: "Screens/Welcome", rows: { "Welcome": [with_recent_folders, the_first_time] } }

fn story(recent: Vec<PathBuf>) -> Story<Welcome> {
    Story::of(WelcomeStub { recent: recent.into(), ..Default::default() }).size(620.0, 520.0)
}
#[story]
fn with_recent_folders() -> Story<Welcome> {
    story(vec!["/work/notes".into(), "/work/letters".into()])
}
#[story]
fn the_first_time() -> Story<Welcome> {
    story(vec![])
}
