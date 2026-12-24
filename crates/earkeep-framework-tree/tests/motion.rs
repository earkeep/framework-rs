use std::{cell::RefCell, rc::Rc, time::Duration};

use earkeep_framework_lifecycle::{clock, executor};
use earkeep_framework_scene::{Fill, Point, Shape};
use earkeep_framework_style::{Color, Style};
use earkeep_framework_tree::*;

struct Page(Tree);
impl Page {
    fn new() -> Self {
        clock::make_virtual();
        Page(Tree::new((400.0, 300.0), 1.0))
    }
    fn el(&self, parent: NodeId, tag: Tag, css: &str) -> NodeId {
        let id = self.0.create(tag);
        self.style(id, css);
        let mut children = self.0.children(parent);
        children.push(id);
        self.0.set_children(parent, children);
        id
    }
    fn on_root(&self, css: &str) -> NodeId {
        self.el(self.0.root(), Tag::Box, css)
    }
    fn style(&self, id: NodeId, css: &str) {
        self.0.set(id, Attr::Styles(vec![Style::parse(css).unwrap_or_else(|e| panic!("{e}: {css}"))]));
    }
    fn at(&self, id: NodeId) -> [f32; 4] {
        let r = self.0.bounds(id).unwrap();
        [r.x, r.y, r.w, r.h]
    }
    /// Draws the page at a time in milliseconds.
    fn to(&self, ms: u64) -> Next {
        clock::advance_to(Duration::from_millis(ms));
        clock::fire_due();
        self.0.frame().next
    }
    /// The opacity and the colour of all boxes.
    fn boxes(&self) -> Vec<(f32, Color)> {
        let scene = self.0.frame().scene;
        let boxes = scene.prims.iter().filter_map(|p| match &p.shape {
            Shape::Quad { fill: Fill::Solid(c), .. } => Some((p.opacity, *c)),
            _ => None,
        });
        boxes.collect()
    }
    fn hear(&self, id: NodeId, kinds: &[EventKind]) -> Rc<RefCell<Vec<String>>> {
        let log = Rc::new(RefCell::new(vec![]));
        let handler = |kind: &EventKind| {
            let to = log.clone();
            let call = move |e: &Event| to.borrow_mut().push(format!("{:?} {}", e.kind, e.value()));
            Handler { on: On::new(*kind), call: Rc::new(call) }
        };
        self.0.set_handlers(id, kinds.iter().map(handler).collect());
        log
    }
}
fn near(a: f32, b: f32) {
    assert!((a - b).abs() < 0.02 * b.abs().max(1.0), "{a} is not about {b}");
}

#[test]
fn an_animation_runs_and_ends() {
    let p = Page::new();
    let a = p.on_root(
        "width: 10px; height: 10px; animation: go 100ms linear; @keyframes go { to { transform: translate(100px, 0); } }",
    );
    let log = p.hear(a, &[EventKind::AnimationEnd]);
    assert_eq!(p.to(0), Next::Now);
    near(p.at(a)[0], 0.0);
    p.to(50);
    near(p.at(a)[0], 50.0);
    p.to(99);
    near(p.at(a)[0], 99.0);
    // Without a fill it is back where its style says, and rests.
    p.to(100);
    near(p.at(a)[0], 0.0);
    assert_eq!(p.to(110), Next::Idle);
    assert_eq!(*log.borrow(), ["AnimationEnd go"]);
    // A restyle does not start it again.
    p.0.restyle_all();
    p.to(130);
    assert_eq!((p.at(a)[0], p.to(131)), (0.0, Next::Idle));
}

