//! Where to go: the NavigationView and its display modes, the trail of a BreadcrumbBar, the tabs of
//! documents and of a page, the title bar, and the SplitView.

use std::{cell::RefCell, time::Duration};

use earkeep_framework::{lifecycle::clock, prelude::*, reactive, style::Str};
use earkeep_framework_kit::{Entry, Place, context_menu::flyout_menu};

use crate::{looks::MENU, theme::token};

const MENU_ICON: &str = "M4 7h16M4 12h16M4 17h16";
const BACK: &str = "M20 12H5M11 6l-6 6 6 6";
const GEAR: &str = "M12 8.5a3.5 3.5 0 1 0 0 7a3.5 3.5 0 1 0 0-7M12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.1 2.1M16.3 16.3l2.1 2.1M18.4 5.6l-2.1 2.1M7.7 16.3l-2.1 2.1";

#[derive(Default)]
struct Refs(RefCell<Vec<ElementRef>>);
impl Refs {
    fn get(&self, i: usize) -> ElementRef {
        let mut all = self.0.borrow_mut();
        while all.len() <= i {
            all.push(ElementRef::default());
        }
        all[i].clone()
    }
}

/// How the places of a [`NavigationView`] are shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PaneMode {
    /// By its width: minimal under 641, compact under 1008, else left.
    #[default]
    Auto,
    /// A pane of 320 with icons and names.
    Left,
    /// A strip of 48 with icons. The pane opens over the content.
    LeftCompact,
    /// Only the button that opens the pane.
    LeftMinimal,
    /// In a row above the content.
    Top,
}

impl PaneMode {
    /// `CompactModeThresholdWidth` and `ExpandedModeThresholdWidth`.
    fn at(self, width: f32) -> Self {
        match self {
            PaneMode::Auto if width < 641.0 => PaneMode::LeftMinimal,
            PaneMode::Auto if width < 1008.0 => PaneMode::LeftCompact,
            PaneMode::Auto => PaneMode::Left,
            mode => mode,
        }
    }
}

