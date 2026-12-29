//! Navigation rail, bar and drawer, app bars, toolbars, search, sheets and the carousel.

use earkeep_framework::{prelude::*, reactive, style::Str, view::handler};
use earkeep_framework_kit::drawer::{self, DrawerProps, Side};

use crate::{IconButton, buttons::when, looks, macros::component, style::paths, theme::token};

#[derive(Props)]
pub struct NavigationDrawerProps {
    pub label: Str,
    pub open: Value<bool>,
    /// Beside the content and always there, instead of over it.
    #[prop(default)]
    pub standard: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
    #[prop(default)]
    pub children: Children,
}

component! {
    /// The navigation drawer, from the start side: the expanded rail of Material 3 Expressive.
    /// Put a [`NavigationList`](crate::NavigationList) in it.
    NavigationDrawer(NavigationDrawerProps) => |props| {
        template! { {drawer_of(&props)} }
    };
}

fn drawer_of(props: &Props<NavigationDrawerProps>) -> Template {
    let props = props.clone();
    template! {
        <Drawer label={props.label()} open={props.open()} standard={props.standard()} style={props.style()}>{props.children()}</Drawer>
    }
}

component! {
    /// A panel from a side or from below, which the drawers and sheets are.
    Drawer(DrawerProps) => |props| drawer::drawer(props, &looks::DRAWER);
}

#[derive(Props)]
pub struct SheetOfProps {
    pub title: Str,
    pub open: Value<bool>,
    /// Beside the content, instead of over it.
    #[prop(default)]
    pub standard: bool,
    /// A modal bottom sheet opens to half of the window, and its handle pulls it up.
    #[prop(default)]
    pub half: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
    #[prop(default)]
    pub children: Children,
}

const ICON: Style = css! { width: 24px; height: 24px; color: $text-2; };
const HANDLE_AREA: Style = css! {
    flex-shrink: 0; height: 36px; &:hover { background: $state-hover; } &:focus-visible { outline: 3px solid $secondary; outline-offset: -3px; }
};
const HANDLE: Style = css! { width: 32px; height: 4px; border-radius: 2px; background: $text-2; };
const SHEET_BODY: Style = css! { display: flex; flex-direction: column; gap: 8px; padding: 0 24px 24px 24px; };
const SHEET_HEADER: Style =
    css! { display: flex; flex-shrink: 0; align-items: center; gap: 12px; padding: 16px 12px 8px 24px; };
const SHEET_TITLE: Style =
    css! { flex: 1; font-family: $brand; font-size: $title-size; line-height: 28px; color: $text-2; };

/// How far a bottom sheet has to be dragged before it goes somewhere else.
const PULLS: f32 = 56.0;

/// Where the finger took the handle, and where it is now.
#[derive(Clone, Copy, PartialEq)]
struct Drag {
    from: f32,
    by: f32,
}

/// What a bottom sheet remembers. It outlives the handle, whose part of the view can run again.
#[derive(Clone)]
struct Held {
    drag: Value<Option<Drag>>,
    expanded: Value<bool>,
    /// The pointer moved, so what follows is no press.
    dragged: Value<bool>,
}

/// A sheet that opens half way is 90% of the window tall and shows 50% of it.
fn sheet_place(half: bool, expanded: bool, drag: Option<Drag>) -> Style {
    let lowered = if half && !expanded { 100.0 * 40.0 / 90.0 } else { 0.0 };
    let tall = if half {
        css! { height: 90%; }
    } else {
        Style::NONE
    };
    let place = match drag {
        Some(Drag { by, .. }) if by != 0.0 => {
            css! { transform: translate(0px, {lowered}%) translate(0px, {by}px); transition: none; }
        }
        _ if lowered > 0.0 => css! { transform: translate(0px, {lowered}%); },
        _ => Style::NONE,
    };
    place.then(&tall)
}

fn bottom_sheet(props: Props<SheetOfProps>) -> Template {
    let body = props.clone();
    let held = Held { drag: Value::new(None), expanded: Value::new(false), dragged: Value::new(false) };
    let (drag, expanded) = (held.drag.clone(), held.expanded.clone());
    let place = {
        let (props, drag, expanded) = (props.clone(), drag.clone(), expanded.clone());
        move || props.style().then(&sheet_place(props.half() && !props.standard(), expanded.get(), drag.get()))
    };
    template! {
        <Drawer label={props.title()} open={props.open()} side={Side::Bottom} standard={props.standard()} style={place()}>
            {drag_handle(&body, &held)}
            <box style={SHEET_BODY}>{body.children()}</box>
        </Drawer>
    }
}

