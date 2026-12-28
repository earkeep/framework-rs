//! Buttons that open a `MenuFlyout`, and the command bars.

use earkeep_framework::{prelude::*, scene::Point, style::Str};
use earkeep_framework_kit::{Entry, MenuItem, context_menu::flyout_menu};

use crate::{
    looks::{MENU, STANDARD},
    theme::token,
};

const CHEVRON: &str = "M5 9l7 7 7-7";
const MORE: &str = "M5 12h.01M12 12h.01M19 12h.01";

/// One command of a command bar.
#[derive(Clone, PartialEq)]
pub struct Command {
    pub label: String,
    pub icon: Picture,
    pub action: Callback,
    /// Given, the command stays pressed while it is true.
    pub checked: Option<Checked>,
    pub is_disabled: bool,
    /// A line before this one.
    pub starts_group: bool,
}

/// A value as part of a [`Command`].
#[derive(Clone)]
pub struct Checked(pub Value<bool>);
impl PartialEq for Checked {
    fn eq(&self, other: &Self) -> bool {
        self.0.same_cell(&other.0)
    }
}

impl Command {
    pub fn new(label: impl Into<String>, icon: impl Into<Picture>, action: impl Fn() + 'static) -> Self {
        let (label, icon) = (label.into(), icon.into());
        let action = Callback::new(move |()| action());
        Self { label, icon, action, checked: None, is_disabled: false, starts_group: false }
    }
    pub fn toggle(mut self, on: Value<bool>) -> Self {
        self.checked = Some(Checked(on));
        self
    }
    pub fn disabled(mut self, on: bool) -> Self {
        self.is_disabled = on;
        self
    }
    pub fn group(mut self) -> Self {
        self.starts_group = true;
        self
    }
}

