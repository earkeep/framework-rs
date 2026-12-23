//! The document: markdown and CriticMarkup in one tree that the editor changes directly.
//!
//! - **A clean node is a byte copy of its own source.** `span` is exactly what the node was read
//!   from, and that is what is printed until `dirty` is set. Dirtiness goes neither up nor down, so
//!   only what someone edited is ever spelled out again, and the rest of the file stays as it was.
//! - **How something was spelled is kept** although it is rarely needed: a node that becomes dirty
//!   has to be printed, and by then its source is gone.
//!
//! Nodes live in one `Vec` and are named by [`Id`]. Taking a node out of the tree leaves its slot
//! behind, which costs little: every commit reads the document anew.

use std::{
    collections::HashMap,
    ops::{Index, IndexMut},
    rc::Rc,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Id(pub u32);

/// A range of bytes in the source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, Debug)]
pub struct Node {
    pub kind: Kind,
    /// `None` for what an edit made: there is nothing to copy.
    pub span: Option<Span>,
    /// The node no longer says what `span` does. Means nothing for its children.
    pub dirty: bool,
    pub parent: Option<Id>,
    pub children: Vec<Id>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fence {
    pub char: char,
    pub length: usize,
    pub indent: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

/// GitHub's alerts: `> [!NOTE]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alert {
    Note,
    Tip,
    Important,
    Warning,
    Caution,
}
impl Alert {
    pub const EACH: [Alert; 5] = [Alert::Note, Alert::Tip, Alert::Important, Alert::Warning, Alert::Caution];

    pub fn name(self) -> &'static str {
        match self {
            Alert::Note => "note",
            Alert::Tip => "tip",
            Alert::Important => "important",
            Alert::Warning => "warning",
            Alert::Caution => "caution",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkStyle {
    Inline,
    Reference,
    Collapsed,
    Shortcut,
    Autolink,
    /// A bare address, which has no delimiters at all.
    Bare,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub url: String,
    pub title: Option<String>,
    pub style: LinkStyle,
    /// As written.
    pub label: Option<String>,
}

/// `{++text++}`, `{--text--}` and `{==text==}`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Ins,
    Del,
    Highlight,
}

/// What says which suggestion or note a marker belongs to.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tag {
    /// `{#id}`, which names its entry in the metadata at the end of the file.
    pub id: Option<String>,
    /// Typed, and not in the file yet: it has no id until it is committed.
    pub provisional: bool,
    /// Markers that one key press made in several blocks. They get one id, since they are one
    /// thing to accept or refuse. Never written.
    pub group: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Document,
    Paragraph,
    Heading {
        level: u8,
        setext: bool,
        /// The `#`s an ATX heading may end with.
        closing: String,
    },
    ThematicBreak,
    CodeBlock {
        /// `None` for code that is only indented.
        fence: Option<Fence>,
        info: String,
        /// The code. A fenced block whose lines are the file's own bytes also has it as one text
        /// child, which can be typed into.
        value: String,
    },
    Blockquote {
        alert: Option<Alert>,
    },
    List {
        ordered: bool,
        start: u32,
        tight: bool,
    },
    ListItem {
        marker: char,
        /// Columns from the marker to the content.
        padding: usize,
        /// `- [ ]`: whether it is done.
        task: Option<bool>,
    },
    Table {
        align: Vec<Option<Align>>,
    },
    TableRow {
        header: bool,
    },
    TableCell {
        header: bool,
        align: Option<Align>,
    },
    /// `[label]: url "title"`, which shows nothing.
    LinkDefinition {
        label: String,
        url: String,
        title: Option<String>,
    },

    Text {
        /// What is shown: `\*` is one character here and two in the source.
        value: String,
        /// The value as it was read, kept by the first edit in place, so that the escapes around
        /// the edit survive it.
        original: Option<String>,
    },
    Emphasis {
        marker: char,
    },
    Strong {
        marker: char,
    },
    Strike,
    CodeSpan {
        fence: usize,
        value: String,
    },
    Link(Link),
    Image {
        link: Link,
        alt: String,
    },
    HardBreak {
        backslash: bool,
    },
    SoftBreak,
    /// `[ ] ` at the start of a task.
    TaskMarker {
        checked: bool,
        raw: String,
    },
    /// `[!NOTE]` at the start of an alert.
    AlertMarker {
        alert: Alert,
        raw: String,
    },

    Critic {
        mark: Mark,
        tag: Tag,
    },
    /// `{~~old~>new~~}`: two children, `SubOld` and `SubNew`.
    Substitution {
        tag: Tag,
    },
    SubOld,
    SubNew,
    /// `{>>note<<}`, which is shown beside the text.
    Comment {
        value: String,
        /// The highlight it is about, if it directly follows one.
        anchor: Option<Id>,
        tag: Tag,
    },
}

#[derive(Clone, Debug)]
pub struct Doc {
    /// What every span points into.
    pub source: Rc<str>,
    pub nodes: Vec<Node>,
    /// By normalized label.
    pub definitions: HashMap<String, (String, Option<String>)>,
}

pub const ROOT: Id = Id(0);

impl Index<Id> for Doc {
    type Output = Node;
    fn index(&self, id: Id) -> &Node {
        &self.nodes[id.0 as usize]
    }
}
impl IndexMut<Id> for Doc {
    fn index_mut(&mut self, id: Id) -> &mut Node {
        &mut self.nodes[id.0 as usize]
    }
}

impl Kind {
    pub fn text(value: impl Into<String>) -> Kind {
        Kind::Text { value: value.into(), original: None }
    }
    pub fn critic(mark: Mark, tag: Tag) -> Kind {
        Kind::Critic { mark, tag }
    }

    /// Whether it can have children.
    pub fn is_parent(&self) -> bool {
        !matches!(
            self,
            Kind::ThematicBreak
                | Kind::LinkDefinition { .. }
                | Kind::Text { .. }
                | Kind::CodeSpan { .. }
                | Kind::Image { .. }
                | Kind::HardBreak { .. }
                | Kind::SoftBreak
                | Kind::TaskMarker { .. }
                | Kind::AlertMarker { .. }
                | Kind::Comment { .. }
        )
    }

    pub fn is_inline(&self) -> bool {
        matches!(
            self,
            Kind::Text { .. }
                | Kind::Emphasis { .. }
                | Kind::Strong { .. }
                | Kind::Strike
                | Kind::CodeSpan { .. }
                | Kind::Link(_)
                | Kind::Image { .. }
                | Kind::HardBreak { .. }
                | Kind::SoftBreak
                | Kind::TaskMarker { .. }
                | Kind::AlertMarker { .. }
                | Kind::Critic { .. }
                | Kind::Substitution { .. }
                | Kind::SubOld
                | Kind::SubNew
                | Kind::Comment { .. }
        )
    }

    pub fn is_text(&self) -> bool {
        matches!(self, Kind::Text { .. })
    }
    pub fn is_mark(&self, wanted: Mark) -> bool {
        matches!(self, Kind::Critic { mark, .. } if *mark == wanted)
    }
    pub fn is_format(&self) -> bool {
        matches!(self, Kind::Emphasis { .. } | Kind::Strong { .. } | Kind::Strike)
    }

    /// Of a marker, a substitution or a note.
    pub fn tag(&self) -> Option<&Tag> {
        match self {
            Kind::Critic { tag, .. } | Kind::Substitution { tag } | Kind::Comment { tag, .. } => Some(tag),
            _ => None,
        }
    }
    pub fn tag_mut(&mut self) -> Option<&mut Tag> {
        match self {
            Kind::Critic { tag, .. } | Kind::Substitution { tag } | Kind::Comment { tag, .. } => Some(tag),
            _ => None,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Kind::Document => "document",
            Kind::Paragraph => "paragraph",
            Kind::Heading { .. } => "heading",
            Kind::ThematicBreak => "thematicBreak",
            Kind::CodeBlock { .. } => "codeBlock",
            Kind::Blockquote { .. } => "blockquote",
            Kind::List { .. } => "list",
            Kind::ListItem { .. } => "listItem",
            Kind::Table { .. } => "table",
            Kind::TableRow { .. } => "tableRow",
            Kind::TableCell { .. } => "tableCell",
            Kind::LinkDefinition { .. } => "linkDefinition",
            Kind::Text { .. } => "text",
            Kind::Emphasis { .. } => "emphasis",
            Kind::Strong { .. } => "strong",
            Kind::Strike => "strike",
            Kind::CodeSpan { .. } => "codeSpan",
            Kind::Link(_) => "link",
            Kind::Image { .. } => "image",
            Kind::HardBreak { .. } => "hardBreak",
            Kind::SoftBreak => "softBreak",
            Kind::TaskMarker { .. } => "taskMarker",
            Kind::AlertMarker { .. } => "alertMarker",
            Kind::Critic { mark: Mark::Ins, .. } => "ins",
            Kind::Critic { mark: Mark::Del, .. } => "del",
            Kind::Critic { mark: Mark::Highlight, .. } => "mark",
            Kind::Substitution { .. } => "substitution",
            Kind::SubOld => "subOld",
            Kind::SubNew => "subNew",
            Kind::Comment { .. } => "comment",
        }
    }
}

impl Doc {
    pub fn new(source: &str) -> Self {
        let root = Node {
            kind: Kind::Document,
            span: Some(Span { start: 0, end: source.len() }),
            dirty: false,
            parent: None,
            children: vec![],
        };
        Self { source: source.into(), nodes: vec![root], definitions: HashMap::new() }
    }

    /// A node read from the source, not yet anywhere in the tree.
    pub fn add(&mut self, kind: Kind, start: usize, end: usize) -> Id {
        self.push(Node { kind, span: Some(Span { start, end }), dirty: false, parent: None, children: vec![] })
    }
    /// A node that an edit makes.
    pub fn create(&mut self, kind: Kind, children: Vec<Id>) -> Id {
        let id = self.push(Node { kind, span: None, dirty: true, parent: None, children: vec![] });
        self.set_children(id, children);
        id
    }
    fn push(&mut self, node: Node) -> Id {
        self.nodes.push(node);
        Id(self.nodes.len() as u32 - 1)
    }

    pub fn kind(&self, id: Id) -> &Kind {
        &self[id].kind
    }
    pub fn parent(&self, id: Id) -> Option<Id> {
        self[id].parent
    }
    pub fn children(&self, id: Id) -> &[Id] {
        &self[id].children
    }
    pub fn set_children(&mut self, id: Id, children: Vec<Id>) {
        for child in &children {
            self[*child].parent = Some(id);
        }
        self[id].children = children;
    }
    /// Replaces `remove` children from `at` on, and marks the parent, whose content that is.
    pub fn splice(&mut self, parent: Id, at: usize, remove: usize, insert: &[Id]) {
        for child in insert {
            self[*child].parent = Some(parent);
        }
        self[parent].children.splice(at..at + remove, insert.iter().copied());
        self[parent].dirty = true;
    }

    pub fn mark_dirty(&mut self, id: Id) {
        self[id].dirty = true;
    }
    /// Whether it, or anything in it, has to be printed and cannot be copied.
    pub fn has_dirty(&self, id: Id) -> bool {
        let node = &self[id];
        node.dirty || node.span.is_none() || node.children.iter().any(|c| self.has_dirty(*c))
    }

    /// A run's characters; empty for anything else.
    pub fn text(&self, id: Id) -> &str {
        match &self[id].kind {
            Kind::Text { value, .. } => value,
            _ => "",
        }
    }
    pub fn set_text(&mut self, id: Id, to: String) {
        if let Kind::Text { value, .. } = &mut self[id].kind {
            *value = to;
        }
    }

    /// Itself and everything in it, parents first.
    pub fn walk(&self, id: Id) -> Vec<Id> {
        let mut out = vec![];
        let mut stack = vec![id];
        while let Some(at) = stack.pop() {
            out.push(at);
            stack.extend(self[at].children.iter().rev());
        }
        out
    }
    /// Its parent, that one's parent, and so on.
    pub fn ancestors(&self, id: Id) -> impl Iterator<Item = Id> + '_ {
        std::iter::successors(self[id].parent, |at| self[*at].parent)
    }
    pub fn is_in(&self, id: Id, ancestor: Id) -> bool {
        id == ancestor || self.ancestors(id).any(|a| a == ancestor)
    }
    /// Whether it can still be reached from the document.
    pub fn is_attached(&self, id: Id) -> bool {
        let mut at = id;
        while let Some(parent) = self[at].parent {
            if !self[parent].children.contains(&at) {
                return false;
            }
            at = parent;
        }
        at == ROOT
    }
    /// The paragraph, heading, cell or code that holds the words: what an edit may not leave.
    pub fn block_of(&self, id: Id) -> Id {
        let mut at = id;
        while self[at].kind.is_inline() {
            match self[at].parent {
                Some(parent) => at = parent,
                None => break,
            }
        }
        at
    }
    pub fn index_in_parent(&self, id: Id) -> Option<usize> {
        self[self[id].parent?].children.iter().position(|c| *c == id)
    }
    /// The bytes a node was read from.
    pub fn slice(&self, id: Id) -> &str {
        self[id].span.map_or("", |s| &self.source[s.start..s.end])
    }
}