#[derive(Props)]
pub struct NavigationViewProps {
    pub label: Str,
    pub places: Vec<Place>,
    /// Places under one of `places`, each with the index of that one. `bind` counts them after
    /// `places`: the first of them is `places.len()`.
    #[prop(default)]
    pub nested: Vec<(usize, Place)>,
    /// Which of `places` show what is under them.
    #[prop(default)]
    pub expanded: Value<Vec<usize>>,
    pub bind: Value<usize>,
    #[prop(default)]
    pub mode: PaneMode,
    /// Above the content.
    #[prop(default = "".into())]
    pub header: Str,
    /// Whether the pane shows its names. In the compact and minimal modes it opens over the content.
    #[prop(default = Value::new(true))]
    pub open: Value<bool>,
    /// Given, there is a Settings item at the bottom.
    #[prop(default)]
    pub on_settings: Callback,
    /// Given, there is a back button at the top.
    #[prop(default)]
    pub on_back: Callback,
    /// The content of the chosen place.
    #[prop(default)]
    pub children: Children,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// NavigationView: the main places of an app, beside or above their content.
#[derive(Default)]
pub struct NavigationView;

#[view]
impl View for NavigationView {
    type Props = NavigationViewProps;
    fn render(&self, props: Props<NavigationViewProps>) -> Template {
        let width = Value::new(1008.0f32);
        let mode = {
            let (props, width) = (props.clone(), width.clone());
            move || props.mode().at(width.get())
        };
        // Over the content, so closed until asked for.
        let over = Value::new(false);
        let shown = {
            let (props, mode, over) = (props.clone(), mode.clone(), over.clone());
            move || match mode() {
                PaneMode::LeftCompact | PaneMode::LeftMinimal => over.get(),
                _ => props.open().get(),
            }
        };
        // While the pane narrows: until then it keeps its names and, over the content, its ground.
        let closes = Value::new(false);
        let turn = Rc::new(std::cell::Cell::new(0u32));
        let show = {
            let (props, mode, shown, over, closes) =
                (props.clone(), mode.clone(), shown.clone(), over.clone(), closes.clone());
            move |open: bool| {
                if shown() == open {
                    return;
                }
                closes.set(!open);
                if matches!(mode(), PaneMode::LeftCompact | PaneMode::LeftMinimal) {
                    over.set(open);
                } else {
                    props.open().set(open);
                }
                let now = turn.get() + 1;
                turn.set(now);
                let (closes, turn) = (closes.clone(), turn.clone());
                clock::after(PANE_CLOSES, move || {
                    if turn.get() == now {
                        closes.set(false);
                    }
                });
            }
        };
        let toggle = {
            let (shown, show) = (shown.clone(), show.clone());
            move || show(!shown())
        };
        // A click on a place closes only a pane that is over the content.
        let put_away = {
            let (over, show) = (over.clone(), show);
            move || {
                if over.get() {
                    show(false);
                }
            }
        };
        let named = {
            let (shown, closes) = (shown.clone(), closes.clone());
            move || shown() || closes.get()
        };
        let refs: Rc<Refs> = Rc::default();
        // The places on show, in the order of the screen: what `bind` says for each and how deep it is.
        let rows = {
            let (props, mode, shown) = (props.clone(), mode.clone(), named.clone());
            move || {
                let places = props.places();
                let (count, nested) = (places.len(), props.nested());
                // In the strip and at the top there is no room for what is under a place.
                let is_tree = mode() != PaneMode::Top && shown();
                let open = props.expanded().get();
                let mut rows = Vec::new();
                for (i, place) in places.into_iter().enumerate() {
                    let parent = nested.iter().any(|n| n.0 == i);
                    rows.push((i, 0usize, parent, place));
                    if is_tree && open.contains(&i) {
                        for (k, (_, child)) in nested.iter().enumerate().filter(|(_, n)| n.0 == i) {
                            rows.push((count + k, 1, false, child.clone()));
                        }
                    }
                }
                rows
            }
        };
        let menu = Value::new(None::<usize>);
        // Which place the focus is on.
        let focused = Value::new(reactive::untracked(|| props.bind().get()));
        let keys = {
            let (props, refs, mode, over) = (props.clone(), refs.clone(), mode.clone(), over.clone());
            let put_away = put_away.clone();
            let focused = focused.clone();
            let rows = rows.clone();
            move |event: &Event| {
                let rows = rows();
                let count = rows.len();
                let here = rows.iter().position(|r| r.0 == focused.get()).unwrap_or(0);
                let now = here;
                // Right and Left open and close what is under a place.
                if let Some(&(i, _, true, _)) = rows.get(here).filter(|_| mode() != PaneMode::Top) {
                    let open = props.expanded().get().contains(&i);
                    let key = &*event.key.key;
                    if (key == "ArrowRight" && !open) || (key == "ArrowLeft" && open) {
                        event.prevent_default();
                        return props.expanded().update(|all| toggled(all, i));
                    }
                }
                let (next, back) =
                    if mode() == PaneMode::Top { ("ArrowRight", "ArrowLeft") } else { ("ArrowDown", "ArrowUp") };
                let to = match &*event.key.key {
                    key if key == next => (now + 1) % count.max(1),
                    key if key == back => (now + count - 1) % count.max(1),
                    "Home" => 0,
                    "End" => count.saturating_sub(1),
                    "Escape" if over.get() => {
                        event.prevent_default();
                        return put_away();
                    }
                    _ => return,
                };
                let Some(to) = rows.get(to).map(|r| r.0) else { return };
                event.prevent_default();
                focused.set(to);
                reactive::flush();
                refs.get(to).focus();
            }
        };
        let item = {
            let (props, refs, mode, shown, over) =
                (props.clone(), refs.clone(), mode.clone(), named.clone(), over.clone());
            let (focused, put_away) = (focused.clone(), put_away.clone());
            let menu = menu.clone();
            move |(i, depth, is_parent, place): (usize, usize, bool, Place)| {
                let anchor = refs.get(i);
                let (opened, chevroned) = (props.expanded(), props.expanded());
                let (clicked_focus, clicked_anchor) = (focused.clone(), anchor.clone());
                let (menu, put_away) = (menu.clone(), put_away.clone());
                let (tabbed, focus) = (focused.clone(), focused.clone());
                let is_on = {
                    let props = props.clone();
                    move || props.bind().get() == i
                };
                let is_top = {
                    let mode = mode.clone();
                    move || mode() == PaneMode::Top
                };
                let (checked, styled, marked) = (is_on.clone(), is_on.clone(), is_on);
                let (top, topped) = (is_top.clone(), is_top);
                let (named, over, choose, pane_mode) = (shown.clone(), over.clone(), props.clone(), mode.clone());
                let (chevron_named, chevron_mode, clicked_mode) = (named.clone(), pane_mode.clone(), pane_mode.clone());
                let label = place.label.clone();
                template! {
                    <button
                        ref={anchor.clone()} label={label.clone()} checked={checked()} focusable={tabbed.get() == i}
                        on:focus={|_| focus.set(i)}
                        style={[if top() { TOP_ITEM } else { ITEM }, if styled() { ITEM_ON } else { Style::NONE },
                            if depth > 0 { DEEPER } else { Style::NONE }]}
                        on:click={|_| {
                            // Also one that Tab does not stop at gets the arrows after a click.
                            clicked_focus.set(i);
                            earkeep_framework::reactive::flush();
                            clicked_anchor.focus();
                            choose.bind().set(i);
                            if is_parent {
                                match clicked_mode() {
                                    // Its places drop down in a menu.
                                    PaneMode::Top => menu.set(Some(i)),
                                    PaneMode::LeftCompact | PaneMode::LeftMinimal if !over.get() => {
                                        over.set(true);
                                        opened.update(|all| if !all.contains(&i) { all.push(i) });
                                    }
                                    _ => opened.update(|all| toggled(all, i)),
                                }
                            } else {
                                put_away();
                            }
                        }}
                    >
                        <box style={[if topped() { TOP_PILL } else { PILL }, if marked() { SHOWN } else { Style::NONE }]} />
                        <icon src={place.icon.clone()} style={ICON} />
                        {(named() || pane_mode() == PaneMode::Top).then(|| template! { <text style={TEXT}>{label.clone()}</text> })}
                        {(is_parent && (chevron_named() || chevron_mode() == PaneMode::Top)).then(|| {
                            let (chevroned, pane_mode) = (chevroned.clone(), chevron_mode.clone());
                            template! {
                                <icon
                                    path={if pane_mode() != PaneMode::Top && chevroned.get().contains(&i) { "M6 15l6-6 6 6" } else { "M6 9l6 6 6-6" }}
                                    stroke={1.6} style={[CHEVRON, FAR]}
                                />
                            }
                        })}
                    </button>
                }
            }
        };
        let hamburger = {
            let (mode, toggle, shown) = (mode.clone(), toggle.clone(), shown.clone());
            move || {
                (mode() != PaneMode::Top).then(|| {
                    let (toggle, shown) = (toggle.clone(), shown.clone());
                    template! {
                        <button label={if shown() { "Close navigation" } else { "Open navigation" }} style={BUTTON} on:click={|_| toggle()}>
                            <icon path={MENU_ICON} stroke={1.4} style={ICON} />
                        </button>
                    }
                })
            }
        };
        let back = {
            let props = props.clone();
            move || {
                props.on_back().is_set().then(|| {
                    let props = props.clone();
                    template! {
                        <button label="Back" style={BUTTON} on:click={|_| props.on_back().call(())}>
                            <icon path={BACK} stroke={1.4} style={ICON} />
                        </button>
                    }
                })
            }
        };
        let settings = {
            let (props, mode, shown) = (props.clone(), mode.clone(), named.clone());
            move || {
                let (props, mode, shown, put_away) = (props.clone(), mode.clone(), shown.clone(), put_away.clone());
                template! {
                    {(props.on_settings().is_set() && !(mode() == PaneMode::LeftMinimal && !shown())).then(|| {
                        let (props, mode, shown, put_away) = (props.clone(), mode.clone(), shown.clone(), put_away.clone());
                        let top = mode.clone();
                        template! {
                            <button label="Settings" style={[if top() == PaneMode::Top { TOP_ITEM } else { ITEM }, END]} on:click={|_| {
                                put_away();
                                props.on_settings().call(());
                            }}>
                                <icon path={GEAR} stroke={1.4} style={ICON} />
                                {(shown() || mode() == PaneMode::Top).then(|| template! { <text style={TEXT}>"Settings"</text> })}
                            </button>
                        }
                    })}
                }
            }
        };
        let pane = {
            let (mode, shown, named) = (mode.clone(), shown.clone(), named.clone());
            move || {
                let (mode, shown) = (mode(), shown());
                let width = match (mode, shown) {
                    (PaneMode::Top, _) => TOP,
                    (PaneMode::Left, true) => OPEN,
                    (PaneMode::Left, false) => STRIP,
                    (_, true) => OPEN,
                    (_, false) => STRIP,
                };
                let is_over = matches!(mode, PaneMode::LeftCompact | PaneMode::LeftMinimal);
                [
                    PANE,
                    width,
                    if is_over { APART } else { Style::NONE },
                    if is_over && named() { OVER } else { Style::NONE },
                ]
            }
        };
        let list = {
            let (mode, shown, rows, item) = (mode.clone(), named.clone(), rows.clone(), item.clone());
            move || {
                let visible = !(mode() == PaneMode::LeftMinimal && !shown());
                visible.then(|| {
                    let (rows, item) = (rows.clone(), item.clone());
                    template! { {repeat(rows(), |p| (p.0, p.3.label.clone()), item.clone())} }
                })
            }
        };
        let under = {
            let (props, refs, menu) = (props.clone(), refs.clone(), menu.clone());
            move || {
                let i = menu.get()?;
                let count = props.places().len();
                let entries =
                    props.nested().into_iter().enumerate().filter(|(_, n)| n.0 == i).map(|(k, (_, place))| {
                        let bind = props.bind();
                        Entry::item(place.label.clone(), move || bind.set(count + k))
                    });
                let open = Value::new(true);
                let shut = menu.clone();
                let watched = open.clone();
                let entries: Vec<_> = entries.collect();
                let anchor = refs.get(i);
                let close = move || {
                    if !watched.get() {
                        shut.set(None);
                    }
                };
                let listed = move || flyout_menu(open.clone(), &anchor, "Places".into(), entries.clone(), &MENU);
                Some(template! {
                    {close()}
                    {listed()}
                })
            }
        };
        let (resized, frame) = (width.clone(), ElementRef::default());
        let measured = frame.clone();
        let kept = {
            let mode = mode.clone();
            // The room of the strip: a pane that comes over the content does not move it.
            move || {
                matches!(mode(), PaneMode::LeftCompact | PaneMode::LeftMinimal)
                    .then(|| template! { <box style={STRIP} /> })
            }
        };
        let framed = {
            let mode = mode.clone();
            move || if mode() == PaneMode::Top { COLUMN } else { Style::NONE }
        };
        template! {
            <box ref={frame} style={[FRAME, framed(), props.style()]} on:resize={|_| {
                if let Some(bounds) = measured.bounds() {
                    resized.set(bounds.w);
                }
            }}>
                {kept()}
                <box role="navigation" label={props.label()} style={pane()} on:keydown={|e| keys(e)}>
                    {back()}
                    {hamburger()}
                    {list()}
                    {settings()}
                </box>
                {under()}
                <box role="main" style={CONTENT}>
                    {(!props.header().is_empty()).then(|| template! { <text role="heading" style={HEADER}>{props.header()}</text> })}
                    {props.children()}
                </box>
            </box>
        }
    }
}

fn toggled(all: &mut Vec<usize>, i: usize) {
    match all.iter().position(|x| *x == i) {
        Some(found) => {
            all.remove(found);
        }
        None => all.push(i),
    }
}

const DEEPER: Style = css! { padding-left: 44px; };
const FAR: Style = css! { margin-left: auto; };
const FRAME: Style =
    css! { display: flex; position: relative; flex: 1; min-width: 0; min-height: 0; background: $mica; };
const COLUMN: Style = css! { flex-direction: column; };
const PANE: Style = css! {
    display: flex; flex-direction: column; flex-shrink: 0; gap: 4px; padding: 4px; min-height: 0; overflow: hidden;
    transition: width 200ms cubic-bezier(0, 0, 0, 1);
};
/// `OpenPaneLength` and `CompactPaneLength`.
const OPEN: Style = css! { width: 320px; };
const STRIP: Style = css! { width: 48px; flex-shrink: 0; };
const PANE_CLOSES: Duration = Duration::from_millis(200);
const APART: Style = css! { position: absolute; left: 0; top: 0; bottom: 0; z-index: 1; };
const OVER: Style = css! {
    border-right: 1px solid $flyout-edge;
    border-top-right-radius: $radius-panel; border-bottom-right-radius: $radius-panel; background: $acrylic; backdrop-filter: blur(30px) saturate(125%); @media (prefers-reduced-transparency: reduce) { backdrop-filter: none; background: $flyout; }
    box-shadow: 0 8px 16px $shadow;
};
const TOP: Style = css! { flex-direction: row; align-items: center; height: 48px; overflow: hidden; transition: none; };
const BUTTON: Style = css! {
    width: 40px; height: 36px; flex-shrink: 0; border-radius: $radius; cursor: default;
    &:hover { background: $subtle-hover; } &:active { background: $subtle-press; }
    &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -2px; }
};
/// NavigationView_themeresources: items of 36, icons of 16 in a box of 40.
const ITEM: Style = css! {
    position: relative; justify-content: flex-start; flex-shrink: 0; gap: 16px; height: 36px; padding: 0 12px; border-radius: $radius;
    cursor: default; &:hover { background: $subtle-hover; } &:active { background: $subtle-press; }
    &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -2px; }
};
const TOP_ITEM: Style = css! {
    position: relative; flex-shrink: 0; gap: 8px; height: 36px; padding: 0 12px; border-radius: $radius; cursor: default;
    &:hover { background: $subtle-hover; } &:active { background: $subtle-press; }
    &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -2px; }
};
const ITEM_ON: Style = css! { background: $subtle-hover; };
const END: Style = css! { margin-top: auto; margin-left: 0; };
const PILL: Style = css! { position: absolute; left: 0; top: 10px; width: 3px; height: 16px; border-radius: 2px; background: $accent; opacity: 0;
transform: scale(1, 0); transition: transform 167ms cubic-bezier(0, 0, 0, 1), opacity 83ms linear; };
const TOP_PILL: Style = css! {
    position: absolute; left: 50%; bottom: 0; width: 16px; height: 3px; margin-left: -8px; border-radius: 2px; background: $accent; opacity: 0;
    transform: scale(0, 1); transition: transform 167ms cubic-bezier(0, 0, 0, 1), opacity 83ms linear;
};
const SHOWN: Style = css! { opacity: 1; transform: scale(1, 1); };
const ICON: Style = css! { width: 16px; height: 16px; flex-shrink: 0; color: $ink; };
const TEXT: Style =
    css! { font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; white-space: nowrap; };
