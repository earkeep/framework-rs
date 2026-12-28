//! What floats over the content in glass: the toolbar and its groups, the sidebar with sections,
//! tab views and page controls.

use std::{cell::RefCell, collections::HashMap};

use earkeep_framework::{prelude::*, reactive, style::Str};
use earkeep_framework_kit::{NavigationProps, Place};

use crate::{looks, theme::token};

#[derive(Props)]
pub struct ToolbarProps {
    /// Names the toolbar for screen readers.
    pub label: Str,
    /// Of the view it acts on, at the leading edge.
    #[prop(default = "".into())]
    pub title: Str,
    #[prop(default = "".into())]
    pub subtitle: Str,
    /// Back, or the button for the sidebar, before the title.
    #[prop(default)]
    pub leading: Children,
    /// The groups at the trailing edge.
    #[prop(default)]
    pub children: Children,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// The bar at the top of a window. Put buttons that belong together in a [`ToolbarGroup`]. It moves
/// the window, and keeps clear of the round buttons of a window without a title bar.
#[derive(Default)]
pub struct Toolbar;

fn title(props: Props<ToolbarProps>) -> Template {
    template! {
        <box style={TITLES}>
            <text role="heading" style={TITLE}>{props.title()}</text>
            {(!props.subtitle().is_empty()).then(|| template! { <text style={SUBTITLE}>{props.subtitle()}</text> })}
        </box>
    }
}

#[view]
impl View for Toolbar {
    type Props = ToolbarProps;
    fn render(&self, props: Props<ToolbarProps>) -> Template {
        template! {
            <box role="toolbar" label={props.label()} style={[TOOLBAR, props.style()]}>
                {props.leading()}
                {(!props.title().is_empty()).then(|| title(props.clone()))}
                <box style={SPRING} />
                {props.children()}
            </box>
        }
    }
}
const TOOLBAR: Style = css! {
    display: flex; flex-shrink: 0; align-items: center; gap: 8px; min-height: max(52px, env(titlebar-height));
    padding: 8px 12px; padding-top: max(8px, env(safe-area-inset-top)); padding-left: max(12px, env(titlebar-inset-left));
    padding-right: max(12px, env(titlebar-inset-right)); app-region: drag;
};
const TITLES: Style = css! { display: flex; flex-direction: column; min-width: 0; };
const TITLE: Style =
    css! { font-family: $sans; font-size: $title-size; font-weight: 700; color: $ink; white-space: nowrap; };
const SUBTITLE: Style = css! { font-family: $sans; font-size: $text-small; color: $text-2; white-space: nowrap; };
const SPRING: Style = css! { flex: 1; };

#[derive(Props)]
pub struct ToolbarGroupProps {
    pub label: Str,
    #[prop(default)]
    pub children: Children,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// Items on one pane of glass.
#[derive(Default)]
pub struct ToolbarGroup;

#[view]
impl View for ToolbarGroup {
    type Props = ToolbarGroupProps;
    fn render(&self, props: Props<ToolbarGroupProps>) -> Template {
        template! {
            <box role="group" label={props.label()} style={[crate::glass::CONTAINER, props.style()]}>
                {props.children()}
            </box>
        }
    }
}

#[derive(Props)]
pub struct ToolbarSpacerProps {
    /// Takes all the room, not just keeps two groups apart.
    #[prop(default)]
    pub flexible: bool,
}

/// Keeps groups of a toolbar apart.
#[derive(Default)]
pub struct ToolbarSpacer;

#[view]
impl View for ToolbarSpacer {
    type Props = ToolbarSpacerProps;
    fn render(&self, props: Props<ToolbarSpacerProps>) -> Template {
        template! { <box style={if props.flexible() { SPRING } else { FIXED }} /> }
    }
}
const FIXED: Style = css! { width: 4px; flex-shrink: 0; };

/// Places under one heading.
#[derive(Clone, PartialEq)]
pub struct SidebarSection {
    /// Empty for places without a heading.
    pub title: String,
    pub places: Vec<Place>,
}
impl SidebarSection {
    pub fn new(title: impl Into<String>, places: Vec<Place>) -> Self {
        Self { title: title.into(), places }
    }
}

#[derive(Props)]
pub struct SidebarProps {
    pub label: Str,
    pub sections: Vec<SidebarSection>,
    /// Which place, counted through all sections.
    pub bind: Value<usize>,
    /// The titles of the closed sections.
    #[prop(default)]
    pub closed: Value<Vec<String>>,
    /// At the bottom.
    #[prop(default)]
    pub footer: Children,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// A sidebar with sections that open and close. Up and down go through the places, left closes the
/// section and right opens it.
#[derive(Default)]
pub struct Sidebar;

#[derive(Clone)]
struct Model {
    props: Props<SidebarProps>,
    refs: Rc<RefCell<HashMap<usize, ElementRef>>>,
}

impl Model {
    fn at(&self, i: usize) -> ElementRef {
        self.refs.borrow_mut().entry(i).or_default().clone()
    }
    /// The places that show, by their number.
    fn shown(&self) -> Vec<usize> {
        let closed = self.props.closed().get();
        let mut n = 0;
        let mut out = Vec::new();
        for section in self.props.sections() {
            for _ in &section.places {
                if !closed.contains(&section.title) {
                    out.push(n);
                }
                n += 1;
            }
        }
        out
    }
    fn section_of(&self, place: usize) -> String {
        let mut n = 0;
        for section in self.props.sections() {
            n += section.places.len();
            if place < n {
                return section.title;
            }
        }
        String::new()
    }
    fn set_closed(&self, title: &str, closed: bool) {
        let all = self.props.closed();
        let is = all.with(|c| c.iter().any(|t| t == title));
        if is != closed && !title.is_empty() {
            all.update(|c| if closed { c.push(title.to_owned()) } else { c.retain(|t| t != title) });
        }
    }
    /// The one that Tab goes to: the chosen one, or the first one that shows.
    fn home(&self) -> Option<usize> {
        let shown = self.shown();
        let now = self.props.bind().get();
        shown.contains(&now).then_some(now).or_else(|| shown.first().copied())
    }
    fn keys(&self, event: &Event) {
        let shown = self.shown();
        let now = self.props.bind().get();
        let at = shown.iter().position(|i| *i == now);
        let to = match &*event.key.key {
            "ArrowDown" => at.map_or(Some(0), |a| Some((a + 1).min(shown.len().saturating_sub(1)))),
            "ArrowUp" => at.map_or(Some(0), |a| Some(a.saturating_sub(1))),
            "Home" => Some(0),
            "End" => shown.len().checked_sub(1),
            key @ ("ArrowLeft" | "ArrowRight") => {
                event.prevent_default();
                return self.set_closed(&self.section_of(now), key == "ArrowLeft");
            }
            _ => return,
        };
        let Some(to) = to.and_then(|to| shown.get(to).copied()) else { return };
        event.prevent_default();
        self.props.bind().set(to);
        reactive::flush();
        self.at(to).focus();
    }
}

fn item(model: Model, n: usize, place: Place) -> Template {
    let look = &looks::NAVIGATION;
    let is_on = {
        let model = model.clone();
        move || model.props.bind().get() == n
    };
    let (on_item, on_icon, on_text) = (is_on.clone(), is_on.clone(), is_on.clone());
    let home = {
        let model = model.clone();
        move || model.home() == Some(n)
    };
    let name = match place.count {
        Some(count) => format!("{}, {count}", place.label),
        None => place.label.clone(),
    };
    let choose = {
        let model = model.clone();
        move || model.props.bind().set(n)
    };
    let count = place.count;
    template! {
        <button
            ref={model.at(n)} checked={is_on()} focusable={home()} label={name.clone()}
            style={[look.item.clone(), if on_item() { look.item_on.clone() } else { Style::NONE }]}
            on:click={|_| choose()}
        >
            <icon src={place.icon.clone()} style={[look.icon.clone(), if on_icon() { look.icon_on.clone() } else { Style::NONE }]} />
            <text style={[look.text.clone(), if on_text() { look.text_on.clone() } else { Style::NONE }]}>{place.label.clone()}</text>
            {count.map(|count| template! { <text style={COUNT}>{count}</text> })}
        </button>
    }
}
const COUNT: Style = css! { margin-left: auto; font-family: $sans; font-size: $text-small; color: $text-2; };

fn heading(
    title: String,
    chevron: impl Fn() -> bool + Clone + 'static,
    is_closed: impl Fn() -> bool + Clone + 'static,
    toggle: impl Fn() + Clone + 'static,
) -> Template {
    let name = title.clone();
    template! {
        <button label={name.clone()} style={HEADING} on:click={|_| toggle()} checked={!is_closed()}>
            <text style={HEADING_TEXT}>{name.clone()}</text>
            <icon
                path="M9 6l6 6-6 6" stroke={2.5}
                style={[CHEVRON, if chevron() { Style::NONE } else { css! { transform: rotate(90deg); } }]}
            />
        </button>
    }
}

fn section(model: Model, first: usize, section: SidebarSection) -> Template {
    let title = section.title.clone();
    let is_closed = {
        let (model, title) = (model.clone(), title.clone());
        move || model.props.closed().with(|c| c.contains(&title))
    };
    let (chevron, hidden) = (is_closed.clone(), is_closed.clone());
    let toggle = {
        let (model, title, is_closed) = (model.clone(), title.clone(), is_closed.clone());
        move || model.set_closed(&title, !is_closed())
    };
    let places: Vec<(usize, Place)> = section.places.iter().cloned().enumerate().map(|(i, p)| (first + i, p)).collect();
    let heading = {
        let (title, chevron, is_closed) = (title.clone(), chevron.clone(), is_closed.clone());
        move || heading(title.clone(), chevron.clone(), is_closed.clone(), toggle.clone())
    };
    let items = {
        let model = model.clone();
        move || {
            let model = model.clone();
            let one = move |(n, place)| item(model.clone(), n, place);
            template! { <box style={PLACES}>{repeat(places.clone(), |p| (p.0, p.1.label.clone(), p.1.count), one.clone())}</box> }
        }
    };
    template! {
        {(!title.is_empty()).then(&heading)}
        {(!hidden()).then(&items)}
    }
}
const PLACES: Style = css! { display: flex; flex-direction: column; gap: 2px; flex-shrink: 0; overflow: hidden; transition: height 200ms ease, padding 200ms ease, margin 200ms ease, opacity 200ms ease; @starting { height: 0; padding-top: 0; padding-bottom: 0; margin-top: -2px; opacity: 0; } @leaving { height: 0; padding-top: 0; padding-bottom: 0; margin-top: -2px; opacity: 0; } };
const HEADING: Style = css! {
    justify-content: space-between; height: 24px; margin-top: 6px; padding: 0 8px; border-radius: 6px; cursor: default;
};
const HEADING_TEXT: Style = css! { font-family: $sans; font-size: $text-small; font-weight: 700; color: $text-2; };
const CHEVRON: Style = css! { width: 11px; height: 11px; color: $text-2; transition: transform 140ms ease; };

#[view]
impl View for Sidebar {
    type Props = SidebarProps;
    fn render(&self, props: Props<SidebarProps>) -> Template {
        let model = Model { props: props.clone(), refs: Rc::default() };
        let keys = {
            let model = model.clone();
            move |event: &Event| model.keys(event)
        };
        let sections = {
            let props = props.clone();
            move || {
                let mut first = 0;
                props
                    .sections()
                    .into_iter()
                    .map(|s| {
                        let at = first;
                        first += s.places.len();
                        (at, s)
                    })
                    .collect::<Vec<_>>()
            }
        };
        let one = {
            let model = model.clone();
            move |(first, s): (usize, SidebarSection)| section(model.clone(), first, s)
        };
        template! {
            <box role="navigation" label={props.label()} style={[looks::NAVIGATION.group.clone(), props.style()]} on:keydown={|e| keys(e)}>
                <box style={SCROLLS}>
                    {repeat(sections(), |s| (s.0, s.1.title.clone(), s.1.places.len()), one.clone())}
                </box>
                {props.footer()}
            </box>
        }
    }
}
const SCROLLS: Style =
    css! { display: flex; flex-direction: column; flex: 1; min-height: 0; gap: 2px; overflow-y: auto; };

#[derive(Props)]
pub struct TabViewProps {
    pub label: Str,
    pub options: Vec<String>,
    pub bind: Value<usize>,
    /// The pane of the chosen tab.
    #[prop(default)]
    pub children: Children,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// Panes that share a place, with the tabbed control on the top edge of the box.
#[derive(Default)]
pub struct TabView;

#[view]
impl View for TabView {
    type Props = TabViewProps;
    fn render(&self, props: Props<TabViewProps>) -> Template {
        let name = {
            let props = props.clone();
            move || props.options().get(props.bind().get()).cloned().unwrap_or_default()
        };
        template! {
            <box style={[TAB_VIEW, props.style()]}>
                <box style={TAB_ROW}>
                    <crate::Tabs label={props.label()} options={props.options()} bind={props.bind()} />
                </box>
                <box role="tabpanel" label={name()} style={PANE}>{props.children()}</box>
            </box>
        }
    }
}
const TAB_VIEW: Style = css! { display: flex; flex-direction: column; min-width: 0; };
const TAB_ROW: Style = css! { display: flex; justify-content: center; margin-bottom: -15px; z-index: 1; };
const PANE: Style = css! {
    display: flex; flex-direction: column; gap: 10px; min-height: 60px; padding: 26px 16px 16px; border-radius: $radius-card;
    background: $soft; box-shadow: 0 0 0 0.5px $border;
};

#[derive(Props)]
pub struct PageControlProps {
    pub label: Str,
    pub count: usize,
    pub bind: Value<usize>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// A row of dots for pages in a list. Left and right go through them.
#[derive(Default)]
pub struct PageControl;

fn dot(props: Props<PageControlProps>, refs: Rc<RefCell<HashMap<usize, ElementRef>>>, i: usize) -> Template {
    let is_on = {
        let props = props.clone();
        move || props.bind().get() == i
    };
    let (on, home) = (is_on.clone(), is_on.clone());
    let reference = refs.borrow_mut().entry(i).or_default().clone();
    let choose = {
        let (props, reference) = (props.clone(), reference.clone());
        move || {
            props.bind().set(i);
            reactive::flush();
            reference.focus();
        }
    };
    template! {
        <button
            ref={reference} role="tab" checked={is_on()} focusable={home()} label={format!("Page {}", i + 1)} style={DOT_HIT}
            on:click={|_| choose()}
        >
            <box style={[DOT, if on() { css! { background: $ink; } } else { Style::NONE }]} />
        </button>
    }
}

#[view]
impl View for PageControl {
    type Props = PageControlProps;
    fn render(&self, props: Props<PageControlProps>) -> Template {
        let refs: Rc<RefCell<HashMap<usize, ElementRef>>> = Rc::default();
        let keys = {
            let (props, refs) = (props.clone(), refs.clone());
            move |event: &Event| {
                let last = props.count().saturating_sub(1);
                let now = props.bind().get();
                let to = match &*event.key.key {
                    "ArrowRight" => (now + 1).min(last),
                    "ArrowLeft" => now.saturating_sub(1),
                    "Home" => 0,
                    "End" => last,
                    _ => return,
                };
                event.prevent_default();
                props.bind().set(to);
                reactive::flush();
                if let Some(dot) = refs.borrow().get(&to) {
                    dot.focus();
                }
            }
        };
        let dots = {
            let props = props.clone();
            move || (0..props.count()).collect::<Vec<_>>()
        };
        let one = {
            let (props, refs) = (props.clone(), refs.clone());
            move |i: usize| dot(props.clone(), refs.clone(), i)
        };
        template! {
            <box role="tablist" label={props.label()} style={[DOTS, props.style()]} on:keydown={|e| keys(e)}>
                {repeat(dots(), |i| *i, one.clone())}
            </box>
        }
    }
}
const DOTS: Style = css! { display: flex; justify-content: center; };
const DOT_HIT: Style = css! { width: 16px; height: 16px; border-radius: 8px; cursor: default; };
const DOT: Style =
    css! { width: 7px; height: 7px; border-radius: 4px; background: $text-3; transition: background 180ms ease; };

/// The places of the app in a capsule of glass, with a badge on those that have a count.
#[derive(Default)]
pub struct TabBar;

fn tab(
    props: Props<NavigationProps>,
    refs: Rc<RefCell<HashMap<usize, ElementRef>>>,
    i: usize,
    place: Place,
) -> Template {
    let look = &looks::TAB_BAR;
    let is_on = {
        let props = props.clone();
        move || props.bind().get() == i
    };
    let (on_item, on_icon, on_text, home) = (is_on.clone(), is_on.clone(), is_on.clone(), is_on.clone());
    let reference = refs.borrow_mut().entry(i).or_default().clone();
    let choose = {
        let (props, reference) = (props.clone(), reference.clone());
        move || {
            props.bind().set(i);
            reactive::flush();
            reference.focus();
            props.on_change().call(i);
        }
    };
    let name = match place.count {
        Some(count) => format!("{}, {count}", place.label),
        None => place.label.clone(),
    };
    let count = place.count;
    template! {
        <button
            ref={reference.clone()} checked={is_on()} focusable={home()} label={name.clone()}
            style={[look.item.clone(), RELATIVE, if on_item() { look.item_on.clone() } else { Style::NONE }]}
            on:click={|_| choose()}
        >
            <icon src={place.icon.clone()} style={[look.icon.clone(), if on_icon() { look.icon_on.clone() } else { Style::NONE }]} />
            <text style={[look.text.clone(), if on_text() { look.text_on.clone() } else { Style::NONE }]}>{place.label.clone()}</text>
            {count.map(|count| template! { <box style={BADGE}><text style={BADGE_TEXT}>{count}</text></box> })}
        </button>
    }
}
const RELATIVE: Style = css! { position: relative; };
const BADGE: Style = css! {
    display: flex; justify-content: center; align-items: center; position: absolute; top: 3px; right: 16px; min-width: 16px;
    height: 16px; padding: 0 4px; border-radius: 8px; background: $danger;
};
const BADGE_TEXT: Style = css! { font-family: $sans; font-size: 10px; font-weight: 700; color: $on-accent; };

#[view]
impl View for TabBar {
    type Props = NavigationProps;
    fn render(&self, props: Props<NavigationProps>) -> Template {
        let refs: Rc<RefCell<HashMap<usize, ElementRef>>> = Rc::default();
        let keys = {
            let (props, refs) = (props.clone(), refs.clone());
            move |event: &Event| {
                let Some(last) = props.places().len().checked_sub(1) else { return };
                let now = props.bind().get();
                let to = match &*event.key.key {
                    "ArrowRight" | "ArrowDown" => (now + 1) % (last + 1),
                    "ArrowLeft" | "ArrowUp" => (now + last) % (last + 1),
                    "Home" => 0,
                    "End" => last,
                    _ => return,
                };
                event.prevent_default();
                props.bind().set(to);
                reactive::flush();
                if let Some(tab) = refs.borrow().get(&to) {
                    tab.focus();
                }
                props.on_change().call(to);
            }
        };
        let places = {
            let props = props.clone();
            move || props.places().into_iter().enumerate().collect::<Vec<_>>()
        };
        let one = {
            let (props, refs) = (props.clone(), refs.clone());
            move |(i, place): (usize, Place)| tab(props.clone(), refs.clone(), i, place)
        };
        template! {
            <box role="navigation" label={props.label()} style={[looks::TAB_BAR.group.clone(), props.style()]} on:keydown={|e| keys(e)}>
                {repeat(places(), |p| (p.0, p.1.label.clone(), p.1.count), one.clone())}
            </box>
        }
    }
}
