use earkeep_framework::prelude::*;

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

#[component(container = EditorContainer)]
impl View for MarkdownApp {
    type Vm = dyn AppViewModel;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        view! {
            <box style={SHELL}>
                {match vm.loaded() {
                    Op::Idle | Op::Running => view! { <text style={EMPTY}>"Loading…"</text> },
                    Op::Failed(error) => view! { <text style={EMPTY} role="alert">{error}</text> },
                    Op::Done(()) => view! {
                        <Toolbar />
                        {vm.problem().map(|p| view! { <text style={BANNER} role="alert">{p}</text> })}
                        <Page />
                    },
                }}
            </box>
        }
    }
}

const SHELL: Style = css! { display: flex; flex-direction: column; height: 100%; };
const EMPTY: Style = css! { app-region: drag; padding: 80px 24px; color: $text-2; text-align: center; };
const BANNER: Style = css! {
    padding: 8px 18px; background: $removed-soft; color: $removed; font-size: 13px; border-bottom: 1px solid $border;
};

stories! { title: "App" }

/// Everything real except the file.
#[story]
pub fn whole_app() -> Story<MarkdownApp> {
    Story::real::<TestOutside>().size(1080.0, 760.0)
}
#[story]
fn narrow_window() -> Story<MarkdownApp> {
    whole_app().size(480.0, 760.0)
}
