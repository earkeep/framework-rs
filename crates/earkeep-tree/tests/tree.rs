use std::{cell::RefCell, rc::Rc, time::Duration};

use earkeep_lifecycle::clock;
use earkeep_scene::{Fill, Point, Rect, Shape};
use earkeep_style::{Color, Style};
use earkeep_tree::*;

struct Page(Tree);
impl Page {
    fn new() -> Self {
        clock::make_virtual();
        Page(Tree::new((400.0, 300.0), 1.0))
    }
    fn el(&self, parent: NodeId, tag: Tag, css: &str) -> NodeId {
        let id = self.0.create(tag);
        self.0.set(id, Attr::Styles(vec![Style::parse(css).unwrap()]));
        self.add(parent, id);
        id
    }
    fn add(&self, parent: NodeId, id: NodeId) {
        let mut children = self.0.children(parent);
        children.push(id);
        self.0.set_children(parent, children);
    }
    fn text(&self, parent: NodeId, text: &str) -> NodeId {
        let id = self.0.create_chars(text);
        self.add(parent, id);
        id
    }
    fn at(&self, id: NodeId) -> [f32; 4] {
        let r = self.0.bounds(id).unwrap();
        [r.x, r.y, r.w, r.h]
    }
    fn on(&self, id: NodeId, kind: EventKind, f: impl Fn(&Event) + 'static) {
        self.0.set_handlers(id, vec![Handler { on: On::new(kind), call: Rc::new(f) }]);
    }
    fn click(&self, x: f32, y: f32) {
        self.0.pointer_pressed(Point::new(x, y), Button::Left, Modifiers::NONE);
        self.0.pointer_released(Point::new(x, y), Button::Left, Modifiers::NONE);
    }
    fn key(&self, key: &str) {
        self.key_with(key, Modifiers::NONE);
    }
    fn key_with(&self, key: &str, modifiers: Modifiers) {
        let text = (key.chars().count() == 1).then(|| key.into());
        self.0.key_pressed(KeyPress { key: key.into(), text, modifiers, repeat: false });
    }
}
fn log() -> (Rc<RefCell<Vec<String>>>, impl Fn(&str) + Clone) {
    let log = Rc::new(RefCell::new(vec![]));
    let to = log.clone();
    (log, move |s: &str| to.borrow_mut().push(s.into()))
}

#[test]
fn flex_grid_and_absolute() {
    let p = Page::new();
    let row = p.el(p.0.root(), Tag::Box, "display: flex; gap: 10px; padding: 10px; height: 100px; position: relative");
    let a = p.el(row, Tag::Box, "width: 50px");
    let b = p.el(row, Tag::Box, "flex: 1; display: grid; grid-template-columns: 1fr 2fr; gap: 6px");
    let (c, d) = (p.el(b, Tag::Box, ""), p.el(b, Tag::Box, ""));
    // Inside `d`, which is static, but positioned by the row.
    let abs = p.el(d, Tag::Box, "position: absolute; right: 5px; bottom: 5px; width: 20px; height: 20px");
    p.0.frame();
    assert_eq!(p.at(a), [10.0, 10.0, 50.0, 80.0]);
    assert_eq!(p.at(b), [70.0, 10.0, 320.0, 80.0]);
    assert_eq!(p.at(c)[0], 70.0);
    assert!((p.at(d)[2] - 209.0).abs() <= 1.0, "{:?}", p.at(d));
    assert_eq!(p.at(abs), [375.0, 75.0, 20.0, 20.0]);
    // Shrinking the window lays out again.
    p.0.resize((200.0, 300.0), 1.0);
    p.0.frame();
    assert_eq!(p.at(abs)[0], 175.0);
}

#[test]
fn text_wraps_and_strings_in_a_box_are_one_paragraph() {
    let p = Page::new();
    let a = p.el(p.0.root(), Tag::Text, "font-size: 14px; line-height: 20px");
    let words = p.text(a, "one two three");
    let b = p.el(p.0.root(), Tag::Box, "width: 60px; line-height: 20px");
    p.text(b, "one two  ");
    p.text(b, " three four five");
    p.0.frame();
    assert_eq!(p.at(a)[3], 20.0);
    assert!(p.at(b)[3] >= 60.0, "wraps: {:?}", p.at(b));
    assert_eq!(p.0.semantics().children[1].name, "one two three four five");
    p.0.set_chars(words, &"word ".repeat(40));
    p.0.frame();
    assert!(p.at(a)[3] >= 40.0);
}