/// The content lies on a layer with a rounded corner, over Mica.
const CONTENT: Style = css! {
    display: flex; flex-direction: column; flex: 1; gap: 12px; min-width: 0; min-height: 0; padding: 0 24px 24px; overflow-y: auto;
    border-top: 1px solid $card-edge; border-left: 1px solid $card-edge; border-top-left-radius: $radius-panel; background: $layer-fill;
};
const HEADER: Style = css! { padding-top: 24px; font-family: $sans-display; font-size: $heading-size; line-height: 36px; font-weight: 600; color: $ink; };

#[derive(Props)]
pub struct BreadcrumbProps {
    pub label: Str,
    /// From the top of the hierarchy to here.
    pub crumbs: Vec<String>,
    /// How many show before the first ones go behind a button with three dots.
    #[prop(default = 6)]
    pub max: usize,
    #[prop(default)]
    pub on_choose: Callback<usize>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// BreadcrumbBar: the way from the top to where you are.
#[derive(Default)]
pub struct BreadcrumbBar;

#[view]
impl View for BreadcrumbBar {
    type Props = BreadcrumbProps;
    fn render(&self, props: Props<BreadcrumbProps>) -> Template {
        let (open, anchor) = (Value::new(false), ElementRef::default());
        let hidden = {
            let props = props.clone();
            move || props.crumbs().len().saturating_sub(props.max().max(1))
        };
        let menu = {
            let (props, open, anchor, hidden) = (props.clone(), open.clone(), anchor.clone(), hidden.clone());
            move || {
                let entries = props.crumbs().into_iter().take(hidden()).enumerate().map(|(i, crumb)| {
                    let choose = props.on_choose();
                    Entry::item(crumb, move || choose.call(i))
                });
                flyout_menu(open.clone(), &anchor, "Hidden places".into(), entries.collect(), &MENU)
            }
        };
        let shown = {
            let (props, hidden) = (props.clone(), hidden.clone());
            move || {
                let count = props.crumbs().len();
                props
                    .crumbs()
                    .into_iter()
                    .enumerate()
                    .skip(hidden())
                    .map(|(i, c)| (i, c, i + 1 == count))
                    .collect::<Vec<_>>()
            }
        };
        let one = {
            let props = props.clone();
            move |(i, crumb, is_last): (usize, String, bool)| {
                let props = props.clone();
                template! {
                    <button
                        label={crumb.clone()} checked={is_last} style={CRUMB}
                        on:click={|_| props.on_choose().call(i)}
                    >
                        <text style={if is_last { HERE } else { THERE }}>{crumb.clone()}</text>
                    </button>
                    {(!is_last).then(|| template! { <icon path="M9 6l6 6-6 6" stroke={1.6} style={CHEVRON} /> })}
                }
            }
        };
        template! {
            <box role="navigation" label={props.label()} style={[CRUMBS, props.style()]}>
                {(hidden() > 0).then(|| {
                    let (open, anchor) = (open.clone(), anchor.clone());
                    template! {
                        <button ref={anchor.clone()} label="More places" style={CRUMB} on:click={|_| open.set(true)}>
                            <icon path="M5 12h.01M12 12h.01M19 12h.01" stroke={2.4} style={ICON} />
                        </button>
                        <icon path="M9 6l6 6-6 6" stroke={1.6} style={CHEVRON} />
                    }
                })}
                {repeat(shown(), |c| c.clone(), one.clone())}
                {open.get().then(&menu)}
            </box>
        }
    }
}
const CRUMBS: Style = css! { display: flex; align-items: center; gap: 2px; min-width: 0; };
const CRUMB: Style = css! {
    min-width: 24px; height: 24px; padding: 0 3px; border-radius: $radius; cursor: default; &:hover { background: $subtle-hover; }
    &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -2px; }
};
const THERE: Style = css! { font-family: $sans; font-size: $text-size; color: $text-2; white-space: nowrap; };
const HERE: Style =
    css! { font-family: $sans; font-size: $text-size; font-weight: 600; color: $ink; white-space: nowrap; };
