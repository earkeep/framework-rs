//! Boxes, labels, disclosure controls, collections, column views, path controls, scroll views,
//! image views and wells, and text views.

use std::{cell::RefCell, collections::HashMap};

use earkeep_framework::{prelude::*, reactive, style::Str};
use earkeep_framework_kit::OutlineRow;

use crate::theme::token;

#[derive(Props)]
pub struct GroupBoxProps {
    /// Above the box.
    #[prop(default = "".into())]
    pub title: Str,
    #[prop(default)]
    pub children: Children,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// A box, `GroupBox` in SwiftUI: things that belong together.
#[derive(Default)]
pub struct GroupBox;

#[view]
impl View for GroupBox {
    type Props = GroupBoxProps;
    fn render(&self, props: Props<GroupBoxProps>) -> Template {
        template! {
            <box role="group" label={props.title()} style={[GROUP, props.style()]}>
                {(!props.title().is_empty()).then(|| template! { <text style={GROUP_TITLE}>{props.title()}</text> })}
                <box style={GROUP_BOX}>{props.children()}</box>
            </box>
        }
    }
}
const GROUP: Style = css! { display: flex; flex-direction: column; gap: 6px; min-width: 0; };
const GROUP_TITLE: Style =
    css! { padding: 0 8px; font-family: $sans; font-size: $text-small; font-weight: 600; color: $ink; };
const GROUP_BOX: Style = css! {
    display: flex; flex-direction: column; gap: 10px; padding: 12px; border-radius: $radius-card; background: $soft;
    box-shadow: 0 0 0 0.5px $border;
};

/// The four label colours, from the most important text to a watermark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Prominence {
    #[default]
    Primary,
    Secondary,
    Tertiary,
    Quaternary,
}

