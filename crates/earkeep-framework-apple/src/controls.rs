//! More buttons of macOS, and the color well.

use earkeep_framework::{
    prelude::*,
    style::{Color, Str},
};
use earkeep_framework_kit::ToggleProps;

use crate::theme::token;

/// A button that stays on, for where a switch would be too much, such as in a toolbar or above a
/// list. Its text is the label.
#[derive(Default)]
pub struct ToggleButton;

#[view]
impl View for ToggleButton {
    type Props = ToggleProps;
    fn render(&self, props: Props<ToggleProps>) -> Template {
        let flip = {
            let props = props.clone();
            move || {
                let bind = props.bind();
                bind.update(|on| *on = !*on);
                props.on_change().call(bind.get());
            }
        };
        let (surface, ink) = (props.clone(), props.clone());
        template! {
            <button
                label={props.label()} checked={props.bind().get()} disabled={props.disabled()}
                style={[TOGGLE, if surface.bind().get() { css! { background: $accent; } } else { Style::NONE }, props.style()]}
                on:click={|_| flip()}
            >
                <text style={[TOGGLE_TEXT, if ink.bind().get() { css! { color: $on-accent; } } else { Style::NONE }]}>{props.label()}</text>
            </button>
        }
    }
}
const TOGGLE: Style = css! {
    height: $control-height; padding: 0 $control-padding; border-radius: $radius; background: $control; cursor: default; &:active { opacity: 0.8; } &:disabled { opacity: 0.4; }
};
const TOGGLE_TEXT: Style =
    css! { font-family: $sans; font-size: $text-size; font-weight: 500; color: $ink; white-space: nowrap; };

#[derive(Props)]
pub struct HelpButtonProps {
    /// Says what help it opens.
    #[prop(default = "Help".into())]
    pub label: Str,
    #[prop(default)]
    pub on_click: Callback,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// The round button with a question mark. One in a window.
#[derive(Default)]
pub struct HelpButton;

#[view]
impl View for HelpButton {
    type Props = HelpButtonProps;
    fn render(&self, props: Props<HelpButtonProps>) -> Template {
        template! {
            <button label={props.label()} style={[HELP, props.style()]} on:click={|_| props.on_click().call(())}>
                <icon path="M9.2 9.2a2.9 2.9 0 0 1 5.6 1c0 1.9-2.8 2.2-2.8 4M12 17.6v.2" stroke={2.2} style={HELP_ICON} />
            </button>
        }
    }
}
const HELP: Style = css! {
    width: $control-height; height: $control-height; border-radius: 999px; background: $control; cursor: default; &:active { background: $control-press; }
};
const HELP_ICON: Style = css! { width: 14px; height: 14px; color: $ink; };

#[derive(Props)]
pub struct SquareButtonProps {
    pub icon: Picture,
    pub label: Str,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default)]
    pub on_click: Callback,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// A square button under a list or a table, such as add and remove.
#[derive(Default)]
pub struct SquareButton;

#[view]
impl View for SquareButton {
    type Props = SquareButtonProps;
    fn render(&self, props: Props<SquareButtonProps>) -> Template {
        template! {
            <button
                label={props.label()} disabled={props.disabled()} style={[SQUARE, props.style()]}
                on:click={|_| props.on_click().call(())}
            >
                <icon src={props.icon()} style={SQUARE_ICON} />
            </button>
        }
    }
}
const SQUARE: Style = css! {
    width: 24px; height: $control-height; border-radius: 5px; background: $control; cursor: default; &:active { background: $control-press; } &:disabled { opacity: 0.35; }
};
const SQUARE_ICON: Style = css! { width: 13px; height: 13px; color: $ink; };

/// The colours that a color well offers if it is given none: the system colours, then greys.
pub const SWATCHES: [(&str, u32); 16] = [
    ("Red", 0xff383cff),
    ("Orange", 0xff8d28ff),
    ("Yellow", 0xffcc00ff),
    ("Green", 0x34c759ff),
    ("Mint", 0x00c8b3ff),
    ("Teal", 0x00c3d0ff),
    ("Cyan", 0x00c0e8ff),
    ("Blue", 0x0088ffff),
    ("Indigo", 0x6155f5ff),
    ("Purple", 0xcb30e0ff),
    ("Pink", 0xff2d55ff),
    ("Brown", 0xac7f5eff),
    ("White", 0xffffffff),
    ("Light gray", 0xc7c7ccff),
    ("Gray", 0x8e8e93ff),
    ("Black", 0x000000ff),
];

