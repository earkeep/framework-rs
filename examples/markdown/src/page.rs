//! The text, and the keys and clicks that change it.

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
};

use earkeep_framework_native::Checkbox;

use earkeep_framework::{
    prelude::*,
    scene::Picture,
    tree::{Button, EventKind, On, Tag},
    view::{el, fragment},
};

use crate::{
    editor::{
        Cell as TableCell, Geometry, Marker, Mode, Nest, Piece, Row, RowKind, Slash, Stride, TextKind, TextRow,
        Vertical, lines,
    },
    files::{address, is_local},
    margin::{Margin, MarginViewModel},
    md::{
        Id, Mark,
        node::{Alert, Align},
        slash::Section,
    },
    model::DocModel,
    places::Places,
    properties::{Properties, PropertiesViewModel},
    theme::token,
};

/// A row that is drawn again only when it changes. The place in the page is its identity: what a
/// save reads again is the same rows for the reader.
#[derive(Clone, PartialEq)]
pub struct Shown {
    pub at: usize,
    pub row: RowCell,
}
#[derive(Clone)]
pub struct RowCell(Value<Row>);
impl PartialEq for RowCell {
    fn eq(&self, other: &Self) -> bool {
        self.0.same_cell(&other.0)
    }
}
impl Shown {
    pub fn all(rows: Vec<Row>) -> Vec<Self> {
        rows.into_iter().enumerate().map(|(at, row)| Self { at, row: RowCell(Value::new(row)) }).collect()
    }
    pub fn get(&self) -> Row {
        self.row.0.get()
    }
}

#[view_model]
pub trait PageViewModel {
    fn rows(&self) -> Vec<Shown>;
    fn mode(&self) -> Mode;
    fn slash(&self) -> Option<Slash>;
    /// The keyboard corrects no words there.
    fn is_in_code(&self) -> bool;
    fn image(&self, src: &str) -> Option<Picture>;
    /// The page was asked to take the focus; it differs each time.
    fn wanted(&self) -> u32;
    fn tick(&self, item: Id);
    fn focused(&self);
    fn pick(&self, index: usize);
    fn press(&self, event: &Event, places: &Places);
    /// `clicks` in a row at a point; `extend` with Shift or while dragging.
    fn point(&self, event: &Event, clicks: u32, extend: bool, places: &Places);
    fn hold(&self, block: Id);
    fn press_picture(&self, event: &Event, src: &str, block: Id);
    fn typed(&self, text: String);
}

pub struct PageVm {
    model: Rc<DocModel>,
    rows: Value<Vec<Shown>>,
    images: RefCell<HashMap<String, Option<Picture>>>,
    /// Where Up and Down want to be.
    goal: Cell<Option<f32>>,
}
/// `a%20b.png` as the file is named. Anything else with a percent sign is left alone.
fn decoded(url: &str) -> String {
    let mut out = vec![];
    let mut rest = url.as_bytes();
    while let [first, after @ ..] = rest {
        let code = after.get(..2).filter(|_| *first == b'%').and_then(|hex| std::str::from_utf8(hex).ok());
        let byte =
            code.filter(|c| c.bytes().all(|b| b.is_ascii_hexdigit())).and_then(|c| u8::from_str_radix(c, 16).ok());
        out.push(byte.unwrap_or(*first));
        rest = if byte.is_some() { &after[2..] } else { after };
    }
    String::from_utf8(out).unwrap_or_else(|_| url.to_owned())
}
#[service]
impl PageVm {
    pub fn new(model: Rc<DocModel>) -> Self {
        Self { model, rows: Value::default(), images: RefCell::default(), goal: Cell::default() }
    }
    fn start(self: Rc<Self>, life: Life) {
        life.effect(move || {
            let new = self.model.read(|e| e.rows()).unwrap_or_default();
            let old = self.rows.with(Vec::clone);
            if old.len() == new.len() {
                old.iter().zip(new).for_each(|(shown, row)| shown.row.0.set(row));
                return;
            }
            let mut all = Shown::all(new);
            for (new, old) in all.iter_mut().zip(old) {
                old.row.0.set(new.get());
                *new = old;
            }
            self.rows.set(all);
        });
    }
}