fn drag_handle(props: &Props<SheetOfProps>, held: &Held) -> Template {
    let Held { drag, expanded, dragged } = held.clone();
    let start = {
        let (drag, dragged, props) = (drag.clone(), dragged.clone(), props.clone());
        move |event: &Event| {
            dragged.set(false);
            if !props.standard() {
                event.capture_pointer();
                drag.set(Some(Drag { from: event.position.y, by: 0.0 }));
            }
        }
    };
    let moved = {
        let (drag, dragged) = (drag.clone(), dragged.clone());
        move |event: &Event| {
            if let Some(Drag { from, .. }) = drag.get() {
                let by = event.position.y - from;
                if by.abs() > 4.0 {
                    dragged.set(true);
                }
                drag.set(Some(Drag { from, by }));
            }
        }
    };
    let dropped = {
        let (drag, expanded, props, close) = (drag.clone(), expanded.clone(), props.clone(), props.open());
        move |_: &Event| {
            let Some(Drag { by, .. }) = drag.get() else { return };
            drag.set(None);
            if by < -PULLS && props.half() {
                expanded.set(true);
            } else if by > PULLS && props.half() && expanded.get() && by < 4.0 * PULLS {
                expanded.set(false);
            } else if by > 2.0 * PULLS || (by > PULLS && props.half()) {
                expanded.set(false);
                close.set(false);
            }
        }
    };
    // A press on the handle does what a drag does, for those who cannot drag.
    let pressed = {
        let (expanded, dragged, props, close) = (expanded.clone(), dragged.clone(), props.clone(), props.open());
        move |_: &Event| {
            if dragged.get() {
                return;
            }
            if props.half() && !props.standard() {
                expanded.set(!expanded.get());
            } else {
                close.set(false);
            }
        }
    };
    let name = {
        let (props, expanded) = (props.clone(), expanded.clone());
        move || match (props.half() && !props.standard(), expanded.get()) {
            (false, _) => "Close the sheet",
            (true, false) => "Show all of the sheet",
            (true, true) => "Show half of the sheet",
        }
    };
    template! {
        <button label={name()} autofocus style={HANDLE_AREA} on:pointerdown={handler(start.clone())}
            on:pointermove={handler(moved.clone())} on:pointerup={handler(dropped.clone())} on:click={handler(pressed.clone())}>
            <box style={HANDLE} />
        </button>
    }
}

fn cross_icon() -> Svg {
    svg!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2'><path d='M18 6 6 18M6 6l12 12'/></svg>"
    )
}

fn side_sheet(props: Props<SheetOfProps>) -> Template {
    let close = props.open();
    let body = props.clone();
    template! {
        <Drawer label={props.title()} open={props.open()} side={Side::End} standard={props.standard()} style={props.style()}>
            <box style={SHEET_HEADER}>
                <text role="heading" style={SHEET_TITLE}>{body.title()}</text>
                <IconButton label="Close" icon={cross_icon()} on:click={|_| close.set(false)} />
            </box>
            <box style={SHEET_BODY}>{body.children()}</box>
        </Drawer>
    }
}

component! {
    /// A sheet from below, with its drag handle. Dragged down it closes, and so does a press on the
    /// handle. With `half` it opens to half of the window, and the handle pulls it up and down.
    BottomSheet(SheetOfProps) => bottom_sheet;
    /// A sheet from the end side, with a title and a cross.
    SideSheet(SheetOfProps) => side_sheet;
}

/// How tall an app bar is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AppBarSize {
    #[default]
    Small,
    /// The medium flexible app bar: the title under the row of buttons.
    Medium,
    Large,
}