const CHEVRON: Style = css! { width: 12px; height: 12px; color: $text-2; };

#[derive(Props)]
pub struct SelectorBarProps {
    pub label: Str,
    pub items: Vec<Place>,
    pub bind: Value<usize>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// SelectorBar: a few views of one thing, with an icon and a name each.
#[derive(Default)]
pub struct SelectorBar;

#[view]
impl View for SelectorBar {
    type Props = SelectorBarProps;
    fn render(&self, props: Props<SelectorBarProps>) -> Template {
        let refs: Rc<Refs> = Rc::default();
        let keys = {
            let (props, refs) = (props.clone(), refs.clone());
            move |event: &Event| {
                let (now, count) = (props.bind().get(), props.items().len().max(1));
                let to = match &*event.key.key {
                    "ArrowRight" => (now + 1) % count,
                    "ArrowLeft" => (now + count - 1) % count,
                    "Home" => 0,
                    "End" => count - 1,
                    _ => return,
                };
                event.prevent_default();
                props.bind().set(to);
                reactive::flush();
                refs.get(to).focus();
            }
        };
        let items = {
            let props = props.clone();
            move || props.items().into_iter().enumerate().collect::<Vec<_>>()
        };
        let one = {
            let (props, refs) = (props.clone(), refs.clone());
            move |(i, item): (usize, Place)| {
                let is_on = {
                    let props = props.clone();
                    move || props.bind().get() == i
                };
                let (checked, tab, texted, marked) = (is_on.clone(), is_on.clone(), is_on.clone(), is_on);
                let props = props.clone();
                template! {
                    <button
                        ref={refs.get(i)} role="tab" label={item.label.clone()} checked={checked()} focusable={tab()}
                        style={SELECTOR} on:click={|_| props.bind().set(i)}
                    >
                        <icon src={item.icon.clone()} style={ICON} />
                        <text style={[TEXT, if texted() { STRONG } else { Style::NONE }]}>{item.label.clone()}</text>
                        <box style={[TOP_PILL, if marked() { SHOWN } else { Style::NONE }]} />
                    </button>
                }
            }
        };
        template! {
            <box role="tablist" label={props.label()} style={[SELECTORS, props.style()]} on:keydown={|e| keys(e)}>
                {repeat(items(), |i| (i.0, i.1.label.clone()), one.clone())}
            </box>
        }
    }
}
const SELECTORS: Style = css! { display: flex; gap: 4px; padding: 4px 0; };
/// SelectorBar_themeresources: padding 12,10,12,7 and a pill 3 high.
const SELECTOR: Style = css! {
    position: relative; gap: 8px; height: 40px; padding: 0 12px; border-radius: $radius; cursor: default;
    &:hover { background: $subtle-hover; }
    &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -2px; }
};
const STRONG: Style = css! { font-weight: 600; };