impl PageVm {
    /// What a key does. False leaves it to the framework.
    fn key(&self, event: &Event, places: &Places) -> bool {
        let model = &self.model;
        let (m, key) = (event.modifiers, &*event.key.key);
        let mode = self.mode();
        let goal = self.goal.take();
        let step = |by| {
            // On Windows and Linux both are Ctrl, and there it goes by words.
            if m.word() {
                Stride::Word
            } else if m.cmd() {
                Stride::Block
            } else {
                by
            }
        };

        if self.slash().is_some() && !m.cmd() && !m.ctrl && !m.alt {
            match key {
                "ArrowDown" | "ArrowUp" => {
                    model.change(|e| e.slash_step(key == "ArrowDown"));
                    return true;
                }
                "Enter" | "Tab" => {
                    let at = self.slash().map_or(0, |s| s.active);
                    self.pick(at);
                    return true;
                }
                "Escape" => {
                    model.change(|e| e.slash_dismiss());
                    return true;
                }
                _ => {}
            }
        }
        match key {
            "ArrowLeft" | "ArrowRight" => {
                let forward = key == "ArrowRight";
                model.change(|e| e.sideways(step(Stride::Letter), forward, m.shift));
            }
            "Home" | "End" if m.cmd() => {
                model.change(|e| e.to_edge(key == "End", m.shift));
            }
            "Home" | "End" => {
                model.change(|e| e.sideways(Stride::Block, key == "End", m.shift));
            }
            "ArrowUp" | "ArrowDown" if m.cmd() => {
                model.change(|e| e.to_edge(key == "ArrowDown", m.shift));
            }
            "ArrowUp" | "ArrowDown" => {
                let to = if key == "ArrowUp" { Vertical::Up } else { Vertical::Down };
                let here = model.read(|e| e.caret_line()).flatten().and_then(|(line, at)| places.caret(line, at));
                let x = goal.or(here.map(|r| r.x)).unwrap_or(0.0);
                self.goal.set(Some(x));
                model.change(|e| e.vertically(to, m.shift, x, places));
            }
            "a" if m.cmd() => {
                model.change(|e| e.select_all());
            }
            "c" if m.cmd() && !m.alt => {
                if let Some(text) = model.read(|e| e.copy()).flatten() {
                    event.copy(&text);
                }
            }
            "Escape" if mode != Mode::View => {
                let selects = model.read(|e| e.selection().is_some_and(|s| !s.is_caret())).unwrap_or(false);
                if selects {
                    model.change(|e| {
                        let at = e.selection().map(|s| crate::editor::Selection::at(s.focus));
                        e.set_selection(at);
                    });
                }
                return selects;
            }
            _ if mode == Mode::View => return false,
            "x" if m.cmd() && !m.shift => {
                if let Some(text) = model.change(|e| e.cut()).flatten() {
                    event.copy(&text);
                }
            }
            "v" if m.cmd() && m.shift => {
                if let Some(text) = event.paste() {
                    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
                    model.change(|e| e.type_text(&line));
                }
            }
            "v" if m.cmd() => {
                if let Some(text) = event.paste() {
                    model.change(|e| e.paste(&text));
                }
            }
            "Backspace" | "Delete" => {
                model.change(|e| e.erase(step(Stride::Letter), key == "Delete"));
            }
            "Enter" if m.shift => {
                model.change(|e| e.line_in_code());
            }
            "Enter" if !m.cmd() => {
                model.change(|e| e.enter());
            }
            // Elsewhere Tab leaves the text, so that the keyboard is never caught in it.
            "Tab" => return model.change(|e| e.indent(m.shift)) == Some(true),
            _ if m.cmd() || m.ctrl => return false,
            _ => {
                let Some(text) = &event.key.text else { return false };
                if model.read(|e| e.whole().is_some()) == Some(true) {
                    return true;
                }
                model.change(|e| e.type_text(text));
            }
        }
        true
    }
}

