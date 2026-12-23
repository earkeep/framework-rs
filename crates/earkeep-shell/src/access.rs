use accesskit::{Action, ActionData, ActionRequest, Node, NodeId, Rect, Role, Toggled, TreeId, TreeUpdate};
use earkeep_tree as tree;
use slotmap::{Key, KeyData};

fn id(of: tree::NodeId) -> NodeId {
    NodeId(of.data().as_ffi())
}

/// The page for the system's accessibility API.
pub fn describe(tree: &tree::Tree) -> TreeUpdate {
    let root = tree.semantics();
    let mut nodes = Vec::new();
    let mut focus = id(root.id);
    root.walk(&mut |s| {
        if s.focused {
            focus = id(s.id);
        }
        nodes.push((id(s.id), node(s)));
    });
    TreeUpdate { nodes, tree: Some(accesskit::TreeInfo::new(id(root.id))), tree_id: TreeId::ROOT, focus }
}

fn node(s: &tree::Semantics) -> Node {
    use tree::Role as R;
    let mut node = Node::new(match s.role {
        R::Window => Role::Window,
        R::Group => Role::Group,
        R::Text => Role::Label,
        R::Button => Role::Button,
        R::TextBox if s.multiline => Role::MultilineTextInput,
        R::TextBox => Role::TextInput,
        R::Checkbox => Role::CheckBox,
        R::Switch => Role::Switch,
        R::Radio => Role::RadioButton,
        R::Image => Role::Image,
        R::Form => Role::Form,
        R::Dialog => Role::Dialog,
        R::List => Role::List,
        R::ListItem => Role::ListItem,
        R::Heading => Role::Heading,
        R::Link => Role::Link,
        R::Tab => Role::Tab,
        R::TabList => Role::TabList,
        R::TabPanel => Role::TabPanel,
        R::Status => Role::Status,
        R::Alert => Role::Alert,
        R::Menu => Role::Menu,
        R::MenuItem => Role::MenuItem,
        R::Navigation => Role::Navigation,
        R::Main => Role::Main,
        R::Toolbar => Role::Toolbar,
        R::Progress => Role::ProgressIndicator,
        R::Slider => Role::Slider,
        R::RadioGroup => Role::RadioGroup,
        R::ComboBox => Role::ComboBox,
        R::ListBox => Role::ListBox,
        R::Option => Role::ListBoxOption,
        R::Tooltip => Role::Tooltip,
        R::Separator => Role::Splitter,
    });
    let b = s.bounds;
    node.set_bounds(Rect { x0: b.x as f64, y0: b.y as f64, x1: b.right() as f64, y1: b.bottom() as f64 });
    node.set_children(s.children.iter().map(|c| id(c.id)).collect::<Vec<_>>());
    if s.role == R::Text {
        node.set_value(s.name.clone());
    } else if !s.name.is_empty() {
        node.set_label(s.name.clone());
    }
    if let Some(value) = &s.value {
        node.set_value(value.clone());
        node.add_action(Action::SetValue);
    }
    if let Some(on) = s.checked {
        node.set_toggled(if on { Toggled::True } else { Toggled::False });
    }
    if let Some(range) = s.range {
        node.set_numeric_value(range.now as f64);
        node.set_min_numeric_value(range.min as f64);
        node.set_max_numeric_value(range.max as f64);
        if s.role == R::Slider && !s.disabled {
            node.add_action(Action::Increment);
            node.add_action(Action::Decrement);
        }
    }
    if s.disabled {
        node.set_disabled();
    }
    if s.modal {
        node.set_modal();
    }
    if s.focusable {
        node.add_action(Action::Focus);
        node.add_action(Action::Click);
        node.add_action(Action::ScrollIntoView);
    }
    node
}

/// Does what a screen reader asks for.
pub fn act(tree: &tree::Tree, request: ActionRequest) {
    let target: tree::NodeId = KeyData::from_ffi(request.target_node.0).into();
    if !tree.exists(target) {
        return;
    }
    match (request.action, request.data) {
        (Action::Click, _) => tree.click(target),
        (Action::Focus, _) => tree.focus(Some(target)),
        // What the arrow keys do, so that a slider needs nothing more.
        (Action::Increment | Action::Decrement, _) => {
            tree.focus(Some(target));
            let key = if request.action == Action::Increment { "ArrowUp" } else { "ArrowDown" };
            tree.key_pressed(tree::KeyPress { key: key.into(), ..Default::default() });
        }
        (Action::ScrollIntoView, _) => tree.scroll_into_view(target),
        (Action::SetValue, Some(ActionData::Value(text))) => tree.enter_text(target, &text),
        _ => {}
    }
}
