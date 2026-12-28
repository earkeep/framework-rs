//! The folder of the window, as a tree.

use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet, HashMap},
    path::{Path, PathBuf},
};

use earkeep_framework::{prelude::*, reactive};
use earkeep_framework_native::{Button, Kind, floating};

use crate::{
    folders::{Folders, Item, name},
    icons::{chevron, file, folder},
    model::LOOK_EVERY,
    theme::token,
    workbench::Workbench,
};

/// The folder of a window, and which file of it is open.
pub struct FolderModel {
    pub root: Value<PathBuf>,
    pub file: Value<Option<PathBuf>>,
    pub is_shown: Value<bool>,
    open: Value<BTreeSet<PathBuf>>,
    lists: Value<BTreeMap<PathBuf, Result<Vec<Item>, String>>>,
    folders: Rc<dyn Folders>,
    life: RefCell<Option<Life>>,
}
#[service]
impl FolderModel {
    pub fn new(folders: Rc<dyn Folders>) -> Self {
        Self {
            root: Value::default(),
            file: Value::default(),
            is_shown: Value::new(true),
            open: Value::default(),
            lists: Value::default(),
            folders,
            life: RefCell::default(),
        }
    }
    fn start(self: Rc<Self>, life: Life) {
        self.life.replace(Some(life.clone()));
        // Others add and remove files too.
        life.every(LOOK_EVERY, move || {
            self.read(self.root.get());
            self.open.get().into_iter().for_each(|path| self.read(path));
        });
    }
}
impl FolderModel {
    pub fn show(self: &Rc<Self>, root: PathBuf, file: Option<PathBuf>) {
        self.root.set(root.clone());
        self.file.set(file);
        self.read(root);
    }
    fn read(self: &Rc<Self>, path: PathBuf) {
        let Some(life) = self.life.borrow().clone() else { return };
        let this = self.clone();
        life.spawn(async move {
            let list = this.folders.list(&path).await;
            this.lists.update(|all| _ = all.insert(path, list));
        });
    }
    pub fn set_open(self: &Rc<Self>, path: &Path, is_open: bool) {
        if is_open {
            self.open.update(|all| _ = all.insert(path.to_owned()));
            self.read(path.to_owned());
        } else {
            self.open.update(|all| _ = all.remove(path));
        }
    }
    /// The rows that show: what is in an open folder is under it.
    pub fn rows(&self) -> Vec<TreeRow> {
        fn walk(this: &FolderModel, folder: &Path, depth: usize, out: &mut Vec<TreeRow>) {
            let items = this.lists.with(|all| all.get(folder).cloned());
            for item in items.and_then(Result::ok).unwrap_or_default() {
                let is_open = item.is_folder.then(|| this.open.with(|open| open.contains(&item.path)));
                out.push(TreeRow { name: item.name(), path: item.path.clone(), depth, is_open });
                if is_open == Some(true) {
                    walk(this, &item.path, depth + 1, out);
                }
            }
        }
        let mut out = Vec::new();
        walk(self, &self.root.get(), 0, &mut out);
        out
    }
    pub fn problem(&self) -> Option<String> {
        let shown: Vec<_> = self.rows().into_iter().filter(|r| r.is_open == Some(true)).map(|r| r.path).collect();
        let shown = [self.root.get()].into_iter().chain(shown);
        self.lists.with(|all| shown.filter_map(|path| all.get(&path)?.clone().err()).next())
    }
    fn is_empty(&self) -> bool {
        self.lists.with(|all| all.get(&self.root.get()).is_some_and(|l| l.as_ref().is_ok_and(Vec::is_empty)))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct TreeRow {
    pub path: PathBuf,
    pub name: String,
    pub depth: usize,
    /// `None` for a file.
    pub is_open: Option<bool>,
}

#[view_model]
pub trait SidebarViewModel {
    fn title(&self) -> String;
    fn rows(&self) -> Vec<TreeRow>;
    /// Nothing in the folder is for this app.
    fn is_empty(&self) -> bool;
    fn problem(&self) -> Option<String>;
    fn file(&self) -> Option<PathBuf>;
    /// Opens a file, or opens and closes a folder.
    fn press(&self, row: TreeRow);
    fn set_open(&self, row: TreeRow, is_open: bool);
    fn open_folder(&self);
    fn hide(&self);
}
pub struct SidebarVm {
    model: Rc<FolderModel>,
    workbench: Rc<Workbench>,
}
#[service]
impl SidebarVm {
    pub fn new(model: Rc<FolderModel>, workbench: Rc<Workbench>) -> Self {
        Self { model, workbench }
    }
}
impl SidebarViewModel for SidebarVm {
    fn title(&self) -> String {
        name(&self.model.root.get())
    }
    #[computed]
    fn rows(&self) -> Vec<TreeRow> {
        self.model.rows()
    }
    #[computed]
    fn is_empty(&self) -> bool {
        self.model.is_empty()
    }
    #[computed]
    fn problem(&self) -> Option<String> {
        self.model.problem()
    }
    fn file(&self) -> Option<PathBuf> {
        self.model.file.get()
    }
    fn press(&self, row: TreeRow) {
        match row.is_open {
            Some(is_open) => self.model.set_open(&row.path, !is_open),
            None => self.model.file.set(Some(row.path)),
        }
    }
    fn set_open(&self, row: TreeRow, is_open: bool) {
        self.model.set_open(&row.path, is_open);
    }
    fn open_folder(&self) {
        self.workbench.pick();
    }
    fn hide(&self) {
        self.model.is_shown.set(false);
    }
}

#[derive(Default)]
pub struct Sidebar {
    /// The row that the keys are at.
    at: Value<Option<PathBuf>>,
    refs: RefCell<HashMap<PathBuf, ElementRef>>,
    all: ElementRef,
}
impl Sidebar {
    fn row_ref(&self, path: &Path) -> ElementRef {
        self.refs.borrow_mut().entry(path.to_owned()).or_default().clone()
    }
    /// The row that Tab goes to.
    fn home(&self, vm: &Rc<dyn SidebarViewModel>) -> Option<PathBuf> {
        let rows = vm.rows();
        let there = |path: &PathBuf| rows.iter().any(|r| r.path == *path);
        self.at.get().filter(there).or_else(|| vm.file().filter(there)).or_else(|| rows.first().map(|r| r.path.clone()))
    }
    fn go(&self, path: &Path) {
        self.at.set(Some(path.to_owned()));
        // Only the row that the keys are at takes the focus.
        reactive::flush();
        self.row_ref(path).focus();
        self.row_ref(path).scroll_into_view();
    }
    fn press(&self, vm: &Rc<dyn SidebarViewModel>, row: &TreeRow) {
        vm.press(row.clone());
        // It would lie over the file.
        if row.is_open.is_none() && self.all.window().is_some_and(|(width, _)| width <= NARROW) {
            vm.hide();
        }
    }
    fn key(&self, vm: &Rc<dyn SidebarViewModel>, event: &Event) {
        let rows = vm.rows();
        let Some(now) = self.home(vm).and_then(|at| rows.iter().position(|r| r.path == at)) else { return };
        let (row, last) = (&rows[now], rows.len() - 1);
        if event.modifiers.cmd() || event.modifiers.alt || event.modifiers.ctrl {
            return;
        }
        match &*event.key.key {
            "ArrowDown" => self.go(&rows[(now + 1).min(last)].path),
            "ArrowUp" => self.go(&rows[now.saturating_sub(1)].path),
            "Home" => self.go(&rows[0].path),
            "End" => self.go(&rows[last].path),
            "ArrowRight" => match row.is_open {
                Some(false) => vm.set_open(row.clone(), true),
                Some(true) if rows.get(now + 1).is_some_and(|r| r.depth > row.depth) => self.go(&rows[now + 1].path),
                _ => {}
            },
            "ArrowLeft" if row.is_open == Some(true) => vm.set_open(row.clone(), false),
            "ArrowLeft" => {
                if let Some(parent) = rows[..now].iter().rfind(|r| r.depth < row.depth) {
                    self.go(&parent.path);
                }
            }
            "Enter" | "Space" | " " => self.press(vm, row),
            _ => return,
        }
        event.prevent_default();
    }
    fn row(self: &Rc<Self>, vm: &Rc<dyn SidebarViewModel>, row: TreeRow) -> Template {
        let (this, vm) = (self.clone(), vm.clone());
        let indent = row.depth as f32 * 14.0;
        let is_file = row.is_open.is_none();
        let is_chosen = {
            let (vm, path) = (vm.clone(), row.path.clone());
            move || vm.file().as_ref() == Some(&path)
        };
        let is_home = {
            let (this, vm, path) = (this.clone(), vm.clone(), row.path.clone());
            move || this.home(&vm).as_ref() == Some(&path)
        };
        let turned = if row.is_open == Some(true) {
            css! { transform: rotate(90deg); }
        } else {
            Style::NONE
        };
        let click = {
            let row = row.clone();
            move || {
                this.at.set(Some(row.path.clone()));
                this.press(&vm, &row);
            }
        };
        let reference = self.row_ref(&row.path);
        let (label, level) = (row.name.clone(), row.depth as i32 + 1);
        let tone = {
            let is_chosen = is_chosen.clone();
            move || if is_chosen() { ROW_ON } else { Style::NONE }
        };
        let name = row.name.clone();
        let inside = move || {
            template! {
                <box style={css! { width: {indent}px; flex-shrink: 0; }} />
                {if is_file {
                    template! { <box style={MARK} /> }
                } else {
                    template! { <icon src={chevron()} style={[MARK, turned.clone()]} /> }
                }}
                <icon src={if is_file { file() } else { folder() }} style={ICON} />
                <text style={NAME} decorative>{name.clone()}</text>
            }
        };
        match row.is_open {
            Some(is_open) => template! {
                <box
                    ref={reference} role="treeitem" label={label} level={level} expanded={is_open} focusable={is_home()}
                    style={ROW} on:click={|_| click()}
                >{inside()}</box>
            },
            None => template! {
                <box
                    ref={reference} role="treeitem" label={label} level={level} chosen={is_chosen()} focusable={is_home()}
                    style={[ROW, tone()]} on:click={|_| click()}
                >{inside()}</box>
            },
        }
    }
}

#[view]
impl View for Sidebar {
    type Vm = dyn SidebarViewModel;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        let (this, for_rows) = (self.clone(), vm.clone());
        template! {
            // The window is also moved by the room around a sidebar that floats.
            <box ref={self.all} style={AROUND}>
                <box style={SIDE.then(&floating())}>
                    <text role="heading" style={TITLE}>{vm.title()}</text>
                    {vm.problem().map(|p| template! { <text role="alert" style={SAID}>{p.clone()}</text> })}
                    {vm.is_empty().then(|| template! { <text style={SAID}>"No markdown files here"</text> })}
                    <box role="tree" label={format!("Files in {}", vm.title())} style={TREE} on:keydown={|e| self.key(&vm, e)}>
                        {repeat(vm.rows(), |r| r.path.clone(), move |r| this.row(&for_rows, r))}
                    </box>
                    <box style={BOTTOM}>
                        <Button kind={Kind::Plain} shortcut="cmd+o" on:click={vm.open_folder}>"Open folder…"</Button>
                    </box>
                </box>
            </box>
        }
    }
}

/// As in the styles.
const NARROW: f32 = 640.0;
const AROUND: Style = css! {
    display: flex; flex-direction: column; flex-shrink: 0; width: 248px; min-height: 0; app-region: drag;
    // No room beside the page: it lies over it.
    @media (max-width: 640px) { position: absolute; top: 0; bottom: 0; left: 0; z-index: 10; }
};
const SIDE: Style = css! {
    display: flex; flex-direction: column; flex: 1; min-height: 0; app-region: drag;
    padding-top: max(46px, env(titlebar-height)); background: $soft; border-right: 1px solid $border;
};
const TITLE: Style = css! {
    flex-shrink: 0; padding: 4px 16px 8px; font-family: $sans; font-size: $text-small; font-weight: 600; color: $text-2;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
};
const SAID: Style = css! { padding: 4px 16px; font-family: $sans; font-size: $text-small; color: $text-2; };
const TREE: Style = css! {
    display: flex; flex-direction: column; flex: 1; min-height: 0; padding: 2px 8px; overflow-y: auto; app-region: no-drag;
};
const ROW: Style = css! {
    display: flex; align-items: center; flex-shrink: 0; gap: 4px; height: 28px; padding: 0 6px; border-radius: 6px;
    cursor: default; &:hover { background: color-mix(in srgb, $ink 6%, transparent); }
    &:focus-visible { outline: 2px solid $accent; outline-offset: -2px; }
};
const ROW_ON: Style = css! {
    background: color-mix(in srgb, $ink 11%, transparent); &:hover { background: color-mix(in srgb, $ink 14%, transparent); }
};
const MARK: Style =
    css! { width: 14px; height: 14px; flex-shrink: 0; color: $text-2; transition: transform 120ms ease; };
const ICON: Style = css! { width: 16px; height: 16px; flex-shrink: 0; margin-right: 2px; color: $text-2; };
const NAME: Style = css! {
    min-width: 0; font-family: $sans; font-size: $text-size; color: $ink; white-space: nowrap; overflow: hidden;
    text-overflow: ellipsis;
};
const BOTTOM: Style = css! { display: flex; flex-shrink: 0; padding: 8px; border-top: 1px solid $border; };

stories! { title: "Components/All", rows: { "Sidebar": [a_folder, nothing_for_us, cannot_be_listed] } }

fn story(stub: SidebarStub) -> Story<Sidebar> {
    Story::of(SidebarStub { title: "notes".to_owned().into(), ..stub }).size(248.0, 360.0)
}
#[story]
fn a_folder() -> Story<Sidebar> {
    let row = |path: &str, depth, is_open| TreeRow { path: path.into(), name: name(Path::new(path)), depth, is_open };
    let rows = vec![
        row("meetings", 0, Some(true)),
        row("meetings/2026", 1, Some(false)),
        row("meetings/Monday.md", 1, None),
        row("Ideas.md", 0, None),
        row("A name that is longer than the sidebar is wide.md", 0, None),
    ];
    story(SidebarStub { rows: rows.into(), file: Some("Ideas.md".into()).into(), ..Default::default() })
}
#[story]
fn nothing_for_us() -> Story<Sidebar> {
    story(SidebarStub { is_empty: true.into(), ..Default::default() })
}
#[story]
fn cannot_be_listed() -> Story<Sidebar> {
    let problem = "/work/notes cannot be read: permission denied".to_owned();
    story(SidebarStub { problem: Some(problem).into(), ..Default::default() })
}
