//! What can be done with the selection, and the mode.

use earkeep_framework::{prelude::*, tree::Modifiers};
use earkeep_framework_native::{Button, IconButton, Kind, MenuButton, MenuItem, TextField, Tooltip, floating};

use crate::{
    editor::{Mode, WhyNot},
    icons::{bold, code, comment, italic, link, redo, strike, undo},
    md::{
        format::{Block, Inline},
        node::Alert,
    },
    model::DocModel,
    theme::token,
};

#[view_model]
pub trait ToolbarViewModel {
    fn name(&self) -> String;
    fn mode(&self) -> Mode;
    fn can_undo(&self) -> bool;
    fn can_redo(&self) -> bool;
    /// The kind of block the selection is in, if there is one that can be changed.
    fn block(&self) -> Option<Block>;
    fn formats(&self) -> Vec<Inline>;
    /// Whether words are selected that can be formatted.
    fn has_words(&self) -> bool;
    /// `None` without words; otherwise whether they can have a comment.
    fn comment(&self) -> Option<Result<(), WhyNot>>;
    /// The address being typed, while a link is made or changed.
    fn link(&self) -> &Value<String>;
    fn linking(&self) -> bool;
    fn has_link(&self) -> bool;
    fn set_mode(&self, mode: Mode);
    fn undo(&self);
    fn redo(&self);
    fn make(&self, kind: Block);
    fn format(&self, kind: Inline);
    fn start_link(&self);
    fn apply_link(&self);
    fn remove_link(&self);
    fn cancel_link(&self);
    fn start_comment(&self);
}

pub struct ToolbarVm {
    model: Rc<DocModel>,
    link: Value<String>,
    linking: Value<bool>,
}
#[service]
impl ToolbarVm {
    pub fn new(model: Rc<DocModel>) -> Self {
        Self { model, link: Value::default(), linking: Value::default() }
    }
}
impl ToolbarVm {
    fn close(&self) {
        self.linking.set(false);
        self.model.focus_page();
    }
}
impl ToolbarViewModel for ToolbarVm {
    fn name(&self) -> String {
        self.model.files.name()
    }
    #[computed]
    fn mode(&self) -> Mode {
        self.model.read(|e| e.mode()).unwrap_or(Mode::View)
    }
    #[computed]
    fn can_undo(&self) -> bool {
        self.model.read(|e| e.can_undo()).unwrap_or(false)
    }
    #[computed]
    fn can_redo(&self) -> bool {
        self.model.read(|e| e.can_redo()).unwrap_or(false)
    }
    #[computed]
    fn block(&self) -> Option<Block> {
        self.model.read(|e| e.block_kind().filter(|_| e.can_change())).flatten()
    }
    #[computed]
    fn formats(&self) -> Vec<Inline> {
        self.model.read(|e| e.formats()).unwrap_or_default()
    }
    #[computed]
    fn has_words(&self) -> bool {
        self.model.read(|e| e.can_change() && e.selection().is_some_and(|s| !s.is_caret())).unwrap_or(false)
    }
    #[computed]
    fn comment(&self) -> Option<Result<(), WhyNot>> {
        self.model.read(|e| e.can_comment()).flatten()
    }
    fn link(&self) -> &Value<String> {
        &self.link
    }
    fn linking(&self) -> bool {
        self.linking.get()
    }
    #[computed]
    fn has_link(&self) -> bool {
        self.model.read(|e| e.link_here().is_some()).unwrap_or(false)
    }
    fn set_mode(&self, mode: Mode) {
        self.linking.set(false);
        self.model.set_mode(mode);
        self.model.focus_page();
    }
    fn undo(&self) {
        self.model.change(|e| e.undo());
    }
    fn redo(&self) {
        self.model.change(|e| e.redo());
    }
    fn make(&self, kind: Block) {
        self.model.change(|e| e.make_block(kind));
        self.model.focus_page();
    }
    fn format(&self, kind: Inline) {
        self.model.change(|e| e.toggle(kind));
    }
    fn start_link(&self) {
        if self.has_words() && self.mode() != Mode::View {
            self.link.set(self.model.read(|e| e.link_here()).flatten().unwrap_or_default());
            self.linking.set(true);
        }
    }
    fn apply_link(&self) {
        let url = self.link.get();
        self.model.change(|e| e.link(&url));
        self.close();
    }
    fn remove_link(&self) {
        self.model.change(|e| e.link(""));
        self.close();
    }
    fn cancel_link(&self) {
        self.close();
    }
    fn start_comment(&self) {
        self.model.change(|e| e.start_comment());
    }
}

