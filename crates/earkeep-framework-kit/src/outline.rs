//! Outline views and tables: rows in columns, which can be sorted, resized and selected, and,
//! in an outline, opened to show the rows below them.
//!
//! A table is an outline whose rows have no children. A kit makes the component with
//! `component! { Table(OutlineProps) => outline(TABLE); }`.
//!
//! Keyboard: up and down move the selection (with shift they extend it, when `multiple`), Home
//! and End go to the ends, right opens a row or goes into it, left closes it or goes to its
//! parent, Enter opens what is selected, and a letter goes to the next row that starts with it.
//! Column headings are buttons, and the edge of a column moves with left and right.

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    time::Duration,
};

use earkeep_framework::{lifecycle::clock, prelude::*, reactive, style::Str, tree::Range};

const CHEVRON: &str = "M9 6l6 6-6 6";
const UP: &str = "M6 15l6-6 6 6";
const DOWN: &str = "M6 9l6 6 6-6";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Column {
    pub title: String,
    /// `0` for what the others leave.
    pub width: f32,
    pub min_width: f32,
    /// Text at the end of the column, as numbers are.
    pub align_end: bool,
    pub is_sortable: bool,
}
impl Column {
    pub fn new(title: impl Into<String>) -> Self {
        Self { title: title.into(), min_width: 40.0, is_sortable: true, ..Self::default() }
    }
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
    pub fn end(mut self) -> Self {
        self.align_end = true;
        self
    }
    pub fn unsorted(mut self) -> Self {
        self.is_sortable = false;
        self
    }
}