#[test]
fn delay_fill_direction_and_count() {
    let p = Page::new();
    let css = |more: &str| {
        format!(
            "width: 10px; height: 10px; animation: go 100ms linear {more}; @keyframes go {{ from {{ transform: translate(10px, 0) }} to {{ transform: translate(110px, 0) }} }}"
        )
    };
    let late = p.on_root(&css("50ms"));
    let both = p.on_root(&css("50ms both"));
    let there_and_back = p.on_root(&css("alternate infinite"));
    let half = p.on_root(&css("1.5 alternate forwards"));
    let reverse = p.on_root(&css("reverse"));
    let x = |id| p.at(id)[0];
    p.to(0);
    assert_eq!([x(late), x(both), x(reverse)], [0.0, 10.0, 110.0]);
    p.to(75);
    [(late, 35.0), (both, 35.0), (there_and_back, 85.0), (reverse, 35.0)].iter().for_each(|(id, at)| near(x(*id), *at));
    p.to(125);
    near(x(there_and_back), 85.0);
    p.to(1000);
    assert_eq!((x(late), x(both)), (0.0, 110.0));
    near(x(half), 60.0);
}

#[test]
fn keyframes_in_the_middle_and_their_timing() {
    let p = Page::new();
    let a = p.on_root(
        "width: 10px; height: 10px; animation: go 100ms linear; @keyframes go { 0% { opacity: 0; animation-timing-function: step-end; } 50% { opacity: 0.5; } 80%, to { opacity: 1; } } background: #ff0000;",
    );
    assert!(p.0.exists(a));
    p.to(0);
    let opacity = |ms| {
        p.to(ms);
        p.boxes().first().map_or(0.0, |b| b.0)
    };
    assert_eq!(opacity(40), 0.0);
    near(opacity(65), 0.75);
    near(opacity(90), 1.0);
}

#[test]
fn several_animations_share_an_element_and_can_be_paused() {
    let p = Page::new();
    let css = |state: &str| {
        format!(
            "width: 10px; height: 10px; animation: x 100ms linear infinite, tall 200ms linear; animation-play-state: {state}; @keyframes x {{ to {{ transform: translate(100px, 0) }} }} @keyframes tall {{ to {{ height: 110px }} }}"
        )
    };
    let a = p.on_root(&css("running"));
    p.to(0);
    p.to(50);
    near(p.at(a)[0], 50.0);
    near(p.at(a)[3], 35.0);
    p.style(a, &css("paused"));
    p.to(50);
    assert_eq!(p.to(170), Next::Idle);
    near(p.at(a)[0], 50.0);
    p.style(a, &css("running"));
    p.to(170);
    p.to(190);
    near(p.at(a)[0], 70.0);
}

#[test]
fn sizes_change_bit_by_bit_and_move_what_is_around() {
    let p = Page::new();
    let css = |height: u32| format!("height: {height}px; transition: height 100ms linear");
    let a = p.on_root(&css(0));
    let below = p.on_root("height: 10px");
    p.to(0);
    p.style(a, &css(80));
    p.to(0);
    p.to(50);
    assert_eq!((p.at(a)[3], p.at(below)[1]), (40.0, 40.0));
    assert_eq!(p.to(100), Next::Idle);
    assert_eq!(p.at(below)[1], 80.0);
}

#[test]
fn a_height_goes_to_auto_and_back() {
    let p = Page::new();
    let css = |height: &str| format!("height: {height}; overflow: hidden; transition: height 100ms linear");
    let a = p.on_root(&css("0"));
    let inside = p.el(a, Tag::Box, "height: 60px");
    p.to(0);
    p.style(a, &css("auto"));
    p.to(0);
    assert_eq!(p.at(a)[3], 0.0);
    p.to(50);
    assert_eq!(p.at(a)[3], 30.0);
    // Back from halfway, which takes half the time.
    p.style(a, &css("0"));
    p.to(50);
    p.to(75);
    near(p.at(a)[3], 15.0);
    p.to(100);
    assert_eq!(p.at(a)[3], 0.0);
    // Once there it is really `auto`.
    p.style(a, &css("auto"));
    p.to(100);
    p.to(200);
    p.style(inside, "height: 90px");
    p.to(200);
    assert_eq!(p.at(a)[3], 90.0);
}