const MODES: [(Mode, &str, &str, &str); 3] = [
    (Mode::Edit, "Editing", "Change the document itself", "1"),
    (Mode::Suggest, "Suggesting", "What you change becomes a suggestion", "2"),
    (Mode::View, "Viewing", "Read the document without changing it", "3"),
];
const BLOCKS: [(Block, &str); 13] = [
    (Block::Paragraph, "Text"),
    (Block::Heading(1), "Heading 1"),
    (Block::Heading(2), "Heading 2"),
    (Block::Heading(3), "Heading 3"),
    (Block::Bullet, "Bulleted list"),
    (Block::Numbered, "Numbered list"),
    (Block::Task, "Checklist"),
    (Block::Alert(Alert::Note), "Note"),
    (Block::Alert(Alert::Tip), "Tip"),
    (Block::Alert(Alert::Warning), "Warning"),
    (Block::Alert(Alert::Caution), "Caution"),
    (Block::Code, "Code block"),
    (Block::Quote, "Quote"),
];
const FORMATS: [(Inline, &str, fn() -> Svg, &str); 4] = [
    (Inline::Strong, "Bold", bold, "cmd+b"),
    (Inline::Emphasis, "Italic", italic, "cmd+i"),
    (Inline::Strike, "Strikethrough", strike, "cmd+shift+x"),
    (Inline::Code, "Code", code, "cmd+e"),
];

/// What is at the left end of the toolbar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Start {
    /// The buttons of the window, where the system has them on the left.
    #[default]
    Window,
    /// The same, and then the button that brings the sidebar back.
    Toggle,
    /// Another part of the window.
    Sidebar,
}

#[derive(Props)]
pub struct ToolbarProps {
    #[prop(default)]
    pub start: Start,
}
#[derive(Default)]
pub struct Toolbar;

#[view]
impl View for Toolbar {
    type Vm = dyn ToolbarViewModel;
    type Props = ToolbarProps;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>, props: Props<ToolbarProps>) -> Template {
        template! {
            // The window is also moved by the room around a bar that floats.
            <box style={AROUND}>
                <box style={BAR.then(&beside(props.start())).then(&floating())} role="toolbar" label="Formatting" on:keydown$window={|e| {
                    let with = Modifiers { alt: true, ..Modifiers::CMD };
                    let wanted = MODES.into_iter().find(|(.., key)| e.modifiers == with && *e.key.key == **key);
                    if let Some((mode, ..)) = wanted {
                        e.prevent_default();
                        vm.set_mode(mode);
                    }
                }}>
                    {(props.start() == Start::Toggle).then(|| template! { <box style={UNDER_TOGGLE} /> })}
                    {if vm.mode() == Mode::View {
                        template! { <text style={NAME} role="heading">{vm.name()}</text> }
                    } else if vm.linking() {
                        link_form(&vm)
                    } else {
                        tools(&vm)
                    }}
                    <box style={SPACE} />
                    // The page keeps the focus, and with it the caret and the selection.
                    <box on:pointerdown={|e| e.prevent_default()}>
                        <MenuButton
                            text={mode_name(vm.mode())} label={format!("Mode: {}", mode_name(vm.mode()))} items={modes(&vm)}
                        />
                    </box>
                </box>
            </box>
        }
    }
}

fn beside(start: Start) -> Style {
    if start == Start::Sidebar { AFTER_SIDEBAR } else { Style::NONE }
}

fn mode_name(mode: Mode) -> &'static str {
    MODES.iter().find(|(m, ..)| *m == mode).map_or("", |(_, name, ..)| name)
}

fn tools(vm: &Rc<dyn ToolbarViewModel>) -> Template {
    let vm = vm.clone();
    template! {
        <box style={TOOLS} on:pointerdown={|e| e.prevent_default()}>
            <Tooltip text="Undo">
                <IconButton style={TOOL} icon={undo()} label="Undo" shortcut="cmd+z" disabled={!vm.can_undo()} on:click={vm.undo} />
            </Tooltip>
            <Tooltip text="Redo">
                <IconButton
                    style={TOOL} icon={redo()} label="Redo" shortcut="cmd+shift+z" disabled={!vm.can_redo()} on:click={vm.redo}
                />
            </Tooltip>
            <box style={LINE} />
            <MenuButton
                kind={Kind::Plain} text={block_name(vm.block())} label={format!("Block: {}", block_name(vm.block()))}
                disabled={vm.block().is_none()} items={blocks(&vm)}
            />
            <box style={LINE} />
            {FORMATS.into_iter().map(|(kind, name, icon, keys)| template! {
                <Tooltip text={name}>
                    <IconButton
                        style={TOOL} icon={icon()} label={name} shortcut={keys} disabled={!vm.has_words()}
                        chosen={vm.formats().contains(&kind)} on:click={|_| vm.format(kind)}
                    />
                </Tooltip>
            }).collect::<Vec<_>>()}
            <Tooltip text="Link">
                <IconButton
                    style={TOOL} icon={link()} label="Link" shortcut="cmd+k" disabled={!vm.has_words()}
                    chosen={vm.formats().contains(&Inline::Link)} on:click={vm.start_link}
                />
            </Tooltip>
            <box style={LINE} />
            <Tooltip text="Comment">
                <IconButton
                    style={TOOL} icon={comment()} label="Comment" shortcut="cmd+alt+m"
                    disabled={vm.comment() != Some(Ok(()))} on:click={vm.start_comment}
                />
            </Tooltip>
            {match vm.comment() {
                Some(Err(why)) => Some(template! { <text style={WHY}>{why.text()}</text> }),
                _ => None,
            }}
        </box>
    }
}