impl PageViewModel for PageVm {
    fn rows(&self) -> Vec<Shown> {
        self.rows.get()
    }
    #[computed]
    fn mode(&self) -> Mode {
        self.model.read(|e| e.mode()).unwrap_or(Mode::View)
    }
    #[computed]
    fn is_in_code(&self) -> bool {
        self.model.read(|e| e.is_in_code()).unwrap_or(false)
    }
    fn slash(&self) -> Option<Slash> {
        self.model.read(|e| e.slash().cloned()).flatten()
    }
    fn image(&self, src: &str) -> Option<Picture> {
        let path = decoded(src);
        let read = || if is_local(&path) { self.model.files.image(&path) } else { None };
        self.images.borrow_mut().entry(src.to_owned()).or_insert_with(read).clone()
    }
    fn wanted(&self) -> u32 {
        self.model.wanted.get()
    }
    fn tick(&self, item: Id) {
        self.model.change(|e| e.tick(item));
    }
    fn focused(&self) {
        self.model.change(|e| e.take_focus());
    }
    fn pick(&self, index: usize) {
        if self.model.change(|e| e.slash_pick(index)) == Some(true) {
            self.model.add_image();
        }
    }
    fn press(&self, event: &Event, places: &Places) {
        if self.key(event, places) {
            event.prevent_default();
        }
    }
    fn point(&self, event: &Event, clicks: u32, extend: bool, places: &Places) {
        self.goal.set(None);
        let p = event.position;
        let all = self.model.read(|e| lines(e.doc())).unwrap_or_default();
        let Some(line) = places.line_at(&all, p) else {
            self.model.change(|e| e.caret_to_end());
            return;
        };
        let below = all.last() == Some(&line) && places.bounds(line).is_some_and(|r| p.y > r.bottom() + 8.0);
        if below && !extend {
            self.model.change(|e| e.caret_to_end());
            return;
        }
        let Some(offset) = places.offset_at(line, p) else { return };
        let link = self.model.read(|e| {
            let node = e.place_in(line, offset).node;
            e.link_of(node).or_else(|| e.picture_of(node).filter(|src| !is_local(&decoded(src))))
        });
        let link = link.flatten();
        let within = places.bounds(line).is_some_and(|r| r.contains(p));
        // While writing a click is for the caret. Shift opens the link instead of selecting to it.
        let (m, is_press) = (event.modifiers, event.kind == EventKind::PointerDown);
        if let Some(url) = link.filter(|_| within && clicks == 1 && is_press)
            && (self.mode() == Mode::View || m.cmd() || m.shift)
        {
            self.model.files.open(&address(&url));
            return;
        }
        self.model.change(|e| match clicks {
            2 => e.select_word(line, offset),
            3.. => e.select_line(line),
            _ => {
                let to = e.place_in(line, offset);
                let anchor = e.selection().filter(|_| extend).map_or(to, |s| s.anchor);
                e.set_selection(Some(crate::editor::Selection { anchor, focus: to }));
            }
        });
    }
    fn hold(&self, block: Id) {
        self.model.change(|e| e.focus_whole(block));
    }
    fn press_picture(&self, event: &Event, src: &str, block: Id) {
        let m = event.modifiers;
        if !is_local(&decoded(src)) && (self.mode() == Mode::View || m.cmd() || m.shift) {
            self.model.files.open(&address(src));
            return;
        }
        self.hold(block);
    }
    fn typed(&self, text: String) {
        self.model.change(|e| e.type_text(&text));
    }
}

#[derive(Default)]
pub struct Page {
    places: Places,
    text: ElementRef,
    menu: ElementRef,
    /// Where the menu of `/` goes, from the paper's corner.
    menu_at: Value<Option<(f32, f32)>>,
    dragging: Cell<bool>,
}

#[view(needs(dyn MarginViewModel, dyn PropertiesViewModel))]
impl View for Page {
    type Vm = dyn PageViewModel;