#[test]
fn each_channel_keeps_its_own_time() {
    let p = Page::new();
    let css = |x: u32, color: &str| {
        format!(
            "width: 10px; height: 10px; background: {color}; transform: translate({x}px, 0); transition: transform 100ms linear, background 100ms linear"
        )
    };
    let a = p.on_root(&css(0, "#000000"));
    p.to(0);
    p.style(a, &css(100, "#000000"));
    p.to(0);
    p.to(50);
    p.style(a, &css(100, "#ffffff"));
    p.to(50);
    p.to(80);
    near(p.at(a)[0], 80.0);
    near(p.boxes()[0].1.r as f32, 76.0);
}

#[test]
fn what_leaves_is_seen_but_gone() {
    let p = Page::new();
    let first = p.on_root("height: 10px; background: #0000ff");
    let a = p.el(
        p.0.root(),
        Tag::Button,
        "height: 20px; background: #ff0000; transition: opacity 100ms linear; @leaving { opacity: 0; }",
    );
    let below = p.on_root("height: 10px");
    let clicks = p.hear(a, &[EventKind::Click]);
    p.to(0);
    p.0.focus(Some(a));
    p.0.remove(a);
    // As the view layer does afterwards, here with one more.
    let new = p.0.create(Tag::Box);
    p.0.set_children(p.0.root(), vec![first, below, new]);
    assert_eq!((p.0.exists(a), p.0.focused()), (false, None));
    assert_eq!(p.0.children(p.0.root()), [first, below, new]);
    p.to(50);
    near(p.boxes()[1].0, 0.5);
    assert_eq!(p.at(below)[1], 30.0);
    assert!(p.0.semantics().to_text().lines().count() == 1);
    p.0.pointer_pressed(Point::new(5.0, 15.0), Button::Left, Modifiers::NONE);
    p.0.pointer_released(Point::new(5.0, 15.0), Button::Left, Modifiers::NONE);
    assert!(clicks.borrow().is_empty());
    p.to(100);
    assert_eq!((p.at(below)[1], p.0.len()), (10.0, 4));
}

#[test]
fn leaving_can_be_an_animation_and_collapse() {
    let p = Page::new();
    let a = p.on_root(
        "height: auto; overflow: hidden; transition: height 100ms linear; @leaving { height: 0; animation: out 200ms linear; } @keyframes out { to { opacity: 0; } } background: #ff0000;",
    );
    p.el(a, Tag::Box, "height: 40px");
    let below = p.on_root("height: 10px");
    p.to(0);
    p.0.remove(a);
    p.to(50);
    assert_eq!(p.at(below)[1], 20.0);
    p.to(150);
    assert_eq!((p.at(below)[1], p.0.len()), (0.0, 4));
    p.to(200);
    assert_eq!(p.0.len(), 2);
}

#[test]
fn only_what_is_taken_away_leaves_but_layers_always_do() {
    let p = Page::new();
    let page = p.on_root("height: 100px");
    p.el(page, Tag::Box, "height: 10px; transition: opacity 100ms; @leaving { opacity: 0; }");
    let layer =
        p.el(page, Tag::Layer, "background: #ff0000; transition: opacity 100ms linear; @leaving { opacity: 0; }");
    p.0.set(layer, Attr::Modal(true));
    p.to(0);
    assert!(p.0.is_modal_open());
    p.0.remove(page);
    p.0.set_children(p.0.root(), vec![]);
    assert!(!p.0.is_modal_open());
    p.to(50);
    assert_eq!(p.0.len(), 2);
    near(p.boxes()[0].0, 0.5);
    p.to(100);
    assert_eq!(p.0.len(), 1);
}

#[test]
fn with_reduced_motion_what_ends_is_over_at_once() {
    let p = Page::new();
    p.0.set_reduced_motion(true);
    let frames = "@keyframes go { to { transform: translate(100px, 0) } }";
    let a = p.on_root(&format!("width: 10px; height: 10px; animation: go 100ms forwards; {frames}"));
    let spins = p.on_root(&format!("width: 10px; height: 10px; animation: go 100ms linear infinite; {frames}"));
    let leaves = p.on_root("transition: opacity 100ms; @leaving { opacity: 0; }");
    p.to(0);
    assert_eq!(p.at(a)[0], 100.0);
    p.0.remove(leaves);
    assert_eq!(p.0.len(), 3);
    p.to(50);
    near(p.at(spins)[0], 50.0);
}

