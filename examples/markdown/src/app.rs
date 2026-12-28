//! A window: a folder with one of its files, or the welcome.

use std::path::PathBuf;

use earkeep_framework::{prelude::*, scene::Picture, tree::Modifiers};
use earkeep_framework_native::{IconButton, Tooltip};

use crate::{
    document::{Document, titlebar},
    files::{Files, Read},
    folders::{FakeFolders, Folders},
    icons::sidebar,
    md::flush::Answer,
    sidebar::{FolderModel, Sidebar, SidebarViewModel, SidebarVm},
    theme::token,
    toolbar::Start,
    welcome::{Welcome, WelcomeViewModel, WelcomeVm},
    workbench::{Place, Workbench},
};

/// What the app gets from outside.
#[derive(Boundary)]
pub struct Outside {
    pub folders: Rc<dyn Folders>,
    pub workbench: Rc<Workbench>,
}

container! {
    /// The same for stories and tests.
    pub TestOutside { provides: [FakeFolders => dyn Folders, Workbench] }
}

container! {
    /// One for each window.
    pub WindowContainer {
        needs: [dyn Folders, Workbench],
        provides: [
            FolderModel,
            FolderVm => dyn FolderViewModel,
            SidebarVm => dyn SidebarViewModel,
            WelcomeVm => dyn WelcomeViewModel,
        ],
    }
}

container! {
    /// One for each file that is opened.
    pub FileContainer { needs: [dyn Folders, FolderModel], provides: [OpenFile => dyn Files] }
}

#[derive(Props)]
pub struct MarkdownProps {
    pub place: Place,
}
#[derive(Default)]
pub struct MarkdownApp;

#[view(container = WindowContainer)]
impl View for MarkdownApp {
    type Vm = ();
    type Props = MarkdownProps;

    fn render(self: Rc<Self>, _: Rc<()>, props: Props<MarkdownProps>) -> Template {
        match props.place() {
            Place::Welcome => template! { <Welcome /> },
            Place::Folder { path, file } => template! { <FolderPage path={path} file={file} /> },
        }
    }
}

#[derive(Props)]
pub struct FolderProps {
    pub path: PathBuf,
    /// What is open first.
    pub file: Option<PathBuf>,
}

#[view_model]
pub trait FolderViewModel {
    fn file(&self) -> Option<PathBuf>;
    fn has_sidebar(&self) -> bool;
    fn toggle_sidebar(&self);
}
pub struct FolderVm {
    model: Rc<FolderModel>,
}
#[service]
impl FolderVm {
    pub fn new(model: Rc<FolderModel>, props: Props<FolderProps>) -> Self {
        model.show(props.path(), props.file());
        Self { model }
    }
}
impl FolderViewModel for FolderVm {
    fn file(&self) -> Option<PathBuf> {
        self.model.file.get()
    }
    fn has_sidebar(&self) -> bool {
        self.model.is_shown.get()
    }
    fn toggle_sidebar(&self) {
        self.model.is_shown.toggle();
    }
}

#[derive(Default)]
pub struct FolderPage;

#[view(needs(dyn SidebarViewModel, dyn Folders, FolderModel))]
impl View for FolderPage {
    type Vm = dyn FolderViewModel;
    type Props = FolderProps;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>, _: Props<FolderProps>) -> Template {
        let start = {
            let vm = vm.clone();
            move || if vm.has_sidebar() { Start::Sidebar } else { Start::Toggle }
        };
        // Another file starts anew. What waits in the one before is written as it goes.
        let page = move |file: Option<PathBuf>| match file {
            Some(_) => {
                let start = start.clone();
                template! { <OpenPage start={start()} /> }
            }
            None => template! { <box style={NOTHING}><text style={HINT}>"Choose a file to open it"</text></box> },
        };
        template! {
            <box style={SHELL}>
                {vm.has_sidebar().then(|| template! { <Sidebar /> })}
                {repeat([vm.file()], |f| f.clone(), page.clone())}
                // At the same place with the sidebar and without it.
                <box style={TOGGLE} on:pointerdown={|e| e.prevent_default()} on:keydown$window={|e| {
                    if e.modifiers == (Modifiers { alt: true, ..Modifiers::CMD }) && *e.key.key == *"s" {
                        e.prevent_default();
                        vm.toggle_sidebar();
                    }
                }}>
                    <Tooltip text={toggle_name(vm.has_sidebar())}>
                        <IconButton
                            style={TOGGLE_BUTTON} icon={sidebar()} label={toggle_name(vm.has_sidebar())}
                            on:click={vm.toggle_sidebar}
                        />
                    </Tooltip>
                </box>
            </box>
        }
    }
}
fn toggle_name(is_shown: bool) -> &'static str {
    if is_shown { "Hide the sidebar" } else { "Show the sidebar" }
}

#[derive(Props)]
pub struct OpenProps {
    pub start: Start,
}
/// The file that is open when this appears.
#[derive(Default)]
pub struct OpenPage;

#[view(container = FileContainer)]
impl View for OpenPage {
    type Vm = ();
    type Props = OpenProps;

    fn render(self: Rc<Self>, _: Rc<()>, props: Props<OpenProps>) -> Template {
        template! { <Document start={props.start()} /> }
    }
}

/// It stays the same file when another one is opened, so that this one can still be written.
pub struct OpenFile(Rc<dyn Files>);
#[service]
impl OpenFile {
    pub fn new(folders: Rc<dyn Folders>, model: Rc<FolderModel>) -> Self {
        Self(folders.file(&model.file.get().unwrap_or_default()))
    }
}
impl Files for OpenFile {
    fn name(&self) -> String {
        self.0.name()
    }
    fn read(&self) -> Task<Result<Read, String>> {
        self.0.read()
    }
    fn write(&self, text: &str, hash: &str) -> Result<Answer, String> {
        self.0.write(text, hash)
    }
    fn image(&self, path: &str) -> Option<Picture> {
        self.0.image(path)
    }
    fn pick_image(&self) -> Task<Option<String>> {
        self.0.pick_image()
    }
    fn open(&self, url: &str) {
        self.0.open(url);
    }
}

const SHELL: Style = css! { display: flex; position: relative; height: 100%; min-height: 0; };
const NOTHING: Style = css! {
    display: flex; flex: 1; align-items: center; justify-content: center; min-width: 0; padding: 24px; app-region: drag;
};
const HINT: Style = css! { font-family: $sans; font-size: $text-size; color: $text-2; };
const TOGGLE: Style = css! {
    display: flex; align-items: center; position: absolute; top: 0; left: max(8px, env(titlebar-inset-left)); z-index: 20;
    height: max(46px, env(titlebar-height)); app-region: no-drag;
};
const TOGGLE_BUTTON: Style = css! { width: 32px; height: 32px; };

stories! { title: "Screens/Window", rows: { "A window": [with_a_file, with_no_file, after_the_last_one] } }

fn window(place: Place) -> Story<MarkdownApp> {
    Story::real::<TestOutside>().props(MarkdownProps { place }).size(1080.0, 760.0).titlebar_height(titlebar())
}
#[story]
pub fn with_a_file() -> Story<MarkdownApp> {
    window(Place::Folder { path: "/work/notes".into(), file: Some("/work/notes/Launch.md".into()) })
}
#[story]
fn with_no_file() -> Story<MarkdownApp> {
    window(Place::Folder { path: "/work/notes".into(), file: None })
}
#[story]
fn after_the_last_one() -> Story<MarkdownApp> {
    window(Place::Welcome)
}