#[derive(Props)]
pub struct ColorWellProps {
    pub label: Str,
    /// As `0xRRGGBBAA`.
    pub bind: Value<u32>,
    #[prop(default = SWATCHES.to_vec())]
    pub swatches: Vec<(&'static str, u32)>,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// Shows a colour, and opens a popover of swatches to choose another. The system's color panel the
/// framework cannot open.
#[derive(Default)]
pub struct ColorWell;

fn colored(rgba: u32) -> Style {
    let color = Color::hex(rgba);
    let (r, g, b, a) = (color.r, color.g, color.b, f32::from(color.a) / 255.0);
    css! { background: rgba({r}, {g}, {b}, {a}); }
}

fn swatch(props: Props<ColorWellProps>, open: Value<bool>, name: &'static str, rgba: u32) -> Template {
    let is_on = {
        let props = props.clone();
        move || props.bind().get() == rgba
    };
    let ring = is_on.clone();
    let choose = {
        let (props, open) = (props.clone(), open.clone());
        move || {
            props.bind().set(rgba);
            open.set(false);
        }
    };
    template! {
        <button
            label={name} checked={is_on()} autofocus={props.bind().get() == rgba}
            style={[SWATCH, colored(rgba), if ring() { css! { box-shadow: 0 0 0 2px $accent; } } else { Style::NONE }]}
            on:click={|_| choose()}
        />
    }
}
const SWATCH: Style =
    css! { width: 24px; height: 24px; border-radius: 12px; box-shadow: 0 0 0 0.5px $text-3; cursor: default; };

fn swatches(props: Props<ColorWellProps>, open: Value<bool>) -> Template {
    let list = {
        let props = props.clone();
        move || props.swatches()
    };
    template! {
        <box style={SWATCH_GRID}>
            {repeat(list(), |s| *s, move |(name, rgba)| swatch(props.clone(), open.clone(), name, rgba))}
        </box>
    }
}
const SWATCH_GRID: Style =
    css! { display: grid; grid-template-columns: repeat(4, 24px); gap: 8px; justify-content: center; };

fn well(props: Props<ColorWellProps>, open: Value<bool>) -> Template {
    let name = {
        let props = props.clone();
        move || {
            let now = props.bind().get();
            match props.swatches().iter().find(|s| s.1 == now) {
                Some((name, _)) => format!("{}, {name}", props.label()),
                None => format!("{}, #{now:08x}", props.label()),
            }
        }
    };
    let shown = {
        let props = props.clone();
        move || colored(props.bind().get())
    };
    template! {
        <button label={name()} disabled={props.disabled()} style={WELL} on:click={|_| open.toggle()}>
            <box style={[WELL_COLOR, shown()]} />
        </button>
    }
}
const WELL: Style = css! {
    width: 44px; height: $control-height; padding: 3px; border-radius: 999px; background: $control; cursor: default; &:disabled { opacity: 0.4; }
};
const WELL_COLOR: Style = css! { width: 100%; height: 100%; border-radius: 999px; box-shadow: 0 0 0 0.5px $border; };

#[view]
impl View for ColorWell {
    type Props = ColorWellProps;
    fn render(&self, props: Props<ColorWellProps>) -> Template {
        let open = Value::new(false);
        let trigger = {
            let (props, open) = (props.clone(), open.clone());
            Children::new(move || well(props.clone(), open.clone()))
        };
        let inside = {
            let (props, open) = (props.clone(), open.clone());
            Children::new(move || swatches(props.clone(), open.clone()))
        };
        template! {
            <box style={props.style()}>
                <crate::Popover label={props.label()} open={open.clone()} trigger={trigger.clone()}>
                    {inside.clone()}
                </crate::Popover>
            </box>
        }
    }
}
