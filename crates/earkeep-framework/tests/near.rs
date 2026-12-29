//! `repeat_near`: a long list looks as `repeat` draws it, and makes only a part of the rows.

use earkeep_framework::{
    prelude::*,
    scene::Point,
    testing::mount_plain,
    tree::{Modifiers, NodeId},
};

thread_local! {
    static ROWS: List<usize> = List::default();
}
fn rows() -> List<usize> {
    ROWS.with(List::clone)
}
fn height(row: usize) -> f32 {
    24.0 + (row % 7) as f32 * 9.0
}

#[derive(Default)]
struct LongList;
#[view]
impl View for LongList {
    fn render(self: Rc<Self>) -> Template {
        template! {
            <box style={css! { height: 100%; overflow-y: auto; }} role="list" label="Rows" keepsplace>
                <text style={css! { height: 50px; }}>"A heading"</text>
                <box style={css! { display: flex; flex-direction: column; gap: 6px; }}>
                    {repeat_near(rows().snapshot(), 40.0, |n| *n, |n| template! { <Line row={n} /> })}
                </box>
                <text style={css! { height: 20px; }}>"The end"</text>
            </box>
        }
    }
}

#[derive(Props)]
struct LineProps {
    row: usize,
}
#[derive(Default)]
struct Line;
#[view]
impl View for Line {
    type Props = LineProps;
    fn render(self: Rc<Self>, props: Props<LineProps>) -> Template {
        template! {
            <box role="listitem" label={props.row().to_string()} style={[css! { flex-shrink: 0; }, height_of(props.row())]}></box>
        }
    }
}
fn height_of(row: usize) -> Style {
    Style::parse(&format!("height: {}px", height(row))).unwrap()
}

/// The rows that are made, from the top, with where they are.
fn made(ui: &Ui) -> Vec<(usize, f32, f32)> {
    let rows = ui.all_by_role(Role::ListItem);
    rows.iter().map(|r| (r.name().parse().unwrap(), r.semantics().bounds.y, r.semantics().bounds.bottom())).collect()
}
/// The first row that is seen, and that there are rows all the way down.
fn seen(ui: &Ui) -> (usize, f32) {
    let made = made(ui);
    for pair in made.windows(2) {
        assert_eq!(pair[1].1 - pair[0].2, 6.0, "{pair:?}");
    }
    let all: Vec<_> = made.into_iter().filter(|(_, top, bottom)| *bottom > 0.0 && *top < 640.0).collect();
    assert!(all[0].1 <= 6.0 && all.last().unwrap().2 >= 634.0, "a gap in what is seen: {all:?}");
    (all[0].0, all[0].1)
}
fn wheel(ui: &Ui, by: f32) {
    ui.tree().wheel(Point::new(10.0, 10.0), Point::new(0.0, by), Modifiers::NONE);
    ui.settle();
}
fn list(ui: &Ui) -> NodeId {
    ui.by_role(Role::List, "Rows").id()
}
fn open(count: usize) -> Ui {
    rows().replace(0..count);
    mount_plain::<LongList>(())
}

#[test]
fn only_rows_near_the_view_are_made() {
    let started = std::time::Instant::now();
    let ui = open(20_000);
    assert!(started.elapsed().as_secs() < 5);
    let few = |ui: &Ui| assert!((10..150).contains(&made(ui).len()), "{} rows", made(ui).len());
    few(&ui);
    assert_eq!(made(&ui)[0], (0, 50.0, 74.0));
    // Far away at once, and to the very end.
    ui.tree().scroll_to(list(&ui), Point::new(0.0, 400_000.0));
    ui.settle();
    few(&ui);
    assert!(seen(&ui).0 > 5000);
    ui.tree().scroll_to(list(&ui), Point::new(0.0, 1e9));
    ui.settle();
    wheel(&ui, 1e9);
    wheel(&ui, 1e9);
    assert_eq!(made(&ui).last().unwrap().0, 19_999);
    assert_eq!(made(&ui).last().unwrap().2, 620.0);
    few(&ui);
    ui.close();
    assert_eq!(ui.tree().len(), 1, "only the window is left");
}

#[test]
fn scrolling_moves_what_is_seen_by_as_much() {
    let ui = open(3000);
    ui.tree().scroll_to(list(&ui), Point::new(0.0, 60_000.0));
    ui.settle();
    // Up through rows whose height nobody knew, and down again.
    for by in [-90.0, -400.0, -55.0, -1000.0, 300.0, 45.0, 1200.0, -700.0] {
        for _ in 0..12 {
            let before = made(&ui);
            wheel(&ui, by);
            seen(&ui);
            let after = made(&ui);
            let same = before.iter().find_map(|b| after.iter().find(|a| a.0 == b.0).map(|a| a.1 - b.1));
            assert!((same.expect("a row stays") + by).abs() < 1.01, "{by} moved it by {same:?}");
        }
    }
}

#[test]
fn what_comes_above_leaves_what_is_read_where_it_is() {
    let ui = open(500);
    ui.tree().scroll_to(list(&ui), Point::new(0.0, 5000.0));
    ui.settle();
    let was = seen(&ui);
    let id = |row: usize| ui.by_role(Role::ListItem, &row.to_string()).id();
    let element = id(was.0);
    rows().replace((1000..1300).chain(0..500));
    ui.settle();
    assert_eq!(seen(&ui), was);
    assert!(ui.tree().scroll_position(list(&ui)).0.y > 15_000.0);
    assert_eq!(id(was.0), element, "it is still the same element");
    // The row that is read goes, and the one below it stays.
    let next = made(&ui).into_iter().find(|row| row.0 == was.0 + 2).unwrap();
    rows().replace((1000..1300).chain(0..500).filter(|n| *n != was.0 && *n != was.0 + 1));
    ui.settle();
    assert!(made(&ui).contains(&next), "{next:?}");
    seen(&ui);
}

#[test]
fn a_short_list_and_an_empty_one_are_whole() {
    let ui = open(3);
    assert_eq!(made(&ui).len(), 3);
    let end = |ui: &Ui| ui.by_text("The end").semantics().bounds.y;
    assert_eq!(end(&ui), 50.0 + height(0) + height(1) + height(2) + 12.0);
    rows().replace(vec![]);
    ui.settle();
    assert_eq!((made(&ui).len(), end(&ui)), (0, 50.0));
    rows().replace(0..200);
    ui.settle();
    assert!(made(&ui)[0].0 == 0 && (10..100).contains(&made(&ui).len()));
}
