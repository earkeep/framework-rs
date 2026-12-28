use earkeep_framework::prelude::*;
use earkeep_framework_native::{Banner, Kit, Spinner, Tone, kit};

use crate::{
    files::{FakeFiles, Files},
    margin::{MarginViewModel, MarginVm},
    model::DocModel,
    page::{Page, PageViewModel, PageVm},
    properties::{PropertiesViewModel, PropertiesVm},
    theme::token,
    toolbar::{Start, Toolbar, ToolbarViewModel, ToolbarVm},
};

container! {
    pub EditorContainer {
        needs: [dyn Files],
        provides: [
            DocModel,
            DocumentVm => dyn DocumentViewModel,
            PageVm => dyn PageViewModel,
            MarginVm => dyn MarginViewModel,
            ToolbarVm => dyn ToolbarViewModel,
            PropertiesVm => dyn PropertiesViewModel,
        ],
    }
}

container! {
    /// A file in memory, for stories and tests.
    pub TestOutside { provides: [FakeFiles => dyn Files] }
}

#[view_model]
pub trait DocumentViewModel {
    fn loaded(&self) -> Op<()>;
    fn problem(&self) -> Option<String>;
}
pub struct DocumentVm {
    model: Rc<DocModel>,
}
#[service]
impl DocumentVm {
    pub fn new(model: Rc<DocModel>) -> Self {
        Self { model }
    }
}
impl DocumentViewModel for DocumentVm {
    fn loaded(&self) -> Op<()> {
        self.model.loaded.get()
    }
    #[computed]
    fn problem(&self) -> Option<String> {
        let failed = self.model.save_error.get().map(|e| format!("Not saved: {e}"));
        failed.or_else(|| self.model.read(|e| e.problem()).flatten().map(str::to_owned))
    }
}

#[derive(Props)]
pub struct DocumentProps {
    #[prop(default)]
    pub start: Start,
}
/// The editor of one file.
#[derive(Default)]
pub struct Document;

#[view(container = EditorContainer)]
impl View for Document {
    type Vm = ();
    type Props = DocumentProps;

    fn render(self: Rc<Self>, _: Rc<Self::Vm>, props: Props<DocumentProps>) -> Template {
        template! { <Screen start={props.start()} /> }
    }
}

/// All of the editor. The document only adds what it needs, so stories can show it in any state.
#[derive(Default)]
pub struct Screen;

#[view(needs(dyn ToolbarViewModel, dyn PageViewModel, dyn MarginViewModel, dyn PropertiesViewModel))]
impl View for Screen {
    type Vm = dyn DocumentViewModel;
    type Props = DocumentProps;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>, props: Props<DocumentProps>) -> Template {
        template! {
            <box style={SHELL}>
                {match vm.loaded() {
                    Op::Idle | Op::Running => template! {
                        <box style={WAIT}><Spinner /><text style={EMPTY}>"Loading…"</text></box>
                    },
                    Op::Failed(error) => template! { <box style={WAIT}><Banner title={error} tone={Tone::Danger} /></box> },
                    Op::Done(()) => template! {
                        <Toolbar start={props.start()} />
                        {vm.problem().map(|p| template! { <Banner title={p} tone={Tone::Danger} /> })}
                        <Page />
                    },
                }}
            </box>
        }
    }
}

const SHELL: Style = css! { display: flex; flex-direction: column; flex: 1; min-width: 0; height: 100%; };
const WAIT: Style = css! {
    display: flex; flex-direction: column; align-items: center; gap: 12px; padding: 80px 24px; app-region: drag;
};
const EMPTY: Style = css! { font-family: $sans; color: $text-2; text-align: center; };

/// As high as the toolbar, for the buttons of the window. Where the toolbar floats, with the room around it.
pub fn titlebar() -> f32 {
    if kit() == Kit::Apple { 62.0 } else { 46.0 }
}

stories! {
    title: "Screens/Editor",
    rows: { "A file": [one_file], "Without a file": [being_read, cannot_be_read] },
}

/// Everything real except the file.
#[story]
pub fn one_file() -> Story<Document> {
    Story::real::<TestOutside>()
        .props(DocumentProps { start: Start::Window })
        .size(1080.0, 760.0)
        .titlebar_height(titlebar())
}

fn screen(loaded: Op<()>) -> Story<Screen> {
    Story::of(DocumentStub { loaded: loaded.into(), ..Default::default() })
        .props(DocumentProps { start: Start::Window })
        .size(1080.0, 760.0)
        .titlebar_height(titlebar())
}
#[story]
fn being_read() -> Story<Screen> {
    screen(Op::Running)
}
#[story]
fn cannot_be_read() -> Story<Screen> {
    screen(Op::Failed("note.md cannot be read: permission denied".to_owned()))
}