#[test]
fn a_clear_row_ends_in_an_ellipsis() {
    let p = Page::new();
    let a = p.el(p.0.root(), Tag::Text, "width: 80px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis");
    p.text(a, "a rather long title that does not fit");
    let scene = p.0.frame().scene.to_text();
    assert!(scene.contains('…'), "{scene}");
    assert!(!scene.contains("not fit"), "{scene}");
}

#[test]
fn events_go_down_and_up_and_can_be_stopped() {
    let p = Page::new();
    let (seen, say) = log();
    let outer = p.el(p.0.root(), Tag::Box, "padding: 20px");
    let inner = p.el(outer, Tag::Button, "width: 40px; height: 40px");
    let handler = |on: On, name: &'static str| {
        let say = say.clone();
        Handler { on, call: Rc::new(move |_: &Event| say(name)) }
    };
    p.0.set_handlers(
        outer,
        vec![
            handler(On { capture: true, ..On::new(EventKind::Click) }, "down"),
            handler(On::new(EventKind::Click), "up"),
            handler(On { only_self: true, ..On::new(EventKind::Click) }, "self"),
        ],
    );
    p.0.set_handlers(inner, vec![handler(On::new(EventKind::Click), "inner")]);
    p.0.frame();
    p.click(30.0, 30.0);
    assert_eq!(seen.take(), ["down", "inner", "up"]);
    p.click(5.0, 5.0);
    assert_eq!(seen.take(), ["down", "up", "self"]);
    p.0.set_handlers(inner, vec![handler(On { stop: true, ..On::new(EventKind::Click) }, "inner")]);
    p.click(30.0, 30.0);
    assert_eq!(seen.take(), ["down", "inner"]);
    // Pressed on one, released on the other: a click on what holds both.
    p.0.pointer_pressed(Point::new(30.0, 30.0), Button::Left, Modifiers::NONE);
    p.0.pointer_released(Point::new(5.0, 5.0), Button::Left, Modifiers::NONE);
    assert_eq!(seen.take(), ["down", "up", "self"]);
    p.0.set(inner, Attr::Disabled(true));
    p.click(30.0, 30.0);
    assert!(seen.take().is_empty(), "a disabled button does nothing");
}

#[test]
fn a_handler_may_delete_its_element() {
    let p = Page::new();
    let a = p.el(p.0.root(), Tag::Button, "width: 40px; height: 40px");
    let tree = p.0.clone();
    p.on(a, EventKind::Click, move |_| tree.remove(a));
    p.0.frame();
    p.click(10.0, 10.0);
    assert!(!p.0.exists(a));
    p.0.frame();
}

#[test]
fn typing_and_undo() {
    let p = Page::new();
    let (seen, say) = log();
    let form = p.el(p.0.root(), Tag::Form, "");
    let input = p.el(form, Tag::Input, "");
    p.on(form, EventKind::Submit, {
        let say = say.clone();
        move |_| say("submit")
    });
    p.0.set(input, Attr::OnEdit(Rc::new(move |text| say(text))));
    p.0.frame();
    p.key("Tab");
    assert_eq!(p.0.focused(), Some(input));
    for c in ["h", "i", "!"] {
        p.key(c);
    }
    p.key("Backspace");
    p.key("Enter");
    assert_eq!(seen.take(), ["h", "hi", "hi!", "hi", "submit"]);
    p.key_with("z", Modifiers::CMD);
    assert_eq!(p.0.value_of(input).unwrap(), "hi!");
    p.key_with("z", Modifiers::CMD);
    assert_eq!(p.0.value_of(input).unwrap(), "");
    p.key_with("z", Modifiers { shift: true, ..Modifiers::CMD });
    assert_eq!(p.0.value_of(input).unwrap(), "hi!");
    p.key_with("a", Modifiers::CMD);
    p.key_with("x", Modifiers::CMD);
    assert_eq!(p.0.value_of(input).unwrap(), "");
    p.key_with("v", Modifiers::CMD);
    p.key_with("v", Modifiers::CMD);
    assert_eq!(p.0.value_of(input).unwrap(), "hi!hi!");
    // Composing shows at once, and counts only when finished.
    seen.take();
    p.0.compose("か", None);
    assert_eq!(p.0.value_of(input).unwrap(), "hi!hi!");
    p.0.commit("か");
    assert_eq!(seen.take(), ["hi!hi!か"]);
    p.0.set(input, Attr::Value("new".into()));
    assert_eq!(p.0.value_of(input).unwrap(), "new");
}