#[derive(Props)]
pub struct TabViewProps {
    pub label: Str,
    /// The names of the tabs.
    pub tabs: Value<Vec<String>>,
    pub bind: Value<usize>,
    /// Whether a tab can be dragged to another place, or moved with Alt+Shift and the arrows.
    #[prop(default = true)]
    pub can_reorder: bool,
    /// Called with the tab that was closed, already gone from `tabs`.
    #[prop(default)]
    pub on_close: Callback<String>,
    /// Given, there is a button that adds one.
    #[prop(default)]
    pub on_add: Callback,
    /// What the chosen tab holds.
    #[prop(default)]
    pub children: Children,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// TabView: documents in tabs that close and are added. Ctrl+Tab goes to the next, Ctrl+F4 and
/// Ctrl+W close, Ctrl+T adds.
#[derive(Default)]
pub struct TabView;

#[view]
impl View for TabView {
    type Props = TabViewProps;
    fn render(&self, props: Props<TabViewProps>) -> Template {
        let refs: Rc<Refs> = Rc::default();
        let choose = {
            let (props, refs) = (props.clone(), refs.clone());
            move |to: usize| {
                props.bind().set(to);
                reactive::flush();
                refs.get(to).focus();
            }
        };
        let close = {
            let (props, choose) = (props.clone(), choose.clone());
            move |i: usize| {
                let Some(name) = props.tabs().with(|t| t.get(i).cloned()) else { return };
                let now = props.bind().get();
                props.tabs().update(|t| {
                    t.remove(i);
                });
                let count = props.tabs().with(Vec::len);
                let to = if now > i { now - 1 } else { now.min(count.saturating_sub(1)) };
                reactive::flush();
                choose(to);
                props.on_close().call(name);
            }
        };
        let reorder = {
            let (props, choose) = (props.clone(), choose.clone());
            move |from: usize, to: usize| {
                let count = props.tabs().with(Vec::len);
                if from == to || from >= count || to >= count {
                    return;
                }
                props.tabs().update(|t| {
                    let tab = t.remove(from);
                    t.insert(to, tab);
                });
                reactive::flush();
                choose(to);
            }
        };
        // The tab that is dragged and where from, and the one that it is over.
        let dragged: Rc<std::cell::Cell<Option<(usize, earkeep_framework::scene::Point)>>> = Rc::default();
        let over = Value::new(None::<(usize, usize)>);
        let keys = {
            let (props, choose, close, reorder) = (props.clone(), choose.clone(), close.clone(), reorder.clone());
            move |event: &Event| {
                let (now, count) = (props.bind().get(), props.tabs().with(Vec::len).max(1));
                let ctrl = event.modifiers.ctrl;
                if props.can_reorder() && event.modifiers.alt && event.modifiers.shift {
                    let to = match &*event.key.key {
                        "ArrowLeft" => now.saturating_sub(1),
                        "ArrowRight" => (now + 1).min(count - 1),
                        _ => return,
                    };
                    event.prevent_default();
                    return reorder(now, to);
                }
                match &*event.key.key {
                    "Tab" if ctrl && event.modifiers.shift => choose((now + count - 1) % count),
                    "Tab" if ctrl => choose((now + 1) % count),
                    "F4" | "w" if ctrl => close(now),
                    "t" if ctrl && props.on_add().is_set() => props.on_add().call(()),
                    "Delete" => close(now),
                    "ArrowRight" => choose((now + 1) % count),
                    "ArrowLeft" => choose((now + count - 1) % count),
                    "Home" => choose(0),
                    "End" => choose(count - 1),
                    _ => return,
                }
                event.prevent_default();
            }
        };
        let tabs = {
            let props = props.clone();
            move || props.tabs().get().into_iter().enumerate().collect::<Vec<_>>()
        };
        let one = {
            let (props, refs, close) = (props.clone(), refs.clone(), close.clone());
            move |(i, name): (usize, String)| {
                let is_on = {
                    let props = props.clone();
                    move || props.bind().get() == i
                };
                let (checked, tab, styled, texted) = (is_on.clone(), is_on.clone(), is_on.clone(), is_on);
                let press = {
                    let (props, dragged) = (props.clone(), dragged.clone());
                    move |event: &Event| {
                        if props.can_reorder() {
                            event.capture_pointer();
                            dragged.set(Some((i, event.position)));
                        }
                    }
                };
                let drag = {
                    let (props, dragged, over, refs) = (props.clone(), dragged.clone(), over.clone(), refs.clone());
                    move |event: &Event| {
                        let Some((from, start)) = dragged.get() else { return };
                        if (event.position.x - start.x).abs() < 4.0 {
                            return;
                        }
                        let x = event.position.x;
                        let under = (0..props.tabs().with(Vec::len))
                            .find(|i| refs.get(*i).bounds().is_some_and(|r| x >= r.x && x < r.right() + 32.0));
                        if let Some(under) = under {
                            over.set(Some((from, under)));
                        }
                    }
                };
                let release = {
                    let (dragged, over, reorder) = (dragged.clone(), over.clone(), reorder.clone());
                    move |_: &Event| {
                        dragged.set(None);
                        if let Some((from, to)) = over.get() {
                            over.set(None);
                            reorder(from, to);
                        }
                    }
                };
                let target = over.clone();
                let mark = move || match target.get() {
                    Some((from, to)) if to == i && from != to => {
                        if from < to {
                            AFTER
                        } else {
                            BEFORE
                        }
                    }
                    _ => Style::NONE,
                };
                let (props, close) = (props.clone(), close.clone());
                template! {
                    <box style={[TAB, if styled() { TAB_ON } else { Style::NONE }, mark()]}>
                        <button
                            ref={refs.get(i)} role="tab" label={name.clone()} checked={checked()} focusable={tab()}
                            style={TAB_NAME} on:click={|_| props.bind().set(i)}
                            on:pointerdown={|e| press(e)} on:pointermove={|e| drag(e)} on:pointerup={|e| release(e)}
                        >
                            <text style={[SMALL_TEXT, if texted() { STRONG } else { Style::NONE }]}>{name.clone()}</text>
                        </button>
                        <button label={format!("Close {name}")} focusable={false} style={TAB_CLOSE} on:click={|_| close(i)}>
                            <icon path="M6 6l12 12M18 6L6 18" stroke={1.6} style={SMALL_ICON} />
                        </button>
                    </box>
                }
            }
        };
        let add = {
            let props = props.clone();
            move || {
                props.on_add().is_set().then(|| {
                    let props = props.clone();
                    template! {
                        <button label="New tab" style={ADD} on:click={|_| props.on_add().call(())}>
                            <icon path="M12 5v14M5 12h14" stroke={1.6} style={SMALL_ICON} />
                        </button>
                    }
                })
            }
        };
        template! {
            <box style={[TABVIEW, props.style()]} on:keydown={|e| keys(e)}>
                <box style={STRIP_OF_TABS}>
                    <box role="tablist" label={props.label()} style={TABS}>
                        {repeat(tabs(), |t| t.clone(), one.clone())}
                    </box>
                    {add()}
                </box>
                <box role="tabpanel" label={props.tabs().with(|t| t.get(props.bind().get()).cloned()).unwrap_or_default()} style={PANEL}>
                    {props.children()}
                </box>
            </box>
        }
    }
}
const TABVIEW: Style = css! { display: flex; flex-direction: column; min-width: 0; min-height: 0; };
const STRIP_OF_TABS: Style =
    css! { display: flex; align-items: flex-end; gap: 4px; padding: 8px 8px 0; background: $mica-alt; };
const TABS: Style = css! { display: flex; align-items: flex-end; min-width: 0; overflow: hidden; };
/// TabView_themeresources: 32 high, 100 to 240 wide.
const TAB: Style = css! {
    display: flex; align-items: center; min-width: 100px; max-width: 240px; height: 32px; padding: 0 4px 0 0;
    border-top-left-radius: $radius-panel; border-top-right-radius: $radius-panel; &:hover { background: $subtle-hover; }
};
const BEFORE: Style = css! { box-shadow: inset 2px 0 0 $accent; };
const AFTER: Style = css! { box-shadow: inset -2px 0 0 $accent; };
const TAB_ON: Style = css! { background: $flyout; &:hover { background: $flyout; } };
const TAB_NAME: Style = css! {
    flex: 1; min-width: 0; justify-content: flex-start; height: 28px; padding: 0 8px; border-radius: $radius; cursor: default;
    &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -2px; }
};
const TAB_CLOSE: Style = css! { width: 32px; height: 24px; flex-shrink: 0; border-radius: $radius; cursor: default; &:hover { background: $subtle-hover; } };
const ADD: Style = css! {
    width: 32px; height: 24px; margin-bottom: 4px; border-radius: $radius; cursor: default; &:hover { background: $subtle-hover; }
    &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -2px; }
};
const SMALL_TEXT: Style = css! { font-family: $sans; font-size: $text-small; color: $ink; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; };
const SMALL_ICON: Style = css! { width: 12px; height: 12px; color: $text-2; };
const PANEL: Style =
    css! { display: flex; flex-direction: column; flex: 1; min-height: 80px; padding: 16px; background: $flyout; };

