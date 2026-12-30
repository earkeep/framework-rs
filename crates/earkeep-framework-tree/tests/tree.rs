use std::{cell::RefCell, rc::Rc, time::Duration};

use earkeep_framework_lifecycle::clock;
use earkeep_framework_scene::{Fill, Point, Rect, Shape};
use earkeep_framework_style::{Color, Style, Theme, token};
use earkeep_framework_tree::*;
use unicode_segmentation::UnicodeSegmentation;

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
    // What is composed counts at once, as in browsers, and is not told again when it is finished.
    seen.take();
    p.0.compose("か", None);
    assert_eq!(p.0.value_of(input).unwrap(), "hi!hi!か");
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
fn a_finger_scrolls_what_scrolls_and_not_what_follows_it() {
    let p = Page::new();
    let list = p.el(p.0.root(), Tag::Box, "height: 100px; overflow-y: auto");
    let button = p.el(list, Tag::Button, "height: 50px");
    let slider = p.el(list, Tag::Box, "height: 50px");
    p.el(list, Tag::Box, "height: 200px");
    p.el(p.0.root(), Tag::Box, "height: 50px; overflow-y: auto");
    let (heard, say) = log();
    let hears = |kind| Handler { on: On::new(kind), call: Rc::new(|_: &Event| {}) };
    p.0.set_handlers(slider, vec![hears(EventKind::PointerDown), hears(EventKind::PointerMove)]);
    p.on(button, EventKind::Click, move |_| say("click"));
    p.0.frame();
    let scrolls = |y: f32| p.0.scrolls_by_touch(Point::new(10.0, y));
    assert_eq!([scrolls(25.0), scrolls(75.0), scrolls(125.0)], [true, false, false], "the last has no more to show");

    let at = Point::new(10.0, 25.0);
    p.0.pointer_pressed(at, Button::Left, Modifiers::NONE);
    p.0.pointer_cancelled();
    p.0.pointer_released(at, Button::Left, Modifiers::NONE);
    assert!(heard.borrow().is_empty(), "a press that the system took is no click");
    p.click(10.0, 25.0);
    assert_eq!(heard.take(), ["click"]);
}

