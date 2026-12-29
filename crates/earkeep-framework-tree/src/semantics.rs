use earkeep_framework_scene::Rect;
use earkeep_framework_style::State;

use crate::{NodeId, Sort, Tag, Tree, tree::Inner};

macro_rules! roles {
    ($($role:ident $name:literal),+ $(,)?) => {
        /// What an element is, for screen readers and tests.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Role { $($role),+ }
        impl Role {
            /// By its ARIA name.
            pub const fn parse(name: &str) -> ::core::option::Option<Role> {
                $(if same(name, $name) { return Some(Role::$role); })+
                None
            }
            pub const fn name(self) -> &'static str {
                match self { $(Role::$role => $name),+ }
            }
        }
    };
}
const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}
roles! {
    Window "window", Group "group", Text "text", Button "button", TextBox "textbox", Checkbox "checkbox",
    Switch "switch", Radio "radio", Image "img", Form "form", Dialog "dialog", List "list", ListItem "listitem",
    Heading "heading", Link "link", Tab "tab", TabList "tablist", TabPanel "tabpanel", Status "status", Alert "alert",
    Menu "menu", MenuItem "menuitem", Navigation "navigation", Main "main", Toolbar "toolbar", Progress "progressbar",
    Slider "slider", RadioGroup "radiogroup", ComboBox "combobox", ListBox "listbox", Option "option",
    Tooltip "tooltip", Separator "separator", MenuBar "menubar", MenuItemCheckbox "menuitemcheckbox",
    MenuItemRadio "menuitemradio", SpinButton "spinbutton", Tree "tree", TreeItem "treeitem", Grid "grid", Row "row",
    GridCell "gridcell", ColumnHeader "columnheader", Document "document",
}

impl Role {
    /// Takes its name from the text in it, and hides that text as separate elements.
    fn named_by_content(self) -> bool {
        use Role::*;
        matches!(
            self,
            Button
                | Checkbox
                | Switch
                | Radio
                | Heading
                | Link
                | Tab
                | MenuItem
                | MenuItemCheckbox
                | MenuItemRadio
                | ColumnHeader
                | Text
                | ComboBox
                | Option
                | Tooltip
        )
    }
}

/// Where a slider or a progress bar is, and between what.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Range {
    pub now: f32,
    pub min: f32,
    pub max: f32,
}

/// An element as a screen reader finds it. Elements that mean nothing are left out, and what is
/// in them moves up.
#[derive(Clone, Debug)]
pub struct Semantics {
    pub id: NodeId,
    pub role: Role,
    pub name: String,
    /// Of an input. Dots for each character of a masked one.
    pub value: Option<String>,
    pub masked: bool,
    pub multiline: bool,
    pub checked: Option<bool>,
    /// Neither checked nor not.
    pub mixed: bool,
    pub expanded: Option<bool>,
    /// As `aria-selected`.
    pub selected: Option<bool>,
    /// In a tree, from 1.
    pub level: Option<u32>,
    pub sort: Option<Sort>,
    /// Of a slider, a spin button or a progress bar.
    pub range: Option<Range>,
    pub disabled: bool,
    pub focusable: bool,
    pub focused: bool,
    pub modal: bool,
    pub bounds: Rect,
    pub children: Vec<Semantics>,
}

impl Semantics {
    /// This element and everything in it, in reading order.
    pub fn walk<'a>(&'a self, f: &mut dyn FnMut(&'a Semantics)) {
        f(self);
        self.children.iter().for_each(|c| c.walk(f));
    }

    /// Its states in words. `unchecked` says so too of what could be checked.
    pub fn states(&self, unchecked: bool) -> Vec<String> {
        let checked = match self.checked {
            _ if self.mixed => Some("mixed"),
            Some(true) => Some("checked"),
            Some(false) => unchecked.then_some("not checked"),
            None => None,
        };
        let expanded = self.expanded.map(|on| if on { "expanded" } else { "collapsed" });
        let sort = self.sort.and_then(|sort| match sort {
            Sort::None => None,
            Sort::Ascending => Some("sorted ascending"),
            Sort::Descending => Some("sorted descending"),
        });
        let level = self.level.map(|level| format!("level {level}"));
        let flags = [self.disabled.then_some("disabled"), self.focused.then_some("focused")];
        let words = [checked, (self.selected == Some(true)).then_some("selected"), expanded, sort];
        words
            .into_iter()
            .flatten()
            .map(str::to_owned)
            .chain(level)
            .chain(flags.into_iter().flatten().map(str::to_owned))
            .collect()
    }

    /// An indented outline, for comparing in tests.
    pub fn to_text(&self) -> String {
        fn write(s: &Semantics, depth: usize, out: &mut String) {
            out.push_str(&"  ".repeat(depth));
            out.push_str(s.role.name());
            if !s.name.is_empty() {
                out.push_str(&format!(" {:?}", s.name));
            }
            if let Some(value) = &s.value {
                out.push_str(&format!(" = {value:?}"));
            }
            for word in s.states(false) {
                out.push_str(&format!(" ({word})"));
            }
            out.push('\n');
            s.children.iter().for_each(|c| write(c, depth + 1, out));
        }
        let mut out = String::new();
        write(self, 0, &mut out);
        out
    }
}