#[derive(Props)]
pub struct TitleBarProps {
    pub title: Str,
    #[prop(default = "".into())]
    pub subtitle: Str,
    #[prop(default)]
    pub icon: Option<Picture>,
    #[prop(default)]
    pub on_back: Callback,
    #[prop(default)]
    pub on_toggle_pane: Callback,
    /// In the middle, such as a search box. With it the bar is 48 high instead of 32.
    #[prop(default)]
    pub children: Children,
    /// At the end, before the buttons of the window.
    #[prop(default)]
    pub footer: Children,
    #[prop(default)]
    pub tall: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// TitleBar, for a window opened `without_titlebar()`: it leaves room for the buttons of the window
/// and moves it when dragged.
#[derive(Default)]
pub struct TitleBar;

#[view]
impl View for TitleBar {
    type Props = TitleBarProps;
    fn render(&self, props: Props<TitleBarProps>) -> Template {
        template! {
            <box style={[BAR, if props.tall() { TALL_BAR } else { Style::NONE }, props.style()]}>
                {props.on_back().is_set().then(|| template! {
                    <button label="Back" style={BUTTON} on:click={|_| props.on_back().call(())}>
                        <icon path={BACK} stroke={1.4} style={ICON} />
                    </button>
                })}
                {props.on_toggle_pane().is_set().then(|| template! {
                    <button label="Toggle navigation" style={BUTTON} on:click={|_| props.on_toggle_pane().call(())}>
                        <icon path={MENU_ICON} stroke={1.4} style={ICON} />
                    </button>
                })}
                {props.icon().map(|icon| template! { <icon src={icon.clone()} style={APP_ICON} /> })}
                <text style={NAME}>{props.title()}</text>
                {(!props.subtitle().is_empty()).then(|| template! { <text style={SUBTITLE}>{props.subtitle()}</text> })}
                <box style={MIDDLE}>{props.children()}</box>
                {props.footer()}
            </box>
        }
    }
}
/// TitleBar_themeresources: 32, or 48 with content.
const BAR: Style = css! {
    display: flex; align-items: center; flex-shrink: 0; gap: 8px; height: 32px; app-region: drag;
    padding-left: max(16px, env(titlebar-inset-left)); padding-right: max(8px, env(titlebar-inset-right));
};
const TALL_BAR: Style = css! { height: 48px; };
const APP_ICON: Style = css! { width: 16px; height: 16px; flex-shrink: 0; color: $ink; };
const NAME: Style = css! { font-family: $sans; font-size: $text-small; color: $ink; white-space: nowrap; };
const SUBTITLE: Style = css! { font-family: $sans; font-size: $text-small; color: $text-2; white-space: nowrap; };
const MIDDLE: Style = css! { display: flex; flex: 1; justify-content: center; min-width: 48px; };

/// How the pane of a [`SplitView`] takes part.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SplitViewMode {
    /// Over the content while open; a click beside it closes it.
    #[default]
    Overlay,
    /// Beside the content while open.
    Inline,
    /// A strip while closed, over the content while open.
    CompactOverlay,
    /// A strip while closed, beside the content while open.
    CompactInline,
}