#[derive(Props)]
pub struct DropDownButtonProps {
    pub text: Str,
    pub entries: Vec<Entry>,
    #[prop(default)]
    pub icon: Option<Picture>,
    #[prop(default)]
    pub disabled: bool,
    /// Whether what it opens is open.
    #[prop(default)]
    pub open: Value<bool>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// DropDownButton: a button with a chevron that opens a menu.
#[derive(Default)]
pub struct DropDownButton;

#[view]
impl View for DropDownButton {
    type Props = DropDownButtonProps;
    fn render(&self, props: Props<DropDownButtonProps>) -> Template {
        let (open, anchor) = (props.open(), ElementRef::default());
        // What is open from the start finds its place once there is a layout.
        let measured = Value::new(0u32);
        let menu = {
            let (props, open, anchor) = (props.clone(), open.clone(), anchor.clone());
            move || flyout_menu(open.clone(), &anchor, props.text(), props.entries(), &MENU)
        };
        template! {
            <box style={props.style()} on:resize={|_| measured.update(|n| *n += 1)}>
                <button
                    ref={anchor} label={format!("{}", props.text())} disabled={props.disabled()} style={STANDARD}
                    on:click={|_| open.set(true)}
                >
                    {props.icon().map(|icon| template! { <icon src={icon.clone()} style={ICON} /> })}
                    {props.text()}
                    <icon path={CHEVRON} stroke={1.6} style={SMALL} />
                </button>
                {{
                    measured.get();
                    open.get().then(&menu)
                }}
            </box>
        }
    }
}
const ICON: Style = css! { width: 16px; height: 16px; color: $ink; };
const SMALL: Style = css! { width: 12px; height: 12px; color: $text-2; };

#[derive(Props)]
pub struct SplitButtonProps {
    pub text: Str,
    /// What the other half opens.
    pub entries: Vec<Entry>,
    #[prop(default)]
    pub on_click: Callback,
    /// Given, it is a ToggleSplitButton: the first half turns this on and off.
    #[prop(default)]
    pub checked: Option<Value<bool>>,
    #[prop(default)]
    pub disabled: bool,
    /// Whether what it opens is open.
    #[prop(default)]
    pub open: Value<bool>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// SplitButton: one half does the usual thing, the other opens what else there is.
#[derive(Default)]
pub struct SplitButton;

#[view]
impl View for SplitButton {
    type Props = SplitButtonProps;
    fn render(&self, props: Props<SplitButtonProps>) -> Template {
        let (open, anchor) = (props.open(), ElementRef::default());
        // What is open from the start finds its place once there is a layout.
        let measured = Value::new(0u32);
        let menu = {
            let (props, open, anchor) = (props.clone(), open.clone(), anchor.clone());
            move || flyout_menu(open.clone(), &anchor, props.text(), props.entries(), &MENU)
        };
        let is_on = {
            let props = props.clone();
            move || props.checked().is_some_and(|c| c.get())
        };
        let click = {
            let props = props.clone();
            move || {
                if let Some(on) = props.checked() {
                    on.toggle();
                }
                props.on_click().call(());
            }
        };
        let (first_on, second_on) = (is_on.clone(), is_on.clone());
        let (checked_on, label_on, chevron_on) = (is_on.clone(), is_on.clone(), is_on);
        let keys = open.clone();
        template! {
            <box style={[SPLIT, props.style()]} ref={anchor} on:resize={|_| measured.update(|n| *n += 1)} on:keydown={|e| {
                if &*e.key.key == "ArrowDown" && !keys.get() {
                    e.prevent_default();
                    keys.set(true);
                }
            }}>
                <button
                    label={format!("{}", props.text())} disabled={props.disabled()}
                    checked={checked_on()} role={if props.checked().is_some() { Role::Switch } else { Role::Button }}
                    style={[HALF, FIRST, if first_on() { HALF_ON } else { Style::NONE }]} on:click={|_| click()}
                >
                    <text style={[TEXT, if label_on() { TEXT_ON } else { Style::NONE }]}>{props.text()}</text>
                </button>
                <button
                    label={format!("{}, more options", props.text())} disabled={props.disabled()}
                    style={[HALF, SECOND, if second_on() { HALF_ON } else { Style::NONE }]} on:click={|_| open.set(true)}
                >
                    <icon path={CHEVRON} stroke={1.6} style={[SMALL, if chevron_on() { TEXT_ON } else { Style::NONE }]} />
                </button>
                {{
                    measured.get();
                    open.get().then(&menu)
                }}
            </box>
        }
    }
}
const SPLIT: Style = css! { display: flex; align-self: flex-start; };
/// SplitButton_themeresources: each half 32 high, the second 35 wide.
const HALF: Style = css! {
    height: $control-height; border: 1px solid $control-edge; border-bottom-color: $control-edge-low;
    background: $control; cursor: default;
    &:hover { background: $control-hover; } &:active { background: $control-press; }
    &:disabled { opacity: 0.4; }
    &:focus-visible { outline: 2px solid $focus-outer; outline-offset: 1px; box-shadow: 0 0 0 1px $focus-inner; }
};
const FIRST: Style = css! { padding: 0 11px; border-top-left-radius: $radius; border-bottom-left-radius: $radius; };
const SECOND: Style =
    css! { width: 35px; margin-left: -1px; border-top-right-radius: $radius; border-bottom-right-radius: $radius; };
const HALF_ON: Style =
    css! { background: $accent; &:hover { background: $accent-hover; } &:active { background: $accent-press; } };
const TEXT: Style =
    css! { font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; white-space: nowrap; };
const TEXT_ON: Style = css! { color: $on-accent; };

/// Where the label of a command goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LabelPosition {
    #[default]
    Right,
    Bottom,
    Collapsed,
}

#[derive(Props)]
pub struct CommandBarProps {
    pub label: Str,
    pub commands: Vec<Command>,
    /// Behind the button with three dots.
    #[prop(default)]
    pub more: Vec<Entry>,
    #[prop(default)]
    pub labels: LabelPosition,
    /// Whether what it opens is open.
    #[prop(default)]
    pub open: Value<bool>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// CommandBar. Arrows go between its commands. Those that there is no room for move into the
/// menu behind the three dots.
#[derive(Default)]
pub struct CommandBar;

#[view]
impl View for CommandBar {
    type Props = CommandBarProps;
    fn render(&self, props: Props<CommandBarProps>) -> Template {
        let (open, anchor) = (props.open(), ElementRef::default());
        let at = Value::new(0usize);
        // How many commands there is room for, and how wide each was when it was last on show.
        let fit = Value::new(usize::MAX);
        let widths: Rc<std::cell::RefCell<Vec<f32>>> = Rc::default();
        let measured = Value::new(0u32);
        let refs: Rc<std::cell::RefCell<Vec<ElementRef>>> = Rc::default();
        let of = move |i: usize| {
            let mut all = refs.borrow_mut();
            while all.len() <= i {
                all.push(ElementRef::default());
            }
            all[i].clone()
        };
        let bar = ElementRef::default();
        let measure = {
            let (props, fit, of, bar, measured) =
                (props.clone(), fit.clone(), of.clone(), bar.clone(), measured.clone());
            move || {
                measured.update(|n| *n += 1);
                let Some(room) = bar.bounds().map(|b| b.w - 8.0) else { return };
                let commands = props.commands();
                let mut widths = widths.borrow_mut();
                widths.resize(commands.len(), 0.0);
                for (i, command) in commands.iter().enumerate() {
                    if let Some(b) = of(i).bounds().filter(|_| i < fit.get()) {
                        widths[i] = b.w + 2.0 + if command.starts_group { 11.0 } else { 0.0 };
                    }
                }
                let all: f32 = widths.iter().sum();
                // The dots, without a gap after them.
                let dots = if props.more().is_empty() { -2.0 } else { 40.0 };
                let count = if all + dots <= room + 0.5 {
                    commands.len()
                } else {
                    let mut used = 40.0;
                    widths
                        .iter()
                        .take_while(|w| {
                            used += **w;
                            used <= room
                        })
                        .count()
                };
                fit.set(count);
            }
        };
        let shown = {
            let (props, fit) = (props.clone(), fit.clone());
            move || props.commands().into_iter().take(fit.get()).enumerate().collect::<Vec<_>>()
        };
        let overflow = {
            let (props, fit) = (props.clone(), fit.clone());
            move || {
                let mut entries: Vec<Entry> = props.commands().into_iter().skip(fit.get()).map(into_entry).collect();
                if !entries.is_empty() && !props.more().is_empty() {
                    entries.push(Entry::Separator);
                }
                entries.extend(props.more());
                entries
            }
        };
        let has_more = {
            let (props, fit) = (props.clone(), fit.clone());
            move || !props.more().is_empty() || fit.get() < props.commands().len()
        };
        let keys = {
            let (props, at, of, fit, more) = (props.clone(), at.clone(), of.clone(), fit.clone(), has_more.clone());
            move |event: &Event| {
                let shown = props.commands().len().min(fit.get());
                let count = shown + usize::from(more());
                let to = match &*event.key.key {
                    "ArrowRight" => (at.get() + 1) % count.max(1),
                    "ArrowLeft" => (at.get() + count - 1) % count.max(1),
                    "Home" => 0,
                    "End" => count.saturating_sub(1),
                    _ => return,
                };
                event.prevent_default();
                at.set(to);
                earkeep_framework::reactive::flush();
                // The dots are after the last command that there could be.
                of(if to == shown { props.commands().len() } else { to }).focus();
            }
        };
        let one = {
            let (props, at, of) = (props.clone(), at.clone(), of.clone());
            move |(i, command): (usize, Command)| command_button(i, command, props.labels(), &at, of(i))
        };
        let menu = {
            let (open, anchor, overflow) = (open.clone(), anchor.clone(), overflow.clone());
            move || flyout_menu(open.clone(), &anchor, "More".into(), overflow(), &MENU)
        };
        let more = {
            let (props, at, of, open, anchor, fit) =
                (props.clone(), at.clone(), of.clone(), open.clone(), anchor.clone(), fit.clone());
            move || {
                has_more().then(|| {
                    let (i, place) = (props.commands().len().min(fit.get()), props.commands().len());
                    let (open, at) = (open.clone(), at.clone());
                    template! {
                        <box ref={anchor.clone()} style={END}>
                            <button
                                ref={of(place)} label="More" focusable={at.get() == i} style={COMMAND}
                                on:click={|_| open.set(true)}
                            >
                                <icon path={MORE} stroke={2.4} style={ICON} />
                            </button>
                        </box>
                    }
                })
            }
        };
        template! {
            <box
                ref={bar} role="toolbar" label={props.label()} style={[BAR, props.style()]} on:keydown={|e| keys(e)}
                on:resize={|_| measure()}
            >
                {repeat(shown(), |c| (c.0, c.1.label.clone()), one.clone())}
                {more()}
                {{
                    measured.get();
                    open.get().then(&menu)
                }}
            </box>
        }
    }
}

/// A command as a line of the overflow menu.
fn into_entry(command: Command) -> Entry {
    let Command { label, icon, action, checked, is_disabled, .. } = command;
    let item = MenuItem::new(label, move || action.call(())).icon(icon).disabled(is_disabled);
    match checked {
        Some(on) => Entry::Check(item, on.0),
        None => Entry::Item(item),
    }
}

fn command_button(i: usize, command: Command, labels: LabelPosition, at: &Value<usize>, this: ElementRef) -> Template {
    let is_on = {
        let checked = command.checked.clone();
        move || checked.as_ref().is_some_and(|c| c.0.get())
    };
    let click = {
        let command = command.clone();
        move || {
            if let Some(on) = &command.checked {
                on.0.toggle();
            }
            command.action.call(());
        }
    };
    let layout = if labels == LabelPosition::Bottom { TALL } else { Style::NONE };
    let (at, focus) = (at.clone(), at.clone());
    let (styled, iconed, texted) = (is_on.clone(), is_on.clone(), is_on.clone());
    let label = command.label.clone();
    template! {
        {command.starts_group.then(|| template! { <box role="separator" style={SEPARATOR} /> })}
        <button
            ref={this} label={label.clone()} checked={is_on()} disabled={command.is_disabled} focusable={at.get() == i}
            style={[COMMAND, layout.clone(), if styled() { HALF_ON } else { Style::NONE }]}
            on:click={|_| click()} on:focus={|_| focus.set(i)}
        >
            <icon src={command.icon.clone()} style={[ICON, if iconed() { TEXT_ON } else { Style::NONE }]} />
            {(labels != LabelPosition::Collapsed).then(|| {
                let texted = texted.clone();
                template! {
                    <text style={[
                        if labels == LabelPosition::Bottom { SMALL_TEXT } else { TEXT },
                        if texted() { TEXT_ON } else { Style::NONE },
                    ]}>{label.clone()}</text>
                }
            })}
        </button>
    }
}
const BAR: Style = css! { display: flex; align-items: center; gap: 2px; min-width: 0; min-height: 48px; padding: 0 4px; overflow: hidden; };
const END: Style = css! { display: flex; margin-left: auto; };
/// AppBarButton_themeresources.
const COMMAND: Style = css! {
    flex-shrink: 0; gap: 8px; min-width: 40px; height: 40px; padding: 0 10px; border-radius: $radius; cursor: default;
    &:hover { background: $subtle-hover; } &:active { background: $subtle-press; } &:disabled { opacity: 0.4; }
    &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -2px; }
};
const TALL: Style = css! { flex-direction: column; gap: 4px; height: 56px; min-width: 68px; };
const SMALL_TEXT: Style =
    css! { font-family: $sans; font-size: $text-small; font-weight: 400; color: $ink; white-space: nowrap; };
const SEPARATOR: Style = css! { width: 1px; height: 24px; margin: 0 4px; background: $divider; };

#[derive(Props)]
pub struct CommandBarFlyoutProps {
    pub label: Str,
    pub commands: Vec<Command>,
    /// Listed under the commands.
    #[prop(default)]
    pub more: Vec<Entry>,
    /// Shown from the start, over the children, as for a picture of it.
    #[prop(default)]
    pub open: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
    /// What a right click, Shift+F10 or the menu key on opens the flyout.
    #[prop(default)]
    pub children: Children,
}

/// CommandBarFlyout: a small toolbar at the pointer, with more commands listed under it.
#[derive(Default)]
pub struct CommandBarFlyout;

#[view]
impl View for CommandBarFlyout {
    type Props = CommandBarFlyoutProps;
    fn render(&self, props: Props<CommandBarFlyoutProps>) -> Template {
        let open: Value<Option<Point>> = Value::new(None);
        let area = ElementRef::default();
        let (at_start, measured) = (Value::new(props.open()), Value::new(0u32));
        let flyout = {
            let (props, open, area, measured) = (props.clone(), open.clone(), area.clone(), measured.clone());
            move || {
                measured.get();
                let waits = at_start.get() && open.get().is_none();
                if let Some(r) = area.bounds().filter(|_| waits) {
                    at_start.set(false);
                    open.set(Some(Point::new(r.x, r.bottom() + 56.0)));
                }
                open.get().map(|at| bar_at(&props, &open, &area, at))
            }
        };
        let (pointed, keyed) = (open.clone(), open.clone());
        template! {
            <box
                ref={area} style={props.style()} on:resize={|_| measured.update(|n| *n += 1)}
                on:contextmenu={|e| {
                    e.prevent_default();
                    pointed.set(Some(e.position));
                }}
                on:keydown={|e| {
                    let key = &*e.key.key;
                    if key == "ContextMenu" || (key == "F10" && e.modifiers.shift) {
                        e.prevent_default();
                        let by = e.bounds();
                        keyed.set(Some(Point::new(by.x, by.y)));
                    }
                }}
            >
                {props.children()}
                {flyout()}
            </box>
        }
    }
}

fn bar_at(props: &Props<CommandBarFlyoutProps>, open: &Value<Option<Point>>, area: &ElementRef, at: Point) -> Template {
    let window = area.window().unwrap_or_default();
    let commands = props.commands();
    let width = commands.len() as f32 * 44.0 + 12.0;
    let left = at.x.min(window.0 - width.max(220.0) - 8.0).max(8.0);
    let top = (at.y - 52.0).max(8.0);
    let place = css! { position: absolute; left: {left}px; top: {top}px; };
    let at_command = Value::new(0usize);
    let commands: Vec<_> = commands
        .into_iter()
        .map(|mut command| {
            let (shut, action) = (open.clone(), command.action.clone());
            command.action = Callback::new(move |()| {
                shut.set(None);
                action.call(());
            });
            command
        })
        .enumerate()
        .collect();
    let one = move |(i, command): (usize, Command)| {
        command_button(i, command, LabelPosition::Collapsed, &at_command, ElementRef::default())
    };
    let listed: Vec<_> = props.more().into_iter().enumerate().collect();
    let (dismiss, label, shut) = (open.clone(), props.label(), open.clone());
    let line = move |(_, entry): (usize, Entry)| listed_line(entry, &shut);
    template! {
        <layer modal label={label.clone()} on:dismiss={|_| dismiss.set(None)}>
            <box style={[FLYOUT_BAR, place.clone()]} on:click={|e| e.stop()} on:contextmenu={|e| e.stop()}>
                <box role="toolbar" label={label.clone()} style={ROW}>
                    {repeat(commands.clone(), |c| c.0, one.clone())}
                </box>
                {(!listed.is_empty()).then(|| {
                    let (listed, line) = (listed.clone(), line.clone());
                    template! { <box role="menu" label="More" style={LIST}>{repeat(listed.clone(), |l| l.0, line.clone())}</box> }
                })}
            </box>
        </layer>
    }
}

fn listed_line(entry: Entry, open: &Value<Option<Point>>) -> Template {
    let (item, check) = match entry {
        Entry::Item(item) => (item, None),
        Entry::Check(item, on) => (item, Some(on)),
        Entry::Separator => return template! { <box role="separator" style={RULE} /> },
        _ => return Template::Empty,
    };
    let shut = open.clone();
    let is_on = {
        let check = check.clone();
        move || check.as_ref().is_some_and(Value::get)
    };
    let (action, label) = (item.action.clone(), item.label.clone());
    template! {
        <button
            role="menuitem" label={label.clone()} checked={is_on()} disabled={item.is_disabled} style={LINE}
            on:click={|_| {
                shut.set(None);
                if let Some(on) = &check {
                    on.toggle();
                }
                action.call(());
            }}
        >
            <text style={TEXT}>{label.clone()}</text>
        </button>
    }
}
const FLYOUT_BAR: Style = css! {
    display: flex; flex-direction: column; align-items: stretch; min-width: 0; border: 1px solid $flyout-edge;
    border-radius: $radius-panel; background: $acrylic; backdrop-filter: blur(30px) saturate(125%); @media (prefers-reduced-transparency: reduce) { backdrop-filter: none; background: $flyout; } box-shadow: 0 8px 16px $shadow;
    transition: opacity 83ms linear; @starting { opacity: 0; } @leaving { opacity: 0; }
};
const ROW: Style = css! { display: flex; gap: 4px; padding: 4px; };
const LIST: Style = css! { display: flex; flex-direction: column; min-width: 220px; padding: 2px 4px 4px; border-top: 1px solid $divider; };
const LINE: Style = css! {
    justify-content: flex-start; height: 32px; padding: 0 11px; border-radius: $radius; cursor: default;
    &:hover { background: $subtle-hover; } &:active { background: $subtle-press; } &:disabled { opacity: 0.4; }
    &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -2px; }
};
const RULE: Style = css! { height: 1px; margin: 2px 0; background: $divider; };