    fn connected(self: Rc<Self>, vm: Rc<Self::Vm>, life: Life) {
        if vm.wanted() > 0 {
            self.text.focus();
        }
        let (this, page) = (self.clone(), vm.clone());
        life.watch(move || page.wanted(), move |_, _| this.text.focus());
        let (this, all) = (self.clone(), life.clone());
        life.effect(move || {
            let slash = vm.slash();
            this.places.laid_out();
            let this = this.clone();
            // After the next frame, when the lines are where they will be.
            all.after(Duration::ZERO, move || {
                let at = slash.as_ref().and_then(|s| {
                    let caret = this.places.caret(s.line, s.offset)?;
                    let paper = this.places.paper().bounds()?;
                    let (x, below) = (caret.x - paper.x, caret.bottom() + 6.0);
                    let height = this.menu.bounds().map_or(0.0, |r| r.h);
                    // Above the line where there is no room below it.
                    let desk = this.places.desk().bounds()?;
                    let above = caret.y - 6.0 - height;
                    let y = if below + height > desk.bottom() && above >= desk.y { above } else { below };
                    Some((x, y - paper.y))
                });
                this.menu_at.set(at);
            });
        });
    }

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        template! {
            <box style={SCROLL} ref={self.places.desk().clone()}><box style={DESK}>
                <box style={PAPER} ref={self.places.paper().clone()} on:resize={|_| self.places.moved()}>
                    <Properties />
                    <box
                        style={[TEXT, if vm.mode() == Mode::View { READING } else { WRITING }]}
                        ref={self.text} focusable role="group" label="Document"
                        on:keydown={|e| if e.target == e.current() { vm.press(e, &self.places) }}
                        autocorrect={!vm.is_in_code()} autocapitalize={vm.is_in_code().then_some(Capitals::None)}
                        on:commit={|e| vm.typed(e.value())}
                        on:focus={vm.focused}
                        on:pointerdown={|e| {
                            if e.button == Button::Left {
                                self.dragging.set(true);
                                e.capture_pointer();
                                vm.point(e, e.clicks, e.modifiers.shift, &self.places);
                            }
                        }}
                        on:pointermove={|e| if self.dragging.get() { vm.point(e, 1, true, &self.places) }}
                        on:pointerup={|_| self.dragging.set(false)}
                    >
                        {repeat(vm.rows(), |r| r.at, |r| template! { {row(&r.get(), &self.places, &vm)} })}
                    </box>
                    {vm.slash().map(|slash| template! { {self.menu(&slash, &vm)} })}
                </box>
                <Margin places={self.places.clone()} />
            </box></box>
        }
    }
}

fn row(row: &Row, places: &Places, vm: &Rc<dyn PageViewModel>) -> Template {
    let content = match &row.kind {
        RowKind::Text(text) => line(text, places, row.marker.is_some()),
        RowKind::Rule => {
            let (vm, block) = (vm.clone(), row.block);
            template! {
                <box style={RULE_BOX} on:pointerdown={|e| { e.stop(); vm.hold(block) }}><box style={RULE} /></box>
            }
        }
        RowKind::Table(table) => {
            let columns = "auto ".repeat(table.first().map_or(1, Vec::len));
            let columns = css! { grid-template-columns: {columns}; };
            let cells: Vec<Template> = table.iter().flatten().map(|c| cell(c, places)).collect();
            boxed([TABLE_BOX], [boxed([TABLE, columns], cells)])
        }
        RowKind::Image { src, alt } => {
            let (image, alt, src) = (vm.image(src), alt.clone(), src.clone());
            let (vm, block, from) = (vm.clone(), row.block, src.clone());
            template! {
                <box style={PICTURE} on:pointerdown={|e| { e.stop(); vm.press_picture(e, &from, block) }}>
                    {match image.clone() {
                        Some(image) => template! { <image src={image.clone()} label={alt.clone()} style={IMAGE} /> },
                        None => template! { <text style={NO_IMAGE}>{format!("Picture: {}", if alt.is_empty() { &src } else { &alt })}</text> },
                    }}
                </box>
            }
        }
    };
    let last = row.nest.iter().rposition(|n| *n == Nest::Item);
    let gap = if row.joined { if row.tight { CLOSE } else { APART } } else { Style::NONE };
    let mut inside = boxed([gap, CONTENT], [content]);
    for (i, nest) in row.nest.iter().enumerate().rev() {
        inside = match nest {
            Nest::Item => {
                let marker = row.marker.clone().filter(|_| last == Some(i)).map(|m| marker(&m, row, vm));
                boxed([ITEM], [boxed([GUTTER], marker), inside])
            }
            Nest::Quote(alert) => {
                let title = alert.filter(|_| !row.joined).map(|a| {
                    let ink = alert_ink(a);
                    template! { <text style={[ALERT, ink]}>{alert_title(a)}</text> }
                });
                let bar = alert.map_or(Style::NONE, alert_bar);
                boxed([QUOTE, bar], title.into_iter().chain([inside]))
            }
        };
    }
    let held = if row.focused { HELD } else { Style::NONE };
    boxed([if row.joined { Style::NONE } else { BLOCK }, held], [inside])
}