#[derive(Props)]
pub struct SplitViewProps {
    /// Names the pane.
    pub label: Str,
    pub open: Value<bool>,
    #[prop(default)]
    pub mode: SplitViewMode,
    #[prop(default = 320.0)]
    pub length: f32,
    #[prop(default = 48.0)]
    pub compact: f32,
    /// The pane is at the right.
    #[prop(default)]
    pub right: bool,
    #[prop(default)]
    pub pane: Children,
    #[prop(default)]
    pub children: Children,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// SplitView: a pane and content, with the pane opening over or beside it.
#[derive(Default)]
pub struct SplitView;

#[view]
impl View for SplitView {
    type Props = SplitViewProps;
    fn render(&self, props: Props<SplitViewProps>) -> Template {
        use SplitViewMode::*;
        let look = {
            let props = props.clone();
            move || {
                let (open, mode) = (props.open().get(), props.mode());
                let compact = matches!(mode, CompactOverlay | CompactInline);
                let over = open && matches!(mode, Overlay | CompactOverlay);
                let width = if open {
                    props.length()
                } else if compact {
                    props.compact()
                } else {
                    0.0
                };
                let side = match (over, props.right()) {
                    (false, _) => Style::NONE,
                    (true, false) => PANE_LEFT,
                    (true, true) => PANE_RIGHT,
                };
                [SPLIT_PANE, side, css! { width: {width}px; }, if compact { Style::NONE } else { FROM_NOTHING }]
            }
        };
        let spacer = {
            let props = props.clone();
            move || {
                (props.open().get() && props.mode() == CompactOverlay).then(|| {
                    let width = props.compact();
                    template! { <box style={[NO_SHRINK, css! { width: {width}px; }]} /> }
                })
            }
        };
        let shut = {
            let props = props.clone();
            move || {
                if props.open().get() && matches!(props.mode(), Overlay | CompactOverlay) {
                    props.open().set(false);
                }
            }
        };
        let (pressed, keyed) = (shut.clone(), shut);
        let order = {
            let props = props.clone();
            move || if props.right() { REVERSED } else { Style::NONE }
        };
        let (area, shown) = (props.clone(), props.clone());
        template! {
            <box style={[SPLIT_VIEW, order(), props.style()]} on:keydown={|e| {
                if &*e.key.key == "Escape" && area.open().get() {
                    e.prevent_default();
                    keyed();
                }
            }}>
                {spacer()}
                {(shown.open().get() || matches!(shown.mode(), CompactOverlay | CompactInline)).then(|| {
                    let props = shown.clone();
                    let look = look.clone();
                    let whole = {
                        let props = props.clone();
                        // The pane uncovers its content, which is not to break its lines anew all the way.
                        move || match props.mode() {
                            Overlay | Inline => css! { width: {props.length()}px; },
                            CompactOverlay | CompactInline => Style::NONE,
                        }
                    };
                    template! { <box role="group" label={props.label()} style={look()}><box style={[PANE_CONTENT, whole()]}>{props.pane()}</box></box> }
                })}
                <box style={SPLIT_CONTENT} on:pointerdown={|_| pressed()}>{props.children()}</box>
            </box>
        }
    }
}
const SPLIT_VIEW: Style = css! { display: flex; position: relative; min-width: 0; min-height: 0; overflow: hidden; };
const REVERSED: Style = css! { flex-direction: row-reverse; };
const SPLIT_PANE: Style = css! {
    display: flex; flex-direction: column; flex-shrink: 0; min-height: 0; overflow: hidden; background: $mica;
    transition: width 200ms cubic-bezier(0, 0, 0, 1);
};
const PANE_CONTENT: Style = css! { display: flex; flex-direction: column; flex: 1; min-height: 0; };
/// A pane without a strip is not there while it is closed.
const FROM_NOTHING: Style = css! { @starting { width: 0; } @leaving { width: 0; } };
const PANE_LEFT: Style = css! { position: absolute; left: 0; top: 0; bottom: 0; z-index: 1; border-right: 1px solid $flyout-edge; background: $acrylic; backdrop-filter: blur(30px) saturate(125%); @media (prefers-reduced-transparency: reduce) { backdrop-filter: none; background: $flyout; } box-shadow: 0 8px 16px $shadow; };
const PANE_RIGHT: Style = css! { position: absolute; right: 0; top: 0; bottom: 0; z-index: 1; border-left: 1px solid $flyout-edge; background: $acrylic; backdrop-filter: blur(30px) saturate(125%); @media (prefers-reduced-transparency: reduce) { backdrop-filter: none; background: $flyout; } box-shadow: 0 8px 16px $shadow; };
const NO_SHRINK: Style = css! { flex-shrink: 0; };
const SPLIT_CONTENT: Style = css! { display: flex; flex-direction: column; flex: 1; min-width: 0; min-height: 0; };

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mode_follows_the_width() {
        assert_eq!(PaneMode::Auto.at(640.0), PaneMode::LeftMinimal);
        assert_eq!(PaneMode::Auto.at(641.0), PaneMode::LeftCompact);
        assert_eq!(PaneMode::Auto.at(1008.0), PaneMode::Left);
        assert_eq!(PaneMode::Top.at(100.0), PaneMode::Top);
    }
}