#[test]
fn back_closes_what_lies_over_the_page_before_the_page_hears_of_it() {
    let p = Page::new();
    let (heard, say) = log();
    let of_layer = say.clone();
    p.on(p.0.root(), EventKind::KeyDown, move |e| {
        say(&e.key.key);
        if &*e.key.key == "BrowserBack" {
            e.prevent_default();
        }
    });
    let layer = p.el(p.0.root(), Tag::Layer, "");
    p.on(layer, EventKind::Dismiss, move |_| of_layer("dismiss"));
    p.0.frame();
    assert!(p.0.go_back());
    assert_eq!(heard.take(), ["Escape", "dismiss"]);
    p.0.remove(layer);
    p.0.frame();
    assert!(p.0.go_back());
    assert_eq!(heard.take(), ["BrowserBack"]);
    p.0.set_handlers(p.0.root(), vec![]);
    assert!(!p.0.go_back(), "the app is left");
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

#[test]
fn what_is_read_stays_when_something_comes_above_it() {
    let p = Page::new();
    let list = p.el(p.0.root(), Tag::Box, "height: 100px; overflow-y: auto");
    p.0.set(list, Attr::KeepsPlace(true));
    // In a box of their own, as a list with a heading has them.
    let group = p.el(list, Tag::Box, "");
    let mut rows: Vec<_> = (0..10).map(|_| p.el(group, Tag::Box, "height: 30px")).collect();
    let put_above = |rows: &mut Vec<NodeId>, height: &str| {
        let new = p.0.create(Tag::Box);
        p.0.set(new, Attr::Styles(vec![Style::parse(height).unwrap()]));
        rows.insert(0, new);
        p.0.set_children(group, rows.clone());
        new
    };
    p.0.frame();
    // At the very top as well.
    let first = put_above(&mut rows, "height: 50px");
    p.0.frame();
    assert_eq!((p.at(rows[1])[1], p.0.scroll_position(list).0.y), (0.0, 50.0));
    // With a row that is cut off, and a wheel that turns before the next frame.
    p.0.wheel(Point::new(10.0, 10.0), Point::new(0.0, 40.0), Modifiers::NONE);
    p.0.frame();
    assert_eq!(p.at(rows[2])[1], -10.0);
    p.0.wheel(Point::new(10.0, 10.0), Point::new(0.0, 5.0), Modifiers::NONE);
    put_above(&mut rows, "height: 33px");
    p.0.set(first, Attr::Styles(vec![Style::parse("height: 57px").unwrap()]));
    p.0.frame();
    assert_eq!(p.at(rows[3])[1], -15.0);
    // What comes below changes nothing, and what is read may go itself: the next one stays then.
    let next = rows[4];
    assert_eq!(p.at(next)[1], 15.0);
    p.el(group, Tag::Box, "height: 30px");
    rows.push(*p.0.children(group).last().unwrap());
    p.0.frame();
    assert_eq!(p.at(next)[1], 15.0);
    rows.remove(3);
    p.0.set_children(group, rows.clone());
    p.0.frame();
    assert_eq!(p.at(next)[1], 15.0);
    // Code that scrolls gets where it wants.
    p.0.scroll_to(list, Point::default());
    let top = put_above(&mut rows, "height: 30px");
    p.0.frame();
    assert_eq!(p.at(top)[1], 0.0);
    // Without it, a box stays as far down as it was.
    p.0.reset(list, AttrKind::KeepsPlace);
    let top = put_above(&mut rows, "height: 30px");
    p.0.frame();
    assert_eq!(p.at(top)[1], 0.0);
}

#[test]
fn a_spinner_above_the_rows_is_not_what_is_read() {
    let p = Page::new();
    let list = p.el(p.0.root(), Tag::Box, "height: 100px; overflow-y: auto");
    p.0.set(list, Attr::KeepsPlace(true));
    let spinner = p.el(list, Tag::Box, "height: 20px");
    p.0.set(spinner, Attr::KeepsPlace(false));
    let rows: Vec<_> = (0..10).map(|_| p.el(list, Tag::Box, "height: 30px")).collect();
    p.0.frame();
    assert_eq!(p.at(rows[0])[1], 20.0);
    let older = p.el(list, Tag::Box, "height: 60px");
    p.0.set_children(list, [vec![spinner, older], rows.clone()].concat());
    p.0.frame();
    assert_eq!(p.at(rows[0])[1], 20.0);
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

#[test]
fn a_text_shows_a_caret_and_a_selection() {
    let p = Page::new();
    let page = p.el(p.0.root(), Tag::Box, "height: 100px; overflow-y: auto; font-size: 14px; line-height: 20px");
    p.0.set(page, Attr::Focusable(true));
    let text = p.el(page, Tag::Text, "white-space: pre-wrap; padding: 5px; width: 390px");
    p.text(text, "one two\n");
    let bold = p.el(text, Tag::Span, "font-weight: 700");
    p.text(bold, "three");
    let quads = |color: Color| {
        let scene = p.0.frame().scene;
        let quad = |s: &Shape| match s {
            Shape::Quad { rect, fill: Fill::Solid(c), .. } if *c == color => Some(*rect),
            _ => None,
        };
        scene.prims.iter().filter_map(|p| quad(&p.shape)).collect::<Vec<_>>()
    };
    p.0.frame();
    // Every place can be found again from where it is drawn.
    for i in (0..=12).filter(|i| *i != 7) {
        let at = p.0.caret_rect(text, i).unwrap();
        assert_eq!(p.0.offset_at(text, Point::new(at.x + 0.5, at.y + 10.0)), Some(i));
    }
    let y = |i: usize| p.0.caret_rect(text, i).unwrap().y;
    assert!((y(0) - 5.0).abs() < 1.0 && (y(8) - 25.0).abs() < 1.0, "{} {}", y(0), y(8));
    assert_eq!(p.0.offset_at(text, Point::new(390.0, 500.0)), Some(13));

    let behind = p.0.theme().color(&token::accent).fade(0.3);
    p.0.set(text, Attr::Selected(Some(4..13)));
    let parts = quads(behind);
    assert_eq!(parts.len(), 2);
    assert!(parts[0].x > 20.0 && parts[1].x == 5.0 && parts[0].y < parts[1].y, "{parts:?}");

    // The caret needs the focus, blinks, and starts anew when it moves.
    let ink = p.0.theme().color(&token::ink);
    p.0.set(text, Attr::Caret(Some(3)));
    assert_eq!((quads(ink).len(), p.0.caret_area()), (0, None));
    p.0.focus(Some(page));
    let shown = quads(ink);
    assert_eq!(shown.len(), 1);
    assert!((shown[0].x - p.0.caret_rect(text, 3).unwrap().x).abs() < 0.1);
    assert_eq!(p.0.caret_area(), p.0.caret_rect(text, 3));
    assert!(matches!(p.0.frame().next, Next::At(_)));
    clock::advance_to(clock::now() + Duration::from_millis(600));
    assert_eq!(quads(ink).len(), 0);
    p.0.set(text, Attr::Caret(Some(4)));
    assert_eq!(quads(ink).len(), 1);

    // One in an empty text is as high as a line, and scrolls into view.
    p.el(page, Tag::Box, "height: 300px");
    let empty = p.el(page, Tag::Text, "min-height: 20px");
    p.0.set(empty, Attr::Caret(Some(0)));
    p.0.set(text, Attr::Caret(None));
    let caret = quads(ink)[0];
    assert!(caret.h > 10.0 && caret.y > 50.0 && caret.bottom() <= 100.0, "{caret:?}");
    p.0.remove(empty);
    assert_eq!(quads(ink).len(), 0);
}

#[test]
fn an_input_method_writes_to_what_is_no_input() {
    let p = Page::new();
    let page = p.el(p.0.root(), Tag::Box, "");
    p.0.set(page, Attr::Focusable(true));
    let (log, say) = log();
    p.on(page, EventKind::Commit, move |e| {
        say(&e.value());
        e.copy("copied");
        say(&e.paste().unwrap());
    });
    p.0.commit("nobody");
    p.0.focus(Some(page));
    p.0.commit("č");
    assert_eq!(*log.borrow(), ["č", "copied"]);
}

#[test]
fn a_field_of_the_system_writes_into_an_input() {
    let p = Page::new();
    let (input, other) = (p.el(p.0.root(), Tag::Input, ""), p.el(p.0.root(), Tag::Input, ""));
    assert!(p.0.written().is_none(), "nothing has the focus");
    p.0.focus(Some(input));
    let (log, say) = log();
    p.on(input, EventKind::Input, move |e| say(&e.value()));
    p.0.write(input, "teh", (3, 3), None);
    // It corrects a word that is already there, and the caret is not at the end of it.
    p.0.write(input, "the 😀", (4, 5), None);
    let written = p.0.written().unwrap();
    assert_eq!((written.id, &*written.text, written.caret), (input, "the 😀", (4, 5)));
    p.0.frame();
    let [first, both] = [(0, 1), (0, 3)].map(|range| p.0.place_of_written(range).unwrap());
    assert!(first.x == both.x && 0.0 < first.w && first.w < both.w, "{first:?} {both:?}");
    // What moves only the caret says nothing.
    p.0.write(input, "the 😀", (0, 0), None);
    assert_eq!(*log.borrow(), ["teh", "the 😀"]);
    p.key_with("z", Modifiers::CMD);
    assert_eq!(p.0.written().unwrap().text, "teh");
    // It came too late.
    p.0.focus(Some(other));
    p.0.write(input, "late", (4, 4), None);
    assert_eq!(p.0.written().unwrap().text, "");
}

#[test]
fn an_emoji_changes_as_a_whole() {
    let p = Page::new();
    let input = p.el(p.0.root(), Tag::Input, "");
    p.0.focus(Some(input));
    let text = || p.0.written().unwrap().text.to_string();
    // The field of the system writes one that starts or ends the same as the one before it.
    let same = [
        "a👍b",
        "a👍🏽b",
        "a👍🏿b",
        "a👨‍👩‍👧b",
        "a👨‍👩‍👧‍👦b",
        "a👩‍👩‍👦b",
        "a👩b",
        "a🇨🇿b",
        "a🇨🇦b",
        "a🇨🇿🇨🇦b",
        "a🇨🇦b",
        "ab",
        "ae\u{301}b",
        "aeb",
    ];
    for now in same {
        p.0.write(input, now, (1, 1), None);
        assert_eq!(text(), now);
    }
    // One press takes all of it, whatever it is made of.
    for emoji in ["😀", "👍🏽", "👨‍👩‍👧‍👦", "🇨🇿", "❤️", "1️⃣", "🏴󠁧󠁢󠁳󠁣󠁴󠁿"]
    {
        let written = format!("a{emoji}");
        let end = written.chars().count();
        p.0.write(input, &written, (end, end), None);
        p.key("Backspace");
        assert_eq!(text(), "a", "{emoji}");
    }
}

#[test]
fn an_element_hears_of_its_new_size() {
    let p = Page::new();
    let a = p.el(p.0.root(), Tag::Box, "height: 20px");
    let (log, say) = log();
    let tree = p.0.clone();
    p.on(a, EventKind::Resize, move |_| say(&format!("{}", tree.bounds(a).unwrap().h)));
    p.0.frame();
    assert_eq!(*log.borrow(), ["20"], "its first size is one");
    p.0.frame();
    p.0.set(a, Attr::Styles(vec![Style::parse("height: 20px; margin-top: 5px").unwrap()]));
    p.0.frame();
    assert_eq!(log.borrow().len(), 1, "another place is no other size");
    p.0.set(a, Attr::Styles(vec![Style::parse("height: 30px").unwrap()]));
    p.0.frame();
    assert_eq!(*log.borrow(), ["20", "30"]);
}

#[test]
fn a_span_has_a_background_on_each_of_its_lines() {
    let p = Page::new();
    let text = p.el(p.0.root(), Tag::Text, "width: 60px; font-size: 14px; line-height: 24px");
    p.text(text, "a ");
    let span = p.el(text, Tag::Span, "background: #ff0000");
    p.text(span, "word");
    let inner = p.el(span, Tag::Span, "font-weight: 700");
    p.text(inner, " another");
    let red = Color::hex(0xff00_00ff);
    let scene = p.0.frame().scene;
    let rects = scene.prims.iter().filter_map(|p| match &p.shape {
        Shape::Quad { rect, fill: Fill::Solid(c), .. } if *c == red => Some(*rect),
        _ => None,
    });
    let rects: Vec<Rect> = rects.filter(|r| r.w > 5.0).collect();
    assert_eq!(rects.len(), 2, "{rects:?}");
    assert!(rects[0].x > 5.0 && rects[1].x == 0.0 && rects[1].y == rects[0].y + 24.0, "{rects:?}");
    assert!(rects.iter().all(|r| r.h > 14.0 && r.h < 24.0));
}

#[test]
fn a_prevented_press_keeps_the_focus_and_still_clicks() {
    let p = Page::new();
    let input = p.el(p.0.root(), Tag::Input, "height: 20px");
    let button = p.el(p.0.root(), Tag::Button, "height: 20px");
    let (log, say) = log();
    let click = say.clone();
    p.0.set_handlers(
        button,
        vec![
            Handler { on: On::new(EventKind::PointerDown), call: Rc::new(|e: &Event| e.prevent_default()) },
            Handler { on: On::new(EventKind::Click), call: Rc::new(move |_: &Event| click("click")) },
        ],
    );
    p.0.frame();
    p.0.focus(Some(input));
    p.click(10.0, 30.0);
    assert_eq!((p.0.focused(), log.borrow().len()), (Some(input), 1));
}

#[test]
fn an_input_tells_of_its_change_when_it_is_left_or_confirmed() {
    let p = Page::new();
    let input = p.el(p.0.root(), Tag::Input, "height: 20px");
    let (log, say) = log();
    p.on(input, EventKind::Change, move |e| say(&e.value()));
    p.0.focus(Some(input));
    p.key("a");
    assert!(log.borrow().is_empty());
    p.key("Enter");
    p.key("Enter");
    assert_eq!(*log.borrow(), ["a"], "once for each change");
    p.key("b");
    p.0.focus(None);
    p.0.focus(Some(input));
    p.0.focus(None);
    assert_eq!(*log.borrow(), ["a", "ab"]);
}

#[test]
fn what_hangs_out_of_an_element_does_not_scroll_it() {
    let p = Page::new();
    let bar = p.el(p.0.root(), Tag::Box, "position: relative; height: 40px");
    let menu = p.el(bar, Tag::Box, "position: absolute; top: 36px; width: 50px; height: 100px");
    p.0.frame();
    let before = p.0.bounds(menu);
    p.0.scroll_into_view(menu);
    p.0.frame();
    assert_eq!(p.0.bounds(menu), before);
}

#[test]
fn what_an_embedded_tree_leaves_is_for_the_one_around_it() {
    let p = Page::new();
    let (inner, embed) = (Tree::default(), p.0.create(Tag::Embed));
    p.0.set(embed, Attr::Styles(vec![Style::parse("width: 200px; height: 100px").unwrap()]));
    p.0.set(embed, Attr::Tree(Some(inner.clone())));
    let around = p.el(p.0.root(), Tag::Box, "");
    p.add(around, embed);
    let (field, tall) = (inner.create(Tag::Input), inner.create(Tag::Box));
    inner.set(tall, Attr::Styles(vec![Style::parse("height: 900px").unwrap()]));
    let page = inner.create(Tag::Box);
    inner.set(page, Attr::Styles(vec![Style::parse("height: 100px; overflow: auto").unwrap()]));
    inner.set_children(page, vec![field, tall]);
    inner.set_children(inner.root(), vec![page]);
    let (heard, say) = log();
    let zoom = say.clone();
    let hears = |kind, call: Rc<dyn Fn(&Event)>| Handler { on: On::new(kind), call };
    p.0.set_handlers(
        around,
        vec![
            hears(EventKind::KeyDown, Rc::new(move |e| say(&e.key.key))),
            hears(EventKind::Wheel, Rc::new(move |e| zoom(&format!("wheel {}", e.delta.y)))),
        ],
    );
    p.0.frame();
    p.click(10.0, 10.0);
    assert!(inner.focused() == Some(field) && p.0.focused() == Some(embed));
    p.key("a");
    p.key("Escape");
    assert_eq!((inner.value_of(field).as_deref(), &*heard.borrow().join(",")), (Some("a"), "Escape"));

    // A wheel scrolls it, and a pinch, which is a wheel with Ctrl, does not.
    let (at, by) = (Point::new(50.0, 60.0), Point::new(0.0, 30.0));
    p.0.wheel(at, by, Modifiers { ctrl: true, ..Modifiers::NONE });
    assert_eq!((inner.scroll_position(page).0.y, &*heard.borrow().join(",")), (0.0, "Escape,wheel 30"));
    p.0.wheel(at, by, Modifiers::NONE);
    assert_eq!((inner.scroll_position(page).0.y, heard.borrow().len()), (30.0, 2));

    // A finger moves the focus in both of them when it lifts.
    p.0.focus(None);
    inner.focus(None);
    p.0.wheel(at, Point::new(0.0, -30.0), Modifiers::NONE);
    p.0.frame();
    p.0.finger_pressed(Point::new(10.0, 10.0));
    assert!(inner.focused().is_none() && p.0.focused().is_none());
    p.0.pointer_released(Point::new(10.0, 10.0), Button::Left, Modifiers::NONE);
    assert!(inner.focused() == Some(field) && p.0.focused() == Some(embed));

    p.0.set(embed, Attr::Focusable(false));
    assert_eq!(p.0.focused(), None);
}

#[test]
fn corners_that_clip_are_as_large_as_the_rest() {
    let p = Page::new();
    let zoomed = p.el(p.0.root(), Tag::Box, "position: absolute; left: 100px; top: 100px; transform: scale(2)");
    let round =
        p.el(zoomed, Tag::Box, "position: absolute; width: 40px; height: 40px; border-radius: 8px; overflow: hidden");
    p.el(round, Tag::Box, "height: 40px; background: #ff0000");
    let scene = p.0.frame().scene;
    let clip = scene.prims.last().unwrap().clip;
    assert_eq!((clip.rect, clip.radii), (Rect::new(100.0, 100.0, 80.0, 80.0), [16.0; 4]));
}

#[test]
fn a_word_that_is_being_composed_is_in_the_value() {
    let p = Page::new();
    let page = p.el(p.0.root(), Tag::Box, "display: flex; flex-direction: column");
    let [input, other] = [(); 2].map(|()| p.el(page, Tag::Input, "width: 200px; height: 40px"));
    let (seen, say) = log();
    let handlers = [EventKind::Input, EventKind::Change].map(|kind| {
        let say = say.clone();
        Handler { on: On::new(kind), call: Rc::new(move |e: &Event| say(&format!("{kind:?} {}", e.value()))) }
    });
    p.0.set_handlers(input, handlers.into());
    p.0.frame();

    // A page that waits for a text would else not see the first word until it is finished.
    p.0.focus(Some(input));
    p.0.compose("Mil", Some((3, 3)));
    p.0.compose("Milk", Some((4, 4)));
    assert_eq!(
        (p.0.value_of(input).as_deref(), seen.take()),
        (Some("Milk"), vec!["Input Mil".into(), "Input Milk".into()])
    );

    // A page that writes back what it was told does not end it.
    p.0.set(input, Attr::Value("Milk".into()));
    p.0.commit("Milk");
    assert_eq!((p.0.value_of(input).as_deref(), seen.take()), (Some("Milk"), vec![]));

    // Where the focus goes elsewhere, the word stays where it was written.
    p.0.commit(" ");
    p.0.compose("tea", Some((3, 3)));
    seen.take();
    p.0.focus(Some(other));
    assert_eq!((p.0.value_of(input).as_deref(), p.0.value_of(other).as_deref()), (Some("Milk tea"), Some("")));
    assert_eq!(seen.take(), ["Change Milk tea"]);
    p.0.compose("b", Some((1, 1)));
    p.0.compose("", None);
    assert!(!p.0.is_composing());
    assert_eq!((p.0.value_of(input).as_deref(), p.0.value_of(other).as_deref()), (Some("Milk tea"), Some("")));
}

#[test]
fn composing_can_be_undone_and_ends_where_the_caret_goes() {
    let p = Page::new();
    let [input, secret] = [(); 2].map(|()| p.el(p.0.root(), Tag::Input, "width: 200px; height: 40px"));
    p.0.set(secret, Attr::Masked(true));
    let (seen, say) = log();
    p.on(input, EventKind::Input, move |e| say(&e.value()));
    p.0.frame();
    let key = |key: &str, meta| {
        p.0.key_pressed(KeyPress {
            key: key.into(),
            modifiers: Modifiers { meta, ctrl: meta, ..Modifiers::NONE },
            ..Default::default()
        })
    };

    // What the word was written over comes back with one step.
    p.0.set(input, Attr::Value("old".into()));
    p.0.focus(Some(input));
    key("a", true);
    p.0.compose("ne", Some((2, 2)));
    p.0.compose("new", Some((3, 3)));
    p.0.commit("new");
    key("z", true);
    assert_eq!(seen.take(), ["ne", "new", "old"]);

    // The field of iOS says all at once, and the page hears once of each change.
    p.0.write(input, "a ", (2, 2), Some(("に", 3)));
    p.0.write(input, "a ", (2, 2), Some(("にほ", 6)));
    let written = p.0.written().unwrap();
    assert_eq!((written.text.as_str(), written.is_composing), ("a ", true));
    p.0.write(input, "a 日本", (4, 4), None);
    assert_eq!(seen.take(), ["a に", "a にほ", "a 日本"]);

    // A key of the page ends it, and works on the whole text.
    p.0.compose("x", Some((1, 1)));
    key("Backspace", false);
    assert_eq!((p.0.is_composing(), seen.take()), (false, vec!["a 日本x".into(), "a 日本".into()]));

    // Nothing is seen of it in a masked input, but it is not lost either.
    p.0.focus(Some(secret));
    p.0.compose("pass", Some((4, 4)));
    assert_eq!((p.0.value_of(secret).as_deref(), p.0.is_composing()), (Some(""), true));
    p.0.focus(None);
    assert_eq!(p.0.value_of(secret).as_deref(), Some("pass"));
}

#[test]
fn an_input_says_what_it_takes() {
    let p = Page::new();
    let input = p.el(p.0.root(), Tag::Input, "width: 200px; height: 40px");
    p.0.frame();
    p.0.focus(Some(input));
    let typing = || p.0.typing();
    assert_eq!((typing().mode, typing().capitals(), typing().corrects()), (InputMode::Text, Capitals::Sentences, true));

    // No sentence, and no words. What is asked for wins.
    p.0.set(input, Attr::InputMode(InputMode::Url));
    assert_eq!((typing().capitals(), typing().corrects()), (Capitals::None, false));
    p.0.set(input, Attr::Capitals(Some(Capitals::Words)));
    p.0.set(input, Attr::Corrects(Some(true)));
    assert_eq!((typing().capitals(), typing().corrects()), (Capitals::Words, true));
    for kind in [AttrKind::InputMode, AttrKind::Capitals, AttrKind::Corrects] {
        p.0.reset(input, kind);
    }
    assert_eq!(typing(), Typing::default());

    // A page that writes by itself asks as well, also while it has the focus.
    let page = p.el(p.0.root(), Tag::Box, "width: 200px; height: 40px");
    p.0.set(page, Attr::Focusable(true));
    p.0.focus(Some(page));
    assert_eq!((p.0.written(), typing()), (None, Typing::default()));
    p.0.set(page, Attr::Corrects(Some(false)));
    p.0.set(page, Attr::Capitals(Some(Capitals::None)));
    assert_eq!((typing().capitals(), typing().corrects()), (Capitals::None, false));
}

#[test]
fn text_grows_with_the_setting_of_the_system() {
    let p = Page::new();
    let page = p.el(p.0.root(), Tag::Box, "display: flex; flex-direction: column; align-items: flex-start");
    let styles = [
        "font-size: 20px",
        "font-size: 20px; line-height: 30px",
        "font-size: 20px; line-height: 1.5",
        "font-size: 20px; line-height: 1.5em",
    ];
    let texts = styles.map(|style| {
        let text = p.el(page, Tag::Text, style);
        p.0.set_children(text, vec![p.0.create_chars("Words")]);
        text
    });
    let input = p.el(page, Tag::Input, "font-size: 20px; width: 200px");
    p.0.set(input, Attr::Value("Words".into()));
    let around = p.el(page, Tag::Box, "width: 40px; height: 40px");
    let sizes = || {
        p.0.frame();
        (texts.map(|id| (p.at(id)[2], p.at(id)[3])), p.at(input)[3], p.at(around))
    };
    let (before, field, _) = sizes();
    p.0.set_text_scale(2.0);
    let (after, large, around) = sizes();
    for ((w, h), (wide, high)) in before.into_iter().zip(after) {
        assert!((wide / w - 2.0).abs() < 0.1 && (high / h - 2.0).abs() < 0.1, "{w} x {h} became {wide} x {high}");
    }
    assert_eq!(large - field, after[0].1 - before[0].1, "all but its text stays as it is");
    assert_eq!(around[2..], [40.0, 40.0], "only text grows");

    // The theme's comes on top.
    p.0.set_theme(Theme { text_scale: Some(0.5), ..Theme::light() });
    assert_eq!(sizes().0, before);
}

#[test]
fn the_focus_follows_a_finger_when_it_lifts() {
    let p = Page::new();
    let page = p.el(p.0.root(), Tag::Box, "display: flex; flex-direction: column; align-items: flex-start");
    let [input, other] = [(); 2].map(|()| p.el(page, Tag::Input, "width: 200px; height: 40px; flex-shrink: 0"));
    let button = p.el(page, Tag::Button, "width: 200px; height: 40px; flex-shrink: 0");
    let (seen, say) = log();
    let (left, clicked) = (say.clone(), say);
    p.on(input, EventKind::Blur, move |_| left("blur"));
    p.on(button, EventKind::Click, move |_| clicked("click"));
    p.0.frame();
    let middle = |id| {
        let [x, y, w, h] = p.at(id);
        Point::new(x + w / 2.0, y + h / 2.0)
    };
    let lift = |at| p.0.pointer_released(at, Button::Left, Modifiers::NONE);
    let (on_input, on_other, on_button) = (middle(input), middle(other), middle(button));
    let beside = Point::new(300.0, on_button.y);

    p.0.finger_pressed(on_input);
    assert_eq!(p.0.focused(), None, "the keyboard would come while the finger is down");
    lift(on_input);
    assert_eq!(p.0.focused(), Some(input));
    p.0.write(input, "teh", (3, 3), None);

    // The page stays as it is under the finger. What was written is still there to be saved before the click.
    p.0.finger_pressed(on_button);
    assert!(p.0.focused() == Some(input) && seen.borrow().is_empty());
    lift(on_button);
    assert_eq!((p.0.focused(), seen.take()), (Some(button), vec!["blur".into(), "click".into()]));

    // A finger that goes elsewhere, or that the system takes away, was no tap.
    p.0.focus(Some(input));
    p.0.finger_pressed(on_button);
    p.0.pointer_moved(beside, Modifiers::NONE);
    lift(beside);
    p.0.finger_pressed(on_button);
    p.0.pointer_cancelled();
    lift(on_button);
    assert_eq!((p.0.focused(), seen.take()), (Some(input), vec![]));

    p.0.finger_pressed(on_other);
    assert_eq!(p.0.focused(), Some(input));
    lift(on_other);
    assert_eq!(p.0.focused(), Some(other));
    p.0.finger_pressed(beside);
    assert_eq!(p.0.focused(), Some(other));
    lift(beside);
    assert_eq!(p.0.focused(), None);

    // A mouse takes the focus at once.
    p.0.pointer_pressed(on_button, Button::Left, Modifiers::NONE);
    assert_eq!(p.0.focused(), Some(button));
}

#[test]
fn what_is_in_something_hidden_is_hidden_unless_it_says_otherwise() {
    let p = Page::new();
    let a = p.el(p.0.root(), Tag::Box, "visibility: hidden");
    let first = p.el(a, Tag::Button, "height: 20px");
    p.text(first, "one");
    let second = p.el(a, Tag::Button, "height: 20px; visibility: visible");
    p.text(second, "two");
    let shown = p.0.frame().scene.to_text();
    assert!(!shown.contains("one") && shown.contains("two"), "{shown}");
    assert_eq!(p.0.bounds(second).unwrap().y, 20.0);
    assert_eq!(p.0.semantics().to_text(), "window\n  button \"two\"\n");
    assert_eq!(p.0.hit_test(Point::new(5.0, 30.0)), Some(second));
    assert_ne!(p.0.hit_test(Point::new(5.0, 10.0)), Some(first));
    p.key("Tab");
    assert_eq!(p.0.focused(), Some(second));

    p.0.set(a, Attr::Styles(vec![]));
    assert!(p.0.frame().scene.to_text().contains("one"));
}

#[test]
fn a_word_longer_than_its_line_is_broken_where_it_may_be() {
    let p = Page::new();
    let high = |css: &str| {
        let row = p.el(p.0.root(), Tag::Box, "width: 60px; font-size: 14px");
        let text = p.el(row, Tag::Text, css);
        p.text(text, "abcdefghijklmnopqrstuvwxyz");
        p.0.frame();
        p.0.bounds(text).unwrap().h
    };
    let line = high("");
    assert!(high("overflow-wrap: anywhere") > line * 2.5);
    assert!(high("overflow-wrap: break-word") > line * 2.5);
}

#[test]
fn a_text_is_aligned_from_its_first_frame() {
    let p = Page::new();
    let text = p.el(p.0.root(), Tag::Text, "width: 200px; text-align: right");
    p.text(text, "ab");
    let first = p.0.frame().scene.to_text();
    let shapes = p.0.frame().scene.prims;
    let start = shapes.iter().find_map(|prim| match &prim.shape {
        Shape::Glyphs(run) => Some(run.glyphs[0].x),
        _ => None,
    });
    assert!(start.unwrap() > 150.0, "{first}");
}

#[test]
fn a_theme_with_other_fonts_shapes_the_text_again() {
    let p = Page::new();
    let text = p.el(p.0.root(), Tag::Text, "position: absolute; font-family: $sans");
    p.text(text, "illicit");
    p.0.frame();
    let was = p.0.bounds(text).unwrap().w;
    p.0.set_theme(Theme::light().with_families(token::sans, "monospace"));
    p.0.frame();
    assert_ne!(p.0.bounds(text).unwrap().w, was);
}

#[test]
fn scrollbars_can_be_left_out_and_coloured() {
    let p = Page::new();
    let list = p.el(p.0.root(), Tag::Box, "height: 100px; overflow-y: auto");
    let inside = p.el(list, Tag::Box, "height: 500px");
    let auto = p.0.frame().scene.prims.len();
    let style = |css| p.0.set(list, Attr::Styles(vec![Style::parse(css).unwrap()]));
    style("height: 100px; overflow-y: auto; scrollbar-width: none");
    assert_eq!(p.0.frame().scene.prims.len(), auto - 1);
    p.0.wheel(Point::new(5.0, 5.0), Point::new(0.0, 40.0), Modifiers::NONE);
    p.0.frame();
    assert_eq!(p.at(inside)[1], -40.0);
    style("height: 100px; overflow-y: auto; scrollbar-width: thin; scrollbar-color: #ff0000 #00ff00");
    let shown = p.0.frame().scene.to_text();
    assert!(shown.contains("ff0000") && shown.contains("00ff00"), "{shown}");
}

/// Fingers on an input that holds "one two three four".
fn words() -> (Page, NodeId) {
    let p = Page::new();
    p.el(p.0.root(), Tag::Box, "height: 100px");
    let input = p.el(p.0.root(), Tag::Input, "width: 300px; height: 30px; font-size: 14px; padding: 0 10px");
    p.0.set(input, Attr::Value("one two three four".into()));
    p.0.frame();
    (p, input)
}
fn chosen(p: &Page) -> String {
    let written = p.0.written().unwrap();
    let (a, b) = written.caret;
    written.text.chars().skip(a.min(b)).take(a.abs_diff(b)).collect()
}
/// Where a grip is, found as a finger does.
fn grip(p: &Page, grip: Grip) -> Point {
    let points = (0..400).flat_map(|x| (80..180).step_by(2).map(move |y| Point::new(x as f32, y as f32)));
    let all: Vec<_> = points.filter(|at| p.0.grip_at(*at) == Some(grip)).collect();
    assert!(!all.is_empty(), "there is no {grip:?}");
    let middle = |of: fn(&Point) -> f32| all.iter().map(of).sum::<f32>() / all.len() as f32;
    Point::new(middle(|p| p.x), middle(|p| p.y))
}

#[test]
fn a_finger_selects_a_word_and_moves_both_ends() {
    let (p, _) = words();
    let at = |p: &Page, range| p.0.place_of_written(range).unwrap();
    assert!(p.0.is_text_at(Point::new(20.0, 115.0)) && !p.0.is_text_at(Point::new(20.0, 50.0)));
    p.click(12.0, 115.0);
    let two = at(&p, (4, 7)).center();
    let plain = p.0.frame().scene.prims.len();
    p.0.finger_rests(two);
    p.0.grip_moved(two.moved(2.0, 1.0));
    p.0.grip_dropped(two.moved(2.0, 1.0));
    assert_eq!(chosen(&p), "two");
    assert!(p.0.frame().scene.prims.len() > plain, "there are grips");
    let gripped = p.0.gripped().unwrap();
    assert!(gripped.copies && gripped.writes && gripped.area.w > 10.0);

    // The end, letter by letter, and the start beyond the end.
    let end = grip(&p, Grip::End);
    p.0.grip_held(Grip::End, end);
    let still = p.0.frame().scene.prims.len();
    let three = at(&p, (8, 13));
    p.0.grip_moved(end.moved(three.right() - at(&p, (4, 7)).right(), 5.0));
    assert_eq!(chosen(&p), "two three");
    assert!(p.0.frame().scene.prims.len() >= still, "with a lens");
    p.0.grip_dropped(end);
    let start = grip(&p, Grip::Start);
    p.0.grip_held(Grip::Start, start);
    p.0.grip_moved(start.moved(three.x - at(&p, (4, 7)).x, 0.0));
    assert_eq!(chosen(&p), "three");
    p.0.grip_moved(start.moved(-500.0, 0.0));
    assert_eq!(chosen(&p), "one two three");
    p.0.grip_moved(start.moved(500.0, 0.0));
    assert_eq!(chosen(&p), " four");
    let lens = p.0.frame().scene.prims.len();
    p.0.grip_dropped(start);
    assert!(p.0.frame().scene.prims.len() < lens, "the lens stays with the finger beyond the other end");

    p.0.commit("!");
    assert!(!p.0.is_gripped() && p.0.gripped().is_none());
    assert_eq!(p.0.written().unwrap().text, "one two three!");
}

#[test]
fn a_tap_gives_the_caret_a_grip_that_does_not_click() {
    let (p, input) = words();
    let (seen, note) = log();
    p.on(input, EventKind::Click, move |_| note("click"));
    p.0.finger_pressed(Point::new(14.0, 115.0));
    p.0.pointer_released(Point::new(14.0, 115.0), Button::Left, Modifiers::NONE);
    p.0.finger_tapped(Point::new(14.0, 115.0));
    p.0.frame();
    let caret = grip(&p, Grip::Caret);
    p.0.grip_held(Grip::Caret, caret);
    p.0.grip_moved(caret.moved(500.0, 3.0));
    p.0.grip_dropped(caret.moved(500.0, 3.0));
    assert_eq!(p.0.written().unwrap().caret, (18, 18));
    assert_eq!(*seen.borrow(), ["click"]);
    p.key("ArrowLeft");
    assert!(!p.0.is_gripped());
}

#[test]
fn what_an_app_selects_by_itself_has_grips_as_well() {
    let p = Page::new();
    p.el(p.0.root(), Tag::Box, "height: 100px");
    let page = p.el(p.0.root(), Tag::Box, "cursor: text; height: 60px");
    p.0.set(page, Attr::Focusable(true));
    let text = p.el(page, Tag::Text, "font-size: 14px");
    p.text(text, "one two three four");
    // As the Markdown example does it: from where it was pressed to where the pointer is.
    let ends = Rc::new(std::cell::Cell::new((0, 0)));
    let clicks = Rc::new(RefCell::new(vec![]));
    let point = {
        let (tree, ends, clicks) = (p.0.clone(), ends.clone(), clicks.clone());
        move |event: &Event| {
            let at = tree.offset_at(text, event.position).unwrap();
            let is_press = event.kind == EventKind::PointerDown;
            if is_press {
                clicks.borrow_mut().push(event.clicks);
            }
            let (a, b) = match event.clicks {
                2 if is_press => (4, 7),
                _ if is_press && !event.modifiers.shift => (at, at),
                _ => (ends.get().0, at),
            };
            ends.set((a, b));
            tree.set(text, Attr::Caret(Some(b)));
            tree.set(text, Attr::Selected(Some(a.min(b)..a.max(b))));
        }
    };
    let call: Rc<dyn Fn(&Event)> = Rc::new(point);
    let hears = |kind| Handler { on: On::new(kind), call: call.clone() };
    p.0.set_handlers(page, vec![hears(EventKind::PointerDown), hears(EventKind::PointerMove)]);
    p.0.frame();
    let caret = |offset| p.0.caret_rect(text, offset).unwrap();
    let two = caret(5).center();
    assert!(p.0.is_text_at(two));
    p.0.finger_rests(two);
    p.0.grip_dropped(two);
    p.0.frame();
    assert_eq!(ends.get(), (4, 7));

    let end = grip(&p, Grip::End);
    p.0.grip_held(Grip::End, end);
    p.0.grip_moved(end.moved(caret(13).x - caret(7).x, 0.0));
    p.0.grip_dropped(end);
    p.0.frame();
    assert_eq!(ends.get(), (4, 13));
    let start = grip(&p, Grip::Start);
    p.0.grip_held(Grip::Start, start);
    p.0.grip_moved(start.moved(caret(0).x - caret(4).x, 0.0));
    p.0.grip_dropped(start);
    assert_eq!(ends.get(), (13, 0), "the caret is where the finger was");
    assert_eq!(*clicks.borrow(), [2, 0, 0], "a grip is no click");
    let gripped = p.0.gripped().unwrap();
    assert!(gripped.copies && !gripped.writes);
}

#[test]
fn an_end_where_a_line_is_broken_is_on_the_line_before_and_not_over_what_covers_it() {
    let p = Page::new();
    let page = p.el(p.0.root(), Tag::Box, "margin: 100px 0 0 40px; width: 70px; cursor: text");
    p.0.set(page, Attr::Focusable(true));
    let text = p.el(page, Tag::Text, "font-size: 14px");
    p.text(text, "one two three four");
    p.0.focus(Some(page));
    p.0.set(text, Attr::Selected(Some(4..8)));
    p.0.set(text, Attr::Caret(Some(8)));
    p.0.frame();
    p.0.grip_all();
    let (before, after) = (p.0.caret_rect(text, 7).unwrap(), p.0.caret_rect(text, 8).unwrap());
    assert!(after.y > before.y, "the line is broken after `two `");
    let area = p.0.gripped().unwrap().area;
    assert!(area.bottom() <= after.y + 1.0 && area.right() >= before.x, "{area:?}");
    grip(&p, Grip::Start);
    grip(&p, Grip::End);

    p.el(p.0.root(), Tag::Box, "position: absolute; left: 0; top: 0; width: 300px; height: 300px; background: #fff");
    p.0.frame();
    assert_eq!(p.0.gripped(), None);
    assert!((0..300).all(|x| p.0.grip_at(Point::new(x as f32, area.bottom() + 8.0)).is_none()));
}

#[test]
fn what_is_read_stays_when_the_rows_before_it_go_with_a_box_cut_off() {
    let p = Page::new();
    let list = p.el(p.0.root(), Tag::Box, "height: 100px; overflow-y: auto");
    p.0.set(list, Attr::KeepsPlace(true));
    let first = p.el(list, Tag::Box, "");
    let mut rows: Vec<_> = (0..10).map(|_| p.el(first, Tag::Box, "height: 30px")).collect();
    let second = p.el(list, Tag::Box, "");
    let next: Vec<_> = (0..10).map(|_| p.el(second, Tag::Box, "height: 30px")).collect();
    p.0.frame();
    p.0.scroll_to(list, Point::new(0.0, 270.0));
    p.0.frame();
    assert_eq!(p.at(next[0])[1], 30.0);
    rows.truncate(7);
    p.0.set_children(first, rows);
    p.0.frame();
    assert_eq!(p.at(next[0])[1], 30.0);
    // With all that is seen gone, the box that it was in stays.
    p.0.set_children(second, next[4..].to_vec());
    p.0.frame();
    assert_eq!(p.at(second)[1], 30.0);
}

#[test]
fn what_is_read_stays_to_the_pixel() {
    // No row lies on half a pixel, where the last digit of a float would say which way it is rounded.
    for scale in [1.0, 1.5, 3.0] {
        let p = Page(Tree::new((400.0, 300.0), scale));
        let list = p.el(p.0.root(), Tag::Box, "height: 100px; overflow-y: auto");
        p.0.set(list, Attr::KeepsPlace(true));
        let mut rows: Vec<_> = (0..20).map(|_| p.el(list, Tag::Box, "height: 21.37px")).collect();
        p.0.frame();
        p.0.scroll_to(list, Point::new(0.0, 100.4));
        p.0.frame();
        let read = rows[5..9].to_vec();
        let places = || read.iter().map(|r| p.at(*r)[1]).collect::<Vec<_>>();
        let was = places();
        for i in 0..40 {
            if i % 3 == 2 {
                rows.remove(0);
            } else {
                rows.insert(0, p.el(list, Tag::Box, "height: 17.45px"));
            }
            p.0.set_children(list, rows.clone());
            p.0.frame();
            let now = places();
            assert!(was.iter().zip(&now).all(|(a, b)| (a - b).abs() < 0.01), "{was:?} {now:?} at {scale}, {i}");
        }
    }
}

#[test]
fn scrolls_an_element_to_where_it_is_wanted() {
    let p = Page::new();
    let list = p.el(p.0.root(), Tag::Box, "height: 100px; overflow-y: auto");
    let rows: Vec<_> = (0..10).map(|_| p.el(list, Tag::Box, "height: 30px")).collect();
    p.0.frame();
    let show = |row: usize, spot| {
        p.0.scroll_into_view_at(rows[row], spot);
        p.0.frame();
        p.at(rows[row])[1]
    };
    assert_eq!(show(5, Spot::Nearest), 70.0);
    assert_eq!(show(5, Spot::Start), 0.0);
    assert_eq!(show(5, Spot::Center), 35.0);
    assert_eq!(show(5, Spot::End), 70.0);
    // Even when it shows already, but not past the ends.
    assert_eq!(show(4, Spot::Start), 0.0);
    assert_eq!(show(9, Spot::Start), 70.0);
    assert_eq!(show(0, Spot::End), 0.0);
}

#[test]
fn a_field_as_high_as_its_text_draws_only_the_lines_that_show() {
    let p = Page::new();
    let page = p.el(p.0.root(), Tag::Box, "height: 100px; overflow-y: auto");
    let field = p.el(page, Tag::TextArea, "width: 300px; font-size: 16px; line-height: 20px");
    p.0.set(field, Attr::Value("word\n".repeat(500)));
    let letters = || {
        let scene = p.0.frame().scene;
        scene.prims.iter().filter(|prim| matches!(prim.shape, Shape::Glyphs { .. })).count()
    };
    letters();
    assert!(p.at(field)[3] > 9000.0, "as high as its text");
    for down in [0.0, 5000.0] {
        p.0.scroll_to(page, Point::new(0.0, down));
        assert!((5..12).contains(&letters()), "{} at {down}", letters());
    }
}

#[test]
fn a_text_with_a_padding_of_its_own_is_as_high_as_its_lines() {
    let p = Page::new();
    let words = "several words that need more than a line";
    let row = p.el(p.0.root(), Tag::Box, "width: 100px; display: flex");
    let text = p.el(row, Tag::Text, "padding: 10px; border: 1px solid #000000; line-height: 20px");
    p.text(text, words);
    let narrow = p.el(p.0.root(), Tag::Text, "width: 78px; line-height: 20px");
    p.text(narrow, words);
    p.0.frame();
    assert!(p.at(narrow)[3] >= 60.0, "it takes several lines");
    assert_eq!(p.at(text)[3], p.at(narrow)[3] + 22.0);
    assert_eq!(p.at(row)[3], p.at(text)[3]);
}

#[test]
fn the_words_around_the_caret_are_told_for_a_keyboard() {
    let p = Page::new();
    let page = p.el(p.0.root(), Tag::Box, "");
    p.0.set(page, Attr::Focusable(true));
    let text = p.el(page, Tag::Text, "");
    p.text(text, "Pair the phone, žluťoučký");
    p.0.frame();
    p.0.focus(Some(page));
    assert_eq!(p.0.around_caret(), None, "there is no caret");
    let around = |before: &str, after: &str, is_selected| {
        Some(AroundCaret { before: before.into(), is_cut: false, after: after.into(), is_selected })
    };
    p.0.set(text, Attr::Caret(Some(14)));
    assert_eq!(p.0.around_caret(), around("Pair the phone", "", false));
    p.0.set(text, Attr::Caret(Some(11)));
    assert_eq!(p.0.around_caret(), around("Pair the ph", "one", false));
    p.0.set(text, Attr::Selected(Some(5..11)));
    assert_eq!(p.0.around_caret(), around("Pair ", "", true));
    // Of a long text only the end, from the start of a word.
    let long = p.el(page, Tag::Text, "");
    p.text(long, &"čtyři ".repeat(400));
    p.0.set(long, Attr::Caret(Some("čtyři ".len() * 300)));
    let AroundCaret { before, is_cut, .. } = p.0.around_caret().unwrap();
    assert!(is_cut);
    assert!(before.len() < 220 && before.starts_with(" čtyři"), "{before}");
}

/// A page that writes in a `text` by itself. Its Backspace takes a whole letter, or only the last character of it.
fn writing(is_whole: bool, before: &str, after: &str) -> (Page, Rc<RefCell<(String, String)>>, impl Fn()) {
    let p = Page::new();
    let page = p.el(p.0.root(), Tag::Box, "");
    let text = p.el(page, Tag::Text, "");
    let string = p.text(text, "");
    p.0.set(page, Attr::Focusable(true));
    let held = Rc::new(RefCell::new((before.to_owned(), after.to_owned())));
    let (a, b) = (held.clone(), held.clone());
    let commit = move |e: &Event| a.borrow_mut().0.push_str(&e.value());
    let press = move |e: &Event| {
        let (before, after) = &mut *b.borrow_mut();
        match &*e.key.key {
            "Backspace" if is_whole => {
                let at = before.grapheme_indices(true).next_back().map_or(0, |(at, _)| at);
                before.truncate(at);
            }
            "Backspace" => drop(before.pop()),
            "Delete" => *after = after.graphemes(true).skip(1).collect(),
            _ => {}
        }
    };
    let handler = |kind, call| Handler { on: On::new(kind), call };
    p.0.set_handlers(
        page,
        vec![handler(EventKind::Commit, Rc::new(commit)), handler(EventKind::KeyDown, Rc::new(press))],
    );
    let (tree, shown) = (p.0.clone(), held.clone());
    let settle = move || {
        let (before, after) = &*shown.borrow();
        tree.set_chars(string, &format!("{before}{after}"));
        tree.set(text, Attr::Caret(Some(before.len())));
    };
    settle();
    p.0.frame();
    p.0.focus(Some(page));
    (p, held, settle)
}

#[test]
fn a_keyboard_takes_whole_letters_out_of_a_page() {
    // What it counts in UTF-16, or in characters.
    let taken = |text: &str, utf16: usize, chars: usize| {
        let took = |n: usize, len: fn(char) -> usize| {
            let (p, held, settle) = writing(true, text, "");
            p.0.take_around(n, 0, len, settle);
            held.take().0
        };
        let left = took(utf16, char::len_utf16);
        assert_eq!(left, took(chars, |_| 1), "{text}");
        left
    };
    assert_eq!(taken("abC😃", 2, 1), "abC");
    assert_eq!(taken("ab.😀", 2, 1), "ab.");
    assert_eq!(taken("c👍🏽", 4, 2), "c");
    assert_eq!(taken("c🇨🇿", 4, 2), "c");
    assert_eq!(taken("c🇨🇿🇨🇿", 4, 2), "c🇨🇿");
    assert_eq!(taken("c❤️", 2, 2), "c");
    assert_eq!(taken("c👨‍👩‍👧", 8, 5), "c");
    assert_eq!(taken("a word", 3, 3), "a w");
    assert_eq!(taken("a👍🏽b", 5, 3), "a");
    // A keyboard that does not know what is there takes a part of it.
    assert_eq!(taken("c👍🏽", 1, 1), "c");
    // Of a letter with an accent only that goes.
    assert_eq!(taken("ce\u{301}", 1, 1), "ce");
    assert_eq!(taken("ce\u{301}", 2, 2), "c");
}

#[test]
fn a_keyboard_takes_letters_that_were_just_written_and_after_the_caret() {
    let (p, held, settle) = writing(true, "", "👍🏽🇨🇿z");
    // The page has not shown them yet.
    p.0.commit("c");
    p.0.commit("😃");
    p.0.take_around(2, 4, char::len_utf16, settle);
    assert_eq!(*held.borrow(), ("c".into(), "🇨🇿z".into()));
    let (p, held, settle) = writing(false, "ce\u{301}", "");
    p.0.take_around(1, 0, char::len_utf16, settle);
    assert_eq!(held.borrow().0, "ce", "this page took the accent alone");
}