/// A box around what is already made, which a hole of `template!` could only make again.
fn boxed<const N: usize>(styles: [Style; N], inside: impl IntoIterator<Item = Template>) -> Template {
    let made = el(Tag::Box).style(styles.to_vec());
    inside.into_iter().fold(made, |made, child| made.child(child)).into_template()
}

fn marker(marker: &Marker, row: &Row, vm: &Rc<dyn PageViewModel>) -> Template {
    let gap = if row.joined { if row.tight { CLOSE } else { APART } } else { Style::NONE };
    match marker {
        Marker::Bullet => template! { <text style={[gap, BULLET]} decorative>"•"</text> },
        Marker::Number(n) => {
            let n = n.clone();
            template! { <text style={[gap, NUMBER]}>{n.clone()}</text> }
        }
        Marker::Task { item, done } => {
            let (vm, item, done) = (vm.clone(), *item, *done);
            template! {
                <box style={[gap, TICK]} on:pointerdown={|e| { e.stop(); e.prevent_default() }}>
                    <Checkbox label="Done" bare bind={Value::new(done)} on:change={|_: bool| vm.tick(item)} />
                </box>
            }
        }
    }
}

fn cell(cell: &TableCell, places: &Places) -> Template {
    let align = match cell.align {
        Some(Align::Center) => css! { text-align: center; },
        Some(Align::Right) => css! { text-align: right; },
        _ => Style::NONE,
    };
    let head = if cell.text.kind == TextKind::Head { HEAD_CELL } else { Style::NONE };
    boxed([CELL, head, align], [line(&cell.text, places, false)])
}

/// A line of text with its caret and selection.
fn line(text: &TextRow, places: &Places, marked: bool) -> Template {
    let element = ElementRef::default();
    places.put(text.line, element.clone());
    let style = match text.kind {
        TextKind::Heading(1) => H1,
        TextKind::Heading(2) => H2,
        TextKind::Heading(_) => H3,
        TextKind::Code => CODE,
        TextKind::Head | TextKind::Cell => CELL_TEXT,
        TextKind::Paragraph => PARAGRAPH,
    };
    let done = if text.done { DONE } else { Style::NONE };
    let role = if matches!(text.kind, TextKind::Heading(_)) { Role::Heading } else { Role::Text };
    let made = el(Tag::Text).style(vec![LINE, style.clone(), done]).role(role).reference(element);
    let made = made.caret(text.caret).selected(text.selected.clone());
    let made = text.pieces.iter().fold(made, |made, p| made.child(piece(p)));
    let hint = (text.hint && !marked).then(
        || template! { <text style={[LINE, style.clone(), HINT]} decorative>"Write, or press / for more"</text> },
    );
    fragment([made.into_template()].into_iter().chain(hint))
}

fn piece(piece: &Piece) -> Template {
    let look = piece.look;
    let on = |is: bool, style: Style| if is { style } else { Style::NONE };
    let mark = match look.mark {
        Some(Mark::Ins) => ADDED,
        Some(Mark::Del) => REMOVED,
        Some(Mark::Highlight) => NOTED,
        None => Style::NONE,
    };
    let style = [
        on(look.strong, STRONG),
        on(look.emphasis, EMPHASIS),
        on(look.link, LINKED),
        on(look.strike, STRUCK),
        on(look.code, SPAN_CODE),
        on(look.image, SPAN_IMAGE),
        mark,
        on(piece.active, NOTED_ACTIVE),
    ];
    let text = piece.text.clone();
    template! { <span style={style.clone()}>{text}</span> }
}

