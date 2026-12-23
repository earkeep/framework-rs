//! What can be done with the selection, and the mode.

use earkeep_framework::{prelude::*, tree::Modifiers};

use crate::{
    editor::{Mode, WhyNot},
    icons::{BOLD, CHECK, CODE, COMMENT, DOWN, ITALIC, LINK, REDO, STRIKE, UNDO},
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
const FORMATS: [(Inline, &str, &str, &str); 4] = [
    (Inline::Strong, "Bold", BOLD, "cmd+b"),
    (Inline::Emphasis, "Italic", ITALIC, "cmd+i"),
    (Inline::Strike, "Strikethrough", STRIKE, "cmd+shift+x"),
    (Inline::Code, "Code", CODE, "cmd+e"),
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Menu {
    Mode,
    Blocks,
}

#[derive(Default)]
pub struct Toolbar {
    open: Value<Option<Menu>>,
    /// The button of the open menu with the menu under it.
    modes_at: ElementRef,
    blocks_at: ElementRef,
}

#[component]
impl View for Toolbar {
    type Vm = dyn ToolbarViewModel;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        view! {
            // The page keeps the focus, and with it the caret and the selection.
            <box style={BAR} role="toolbar" label="Formatting" on:keydown$window={|e| {
                let with = Modifiers { alt: true, ..Modifiers::CMD };
                let wanted = MODES.into_iter().find(|(.., key)| e.modifiers == with && *e.key.key == **key);
                if let Some((mode, ..)) = wanted {
                    e.prevent_default();
                    self.open.set(None);
                    vm.set_mode(mode);
                }
            }}>
                {if vm.mode() == Mode::View {
                    view! { <text style={NAME} role="heading">{vm.name()}</text> }
                } else if vm.linking() {
                    link_form(&vm)
                } else {
                    self.tools(&vm)
                }}
                <box style={SPACE} />
                <box style={ANCHOR} ref={self.modes_at}>
                    <button
                        style={MODE} label={format!("Mode: {}", mode_name(vm.mode()))} on:pointerdown={|e| e.prevent_default()}
                        on:click={|_| self.toggle(Menu::Mode)}
                    >
                        <text>{mode_name(vm.mode())}</text><icon path={DOWN} stroke={2.0} />
                    </button>
                    {(self.open.get() == Some(Menu::Mode)).then(|| self.modes(&vm))}
                </box>
            </box>
        }
    }
}

fn mode_name(mode: Mode) -> &'static str {
    MODES.iter().find(|(m, ..)| *m == mode).map_or("", |(_, name, ..)| name)
}

impl Toolbar {
    fn toggle(&self, menu: Menu) {
        self.open.set(if self.open.get() == Some(menu) { None } else { Some(menu) });
    }