impl Tree {
    /// As of the last frame. While a dialog is open there is only what is in it.
    pub fn semantics(&self) -> Semantics {
        self.read(|s| {
            let mut children = Vec::new();
            match s.modal() {
                Some(modal) => {
                    let above = s.stacked_layers().into_iter().skip_while(|l| *l != modal);
                    above.for_each(|l| s.describe(l, &mut children));
                }
                None => {
                    let page = s.nodes[s.root].children.iter().filter(|c| s.nodes[**c].tag != Tag::Layer);
                    page.for_each(|c| s.describe(*c, &mut children));
                    s.stacked_layers().into_iter().for_each(|l| s.describe(l, &mut children));
                }
            }
            Semantics {
                id: s.root,
                role: Role::Window,
                name: String::new(),
                value: None,
                masked: false,
                multiline: false,
                checked: None,
                mixed: false,
                expanded: None,
                selected: None,
                level: None,
                sort: None,
                range: None,
                disabled: false,
                focusable: false,
                focused: false,
                modal: false,
                bounds: Rect::new(0.0, 0.0, s.size.0, s.size.1),
                children,
            }
        })
    }
}

impl Inner {
    fn describe(&self, id: NodeId, out: &mut Vec<Semantics>) {
        let node = &self.nodes[id];
        if node.gone || !node.placed.visible || node.attrs.decorative {
            return;
        }
        if self.is_hidden(id) {
            node.boxes.iter().for_each(|child| self.describe(*child, out));
            return;
        }
        let role = node.attrs.role.or(match node.tag {
            Tag::Text | Tag::Chars => Some(Role::Text),
            Tag::Button => Some(Role::Button),
            Tag::Input | Tag::TextArea => Some(Role::TextBox),
            Tag::Checkbox => Some(Role::Checkbox),
            Tag::Image => Some(Role::Image),
            Tag::Icon => node.attrs.label.as_ref().map(|_| Role::Image),
            Tag::Form => Some(Role::Form),
            Tag::Layer => node.attrs.modal.then_some(Role::Dialog),
            Tag::WebView => Some(Role::Document),
            Tag::Canvas => node.attrs.label.as_ref().map(|_| Role::Image),
            Tag::Box | Tag::Span | Tag::Embed => node.attrs.label.as_ref().map(|_| Role::Group),
        });
        let mut children = Vec::new();
        // A `<text role="status">` holds only text, whatever its role.
        let by_content = node.tag == Tag::Text || role.is_some_and(Role::named_by_content);
        if !by_content {
            for child in &node.boxes {
                self.describe(*child, &mut children);
            }
        }
        let Some(role) = role else {
            out.extend(children);
            return;
        };
        let mut name = node.attrs.label.as_deref().unwrap_or_default().to_owned();
        if name.is_empty() {
            if node.tag == Tag::Chars {
                name = node.paragraph.as_ref().map(|p| p.text().to_owned()).unwrap_or_default();
            } else if by_content {
                self.collect_text(id, &mut name);
                name = name.split_whitespace().collect::<Vec<_>>().join(" ");
            } else if node.editor.is_some() {
                name = node.attrs.placeholder.to_string();
            }
        }
        if role == Role::Text && name.is_empty() {
            return;
        }
        // A cell or an item of a tree that holds only text is named by it.
        if name.is_empty()
            && matches!(role, Role::GridCell | Role::TreeItem)
            && children.iter().all(|c| c.role == Role::Text)
        {
            name = children.iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join(" ");
            children.clear();
        }
        use Role::{Checkbox, MenuItemCheckbox, MenuItemRadio, Radio, Switch};
        let checks = matches!(role, Checkbox | Switch | Radio | MenuItemCheckbox | MenuItemRadio)
            || node.attrs.checked.is_some()
            || node.attrs.indeterminate;
        out.push(Semantics {
            id,
            role,
            name,
            value: node.editor.as_ref().map(|e| e.shown_text()),
            masked: node.attrs.masked,
            multiline: node.tag == Tag::TextArea,
            checked: checks.then(|| node.is.has(State::Checked) && !node.is.has(State::Indeterminate)),
            mixed: node.is.has(State::Indeterminate),
            expanded: node.attrs.expanded,
            selected: node.attrs.chosen,
            level: node.attrs.level,
            sort: node.attrs.sort,
            range: node.attrs.range,
            disabled: node.attrs.disabled,
            focusable: node.can_focus(),
            focused: self.focused == Some(id),
            modal: node.attrs.modal,
            bounds: node.placed.transform.bounds(node.placed.rect),
            children,
        });
    }
}