#[test]
fn a_long_line_scrolls_to_the_caret() {
    let p = Page::new();
    let input = p.el(p.0.root(), Tag::Input, "width: 80px");
    p.0.frame();
    p.click(20.0, 10.0);
    p.0.commit("a long text that is far wider than the input");
    p.0.frame();
    let (scroll, limit) = p.0.scroll_position(input);
    assert!(scroll.x > 50.0 && (scroll.x - limit.x).abs() < 4.0, "{scroll:?} of {limit:?}");
    let caret = p.0.caret_area().unwrap();
    assert!(caret.x < 80.0 && caret.x > 40.0, "{caret:?}");
    p.key("Home");
    p.0.frame();
    assert_eq!(p.0.scroll_position(input).0.x, 0.0);
}

#[test]
fn a_dialog_keeps_focus_and_gives_it_back() {
    let p = Page::new();
    let (seen, say) = log();
    let open = p.el(p.0.root(), Tag::Button, "width: 40px; height: 40px");
    p.0.frame();
    p.key("Tab");
    assert_eq!(p.0.focused(), Some(open));
    let layer = p.el(p.0.root(), Tag::Layer, "display: flex; align-items: center; justify-content: center");
    p.0.set(layer, Attr::Modal(true));
    let card = p.el(layer, Tag::Box, "width: 100px; height: 100px");
    let (a, b) = (p.el(card, Tag::Button, "height: 20px"), p.el(card, Tag::Button, "height: 20px"));
    p.on(layer, EventKind::Dismiss, move |_| say("dismiss"));
    p.0.frame();
    assert_eq!(p.at(card), [150.0, 100.0, 100.0, 100.0]);
    assert_eq!(p.0.focused(), Some(a));
    p.key("Tab");
    assert_eq!(p.0.focused(), Some(b));
    p.key("Tab");
    assert_eq!(p.0.focused(), Some(a), "Tab stays in the dialog");
    assert_eq!(p.0.hit_test(Point::new(10.0, 10.0)), Some(layer), "what is below cannot be reached");
    p.key("Escape");
    p.click(10.0, 10.0);
    p.click(200.0, 190.0);
    assert_eq!(seen.take(), ["dismiss", "dismiss"]);
    p.0.remove(layer);
    p.0.frame();
    assert_eq!(p.0.focused(), Some(open));
}

#[test]
fn scrolling() {
    let p = Page::new();
    let list = p.el(p.0.root(), Tag::Box, "height: 100px; overflow-y: auto");
    let rows: Vec<_> = (0..10).map(|_| p.el(list, Tag::Button, "height: 30px")).collect();
    p.0.frame();
    p.0.wheel(Point::new(10.0, 10.0), Point::new(0.0, 45.0), Modifiers::NONE);
    p.0.frame();
    assert_eq!(p.at(rows[0])[1], -45.0);
    assert_eq!(p.0.hit_test(Point::new(10.0, 10.0)), Some(rows[1]));
    assert_eq!(p.0.hit_test(Point::new(10.0, 150.0)), Some(p.0.root()), "rows are cut off below the list");
    p.0.wheel(Point::new(10.0, 10.0), Point::new(0.0, 4000.0), Modifiers::NONE);
    p.0.frame();
    assert_eq!(p.at(rows[9])[1], 70.0);
    p.0.scroll_into_view(rows[2]);
    p.0.frame();
    assert_eq!(p.at(rows[2])[1], 0.0);
    // The thumb is at the right edge; dragging it to the end scrolls to the end.
    p.0.scroll_to(list, Point::default());
    p.0.frame();
    p.0.pointer_pressed(Point::new(396.0, 5.0), Button::Left, Modifiers::NONE);
    p.0.pointer_moved(Point::new(396.0, 300.0), Modifiers::NONE);
    p.0.pointer_released(Point::new(396.0, 300.0), Button::Left, Modifiers::NONE);
    p.0.frame();
    assert_eq!(p.0.scroll_position(list).0.y, 200.0);
}