#[derive(Props)]
pub struct LabelProps {
    pub text: Str,
    #[prop(default)]
    pub icon: Option<Picture>,
    #[prop(default)]
    pub prominence: Prominence,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

fn label_icon(props: &Props<LabelProps>, tone: Style) -> Option<Template> {
    let icon = props.icon()?;
    Some(template! { <icon src={icon.clone()} style={[LABEL_ICON, tone.clone()]} /> })
}

/// Static text, with a symbol in front if it helps.
#[derive(Default)]
pub struct Label;

#[view]
impl View for Label {
    type Props = LabelProps;
    fn render(&self, props: Props<LabelProps>) -> Template {
        let tone = {
            let props = props.clone();
            move || match props.prominence() {
                Prominence::Primary => css! { color: $ink; },
                Prominence::Secondary => css! { color: $text-2; },
                Prominence::Tertiary => css! { color: $text-3; },
                // For watermarks only: it is faint on purpose.
                Prominence::Quaternary => css! { color: $text-3; opacity: 0.6; },
            }
        };
        let (of_icon, of_text) = (tone.clone(), tone.clone());
        template! {
            <box style={[LABEL, props.style()]}>
                {label_icon(&props, of_icon())}
                <text style={[LABEL_TEXT, of_text()]}>{props.text()}</text>
            </box>
        }
    }
}
const LABEL: Style = css! { display: flex; align-items: center; gap: 6px; min-width: 0; };
const LABEL_ICON: Style = css! { width: 15px; height: 15px; flex-shrink: 0; };
const LABEL_TEXT: Style = css! { font-family: $sans; font-size: $text-size; };

#[derive(Props)]
pub struct DisclosureProps {
    pub title: Str,
    pub open: Value<bool>,
    #[prop(default)]
    pub children: Children,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// A disclosure triangle: it points to the side while its content is hidden, and down while it
/// shows.
#[derive(Default)]
pub struct Disclosure;

fn disclosed(props: Props<DisclosureProps>) -> Template {
    template! { <box style={DISCLOSED}>{props.children()}</box> }
}

#[view]
impl View for Disclosure {
    type Props = DisclosureProps;
    fn render(&self, props: Props<DisclosureProps>) -> Template {
        let turned = {
            let props = props.clone();
            move || {
                if props.open().get() {
                    css! { transform: rotate(90deg); }
                } else {
                    Style::NONE
                }
            }
        };
        template! {
            <box style={[DISCLOSURE, props.style()]}>
                <button
                    label={props.title()} checked={props.open().get()} style={TRIANGLE_ROW}
                    on:click={|_| props.open().toggle()}
                >
                    <icon path="M9 6l6 6-6 6" stroke={2.5} style={[TRIANGLE, turned()]} />
                    <text style={LABEL_TEXT_INK}>{props.title()}</text>
                </button>
                {props.open().get().then(|| disclosed(props.clone()))}
            </box>
        }
    }
}
const DISCLOSURE: Style = css! { display: flex; flex-direction: column; gap: 6px; min-width: 0; };
const TRIANGLE_ROW: Style =
    css! { justify-content: flex-start; gap: 6px; height: 20px; border-radius: 4px; cursor: default; };
const TRIANGLE: Style = css! { width: 11px; height: 11px; color: $text-2; transition: transform 140ms ease; };
const LABEL_TEXT_INK: Style = css! { font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; };
// Wider than its place by what a focus ring takes, which would be cut off.
const DISCLOSED: Style = css! { display: flex; flex-direction: column; gap: 8px; margin: 0 -5px -5px; padding: 0 5px 5px 22px; flex-shrink: 0; overflow: hidden; transition: height 200ms ease, padding 200ms ease, margin 200ms ease, opacity 200ms ease; @starting { height: 0; padding-top: 0; padding-bottom: 0; margin-top: -6px; margin-bottom: 0; opacity: 0; } @leaving { height: 0; padding-top: 0; padding-bottom: 0; margin-top: -6px; margin-bottom: 0; opacity: 0; } };

#[derive(Props)]
pub struct DisclosureButtonProps {
    /// What it shows and hides.
    pub label: Str,
    pub open: Value<bool>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// A small button next to the control it shows more of: it points down while that is hidden, and
/// up while it shows.
#[derive(Default)]
pub struct DisclosureButton;

#[view]
impl View for DisclosureButton {
    type Props = DisclosureButtonProps;
    fn render(&self, props: Props<DisclosureButtonProps>) -> Template {
        let turned = {
            let props = props.clone();
            move || {
                if props.open().get() {
                    css! { transform: rotate(180deg); }
                } else {
                    Style::NONE
                }
            }
        };
        template! {
            <button
                label={props.label()} checked={props.open().get()} style={[PUSH_DISCLOSURE, props.style()]}
                on:click={|_| props.open().toggle()}
            >
                <icon path="M6 9l6 6 6-6" stroke={2.5} style={[TRIANGLE_DOWN, turned()]} />
            </button>
        }
    }
}
const PUSH_DISCLOSURE: Style = css! {
    width: $control-height; height: $control-height; border-radius: $radius; background: $control; cursor: default; &:active { background: $control-press; }
};
const TRIANGLE_DOWN: Style = css! { width: 13px; height: 13px; color: $ink; transition: transform 140ms ease; };

#[derive(Clone, PartialEq)]
pub struct CollectionItem {
    pub title: String,
    pub detail: String,
    pub picture: Picture,
}
impl CollectionItem {
    pub fn new(title: impl Into<String>, picture: impl Into<Picture>) -> Self {
        Self { title: title.into(), detail: String::new(), picture: picture.into() }
    }
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = detail.into();
        self
    }
}

#[derive(Props)]
pub struct CollectionProps {
    pub label: Str,
    pub items: Vec<CollectionItem>,
    pub selected: Value<Option<usize>>,
    /// A double click or Enter.
    #[prop(default)]
    pub on_open: Callback<usize>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// A grid of items with pictures. The arrows move the selection, up and down by rows.
#[derive(Default)]
pub struct Collection;

#[derive(Clone)]
struct Grid {
    props: Props<CollectionProps>,
    refs: Rc<RefCell<HashMap<usize, ElementRef>>>,
}
impl Grid {
    fn at(&self, i: usize) -> ElementRef {
        self.refs.borrow_mut().entry(i).or_default().clone()
    }
    fn choose(&self, i: usize) {
        self.props.selected().set(Some(i));
        reactive::flush();
        self.at(i).focus();
    }
    /// The one in the next row, or the last, that is closest sideways.
    fn across(&self, from: usize, down: bool) -> usize {
        let Some(now) = self.at(from).bounds() else { return from };
        let count = self.props.items().len();
        (0..count)
            .filter_map(|i| self.at(i).bounds().map(|b| (i, b)))
            .filter(|(_, b)| if down { b.y > now.y + 1.0 } else { b.y < now.y - 1.0 })
            .min_by(|(_, a), (_, b)| {
                let key = |r: &earkeep_framework::scene::Rect| ((r.y - now.y).abs(), (r.x - now.x).abs());
                key(a).partial_cmp(&key(b)).unwrap_or(std::cmp::Ordering::Equal)
            })
            .map_or(from, |(i, _)| i)
    }
    fn keys(&self, event: &Event) {
        let count = self.props.items().len();
        let Some(last) = count.checked_sub(1) else { return };
        let now = self.props.selected().get().unwrap_or(0).min(last);
        let to = match &*event.key.key {
            "ArrowRight" => (now + 1).min(last),
            "ArrowLeft" => now.saturating_sub(1),
            "ArrowDown" => self.across(now, true),
            "ArrowUp" => self.across(now, false),
            "Home" => 0,
            "End" => last,
            "Enter" => {
                event.prevent_default();
                return self.props.on_open().call(now);
            }
            _ => return,
        };
        event.prevent_default();
        self.choose(to);
    }
}

fn card(grid: Grid, i: usize, item: CollectionItem) -> Template {
    let is_on = {
        let grid = grid.clone();
        move || grid.props.selected().get() == Some(i)
    };
    let (framed, named) = (is_on.clone(), is_on.clone());
    let home = {
        let grid = grid.clone();
        move || grid.props.selected().get().unwrap_or(0) == i
    };
    let (click, open) = (grid.clone(), grid.clone());
    let name = if item.detail.is_empty() { item.title.clone() } else { format!("{}, {}", item.title, item.detail) };
    template! {
        <box
            ref={grid.at(i)} role="listitem" label={name.clone()} checked={is_on()} focusable={home()} style={ITEM}
            on:click={|_| click.choose(i)} on:dblclick={|_| open.props.on_open().call(i)}
        >
            <box style={[PICTURE_FRAME, if framed() { css! { background: $well; } } else { Style::NONE }]}>
                <image src={Some(item.picture.clone())} label={item.title.clone()} style={PICTURE} />
            </box>
            <text style={[ITEM_TITLE, if named() { css! { background: $accent; color: $on-accent; } } else { Style::NONE }]}>
                {item.title.clone()}
            </text>
            {(!item.detail.is_empty()).then(|| template! { <text style={ITEM_DETAIL}>{item.detail.clone()}</text> })}
        </box>
    }
}
const ITEM: Style = css! { display: flex; flex-direction: column; align-items: center; gap: 3px; width: 88px; border-radius: 8px; cursor: default; };
const PICTURE_FRAME: Style = css! { display: flex; align-items: center; justify-content: center; width: 72px; height: 64px; border-radius: 8px; };
const PICTURE: Style = css! { width: 48px; height: 48px; object-fit: contain; color: $accent; };
const ITEM_TITLE: Style =
    css! { padding: 0 5px; border-radius: 4px; font-family: $sans; font-size: 12px; color: $ink; text-align: center; };
const ITEM_DETAIL: Style = css! { font-family: $sans; font-size: 10px; color: $text-2; };

#[view]
impl View for Collection {
    type Props = CollectionProps;
    fn render(&self, props: Props<CollectionProps>) -> Template {
        let grid = Grid { props: props.clone(), refs: Rc::default() };
        let keys = {
            let grid = grid.clone();
            move |event: &Event| grid.keys(event)
        };
        let items = {
            let props = props.clone();
            move || props.items().into_iter().enumerate().collect::<Vec<_>>()
        };
        let one = {
            let grid = grid.clone();
            move |(i, item): (usize, CollectionItem)| card(grid.clone(), i, item)
        };
        template! {
            <box role="list" label={props.label()} style={[COLLECTION, props.style()]} on:keydown={|e| keys(e)}>
                {repeat(items(), |i| (i.0, i.1.title.clone(), i.1.detail.clone()), one.clone())}
            </box>
        }
    }
}
const COLLECTION: Style = css! { display: flex; flex-wrap: wrap; align-content: flex-start; gap: 12px; min-width: 0; };

#[derive(Props)]
pub struct ColumnViewProps {
    pub label: Str,
    /// The tree; `cells[0]` is what a column shows.
    pub rows: Vec<OutlineRow>,
    /// The keys from the first column to the selected row.
    #[prop(default)]
    pub path: Value<Vec<String>>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// A browser: one column for each level. Up and down move in a column, right goes into what is
/// selected, left goes back.
#[derive(Default)]
pub struct ColumnView;

#[derive(Clone)]
struct Browser {
    props: Props<ColumnViewProps>,
    refs: Rc<RefCell<HashMap<String, ElementRef>>>,
}
impl Browser {
    fn at(&self, key: &str) -> ElementRef {
        self.refs.borrow_mut().entry(key.to_owned()).or_default().clone()
    }
    /// The rows of each column that shows, and the selected key in it.
    fn columns(&self) -> Vec<(Vec<OutlineRow>, Option<String>)> {
        let path = self.props.path().get();
        let mut rows = self.props.rows();
        let mut out = Vec::new();
        for depth in 0.. {
            let chosen = path.get(depth).cloned();
            let next = chosen.as_ref().and_then(|k| rows.iter().find(|r| &r.key == k)).map(|r| r.children.clone());
            out.push((rows, chosen));
            match next {
                Some(children) if !children.is_empty() => rows = children,
                _ => break,
            }
        }
        out
    }
    fn select(&self, depth: usize, key: &str) {
        self.props.path().update(|path| {
            path.truncate(depth);
            path.push(key.to_owned());
        });
        reactive::flush();
        self.at(key).focus();
    }
    fn keys(&self, event: &Event) {
        let columns = self.columns();
        let depth = self.props.path().with(|p| p.len()).saturating_sub(1).min(columns.len().saturating_sub(1));
        let Some((rows, chosen)) = columns.get(depth) else { return };
        let Some(last) = rows.len().checked_sub(1) else { return };
        let now = chosen.as_ref().and_then(|k| rows.iter().position(|r| &r.key == k));
        let to = match &*event.key.key {
            "ArrowDown" => now.map_or(0, |n| (n + 1).min(last)),
            "ArrowUp" => now.map_or(0, |n| n.saturating_sub(1)),
            "Home" => 0,
            "End" => last,
            "ArrowRight" => {
                event.prevent_default();
                if let Some(first) = now.and_then(|n| rows[n].children.first()) {
                    self.select(depth + 1, &first.key);
                }
                return;
            }
            "ArrowLeft" => {
                event.prevent_default();
                if depth > 0 {
                    let parent = self.props.path().with(|p| p[depth - 1].clone());
                    self.select(depth - 1, &parent);
                }
                return;
            }
            _ => return,
        };
        event.prevent_default();
        self.select(depth, &rows[to].key);
    }
}

fn entry(browser: Browser, depth: usize, row: OutlineRow, is_home: bool) -> Template {
    let key = row.key.clone();
    let is_on = {
        let (browser, key) = (browser.clone(), key.clone());
        move || browser.props.path().with(|p| p.get(depth) == Some(&key))
    };
    let (tone, ink) = (is_on.clone(), is_on.clone());
    let click = {
        let (browser, key) = (browser.clone(), key.clone());
        move || browser.select(depth, &key)
    };
    let text = row.cells.first().cloned().unwrap_or_default();
    let has_children = !row.children.is_empty();
    template! {
        <box
            ref={browser.at(&key)} role="listitem" label={text.clone()} checked={is_on()} focusable={is_home}
            style={[ENTRY, if tone() { css! { background: $accent; } } else { Style::NONE }]} on:click={|_| click()}
        >
            {row.icon.clone().map(|icon| template! { <icon src={icon.clone()} style={ENTRY_ICON} /> })}
            <text style={[ENTRY_TEXT, if ink() { css! { color: $on-accent; } } else { Style::NONE }]}>{text.clone()}</text>
            {has_children.then(|| template! { <icon path="M9 6l6 6-6 6" stroke={2.5} style={ENTRY_MORE} /> })}
        </box>
    }
}
const ENTRY: Style = css! { display: flex; flex-shrink: 0; align-items: center; gap: 5px; height: 24px; padding: 0 6px; border-radius: 6px; cursor: default; };
const ENTRY_ICON: Style = css! { width: 14px; height: 14px; flex-shrink: 0; color: $text-2; };
const ENTRY_TEXT: Style = css! { flex: 1; font-family: $sans; font-size: $text-size; color: $ink; white-space: nowrap; text-overflow: ellipsis; };
const ENTRY_MORE: Style = css! { width: 10px; height: 10px; flex-shrink: 0; color: $text-2; };

fn column(browser: Browser, depth: usize, rows: Vec<OutlineRow>) -> Template {
    let path = browser.props.path().get();
    // Tab goes to one row: the selected one of the deepest column, or the very first.
    let home = path.last().cloned();
    let lines: Vec<(OutlineRow, bool)> = rows
        .into_iter()
        .enumerate()
        .map(|(i, row)| {
            let is_home = home.as_ref().map_or(depth == 0 && i == 0, |h| h == &row.key);
            (row, is_home)
        })
        .collect();
    let name = format!("Column {}", depth + 1);
    template! {
        <box role="list" label={name.clone()} style={COLUMN}>
            {repeat(lines.clone(), |l| (l.0.key.clone(), l.1), move |(row, is_home)| entry(browser.clone(), depth, row, is_home))}
        </box>
    }
}
const COLUMN: Style = css! {
    display: flex; flex-direction: column; flex-shrink: 0; gap: 1px; width: 160px; min-height: 0; padding: 4px; overflow-y: auto;
    border-right: 1px solid $border;
};

#[view]
impl View for ColumnView {
    type Props = ColumnViewProps;
    fn render(&self, props: Props<ColumnViewProps>) -> Template {
        let browser = Browser { props: props.clone(), refs: Rc::default() };
        let keys = {
            let browser = browser.clone();
            move |event: &Event| browser.keys(event)
        };
        let columns = {
            let browser = browser.clone();
            move || browser.columns().into_iter().map(|(rows, _)| rows).enumerate().collect::<Vec<_>>()
        };
        let path = {
            let props = props.clone();
            move || props.path().get()
        };
        let one = {
            let browser = browser.clone();
            move |(depth, rows): (usize, Vec<OutlineRow>)| column(browser.clone(), depth, rows)
        };
        template! {
            <box role="group" label={props.label()} style={[BROWSER, props.style()]} on:keydown={|e| keys(e)}>
                {repeat(columns(), {
                    let path = path.clone();
                    move |c| (c.0, c.1.iter().map(|r| r.key.clone()).collect::<Vec<_>>(), path())
                }, one.clone())}
            </box>
        }
    }
}
const BROWSER: Style = css! {
    display: flex; min-width: 0; border-radius: $radius-card; background: $card; box-shadow: 0 0 0 0.5px $border; overflow-x: auto;
};

#[derive(Props)]
pub struct PathControlProps {
    pub label: Str,
    /// From the root to the selected item.
    pub path: Vec<String>,
    /// The symbol in front of each, such as a folder.
    #[prop(default)]
    pub icon: Option<Picture>,
    #[prop(default)]
    pub on_choose: Callback<usize>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// Where a file is, each step of it a button.
#[derive(Default)]
pub struct PathControl;

fn step(props: Props<PathControlProps>, i: usize, name: String) -> Template {
    let is_last = {
        let props = props.clone();
        move || i + 1 == props.path().len()
    };
    let choose = {
        let props = props.clone();
        move || props.on_choose().call(i)
    };
    let label = name.clone();
    template! {
        {(i > 0).then(|| template! { <icon path="M9 6l6 6-6 6" stroke={2.0} style={SEPARATOR} /> })}
        <button label={label.clone()} style={STEP} on:click={|_| choose()}>
            {props.icon().map(|icon| template! { <icon src={icon.clone()} style={STEP_ICON} /> })}
            <text style={[STEP_TEXT, if is_last() { css! { font-weight: 600; } } else { Style::NONE }]}>{name.clone()}</text>
        </button>
    }
}
const SEPARATOR: Style = css! { width: 10px; height: 10px; flex-shrink: 0; color: $text-3; };
const STEP: Style = css! { gap: 4px; min-width: 0; height: 20px; padding: 0 4px; border-radius: 4px; cursor: default; &:hover { background: $well; } };
const STEP_ICON: Style = css! { width: 13px; height: 13px; color: $accent; };
const STEP_TEXT: Style =
    css! { font-family: $sans; font-size: 12px; font-weight: 400; color: $ink; white-space: nowrap; };

#[view]
impl View for PathControl {
    type Props = PathControlProps;
    fn render(&self, props: Props<PathControlProps>) -> Template {
        let steps = {
            let props = props.clone();
            move || props.path().into_iter().enumerate().collect::<Vec<_>>()
        };
        let one = {
            let props = props.clone();
            move |(i, name): (usize, String)| step(props.clone(), i, name)
        };
        template! {
            <box role="navigation" label={props.label()} style={[PATH, props.style()]}>
                {repeat(steps(), |s| s.clone(), one.clone())}
            </box>
        }
    }
}
const PATH: Style = css! { display: flex; align-items: center; gap: 2px; min-width: 0; overflow: hidden; };

#[derive(Props)]
pub struct ScrollViewProps {
    pub label: Str,
    /// Fades the content where it goes under what is above, such as a toolbar.
    #[prop(default = true)]
    pub edge: bool,
    #[prop(default)]
    pub children: Children,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// Content that scrolls, with the soft scroll edge effect of macOS 26 at its top and bottom.
#[derive(Default)]
pub struct ScrollView;

#[view]
impl View for ScrollView {
    type Props = ScrollViewProps;
    fn render(&self, props: Props<ScrollViewProps>) -> Template {
        template! {
            <box style={[SCROLL_VIEW, props.style()]}>
                <box role="group" label={props.label()} style={SCROLLER}>{props.children()}</box>
                {props.edge().then(|| template! { <box style={EDGE} /> <box style={BOTTOM_EDGE} /> })}
            </box>
        }
    }
}
const SCROLL_VIEW: Style =
    css! { display: flex; flex-direction: column; position: relative; min-width: 0; min-height: 0; };
const SCROLLER: Style = css! { display: flex; flex-direction: column; flex: 1; min-height: 0; gap: 8px; padding: 12px 12px 20px; overflow-y: auto; };
const EDGE: Style = css! {
    position: absolute; left: 0px; right: 0px; top: 0px; height: 16px; pointer-events: none;
    background: linear-gradient(to bottom, $paper, transparent);
};
const BOTTOM_EDGE: Style = css! {
    position: absolute; left: 0px; right: 0px; bottom: 0px; height: 24px; pointer-events: none;
    background: linear-gradient(to top, $paper, transparent);
};

#[derive(Props)]
pub struct ImageViewProps {
    /// What the picture shows, for screen readers.
    pub label: Str,
    pub src: Picture,
    /// Added to the picture's style, such as `object-fit: cover`.
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// A picture that is only looked at.
#[derive(Default)]
pub struct ImageView;

#[view]
impl View for ImageView {
    type Props = ImageViewProps;
    fn render(&self, props: Props<ImageViewProps>) -> Template {
        template! { <image src={Some(props.src())} label={props.label()} style={[IMAGE, props.style()]} /> }
    }
}
const IMAGE: Style = css! { width: 120px; height: 80px; object-fit: contain; border-radius: 8px; color: $text-2; };

#[derive(Props)]
pub struct ImageWellProps {
    pub label: Str,
    pub bind: Value<Option<Picture>>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// An image that can be taken out with the Delete key. Dropping and pasting pictures the framework
/// cannot do yet: the app puts them in `bind`.
#[derive(Default)]
pub struct ImageWell;

fn held_picture(picture: Picture) -> Template {
    template! { <image src={Some(picture.clone())} label="" style={WELL_PICTURE} /> }
}

#[view]
impl View for ImageWell {
    type Props = ImageWellProps;
    fn render(&self, props: Props<ImageWellProps>) -> Template {
        let name = {
            let props = props.clone();
            move || {
                let state = if props.bind().with(Option::is_some) { "with a picture" } else { "empty" };
                format!("{}, {state}", props.label())
            }
        };
        let keys = {
            let props = props.clone();
            move |event: &Event| {
                if matches!(&*event.key.key, "Delete" | "Backspace") {
                    event.prevent_default();
                    props.bind().set(None);
                }
            }
        };
        template! {
            <box role="group" label={name()} focusable style={[WELL, props.style()]} on:keydown={|e| keys(e)}>
                {props.bind().get().map(held_picture)}
            </box>
        }
    }
}
const WELL: Style = css! {
    display: flex; align-items: center; justify-content: center; width: 72px; height: 72px; padding: 6px; border-radius: 10px;
    background: $card; box-shadow: 0 0 0 1px $border; &:focus { outline: 3px solid $accent-soft; }
};
const WELL_PICTURE: Style = css! { width: 100%; height: 100%; object-fit: contain; color: $text-2; };

#[derive(Props)]
pub struct TextViewProps {
    pub label: Str,
    pub bind: Value<String>,
    /// Shows text that can be selected and copied but not changed.
    #[prop(default)]
    pub readonly: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// Long text over several lines, which scrolls.
#[derive(Default)]
pub struct TextView;

#[view]
impl View for TextView {
    type Props = TextViewProps;
    fn render(&self, props: Props<TextViewProps>) -> Template {
        template! {
            <textarea label={props.label()} bind={props.bind()} readonly={props.readonly()} style={[TEXT_VIEW, props.style()]} />
        }
    }
}
const TEXT_VIEW: Style = css! {
    height: 110px; padding: 8px 10px; border: 0px solid transparent; border-radius: 8px; background: $card; font-family: $sans;
    font-size: $text-size; color: $ink; box-shadow: 0 0 0 0.5px $border; &:focus { outline: 3px solid $accent-soft; }
};