fn alert_title(alert: Alert) -> &'static str {
    match alert {
        Alert::Note => "Note",
        Alert::Tip => "Tip",
        Alert::Important => "Important",
        Alert::Warning => "Warning",
        Alert::Caution => "Caution",
    }
}
fn alert_ink(alert: Alert) -> Style {
    match alert {
        Alert::Note | Alert::Important => css! { color: $link; },
        Alert::Tip => css! { color: $tip; },
        Alert::Warning => css! { color: $warning; },
        Alert::Caution => css! { color: $danger; },
    }
}
fn alert_bar(alert: Alert) -> Style {
    match alert {
        Alert::Note | Alert::Important => css! { border-left-color: $link; color: $ink; },
        Alert::Tip => css! { border-left-color: $tip; color: $ink; },
        Alert::Warning => css! { border-left-color: $warning; color: $ink; },
        Alert::Caution => css! { border-left-color: $danger; color: $ink; },
    }
}

impl Page {
    fn menu(&self, slash: &Slash, vm: &Rc<dyn PageViewModel>) -> Template {
        // Its height says where it goes, so it is there for a frame before it is seen.
        let place = match self.menu_at.get() {
            Some((x, y)) => css! { left: {x}px; top: {y}px; },
            None => css! { opacity: 0; },
        };
        let (active, vm) = (slash.active, vm.clone());
        let rows: Vec<_> = slash.items.iter().enumerate().map(|(i, c)| (i, *c)).collect();
        let first = |i: usize| i == 0 || rows[i].1.section != rows[i - 1].1.section;
        let rows = rows.iter().map(|(i, c)| {
            let title = first(*i).then_some(match c.section {
                Section::Text => "Text",
                Section::Block => "Block",
                Section::Insert => "Insert",
            });
            let (i, label, vm) = (*i, c.label, vm.clone());
            template! {
                {title.map(|t| template! { <text style={SECTION}>{t}</text> })}
                <box
                    role="menuitem" style={[COMMAND, if i == active { CHOSEN } else { Style::NONE }]}
                    on:pointerdown={|e| { e.stop(); e.prevent_default() }}
                    on:click={|_| vm.pick(i)}
                >
                    <text>{label}</text>
                </box>
            }
        });
        let menu = el(Tag::Box).style(vec![MENU, place]).role(Role::Menu).label("Insert").reference(self.menu.clone());
        let places = self.places.clone();
        let menu = menu.on(On::new(EventKind::Resize), Rc::new(move |_| places.moved()));
        rows.fold(menu, |menu, row| menu.child(row)).into_template()
    }
}

const SCROLL: Style = css! { flex: 1; min-height: 0; overflow-y: auto; };
const DESK: Style = css! {
    display: flex; align-items: flex-start; justify-content: center; gap: 28px; min-height: 100%;
    padding: 28px 32px 0;
    @media (max-width: 860px) { flex-direction: column; align-items: stretch; justify-content: flex-start; padding: 20px 20px 0; }
};
const PAPER: Style = css! {
    position: relative; display: flex; flex-direction: column; flex: 1; min-width: 0; max-width: 700px; align-self: stretch;
    @media (max-width: 860px) { flex: none; }
};
const TEXT: Style = css! {
    flex: 1; padding-bottom: 160px; font-size: 16px; line-height: 1.6; outline-width: 0;
    &:focus-visible { outline: 0px solid $accent; }
};
const WRITING: Style = css! { cursor: text; };
const READING: Style = css! { cursor: default; };