    fn tools(self: &Rc<Self>, vm: &Rc<dyn ToolbarViewModel>) -> Template {
        let (this, vm) = (self.clone(), vm.clone());
        view! {
            <button style={TOOL} label="Undo" shortcut="cmd+z" disabled={!vm.can_undo()} on:pointerdown={|e| e.prevent_default()} on:click={vm.undo}>
                <icon path={UNDO} stroke={2.0} />
            </button>
            <button style={TOOL} label="Redo" shortcut="cmd+shift+z" disabled={!vm.can_redo()} on:pointerdown={|e| e.prevent_default()} on:click={vm.redo}>
                <icon path={REDO} stroke={2.0} />
            </button>
            <box style={LINE} />
            <box style={ANCHOR} ref={this.blocks_at}>
                <button
                    style={BLOCK} label={format!("Block: {}", block_name(vm.block()))} disabled={vm.block().is_none()}
                    on:pointerdown={|e| e.prevent_default()} on:click={|_| this.toggle(Menu::Blocks)}
                >
                    <text>{block_name(vm.block())}</text><icon path={DOWN} stroke={2.0} />
                </button>
                {(this.open.get() == Some(Menu::Blocks)).then(|| this.blocks(&vm))}
            </box>
            <box style={LINE} />
            {FORMATS.into_iter().map(|(kind, name, icon, keys)| view! {
                <button
                    style={[TOOL, if vm.formats().contains(&kind) { ON } else { Style::NONE }]}
                    label={name} shortcut={keys} disabled={!vm.has_words()}
                    on:pointerdown={|e| e.prevent_default()} on:click={|_| vm.format(kind)}
                >
                    <icon path={icon} stroke={2.0} />
                </button>
            }).collect::<Vec<_>>()}
            <button
                style={[TOOL, if vm.formats().contains(&Inline::Link) { ON } else { Style::NONE }]}
                label="Link" shortcut="cmd+k" disabled={!vm.has_words()}
                on:pointerdown={|e| e.prevent_default()} on:click={vm.start_link}
            >
                <icon path={LINK} stroke={2.0} />
            </button>
            <box style={LINE} />
            <button
                style={TOOL} label="Comment" shortcut="cmd+alt+m" disabled={vm.comment() != Some(Ok(()))}
                on:pointerdown={|e| e.prevent_default()} on:click={vm.start_comment}
            >
                <icon path={COMMENT} stroke={2.0} />
            </button>
            {match vm.comment() {
                Some(Err(why)) => Some(view! { <text style={WHY}>{why.text()}</text> }),
                _ => None,
            }}
        }
    }

    fn modes(self: &Rc<Self>, vm: &Rc<dyn ToolbarViewModel>) -> Template {
        let (this, vm) = (self.clone(), vm.clone());
        let row = move |(mode, name, hint, _): (Mode, &'static str, &'static str, &'static str)| {
            view! {
                <button style={[ROW, TALL]} role="menuitem" label={name} on:click={|_| { this.open.set(None); vm.set_mode(mode) }}>
                    <box><text>{name}</text><text style={HINT}>{hint}</text></box>
                    {(vm.mode() == mode).then(|| view! { <icon path={CHECK} stroke={2.0} /> })}
                </button>
            }
        };
        self.menu(
            "Mode",
            &self.modes_at,
            css! { right: 0; width: 290px; },
            Children::new(move || MODES.into_iter().map(&row).collect::<Vec<_>>()),
        )
    }
    fn blocks(self: &Rc<Self>, vm: &Rc<dyn ToolbarViewModel>) -> Template {
        let (this, vm) = (self.clone(), vm.clone());
        let edits = vm.mode() == Mode::Edit;
        let row = move |(kind, name): (Block, &'static str)| {
            view! {
                <button style={ROW} role="menuitem" label={name} on:click={|_| { this.open.set(None); vm.make(kind) }}>
                    <text>{name}</text>
                    {(vm.block() == Some(kind)).then(|| view! { <icon path={CHECK} stroke={2.0} /> })}
                </button>
            }
        };
        // A code block takes no suggestions.
        let offered = move || BLOCKS.into_iter().filter(move |(kind, _)| edits || *kind != Block::Code);
        self.menu(
            "Block",
            &self.blocks_at,
            css! { left: 0; width: 190px; },
            Children::new(move || offered().map(&row).collect::<Vec<_>>()),
        )
    }
    fn menu(self: &Rc<Self>, label: &'static str, button: &ElementRef, place: Style, rows: Children) -> Template {
        let (this, button) = (self.clone(), button.clone());
        view! {
            <box
                style={[MENU, place]} role="menu" label={label} on:pointerdown={|e| e.prevent_default()}
                on:pointerdown$window={|e| {
                    let beside = !e.bounds().contains(e.position);
                    if beside && !button.bounds().is_some_and(|b| b.contains(e.position)) {
                        this.open.set(None);
                    }
                }}
                on:keydown$window$capture={|e| if &*e.key.key == "Escape" { e.prevent_default(); e.stop(); this.open.set(None) }}
            >{rows}</box>
        }
    }
}

