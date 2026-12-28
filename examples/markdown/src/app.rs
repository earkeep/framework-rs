use earkeep_framework::prelude::*;
use earkeep_framework_native::{Banner, Spinner, Tone};

use crate::{
    files::{FakeFiles, Files},
    margin::{MarginViewModel, MarginVm},
    model::DocModel,
    page::{Page, PageViewModel, PageVm},
    properties::{PropertiesViewModel, PropertiesVm},
    theme::token,
    toolbar::{Toolbar, ToolbarViewModel, ToolbarVm},
};

container! {
    pub EditorContainer {
        needs: [dyn Files],
        provides: [
            DocModel,
            AppVm => dyn AppViewModel,
            PageVm => dyn PageViewModel,
            MarginVm => dyn MarginViewModel,
            ToolbarVm => dyn ToolbarViewModel,
            PropertiesVm => dyn PropertiesViewModel,
        ],
    }
}

/// What the app gets from outside.
#[derive(Boundary)]
pub struct Outside {
    pub files: Rc<dyn Files>,
}

container! {
    /// The same for stories and tests.
    pub TestOutside { provides: [FakeFiles => dyn Files] }
}

#[view_model]
pub trait AppViewModel {
    fn loaded(&self) -> Op<()>;
    fn problem(&self) -> Option<String>;
}
pub struct AppVm {
    model: Rc<DocModel>,
}
#[service]
impl AppVm {
    pub fn new(model: Rc<DocModel>) -> Self {
        Self { model }
    }
}
impl AppViewModel for AppVm {
    fn loaded(&self) -> Op<()> {
        self.model.loaded.get()
    }
    #[computed]
    fn problem(&self) -> Option<String> {
        let failed = self.model.save_error.get().map(|e| format!("Not saved: {e}"));
        failed.or_else(|| self.model.read(|e| e.problem()).flatten().map(str::to_owned))
    }
}

#[derive(Default)]
pub struct MarkdownApp;

#[view(container = EditorContainer)]
impl View for MarkdownApp {
    type Vm = ();

    fn render(self: Rc<Self>, _: Rc<Self::Vm>) -> Template {
        template! { <Screen /> }
    }
}

/// All of the window. The app only adds what it needs, so stories can show it in any state.
#[derive(Default)]
pub struct Screen;

#[view(needs(dyn ToolbarViewModel, dyn PageViewModel, dyn MarginViewModel, dyn PropertiesViewModel))]
impl View for Screen {
    type Vm = dyn AppViewModel;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        template! {
            <box style={SHELL}>
                {match vm.loaded() {
                    Op::Idle | Op::Running => template! {
                        <box style={WAIT}><Spinner /><text style={EMPTY}>"Loading…"</text></box>
                    },
                    Op::Failed(error) => template! { <box style={WAIT}><Banner title={error} tone={Tone::Danger} /></box> },
                    Op::Done(()) => template! {
                        <Toolbar />
                        {vm.problem().map(|p| template! { <Banner title={p} tone={Tone::Danger} /> })}
                        <Page />
                    },
                }}
            </box>
        }
    }
}

const SHELL: Style = css! { display: flex; flex-direction: column; height: 100%; };
const WAIT: Style = css! {
    display: flex; flex-direction: column; align-items: center; gap: 12px; padding: 80px 24px; app-region: drag;
};
const EMPTY: Style = css! { font-family: $sans; color: $text-2; text-align: center; };

/// As high as the toolbar, for the buttons of the window.
pub const TITLEBAR: f32 = 46.0;

stories! {
    title: "Screens/Editor",
    rows: { "The app": [whole_app], "Without a file": [being_read, cannot_be_read] },
}

/// Everything real except the file.
#[story]
pub fn whole_app() -> Story<MarkdownApp> {
    Story::real::<TestOutside>().size(1080.0, 760.0).titlebar_height(TITLEBAR)
}

fn screen(loaded: Op<()>) -> Story<Screen> {
    Story::of(AppStub { loaded: loaded.into(), ..Default::default() }).size(1080.0, 760.0).titlebar_height(TITLEBAR)
}
#[story]
fn being_read() -> Story<Screen> {
    screen(Op::Running)
}
#[story]
fn cannot_be_read() -> Story<Screen> {
    screen(Op::Failed("note.md cannot be read: permission denied".to_owned()))
}