const BLOCK: Style = css! { margin-top: 14px; };
const CONTENT: Style = css! { position: relative; flex: 1; min-width: 0; };
const APART: Style = css! { padding-top: 10px; };
const CLOSE: Style = css! { padding-top: 3px; };
const HELD: Style = css! { outline: 2px solid $accent; outline-offset: 4px; border-radius: 6px; };
const ITEM: Style = css! { display: flex; align-items: flex-start; flex: 1; min-width: 0; };
const GUTTER: Style = css! { width: 28px; flex-shrink: 0; display: flex; justify-content: flex-start; };
const BULLET: Style = css! { padding-left: 8px; color: $text-3; };
const NUMBER: Style = css! { padding-left: 2px; color: $text-2; white-space: nowrap; };
/// As high as a line, with the box in its middle: kits give a checkbox targets of different heights.
const TICK: Style = css! { display: flex; flex-direction: column; justify-content: center; align-items: center; width: 18px; height: 26px; };
const QUOTE: Style = css! {
    flex: 1; min-width: 0; padding-left: 14px; border-left: 3px solid $border; color: $text-2;
};
const ALERT: Style = css! { font-family: $sans; font-size: $text-size; font-weight: 600; };

/// As high when it is empty as with a letter in it. So `min-height` is the padding and one line.
const LINE: Style = css! { white-space: pre-wrap; line-height: 1.4; min-height: "1.4em"; };
const PARAGRAPH: Style = css! { font-size: 16px; };
const H1: Style =
    css! { font-size: 30px; font-weight: 700; line-height: 1.25; min-height: "1.25em"; letter-spacing: -0.4px; };
const H2: Style = css! { padding-top: 10px; font-size: 22px; font-weight: 700; line-height: 1.3; min-height: 38.6px; letter-spacing: -0.2px; };
const H3: Style = css! { padding-top: 6px; font-size: 17px; font-weight: 700; min-height: 29.8px; };
const CODE: Style = css! {
    padding: 12px 14px; border-radius: $radius; background: $soft; font-family: $mono; font-size: 13.5px; line-height: 1.55;
    min-height: 44.925px;
};
const DONE: Style = css! { color: $text-2; };
const HINT: Style = css! { position: absolute; left: 0; bottom: 0; color: $text-3; pointer-events: none; };

const STRONG: Style = css! { font-weight: 700; };
const EMPHASIS: Style = css! { font-style: italic; };
const LINKED: Style = css! { color: $link; text-decoration: underline; };
const STRUCK: Style = css! { text-decoration: line-through; };
const SPAN_CODE: Style = css! { font-family: $mono; font-size: 14px; background: $soft; border-radius: 4px; };
const SPAN_IMAGE: Style = css! { color: $text-2; font-style: italic; };
const ADDED: Style = css! { color: $added; background: $added-soft; text-decoration: underline; };
const REMOVED: Style = css! { color: $removed; background: $removed-soft; text-decoration: line-through; };
const NOTED: Style = css! { background: $noted; };
const NOTED_ACTIVE: Style = css! { background: $noted-strong; };

const RULE_BOX: Style = css! { padding: 10px 0; cursor: default; };
const RULE: Style = css! { height: 1px; background: $border; };
const TABLE_BOX: Style = css! { display: flex; overflow-x: auto; };
const TABLE: Style = css! { display: grid; border-left: 1px solid $border; border-top: 1px solid $border; };
const CELL: Style = css! {
    padding: 6px 12px; min-width: 64px; border-right: 1px solid $border; border-bottom: 1px solid $border;
};
const HEAD_CELL: Style = css! { background: $soft; font-weight: 600; };
const CELL_TEXT: Style = css! { font-size: 15px; };
const PICTURE: Style = css! { cursor: default; };
const IMAGE: Style = css! { max-width: 100%; border-radius: $radius; };
const NO_IMAGE: Style =
    css! { padding: 28px 16px; border-radius: $radius; background: $soft; color: $text-2; text-align: center; };

const MENU: Style = css! {
    position: absolute; z-index: 10; width: 220px; max-height: 300px; overflow-y: auto; padding: 6px;
    background: $card; border: 1px solid $border; border-radius: $radius; box-shadow: 0 12px 36px $shadow;
    font-family: $sans; font-size: $text-size; line-height: 1.4;
};
const SECTION: Style = css! { padding: 8px 10px 4px; color: $text-3; font-size: $text-small; font-weight: 600; };
const COMMAND: Style = css! {
    display: flex; align-items: center; justify-content: space-between; padding: 6px 10px; border-radius: $radius; cursor: pointer;
    &:hover { background: $soft; }
};
const CHOSEN: Style = css! { background: $accent-soft; color: $accent; };