fn block_name(kind: Option<Block>) -> &'static str {
    BLOCKS.iter().find(|(k, _)| Some(*k) == kind).map_or("Block", |(_, name)| name)
}

fn link_form(vm: &Rc<dyn ToolbarViewModel>) -> Template {
    let vm = vm.clone();
    view! {
        <form
            style={LINKING} on:submit={vm.apply_link}
            on:keydown={|e| if &*e.key.key == "Escape" { e.prevent_default(); vm.cancel_link() }}
        >
            <input label="Link" placeholder="https://" style={FIELD} bind={vm.link()} autofocus />
            <button style={APPLY}>"Apply"</button>
            {vm.has_link().then(|| view! { <button style={TEXT_TOOL} on:click={vm.remove_link}>"Remove"</button> })}
            <button style={TEXT_TOOL} on:click={vm.cancel_link}>"Cancel"</button>
        </form>
    }
}

const BAR: Style = css! {
    /* Its menus hang over the page. */
    position: relative; z-index: 1;
    display: flex; align-items: center; gap: 2px; min-height: 46px; padding: 0 12px; flex-shrink: 0;
    padding-left: max(12px, env(titlebar-inset-left)); padding-right: max(12px, env(titlebar-inset-right)); app-region: drag;
    // Too narrow for the tools and the window's buttons in one row.
    @media (max-width: 640px) { padding: 0 12px; padding-top: env(titlebar-height); }
    border-bottom: 1px solid $border; background: $card; font-size: 13px;
};
const NAME: Style = css! { padding: 0 6px; font-weight: 600; };
const SPACE: Style = css! { flex: 1; };
const ANCHOR: Style = css! { position: relative; };
const LINE: Style = css! { width: 1px; height: 20px; margin: 0 6px; background: $border; };
const TOOL: Style = css! {
    width: 30px; height: 30px; border-radius: 7px; color: $text-2;
    &:hover { background: $soft; color: $ink; }
    &:disabled { opacity: 0.35; background: transparent; }
};
const ON: Style = css! { background: $accent-soft; color: $accent; };
const BLOCK: Style = css! {
    justify-content: space-between; width: 124px; height: 30px; padding: 0 6px 0 10px; border-radius: 7px; font-weight: 400;
    &:hover { background: $soft; }
    &:disabled { opacity: 0.45; background: transparent; }
};
const MODE: Style = css! {
    height: 30px; padding: 0 8px 0 12px; border-radius: 15px; background: $accent-soft; color: $accent;
    white-space: nowrap;
};
const WHY: Style = css! {
    padding-left: 8px; min-width: 0; color: $text-2; font-size: 12px;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
};
const MENU: Style = css! {
    position: absolute; top: 36px; z-index: 20; display: flex; flex-direction: column; padding: 6px;
    background: $card; border: 1px solid $border; border-radius: 12px; box-shadow: 0 12px 36px rgba(0, 0, 0, 0.18);
};
const ROW: Style = css! {
    justify-content: space-between; padding: 6px 10px; border-radius: 7px; font-weight: 400;
    &:hover { background: $soft; }
};
const TALL: Style = css! { padding: 8px 10px; };
const HINT: Style = css! { color: $text-2; font-size: 12px; };
const LINKING: Style = css! { display: flex; align-items: center; gap: 6px; flex: 4; max-width: 520px; };
const FIELD: Style = css! { flex: 1; min-width: 0; padding: 5px 10px; };
const APPLY: Style = css! {
    padding: 6px 12px; border-radius: 7px; background: $accent; color: $on-accent;
    &:hover { background: $accent-strong; }
};
const TEXT_TOOL: Style =
    css! { padding: 6px 10px; border-radius: 7px; font-weight: 400; &:hover { background: $soft; } };

stories! { title: "Components/Toolbar" }

fn story(stub: ToolbarStub) -> Story<Toolbar> {
    Story::of(stub).size(720.0, 60.0)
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
