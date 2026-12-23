//! What `/` offers: formats for the words about to be typed, kinds for the block, things to insert.
//! In both editing modes, since a format is never a suggestion.

use super::{
    format::{Block, Inline},
    node::Alert,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Section {
    Text,
    Block,
    Insert,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    /// For the words typed next. `None` leaves every format.
    Format(Option<Inline>),
    Block(Block),
    Divider,
    Table,
    Image,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Command {
    pub label: &'static str,
    pub section: Section,
    pub action: Action,
    /// Names that people know from elsewhere: `h1`, `ul`, `hr`.
    pub aliases: &'static [&'static str],
}

const fn command(section: Section, label: &'static str, action: Action, aliases: &'static [&'static str]) -> Command {
    Command { label, section, action, aliases }
}

/// Inline code is not here: it is drawn whole and takes no caret, so nothing could be typed into it.
pub const COMMANDS: [Command; 20] = {
    use Section as S;
    const fn format(format: Inline) -> Action {
        Action::Format(Some(format))
    }
    const fn alert(alert: Alert) -> Action {
        Action::Block(Block::Alert(alert))
    }
    [
        command(S::Text, "Bold", format(Inline::Strong), &["strong", "b"]),
        command(S::Text, "Italic", format(Inline::Emphasis), &["emphasis", "i"]),
        command(S::Text, "Strikethrough", format(Inline::Strike), &["strike", "del", "s"]),
        command(S::Text, "Clear formatting", Action::Format(None), &["clear", "plain", "unformat", "remove"]),
        command(S::Block, "Text", Action::Block(Block::Paragraph), &["paragraph", "normal", "p"]),
        command(S::Block, "Heading 1", Action::Block(Block::Heading(1)), &["h1", "title"]),
        command(S::Block, "Heading 2", Action::Block(Block::Heading(2)), &["h2"]),
        command(S::Block, "Heading 3", Action::Block(Block::Heading(3)), &["h3"]),
        command(S::Block, "Bulleted list", Action::Block(Block::Bullet), &["ul", "bullet", "list"]),
        command(S::Block, "Numbered list", Action::Block(Block::Numbered), &["ol", "ordered", "list"]),
        command(S::Block, "Checklist", Action::Block(Block::Task), &["todo", "task", "checkbox", "list"]),
        command(S::Block, "Note", alert(Alert::Note), &["info", "callout", "hint"]),
        command(S::Block, "Tip", alert(Alert::Tip), &["callout", "hint"]),
        command(S::Block, "Warning", alert(Alert::Warning), &["callout", "hint"]),
        command(S::Block, "Caution", alert(Alert::Caution), &["error", "danger", "callout", "hint"]),
        command(S::Block, "Code block", Action::Block(Block::Code), &["code", "pre", "fence"]),
        command(S::Block, "Quote", Action::Block(Block::Quote), &["blockquote"]),
        command(S::Block, "Divider", Action::Divider, &["hr", "rule", "line"]),
        command(S::Insert, "Table", Action::Table, &["grid"]),
        command(S::Insert, "Image", Action::Image, &["picture", "img", "photo"]),
    ]
};

/// The commands that a filter finds, by the start of a word of the label or of an alias. Suggest
/// mode has no code blocks: CriticMarkup in one is code, so nothing could be suggested there.
pub fn matching(query: &str, suggest: bool) -> Vec<Command> {
    let query = query.to_lowercase();
    let found = |command: &Command| {
        let label = command.label.to_lowercase();
        label.starts_with(&query)
            || label.split(' ').any(|word| word.starts_with(&query))
            || command.aliases.iter().any(|alias| alias.starts_with(&query))
    };
    let offered = COMMANDS.into_iter().filter(|c| !suggest || c.action != Action::Block(Block::Code));
    offered.filter(found).collect()
}