#[derive(Props)]
pub struct AppBarProps {
    pub title: Str,
    #[prop(default = "".into())]
    pub subtitle: Str,
    #[prop(default)]
    pub size: AppBarSize,
    /// The title in the middle, for the small one.
    #[prop(default)]
    pub centered: bool,
    /// Content has scrolled under it.
    #[prop(default)]
    pub scrolled: bool,
    /// Before the title, such as a button to go back.
    #[prop(default)]
    pub leading: Children,
    /// At the end.
    #[prop(default)]
    pub actions: Children,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

const APP_BAR: Style = css! { display: flex; flex-direction: column; flex-shrink: 0; background: $surface; transition: background 200ms ease; };
const SCROLLED: Style = css! { background: $surface-container; };
const APP_ROW: Style = css! { display: flex; align-items: center; gap: 4px; height: 64px; padding: 0 4px; };
const APP_TITLES: Style = css! { display: flex; flex-direction: column; flex: 1; min-width: 0; padding: 0 12px; };
const CENTERED: Style = css! { align-items: center; };
const APP_UNDER: Style = css! { display: flex; flex-direction: column; padding: 0 16px 12px 16px; };
const SUBTITLE: Style = css! { font-family: $sans; font-size: $text-small; line-height: 16px; color: $text-2; };
const SUBTITLE_TALL: Style = css! { font-size: $text-size; line-height: 20px; };
const APP_TITLE: [Style; 3] = [
    css! { font-family: $brand; font-size: $title-size; line-height: 28px; color: $ink; white-space: nowrap; },
    css! { font-family: $brand; font-size: 28px; line-height: 36px; color: $ink; },
    css! { font-family: $brand; font-size: 36px; line-height: 44px; color: $ink; },
];

fn app_titles(props: &Props<AppBarProps>) -> Template {
    let (at, props) = (props.size() as usize, props.clone());
    template! {
        <text role="heading" style={APP_TITLE[at].clone()}>{props.title()}</text>
        {(!props.subtitle().is_empty()).then(|| template! {
            <text style={[SUBTITLE, when(at > 0, &SUBTITLE_TALL)]}>{props.subtitle()}</text>
        })}
    }
}

component! {
    /// A top app bar: what this screen is, with its main actions.
    AppBar(AppBarProps) => |props| {
        let small = {
            let props = props.clone();
            move || props.size() == AppBarSize::Small
        };
        let in_row = {
            let (props, small) = (props.clone(), small.clone());
            move || small().then(|| app_titles(&props))
        };
        let below = {
            let (props, small) = (props.clone(), small);
            move || (!small()).then(|| under_row(&props))
        };
        template! {
            <box style={[APP_BAR, when(props.scrolled(), &SCROLLED), props.style()]}>
                <box style={APP_ROW}>
                    {props.leading()}
                    <box style={[APP_TITLES, when(props.centered(), &CENTERED)]}>{in_row()}</box>
                    {props.actions()}
                </box>
                {below()}
            </box>
        }
    };
}

fn under_row(props: &Props<AppBarProps>) -> Template {
    let props = props.clone();
    template! { <box style={APP_UNDER}>{app_titles(&props)}</box> }
}

#[derive(Props)]
pub struct CollapsingAppBarProps {
    pub title: Str,
    #[prop(default = "".into())]
    pub subtitle: Str,
    /// What it is while nothing has scrolled: `Medium` or `Large`.
    #[prop(default = AppBarSize::Large)]
    pub size: AppBarSize,
    #[prop(default)]
    pub leading: Children,
    #[prop(default)]
    pub actions: Children,
    #[prop(default = Style::NONE)]
    pub style: Style,
    /// The page, which scrolls under the bar.
    #[prop(default)]
    pub children: Children,
}

const PAGE: Style = css! { display: flex; flex-direction: column; min-height: 0; };
const UNDER_BAR: Style = css! { flex: 1; min-height: 0; overflow-y: auto; };
/// How far the page scrolls before the bar is small.
const COLLAPSES: f32 = 48.0;

/// The offset is worked out from where the page is now, and from where the wheel takes it.
fn collapsing(props: Props<CollapsingAppBarProps>) -> Template {
    let (offset, area, page) = (Value::new(0.0f32), ElementRef::default(), ElementRef::default());
    let scrolled = {
        let (offset, area, page) = (offset.clone(), area.clone(), page.clone());
        move |event: &Event| {
            let (Some(area), Some(page)) = (area.bounds(), page.bounds()) else { return };
            let most = (page.h - area.h).max(0.0);
            offset.set((area.y - page.y + event.delta.y).clamp(0.0, most));
        }
    };
    let size = {
        let (props, offset) = (props.clone(), offset.clone());
        move || if offset.get() > COLLAPSES { AppBarSize::Small } else { props.size() }
    };
    template! {
        <box style={[PAGE, props.style()]}>
            <AppBar title={props.title()} subtitle={props.subtitle()} size={size()} scrolled={offset.get() > 0.0}
                leading={props.leading()} actions={props.actions()} />
            <box ref={area} style={UNDER_BAR} on:wheel={handler(scrolled.clone())}>
                <box ref={page} style={css! { display: flex; flex-direction: column; flex-shrink: 0; }}>{props.children()}</box>
            </box>
        </box>
    }
}

component! {
    /// A medium or large app bar over a page, which is small once the page has scrolled.
    CollapsingAppBar(CollapsingAppBarProps) => collapsing;
}

#[derive(Props)]
pub struct ToolbarProps {
    pub label: Str,
    /// A pill over the content, instead of a bar across the window.
    #[prop(default)]
    pub floating: bool,
    #[prop(default)]
    pub vertical: bool,
    /// In the primary container colour.
    #[prop(default)]
    pub vibrant: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
    #[prop(default)]
    pub children: Children,
}

const DOCKED: Style = css! {
    display: flex; flex-shrink: 0; align-items: center; justify-content: space-between; gap: 4px; height: 64px; padding: 0 16px;
    background: $surface-container;
};
const FLOATING: Style = css! {
    display: flex; flex-shrink: 0; align-self: center; align-items: center; justify-content: center; gap: 4px; height: 64px;
    padding: 0 8px; border-radius: 32px; background: $surface-container; box-shadow: 0 1px 3px $shadow-strong, 0 4px 8px 3px $shadow;
};
const VERTICAL: Style = css! { flex-direction: column; width: 64px; height: auto; padding: 8px 0; };
const VIBRANT: Style = css! { background: $primary-container; };

component! {
    /// A toolbar: actions for what is on the screen. It replaces the bottom app bar.
    Toolbar(ToolbarProps) => |props| template! {
        <box
            role="toolbar" label={props.label()}
            style={[
                if props.floating() { FLOATING } else { DOCKED }, when(props.vertical(), &VERTICAL),
                when(props.vibrant(), &VIBRANT), props.style(),
            ]}
        >
            {props.children()}
        </box>
    };
}

#[derive(Props)]
pub struct BottomAppBarProps {
    pub label: Str,
    /// Icon buttons at the start.
    #[prop(default)]
    pub children: Children,
    /// A floating action button at the end.
    #[prop(default)]
    pub action: Children,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

component! {
    /// The bottom app bar. Material 3 Expressive has [`Toolbar`] in its place.
    BottomAppBar(BottomAppBarProps) => |props| template! {
        <box
            role="toolbar" label={props.label()}
            style={[css! { display: flex; flex-shrink: 0; align-items: center; gap: 4px; height: 80px; padding: 0 16px 0 4px; background: $surface-container; }, props.style()]}
        >
            {props.children()}
            <box style={css! { flex: 1; }} />
            {props.action()}
        </box>
    };
}

#[derive(Props)]
pub struct SearchBarProps {
    pub label: Str,
    pub bind: Value<String>,
    /// What to offer. Those that have what was typed in them are shown.
    #[prop(default)]
    pub options: Vec<String>,
    #[prop(default = "Search".into())]
    pub placeholder: Str,
    /// Enter, or one of the offered ones.
    #[prop(default)]
    pub on_search: Callback<String>,
    /// At the end of the bar, such as an avatar.
    #[prop(default)]
    pub trailing: Children,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

const SEARCH: Style = css! { display: flex; flex-direction: column; min-width: 0; border-radius: $radius-panel; background: $surface-high; };
const SEARCH_ROW: Style = css! { display: flex; align-items: center; gap: 12px; height: 56px; padding: 0 8px 0 16px; };
const SEARCH_INPUT: Style = css! {
    flex: 1; min-width: 0; height: 56px; border: 0px solid transparent; background: transparent; font-family: $sans; font-size: $text-large; color: $ink;
    &:focus { outline: 0px solid $primary; }
};
const SEARCH_FOCUS: Style = css! { outline: 3px solid $secondary; };
const RESULTS: Style = css! { display: flex; flex-direction: column; padding: 4px 0 8px 0; border-top: 1px solid $outline; flex-shrink: 0; overflow: hidden; transition: height 200ms cubic-bezier(0.2, 0, 0, 1), padding 200ms cubic-bezier(0.2, 0, 0, 1), margin 200ms cubic-bezier(0.2, 0, 0, 1), opacity 200ms cubic-bezier(0.2, 0, 0, 1); @starting { height: 0; padding-top: 0; padding-bottom: 0; opacity: 0; } @leaving { height: 0; padding-top: 0; padding-bottom: 0; opacity: 0; } };
const RESULT: Style = css! { justify-content: flex-start; gap: 16px; height: 48px; flex-shrink: 0; padding: 0 16px; &:hover { background: $state-hover; } };
const RESULT_ON: Style = css! { background: $state-press; };
const RESULT_TEXT: Style = css! { font-family: $sans; font-size: $text-large; color: $ink; white-space: nowrap; };

struct Search {
    open: Value<bool>,
    at: Value<Option<usize>>,
}

fn offered(props: &Props<SearchBarProps>) -> Vec<String> {
    let text = props.bind().get().to_lowercase();
    props.options().into_iter().filter(|o| o.to_lowercase().contains(&text)).take(6).collect()
}

fn choose(props: &Props<SearchBarProps>, open: &Value<bool>, at: &Value<Option<usize>>, value: String) {
    props.bind().set(value.clone());
    open.set(false);
    at.set(None);
    props.on_search().call(value);
}

fn results(props: Props<SearchBarProps>, open: Value<bool>, at: Value<Option<usize>>) -> Template {
    let lines = {
        let props = props.clone();
        move || offered(&props).into_iter().enumerate().collect::<Vec<_>>()
    };
    let line = {
        let (props, open, at) = (props.clone(), open, at);
        move |(i, text): (usize, String)| {
            let (props, open, at, on) = (props.clone(), open.clone(), at.clone(), at.clone());
            let value = text.clone();
            template! {
                <button
                    role="option" label={text.clone()} checked={on.get() == Some(i)} focusable={false}
                    style={[RESULT, when(on.get() == Some(i), &RESULT_ON)]}
                    on:click={|_| choose(&props, &open, &at, value.clone())}
                >
                    <icon path={paths::SEARCH} stroke={2.0} style={ICON} />
                    <text style={RESULT_TEXT}>{text.clone()}</text>
                </button>
            }
        }
    };
    template! { <box role="listbox" label="Suggestions" style={RESULTS}>{repeat(lines(), |l| l.clone(), line.clone())}</box> }
}

component! {
    /// The search bar with its docked search view.
    SearchBar(SearchBarProps) => |props| {
        let state = Search { open: Value::new(false), at: Value::new(None) };
        let (open, at) = (state.open, state.at);
        let keys = {
            let (props, open, at) = (props.clone(), open.clone(), at.clone());
            move |event: &Event| {
                let found = offered(&props);
                let count = found.len();
                match &*event.key.key {
                    "ArrowDown" if count > 0 => at.set(Some(at.get().map_or(0, |i| (i + 1) % count))),
                    "ArrowUp" if count > 0 => at.set(Some(at.get().map_or(count - 1, |i| (i + count - 1) % count))),
                    "Enter" => {
                        let value = at.get().and_then(|i| found.get(i).cloned()).unwrap_or_else(|| props.bind().get());
                        choose(&props, &open, &at, value);
                    }
                    "Escape" if open.get() && count > 0 => open.set(false),
                    "Escape" if !props.bind().with(String::is_empty) => props.bind().set(String::new()),
                    // There is nothing to do with it here. It may close what the bar is in.
                    "Escape" => return,
                    _ => {
                        at.set(None);
                        return open.set(true);
                    }
                }
                event.prevent_default();
                reactive::flush();
            }
        };
        let has_focus = Value::new(false);
        let (focus, blur, press, ring) = (has_focus.clone(), has_focus.clone(), open.clone(), has_focus);
        let shown = {
            let (props, open) = (props.clone(), open.clone());
            move || open.get() && !props.options().is_empty()
        };
        let list = {
            let (props, open, at) = (props.clone(), open.clone(), at.clone());
            move || results(props.clone(), open.clone(), at.clone())
        };
        template! {
            <box style={[SEARCH, when(ring.get(), &SEARCH_FOCUS), props.style()]}>
                <box style={SEARCH_ROW}>
                    <icon path={paths::SEARCH} stroke={2.0} style={ICON} />
                    <input
                        label={props.label()} placeholder={props.placeholder()} bind={props.bind()} inputmode={InputMode::Search} style={SEARCH_INPUT}
                        on:keydown={|e| keys(e)} on:pointerdown={|_| press.set(true)} on:input={|_| open.set(true)}
                        on:focus={|_| focus.set(true)} on:blur={|_| blur.set(false)}
                    />
                    {props.trailing()}
                </box>
                {shown().then(&list)}
            </box>
        }
    };
}

/// How a carousel lays its items out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CarouselLayout {
    /// A large one, a medium one and the edge of the next.
    #[default]
    MultiBrowse,
    /// A large one and the edge of the next.
    Hero,
    /// All of one width, the last one cut off by the edge.
    Uncontained,
    /// One at a time, moving up and down.
    FullScreen,
}

#[derive(Props)]
pub struct CarouselProps {
    pub label: Str,
    /// The name of each and what draws it, such as a background.
    pub items: Vec<(String, Style)>,
    /// The first one that is shown, which is the large one.
    #[prop(default)]
    pub at: Value<usize>,
    #[prop(default)]
    pub layout: CarouselLayout,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

const CAROUSEL: Style = css! { display: flex; gap: 8px; height: 221px; min-width: 0; overflow: hidden; border-radius: $radius-extra-large; };
const SLIDE: Style = css! {
    position: relative; display: flex; align-items: flex-end; justify-content: flex-start; min-width: 0; height: 100%; padding: 16px;
    border-radius: $radius-extra-large; overflow: hidden; background: $surface-highest;
    &:focus-visible { outline: 3px solid $secondary; outline-offset: -3px; }
};
/// Large, medium and small, as the multi-browse layout has them.
const WIDTHS: [Style; 3] =
    [css! { flex: 1; }, css! { flex-shrink: 0; width: 120px; }, css! { flex-shrink: 0; width: 56px; padding: 0; }];
const UNCONTAINED: Style = css! { flex-shrink: 0; width: 186px; };
const WHOLE: Style = css! { flex: 1; min-height: 0; width: 100%; height: auto; };
const FULL: Style = css! { flex-direction: column; height: 400px; };
/// How far a drag, or the wheel, moves before the next item.
const STEPS_AT: f32 = 40.0;

fn slide_width(layout: CarouselLayout, place: usize) -> Style {
    match layout {
        CarouselLayout::MultiBrowse => WIDTHS[place.min(2)].clone(),
        CarouselLayout::Hero => WIDTHS[if place == 0 { 0 } else { 2 }].clone(),
        CarouselLayout::Uncontained => UNCONTAINED,
        CarouselLayout::FullScreen => WHOLE,
    }
}
/// Items grow from nothing and shrink to it, together with the gap beside them.
fn slide_moves(layout: CarouselLayout) -> Style {
    if layout == CarouselLayout::FullScreen {
        css! {
            transition: height 400ms cubic-bezier(0.2, 0, 0, 1), margin-bottom 400ms cubic-bezier(0.2, 0, 0, 1);
            @leaving { flex: none; height: 0; margin-bottom: -8px; padding: 0; }
        }
    } else {
        css! {
            transition: width 400ms cubic-bezier(0.2, 0, 0, 1), margin-right 400ms cubic-bezier(0.2, 0, 0, 1),
                padding 400ms cubic-bezier(0.2, 0, 0, 1);
            @starting { width: 0; margin-right: -8px; padding: 0; }
            @leaving { flex: none; width: 0; margin-right: -8px; padding: 0; }
        }
    }
}
fn slides_shown(layout: CarouselLayout) -> usize {
    match layout {
        CarouselLayout::MultiBrowse => 3,
        CarouselLayout::Hero => 2,
        CarouselLayout::Uncontained => 8,
        CarouselLayout::FullScreen => 1,
    }
}
fn along(layout: CarouselLayout, p: earkeep_framework::scene::Point) -> f32 {
    if layout == CarouselLayout::FullScreen { p.y } else { p.x }
}

/// A drag of the items and a turn of the wheel move to the next or the one before.
fn carousel_moves(layout: CarouselLayout, go: Rc<dyn Fn(isize)>) -> [Rc<dyn Fn(&Event)>; 4] {
    let from = Value::new(None::<f32>);
    let turned = Value::new(0.0f32);
    let start = {
        let from = from.clone();
        move |e: &Event| from.set(Some(along(layout, e.position)))
    };
    let moved = {
        let from = from.clone();
        // Past a few pixels it is a drag, and no press on an item.
        move |e: &Event| {
            if from.get().is_some_and(|from| (along(layout, e.position) - from).abs() > 8.0) {
                e.capture_pointer();
            }
        }
    };
    let dropped = {
        let (from, go) = (from.clone(), go.clone());
        move |e: &Event| {
            let Some(start) = from.get() else { return };
            from.set(None);
            let by = along(layout, e.position) - start;
            if by.abs() > STEPS_AT {
                go(if by < 0.0 { 1 } else { -1 });
            }
        }
    };
    let wheel = move |e: &Event| {
        e.prevent_default();
        let delta = if e.delta.x.abs() > e.delta.y.abs() { e.delta.x } else { e.delta.y };
        let sum = turned.get() + delta;
        if sum.abs() >= STEPS_AT {
            turned.set(0.0);
            go(if sum > 0.0 { 1 } else { -1 });
        } else {
            turned.set(sum);
        }
    };
    [handler(start), handler(moved), handler(dropped), handler(wheel)]
}

const SLIDE_TEXT: Style = css! {
    padding: 4px 8px; border-radius: $radius; background: $surface; font-family: $sans; font-size: $text-size; font-weight: 500;
    color: $ink; white-space: nowrap;
};

component! {
    /// A carousel: a large item, a smaller one and the edge of the next. The arrows, a press on a
    /// smaller item and the wheel move along.
    Carousel(CarouselProps) => |props| {
        let refs: Rc<std::cell::RefCell<Vec<ElementRef>>> = Rc::default();
        let at = move |i: usize| {
            let mut all = refs.borrow_mut();
            while all.len() <= i {
                all.push(ElementRef::default());
            }
            all[i].clone()
        };
        let go = {
            let props = props.clone();
            move |to: isize| {
                let last = props.items().len().saturating_sub(1) as isize;
                let to = to.clamp(0, last) as usize;
                props.at().set(to);
                to
            }
        };
        let keys = {
            let (props, at, go) = (props.clone(), at.clone(), go.clone());
            move |event: &Event| {
                let now = props.at().get() as isize;
                let to = match &*event.key.key {
                    "ArrowRight" | "ArrowDown" => now + 1,
                    "ArrowLeft" | "ArrowUp" => now - 1,
                    "Home" => 0,
                    "End" => isize::MAX,
                    _ => return,
                };
                event.prevent_default();
                let to = go(to);
                reactive::flush();
                at(to).focus();
            }
        };
        let shown = {
            let props = props.clone();
            move || {
                let first = props.at().get();
                let count = slides_shown(props.layout());
                props.items().into_iter().enumerate().skip(first).take(count).collect::<Vec<_>>()
            }
        };
        let layout = props.layout();
        let [start, moved, dropped, wheel] = carousel_moves(layout, {
            let (props, go) = (props.clone(), go.clone());
            Rc::new(move |by| { go(props.at().get() as isize + by); })
        });
        let slide = {
            let (go, props) = (go.clone(), props.clone());
            move |(i, (name, fill)): (usize, (String, Style))| {
                let (go, at) = (go.clone(), at(i));
                // An item stays the same one as it moves, so that its width can follow.
                let place = {
                    let props = props.clone();
                    move || i.saturating_sub(props.at().get())
                };
                let (checked, tabbed, sized, titled) = (place.clone(), place.clone(), place.clone(), place);
                template! {
                    <button
                        ref={at} label={name.clone()} checked={checked() == 0} focusable={tabbed() == 0}
                        style={[SLIDE, fill.clone(), slide_width(layout, sized()), slide_moves(layout)]} on:click={|_| { go(i as isize); }}
                    >
                        {(titled() == 0).then(|| template! { <text style={SLIDE_TEXT}>{name.clone()}</text> })}
                    </button>
                }
            }
        };
        template! {
            <box role="group" label={props.label()} on:keydown={|e| keys(e)}
                style={[CAROUSEL, when(layout == CarouselLayout::FullScreen, &FULL), props.style()]}
                on:pointerdown={start.clone()} on:pointermove={moved.clone()} on:pointerup={dropped.clone()} on:wheel={wheel.clone()}>
                {repeat(shown(), |s| s.0, slide.clone())}
            </box>
        }
    };
}