fn background(p: &Page, id: NodeId) -> Color {
    let rect = p.0.bounds(id).unwrap();
    let scene = p.0.frame().scene;
    let found = scene.prims.iter().find_map(|prim| match &prim.shape {
        Shape::Quad { rect: r, fill: Fill::Solid(c), .. } if *r == rect => Some(*c),
        _ => None,
    });
    found.unwrap_or(Color::TRANSPARENT)
}

#[test]
fn states_and_transitions() {
    let p = Page::new();
    let a = p.el(
        p.0.root(),
        Tag::Box,
        "width: 50px; height: 50px; background: #000000; transition: background 100ms linear; &:hover { background: #ffffff; }",
    );
    p.0.frame();
    assert_eq!(background(&p, a), Color::hex(0x000000ff));
    p.0.pointer_moved(Point::new(10.0, 10.0), Modifiers::NONE);
    assert_eq!(p.0.frame().next, Next::Now);
    clock::advance_to(Duration::from_millis(50));
    let middle = background(&p, a);
    assert!((100..156).contains(&middle.r), "{middle}");
    // Turning round halfway starts from what is on screen.
    p.0.pointer_left();
    assert_eq!(background(&p, a), middle);
    clock::advance_to(Duration::from_millis(500));
    assert_eq!(background(&p, a), Color::hex(0x000000ff));
    assert_eq!(p.0.frame().next, Next::Idle);
}

#[test]
fn container_queries_answer_in_the_same_frame() {
    let p = Page::new();
    let side = p.el(p.0.root(), Tag::Box, "width: 100px; container-type: inline-size");
    let a = p.el(side, Tag::Box, "height: 10px; @container (min-width: 200px) { height: 50px; }");
    p.0.frame();
    assert_eq!(p.at(a)[3], 10.0);
    p.0.set(side, Attr::Styles(vec![Style::parse("width: 300px; container-type: inline-size").unwrap()]));
    p.0.frame();
    assert_eq!(p.at(a)[3], 50.0);
}

#[test]
fn edges_are_on_physical_pixels() {
    let p = Page::new();
    p.0.resize((100.0, 100.0), 1.5);
    let row = p.el(p.0.root(), Tag::Box, "display: flex; height: 10px");
    let parts: Vec<_> = (0..7).map(|_| p.el(row, Tag::Box, "flex: 1")).collect();
    p.0.frame();
    let mut edge = 0.0;
    for part in parts {
        let r: Rect = p.0.bounds(part).unwrap();
        assert!((r.x - edge).abs() < 0.001, "no gap and no overlap");
        assert!(((r.right() * 1.5).round() - r.right() * 1.5).abs() < 0.001, "{r:?}");
        edge = r.right();
    }
    assert!((edge - 100.0).abs() < 0.001);
}

#[test]
fn checkboxes_shortcuts_and_semantics() {
    let p = Page::new();
    let (seen, say) = log();
    let check = p.el(p.0.root(), Tag::Checkbox, "");
    p.0.set(check, Attr::Label("Done".into()));
    p.0.set(check, Attr::Checked(false));
    p.0.set(
        check,
        Attr::OnCheck(Rc::new({
            let say = say.clone();
            move |on| say(&format!("check {on}"))
        })),
    );
    let save = p.el(p.0.root(), Tag::Button, "");
    p.text(save, "Save");
    p.0.set(save, Attr::Shortcut("cmd+s".into()));
    p.on(save, EventKind::Click, move |_| say("save"));
    p.0.frame();
    p.click(8.0, 8.0);
    p.0.set(check, Attr::Checked(true));
    p.key(" ");
    p.key_with("s", Modifiers::CMD);
    p.key("s");
    assert_eq!(seen.take(), ["check true", "check false", "save"]);
    p.0.frame();
    assert_eq!(p.0.semantics().to_text(), "window\n  checkbox \"Done\" (checked) (focused)\n  button \"Save\"\n");
}

#[test]
fn hidden_elements_and_leaks() {
    let p = Page::new();
    let before = p.0.len();
    let a = p.el(p.0.root(), Tag::Box, "display: none");
    let b = p.el(a, Tag::Button, "height: 20px");
    p.text(b, "hidden");
    p.0.frame();
    assert!(!p.0.frame().scene.to_text().contains("hidden"));
    p.0.set(a, Attr::Styles(vec![]));
    assert!(p.0.frame().scene.to_text().contains("hidden"));
    p.0.remove(a);
    assert_eq!(p.0.len(), before);
}