#[derive(Clone, Default, PartialEq)]
pub struct OutlineRow {
    /// Tells the row from all the others, also after the rows are made anew.
    pub key: String,
    /// One text for each column.
    pub cells: Vec<String>,
    /// What to sort a column by, where the text does not do, such as bytes for "2 MB". `NAN` for
    /// the columns that are sorted by their text.
    pub order: Vec<f64>,
    pub icon: Option<Picture>,
    pub children: Vec<OutlineRow>,
}
impl OutlineRow {
    pub fn new(key: impl Into<String>, cells: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self { key: key.into(), cells: cells.into_iter().map(Into::into).collect(), ..Self::default() }
    }
    pub fn icon(mut self, icon: impl Into<Picture>) -> Self {
        self.icon = Some(icon.into());
        self
    }
    pub fn order(mut self, order: impl IntoIterator<Item = f64>) -> Self {
        self.order = order.into_iter().collect();
        self
    }
    pub fn children(mut self, children: impl IntoIterator<Item = OutlineRow>) -> Self {
        self.children = children.into_iter().collect();
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sort {
    pub column: usize,
    pub descending: bool,
}

#[derive(Props)]
pub struct OutlineProps {
    pub label: Str,
    pub columns: Vec<Column>,
    pub rows: Vec<OutlineRow>,
    /// The keys of the selected rows.
    #[prop(default)]
    pub selected: Value<Vec<String>>,
    /// The keys of the open rows.
    #[prop(default)]
    pub expanded: Value<Vec<String>>,
    #[prop(default)]
    pub sort: Value<Option<Sort>>,
    /// Cmd and shift select more than one.
    #[prop(default)]
    pub multiple: bool,
    #[prop(default = true)]
    pub header: bool,
    /// A double click or Enter on a row.
    #[prop(default)]
    pub on_open: Callback<String>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

pub struct OutlineLook {
    pub frame: Style,
    pub header: Style,
    /// A heading.
    pub head: Style,
    pub head_text: Style,
    pub head_text_sorted: Style,
    pub sort_icon: Style,
    /// The edge of a column: what the pointer can grab, at least 16 wide, and the line in it.
    pub handle: Style,
    pub handle_line: Style,
    pub body: Style,
    pub row: Style,
    /// Added to every other row.
    pub row_alt: Style,
    /// Selected while the focus is in the view, and while it is elsewhere.
    pub row_on: Style,
    pub row_on_idle: Style,
    pub cell: Style,
    pub cell_end: Style,
    pub text: Style,
    pub text_on: Style,
    pub icon: Style,
    pub icon_on: Style,
    pub disclosure: Style,
    pub disclosure_icon: Style,
    pub disclosure_icon_on: Style,
    /// What each level is moved in by.
    pub indent: f32,
}

/// One row as it is on screen.
#[derive(Clone, PartialEq)]
struct Line {
    key: String,
    cells: Vec<String>,
    icon: Option<Picture>,
    depth: usize,
    /// `None` for a row without children.
    is_open: Option<bool>,
    parent: Option<String>,
}

fn compare(a: &OutlineRow, b: &OutlineRow, column: usize) -> std::cmp::Ordering {
    let number = |row: &OutlineRow| row.order.get(column).copied().filter(|n| !n.is_nan());
    match (number(a), number(b)) {
        (Some(a), Some(b)) => a.total_cmp(&b),
        _ => {
            let text = |row: &OutlineRow| row.cells.get(column).map(|c| c.to_lowercase()).unwrap_or_default();
            text(a).cmp(&text(b))
        }
    }
}

/// The rows that show, in order: each level sorted by itself, children under their open parent.
fn lines(rows: &[OutlineRow], expanded: &[String], sort: Option<Sort>) -> Vec<Line> {
    fn walk(
        rows: &[OutlineRow],
        expanded: &[String],
        sort: Option<Sort>,
        depth: usize,
        parent: Option<&str>,
        out: &mut Vec<Line>,
    ) {
        let mut order: Vec<&OutlineRow> = rows.iter().collect();
        if let Some(sort) = sort {
            order.sort_by(|a, b| {
                let by = compare(a, b, sort.column);
                if sort.descending { by.reverse() } else { by }
            });
        }
        for row in order {
            let is_open = (!row.children.is_empty()).then(|| expanded.contains(&row.key));
            out.push(Line {
                key: row.key.clone(),
                cells: row.cells.clone(),
                icon: row.icon.clone(),
                depth,
                is_open,
                parent: parent.map(str::to_owned),
            });
            if is_open == Some(true) {
                walk(&row.children, expanded, sort, depth + 1, Some(&row.key), out);
            }
        }
    }
    let mut out = Vec::new();
    walk(rows, expanded, sort, 0, None, &mut out);
    out
}

fn when(on: bool, style: &Style) -> Style {
    if on { style.clone() } else { Style::NONE }
}

fn set_open(expanded: &Value<Vec<String>>, key: &str, open: bool) {
    let is_open = expanded.with(|all| all.iter().any(|k| k == key));
    if is_open != open {
        expanded.update(|all| if open { all.push(key.to_owned()) } else { all.retain(|k| k != key) });
    }
}

/// What all the pieces of one view share.
#[derive(Clone)]
struct Table {
    props: Props<OutlineProps>,
    look: &'static OutlineLook,
    refs: Rc<RefCell<HashMap<String, ElementRef>>>,
    has_focus: Value<bool>,
    /// Where a shift selection starts, and the row the keys are at.
    anchor: Value<Option<String>>,
    cursor: Value<Option<String>>,
    widths: Value<Vec<f32>>,
    /// While rows unfold or fold. Those that come with other data or another order just change.
    unfolds: Value<bool>,
    turn: Rc<Cell<u32>>,
}

const UNFOLD: Duration = Duration::from_millis(160);
const UNFOLDS: Style = css! {
    overflow: hidden; transition: height 150ms ease, opacity 150ms ease;
    @starting { height: 0; opacity: 0; } @leaving { height: 0; opacity: 0; }
};

impl Table {
    /// Shows or hides what is in a row.
    fn unfold(&self, key: &str, is_open: bool) {
        self.unfolds.set(true);
        // The rows that go have to know how before they do.
        reactive::flush();
        set_open(&self.props.expanded(), key, is_open);
        let turn = self.turn.get() + 1;
        self.turn.set(turn);
        let (unfolds, now) = (self.unfolds.clone(), self.turn.clone());
        clock::after(UNFOLD, move || {
            if now.get() == turn {
                unfolds.set(false);
            }
        });
    }

    fn lines(&self) -> Vec<Line> {
        lines(&self.props.rows(), &self.props.expanded().get(), self.props.sort().get())
    }

    fn row_ref(&self, key: &str) -> ElementRef {
        self.refs.borrow_mut().entry(key.to_owned()).or_default().clone()
    }

    /// The row that Tab goes to.
    fn home(&self) -> Option<String> {
        let lines = self.lines();
        let there = |key: &String| lines.iter().any(|l| &l.key == key);
        self.cursor
            .get()
            .filter(there)
            .or_else(|| self.props.selected().get().into_iter().find(there))
            .or_else(|| lines.first().map(|l| l.key.clone()))
    }

    fn go(&self, key: &str, extend: bool) {
        self.cursor.set(Some(key.to_owned()));
        if extend && self.props.multiple() {
            let all = self.lines();
            let from = self.anchor.get().and_then(|a| all.iter().position(|l| l.key == a));
            let to = all.iter().position(|l| l.key == key);
            if let (Some(from), Some(to)) = (from, to) {
                let range = &all[from.min(to)..=from.max(to)];
                self.props.selected().set(range.iter().map(|l| l.key.clone()).collect());
            }
        } else {
            self.anchor.set(Some(key.to_owned()));
            self.props.selected().set(vec![key.to_owned()]);
        }
        earkeep_framework::reactive::flush();
        self.row_ref(key).focus();
    }

    fn open(&self, line: &Line) {
        if let Some(is_open) = line.is_open {
            self.unfold(&line.key, !is_open);
        }
        self.props.on_open().call(line.key.clone());
    }

    /// The row is made anew with its new triangle, so it has to take the focus again.
    fn set_open(&self, key: &str, is_open: bool) {
        self.unfold(key, is_open);
        reactive::flush();
        self.row_ref(key).focus();
    }

    fn keys(&self, event: &Event) {
        let all = self.lines();
        let Some(now) = self.home().and_then(|key| all.iter().position(|l| l.key == key)) else { return };
        let line = &all[now];
        let last = all.len() - 1;
        let to = match &*event.key.key {
            "ArrowDown" => (now + 1).min(last),
            "ArrowUp" => now.saturating_sub(1),
            "PageDown" => (now + 10).min(last),
            "PageUp" => now.saturating_sub(10),
            "Home" => 0,
            "End" => last,
            "ArrowRight" => {
                event.prevent_default();
                match line.is_open {
                    Some(false) => self.set_open(&line.key, true),
                    Some(true) => self.go(&all[(now + 1).min(last)].key, false),
                    None => {}
                }
                return;
            }
            "ArrowLeft" => {
                event.prevent_default();
                if line.is_open == Some(true) {
                    self.set_open(&line.key, false);
                } else if let Some(parent) = &line.parent {
                    self.go(parent, false);
                }
                return;
            }
            "Enter" => {
                event.prevent_default();
                return self.open(line);
            }
            "a" if event.modifiers.cmd() && self.props.multiple() => {
                event.prevent_default();
                return self.props.selected().set(all.iter().map(|l| l.key.clone()).collect());
            }
            _ => {
                let letter = event.key.text.as_ref().filter(|t| !t.trim().is_empty());
                let Some(letter) = letter.filter(|_| !event.modifiers.cmd()) else { return };
                let letter = letter.to_lowercase();
                let starts = |l: &Line| l.cells.first().is_some_and(|c| c.to_lowercase().starts_with(&letter));
                let Some(to) = (1..=all.len()).map(|by| (now + by) % all.len()).find(|i| starts(&all[*i])) else {
                    return;
                };
                to
            }
        };
        event.prevent_default();
        self.go(&all[to].key, event.modifiers.shift);
    }

    fn click(&self, key: &str, event: &Event) {
        if self.props.multiple() && event.modifiers.cmd() {
            self.cursor.set(Some(key.to_owned()));
            self.anchor.set(Some(key.to_owned()));
            self.props.selected().update(|all| {
                if let Some(i) = all.iter().position(|k| k == key) {
                    all.remove(i);
                } else {
                    all.push(key.to_owned());
                }
            });
        } else {
            self.go(key, event.modifiers.shift);
        }
    }

    fn is_on(&self, key: &str) -> bool {
        self.props.selected().with(|all| all.iter().any(|k| k == key))
    }

    /// Selected, and with the focus in the view: the strong selection.
    fn is_lit(&self, key: &str) -> bool {
        self.is_on(key) && self.has_focus.get()
    }

    fn width(&self, column: usize) -> Style {
        let width = self.widths.with(|w| w.get(column).copied().unwrap_or(0.0));
        if width > 0.0 {
            css! { width: {width}px; flex-shrink: 0; }
        } else {
            css! { flex: 1; min-width: 40px; }
        }
    }

    fn set_width(&self, column: usize, to: f32, min: f32) {
        self.widths.update(|w| {
            if let Some(width) = w.get_mut(column) {
                *width = to.clamp(min, 2000.0);
            }
        });
    }
}

/// One heading, with the edge of its column.
fn heading(table: Table, i: usize, column: Column) -> Template {
    let look = table.look;
    let sorted = {
        let table = table.clone();
        move || table.props.sort().get().filter(|s| s.column == i)
    };
    let name = {
        let (sorted, title) = (sorted.clone(), column.title.clone());
        move || match sorted() {
            Some(Sort { descending: false, .. }) => format!("{title}, sorted ascending"),
            Some(_) => format!("{title}, sorted descending"),
            None => title.clone(),
        }
    };
    let click = {
        let (table, sorted, sortable) = (table.clone(), sorted.clone(), column.is_sortable);
        move || {
            if sortable {
                let descending = sorted().is_some_and(|s| !s.descending);
                table.props.sort().set(Some(Sort { column: i, descending }));
            }
        }
    };
    let cell = ElementRef::default();
    let min = column.min_width.max(24.0);
    // A column that takes what is left has no width until it is moved.
    let measured = {
        let (table, cell) = (table.clone(), cell.clone());
        move || {
            let set = table.widths.with(|w| w.get(i).copied().unwrap_or(0.0));
            if set > 0.0 { set } else { cell.bounds().map_or(min, |b| b.w) }
        }
    };
    let start: Rc<std::cell::Cell<Option<(f32, f32)>>> = Rc::default();
    let handle = ElementRef::default();
    let press = {
        let (start, measured, handle) = (start.clone(), measured.clone(), handle.clone());
        move |event: &Event| {
            event.capture_pointer();
            event.prevent_default();
            handle.focus();
            start.set(Some((event.position.x, measured())));
        }
    };
    let drag = {
        let (table, start) = (table.clone(), start.clone());
        move |event: &Event| {
            if let Some((x, width)) = start.get() {
                table.set_width(i, width + event.position.x - x, min);
            }
        }
    };
    let arrows = {
        let (table, measured) = (table.clone(), measured.clone());
        move |event: &Event| {
            let by = if event.modifiers.shift { 50.0 } else { 10.0 };
            match &*event.key.key {
                "ArrowLeft" => table.set_width(i, measured() - by, min),
                "ArrowRight" => table.set_width(i, measured() + by, min),
                _ => return,
            }
            event.prevent_default();
        }
    };
    let range = {
        let table = table.clone();
        move || Range { now: table.widths.with(|w| w.get(i).copied().unwrap_or(0.0)), min, max: 2000.0 }
    };
    let title = column.title.clone();
    let align = column.align_end;
    let is_sorted = sorted.clone();
    template! {
        <box ref={cell} style={[css! { display: flex; position: relative; align-items: center; }, table.width(i)]}>
            <button
                label={name()} style={[look.head.clone(), when(align, &look.cell_end)]}
                on:click={|_| click()}
            >
                <text style={[look.head_text.clone(), when(is_sorted().is_some(), &look.head_text_sorted)]}>
                    {title.clone()}
                </text>
                {sorted().map(|s| template! {
                    <icon path={if s.descending { DOWN } else { UP }} stroke={2.0} style={look.sort_icon.clone()} />
                })}
            </button>
            <box
                ref={handle.clone()} role="separator" label={format!("Width of {title}")} focusable range={Some(range())}
                style={look.handle.clone()}
                on:pointerdown={|e| press(e)} on:pointermove={|e| drag(e)} on:pointerup={|_| start.set(None)}
                on:keydown={|e| arrows(e)}
            >
                <box style={look.handle_line.clone()} />
            </box>
        </box>
    }
}

fn disclosure(table: Table, line: Line) -> Template {
    let look = table.look;
    let Some(on) = line.is_open else { return template! { <box style={look.disclosure.clone()} /> } };
    let key = line.key.clone();
    let toggle = {
        let (table, key) = (table.clone(), key.clone());
        move |event: &Event| {
            event.stop();
            table.unfold(&key, !on);
        }
    };
    template! {
        <button
            focusable={false} label={if on { "Collapse" } else { "Expand" }} style={look.disclosure.clone()}
            on:click={|e| toggle(e)}
        >
            <icon
                path={CHEVRON} stroke={2.5}
                style={[
                    look.disclosure_icon.clone(),
                    if on { css! { transform: rotate(90deg); } } else { Style::NONE },
                    when(table.is_lit(&key), &look.disclosure_icon_on),
                ]}
            />
        </button>
    }
}

/// What a cell holds: in the first one, what shows the level and the state of the row.
fn cell(table: Table, line: Line, i: usize, end: bool) -> Template {
    let look = table.look;
    let text = line.cells.get(i).cloned().unwrap_or_default();
    let first = i == 0;
    let indent = line.depth as f32 * look.indent;
    let is_tree = {
        let table = table.clone();
        move || table.props.rows().iter().any(|r| !r.children.is_empty())
    };
    let key = line.key.clone();
    template! {
        <box style={[look.cell.clone(), table.width(i), when(end, &look.cell_end)]}>
            {(first && indent > 0.0).then(|| template! { <box style={css! { width: {indent}px; flex-shrink: 0; }} /> })}
            {(first && is_tree()).then(|| disclosure(table.clone(), line.clone()))}
            {line.icon.clone().filter(|_| first).map(|icon| template! {
                <icon src={icon.clone()} style={[look.icon.clone(), when(table.is_lit(&key), &look.icon_on)]} />
            })}
            <text style={[look.text.clone(), when(table.is_lit(&key), &look.text_on)]}>{text.clone()}</text>
        </box>
    }
}

fn row(table: Table, line: Line) -> Template {
    let look = table.look;
    let is_odd = {
        let (table, key) = (table.clone(), line.key.clone());
        move || table.lines().iter().position(|l| l.key == key).is_some_and(|i| i % 2 == 1)
    };
    let tone = {
        let (table, key) = (table.clone(), line.key.clone());
        move || {
            if !table.is_on(&key) {
                Style::NONE
            } else if table.has_focus.get() {
                look.row_on.clone()
            } else {
                look.row_on_idle.clone()
            }
        }
    };
    let mut name = line.cells.iter().filter(|c| !c.is_empty()).cloned().collect::<Vec<_>>().join(", ");
    match line.is_open {
        Some(true) => name.push_str(", expanded"),
        Some(false) => name.push_str(", collapsed"),
        None => {}
    }
    let click = {
        let (table, key) = (table.clone(), line.key.clone());
        move |event: &Event| table.click(&key, event)
    };
    let open = {
        let (table, line) = (table.clone(), line.clone());
        move || table.open(&line)
    };
    let columns = {
        let table = table.clone();
        move || table.props.columns().into_iter().map(|c| c.align_end).enumerate().collect::<Vec<_>>()
    };
    let (focus_in, focus_out) = (table.has_focus.clone(), table.has_focus.clone());
    let key = line.key.clone();
    template! {
        <box
            ref={table.row_ref(&key)} role="row" label={name.clone()} chosen={table.is_on(&key)} level={line.depth as i32 + 1}
            focusable={table.home().as_deref() == Some(&*key)}
            style={[look.row.clone(), when(is_odd(), &look.row_alt), tone(), when(table.unfolds.get(), &UNFOLDS)]}
            on:click={|e| click(e)} on:dblclick={|_| open()}
            on:focus={|_| focus_in.set(true)} on:blur={|_| focus_out.set(false)}
        >
            {repeat(columns(), |c| *c, move |(i, end)| cell(table.clone(), line.clone(), i, end))}
        </box>
    }
}

pub fn outline(props: Props<OutlineProps>, look: &'static OutlineLook) -> Template {
    let widths = Value::new(props.columns().iter().map(|c| c.width).collect());
    let table = Table {
        props: props.clone(),
        look,
        refs: Rc::default(),
        has_focus: Value::new(false),
        anchor: Value::default(),
        cursor: Value::default(),
        widths,
        unfolds: Value::new(false),
        turn: Rc::default(),
    };
    let headings = {
        let props = props.clone();
        move || props.columns().into_iter().enumerate().collect::<Vec<_>>()
    };
    let shown = {
        let table = table.clone();
        move || table.lines()
    };
    let keys = {
        let table = table.clone();
        move |event: &Event| table.keys(event)
    };
    let header = {
        let table = table.clone();
        move || {
            let (table, headings) = (table.clone(), headings.clone());
            template! {
                <box style={look.header.clone()}>
                    {repeat(headings(), |c| (c.0, c.1.title.clone()), move |(i, c)| heading(table.clone(), i, c))}
                </box>
            }
        }
    };
    let for_row = table;
    template! {
        <box style={[look.frame.clone(), props.style()]}>
            {props.header().then(&header)}
            <box role="grid" label={props.label()} style={look.body.clone()} on:keydown={|e| keys(e)}>
                {repeat(shown(), |l| (l.key.clone(), l.cells.clone(), l.depth), move |l| row(for_row.clone(), l))}
            </box>
        </box>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(lines: &[Line]) -> Vec<&str> {
        lines.iter().map(|l| l.key.as_str()).collect()
    }

    #[test]
    fn sorted_within_their_parent_and_only_open_ones_show() {
        let rows = [
            OutlineRow::new("b", ["b", "2 MB"]).order([f64::NAN, 2000.0]),
            OutlineRow::new("a", ["a", "300 kB"])
                .order([f64::NAN, 300.0])
                .children([OutlineRow::new("a2", ["z"]), OutlineRow::new("a1", ["y"])]),
        ];
        let by = |column, descending| Some(Sort { column, descending });
        assert_eq!(keys(&lines(&rows, &[], None)), ["b", "a"]);
        assert_eq!(keys(&lines(&rows, &[], by(0, false))), ["a", "b"]);
        assert_eq!(keys(&lines(&rows, &[], by(1, false))), ["a", "b"]);
        assert_eq!(keys(&lines(&rows, &["a".into()], by(0, false))), ["a", "a1", "a2", "b"]);
        assert_eq!(keys(&lines(&rows, &["a".into()], by(1, true))), ["b", "a", "a2", "a1"]);
    }
}