#[test]
fn code_plays_pauses_and_waits() {
    let p = Page::new();
    let a = p.on_root(
        "width: 10px; height: 10px; animation: grow 1s linear infinite; @keyframes grow { to { height: 110px } }",
    );
    p.to(0);
    let go =
        Style::parse("animation: go 100ms linear; @keyframes go { to { transform: translate(100px, 0) } }").unwrap();
    let playing = p.0.play(a, &go);
    let said = Rc::new(RefCell::new(vec![]));
    let wait = |playing: Playing, name: &'static str| {
        let said = said.clone();
        executor::spawn(async move {
            let arrived = playing.await;
            said.borrow_mut().push((name, arrived));
        });
        executor::turn();
    };
    wait(playing.clone(), "first");
    p.to(0);
    p.to(30);
    near(p.at(a)[0], 30.0);
    near(p.at(a)[3], 13.0);
    playing.pause();
    p.to(60);
    near(p.at(a)[0], 30.0);
    playing.resume();
    p.to(80);
    near(p.at(a)[0], 50.0);
    playing.seek(Duration::from_millis(90));
    p.to(80);
    near(p.at(a)[0], 90.0);
    p.to(95);
    executor::turn();
    assert_eq!((said.borrow().as_slice(), p.at(a)[0]), ([("first", true)].as_slice(), 0.0));

    // Stopped, taken away with its element, and of something that has no keyframes.
    let second = p.0.play(a, &go);
    wait(second.clone(), "second");
    p.to(100);
    second.stop();
    wait(p.0.play(a, &go), "third");
    p.to(110);
    near(p.at(a)[0], 0.0);
    wait(p.0.play(a, &Style::parse("animation: nothing 1s").unwrap()), "fourth");
    p.to(110);
    p.0.remove(a);
    executor::turn();
    let mut said = said.borrow()[1..].to_vec();
    said.sort_unstable();
    assert_eq!(said, [("fourth", false), ("second", false), ("third", false)]);
}

#[test]
fn fonts_and_origins() {
    let p = Page::new();
    let css = |size: u32| format!("font-size: {size}px; transition: font-size 100ms linear; position: absolute");
    let a = p.el(p.0.root(), Tag::Text, &css(10));
    let words = p.0.create_chars("some words");
    p.0.set_children(a, vec![words]);
    p.to(0);
    p.style(a, &css(30));
    p.to(0);
    p.to(50);
    let halfway = p.at(a);
    p.style(a, "font-size: 20px; position: absolute");
    p.to(50);
    assert_eq!(p.at(a), halfway);
    let b = p.on_root("width: 100px; height: 100px; transform: scale(0.5); transform-origin: bottom right");
    p.to(60);
    assert_eq!(p.at(b), [50.0, 50.0, 50.0, 50.0]);
}

#[test]
fn the_panel_in_a_layer_leaves_but_not_what_is_in_it() {
    let p = Page::new();
    let layer = p.el(p.0.root(), Tag::Layer, "");
    let panel = p.el(
        layer,
        Tag::Box,
        "height: 50px; background: #ff0000; transition: opacity 100ms linear; @leaving { opacity: 0; }",
    );
    p.el(panel, Tag::Box, "height: 20px; transition: height 300ms; @leaving { height: 0; }");
    let bare = p.el(panel, Tag::Layer, "");
    p.to(0);
    p.0.remove(layer);
    p.to(50);
    near(p.boxes()[0].0, 0.5);
    assert!(!p.0.exists(bare));
    assert_eq!(p.0.len(), 4);
    p.to(100);
    assert_eq!(p.0.len(), 1);
}