fn modes(vm: &Rc<dyn ToolbarViewModel>) -> Vec<MenuItem> {
    let now = vm.mode();
    let item = |(mode, name, hint, _): (Mode, &str, &str, &str)| {
        let vm = vm.clone();
        MenuItem::new(name, move || vm.set_mode(mode)).detail(hint).chosen(now == mode)
    };
    MODES.into_iter().map(item).collect()
}

fn blocks(vm: &Rc<dyn ToolbarViewModel>) -> Vec<MenuItem> {
    let (now, edits) = (vm.block(), vm.mode() == Mode::Edit);
    let item = |(kind, name): (Block, &str)| {
        let vm = vm.clone();
        MenuItem::new(name, move || vm.make(kind)).chosen(now == Some(kind))
    };
    // A code block takes no suggestions.
    BLOCKS.into_iter().filter(|(kind, _)| edits || *kind != Block::Code).map(item).collect()
}

fn block_name(kind: Option<Block>) -> &'static str {
    BLOCKS.iter().find(|(k, _)| Some(*k) == kind).map_or("Block", |(_, name)| name)
}

fn link_form(vm: &Rc<dyn ToolbarViewModel>) -> Template {
    let vm = vm.clone();
    template! {
        <form
            style={LINKING} on:submit={vm.apply_link}
            on:keydown={|e| if &*e.key.key == "Escape" { e.prevent_default(); vm.cancel_link() }}
        >
            <TextField label="Link" bare placeholder="https://" style={FIELD} bind={vm.link().clone()} autofocus />
            <Button kind={Kind::Primary} on:click={vm.apply_link}>"Apply"</Button>
            {vm.has_link().then(|| template! { <Button kind={Kind::Plain} on:click={vm.remove_link}>"Remove"</Button> })}
            <Button kind={Kind::Plain} on:click={vm.cancel_link}>"Cancel"</Button>
        </form>
    }
}

const AROUND: Style = css! { display: flex; flex-direction: column; flex-shrink: 0; app-region: drag; };
const BAR: Style = css! {
    display: flex; flex-wrap: wrap; align-items: center; gap: 2px; min-height: 46px; padding: 0 12px; flex-shrink: 0;
    padding-left: max(12px, env(titlebar-inset-left)); padding-right: max(12px, env(titlebar-inset-right)); app-region: drag;
    // Too narrow for the tools and the window's buttons in one row.
    @media (max-width: 640px) { padding: 0 12px; padding-top: env(titlebar-height); }
    border-bottom: 1px solid $border; background: $card;
};
/// The button itself is the window's, above this.
const UNDER_TOGGLE: Style = css! { width: 34px; flex-shrink: 0; @media (max-width: 640px) { display: none; } };
const AFTER_SIDEBAR: Style = css! { padding-left: 12px; };
const TOOLS: Style = css! { display: flex; flex-wrap: wrap; align-items: center; gap: 2px; min-width: 0; };
const NAME: Style = css! { padding: 0 6px; font-family: $sans; font-size: $text-size; font-weight: 600; };
const SPACE: Style = css! { flex: 1; };
const LINE: Style = css! { width: 1px; height: 20px; margin: 0 6px; background: $border; };
/// Denser than elsewhere: there are many of them in one row.
const TOOL: Style = css! { width: 32px; height: 32px; };
const WHY: Style = css! {
    padding-left: 8px; min-width: 0; font-family: $sans; color: $text-2; font-size: $text-small;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
};
const LINKING: Style = css! { display: flex; align-items: center; gap: 6px; flex: 4; max-width: 520px; };
const FIELD: Style = css! { flex: 1; min-width: 0; };

stories! { title: "Components/All", rows: { "Toolbar": [with_words_selected, no_comment_in_code, making_a_link, viewing] } }

fn story(stub: ToolbarStub) -> Story<Toolbar> {
    Story::of(stub).props(ToolbarProps { start: Start::Window }).size(720.0, 60.0)
}
#[story]
fn with_words_selected() -> Story<Toolbar> {
    story(ToolbarStub {
        name: "note.md".into(),
        mode: Mode::Suggest.into(),
        can_undo: true.into(),
        block: Some(Block::Heading(2)).into(),
        formats: vec![Inline::Strong].into(),
        has_words: true.into(),
        comment: Some(Ok(())).into(),
        ..Default::default()
    })
}
#[story]
fn no_comment_in_code() -> Story<Toolbar> {
    story(ToolbarStub {
        name: "note.md".into(),
        mode: Mode::Edit.into(),
        block: Some(Block::Code).into(),
        has_words: true.into(),
        comment: Some(Err(WhyNot::Code)).into(),
        ..Default::default()
    })
}
#[story]
fn making_a_link() -> Story<Toolbar> {
    story(ToolbarStub {
        name: "note.md".into(),
        mode: Mode::Edit.into(),
        linking: true.into(),
        link: Value::new("https://example.com".to_owned()),
        has_link: true.into(),
        ..Default::default()
    })
}
#[story]
fn viewing() -> Story<Toolbar> {
    story(ToolbarStub { name: "note.md".into(), mode: Mode::View.into(), ..Default::default() })
}
