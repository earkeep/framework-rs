//! The buttons and switches that only this kit has, and the rating.

use earkeep_framework::{prelude::*, style::Str, tree::Range};
use earkeep_framework_kit::number::Held;

use crate::{looks::STANDARD, theme::token};

#[derive(Props)]
pub struct ToggleButtonProps {
    pub bind: Value<bool>,
    #[prop(default)]
    pub icon: Option<Picture>,
    /// Where the content does not say enough.
    #[prop(default = "".into())]
    pub label: Str,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
    #[prop(default)]
    pub children: Children,
}

/// ToggleButton: a button that stays pressed, filled with the accent.
#[derive(Default)]
pub struct ToggleButton;

#[view]
impl View for ToggleButton {
    type Props = ToggleButtonProps;
    fn render(&self, props: Props<ToggleButtonProps>) -> Template {
        template! {
            <button
                role="switch" checked={props.bind().get()} label={props.label()} disabled={props.disabled()}
                style={[STANDARD, if props.bind().get() { ON } else { Style::NONE }, props.style()]}
                on:click={|_| props.bind().update(|on| *on = !*on)}
            >
                {props.icon().map(|icon| template! {
                    <icon src={icon.clone()} style={[ICON, if props.bind().get() { ON_INK } else { Style::NONE }]} />
                })}
                {props.children()}
            </button>
        }
    }
}
const ON: Style = css! {
    background: $accent; color: $on-accent; border-color: transparent;
    &:hover { background: $accent-hover; } &:active { background: $accent-press; color: $on-accent; }
    &:disabled { opacity: 0.999; background: $accent-disabled; color: $on-accent-disabled; }
};
const ICON: Style = css! { width: 16px; height: 16px; color: $ink; };
const ON_INK: Style = css! { color: $on-accent; };

#[derive(Props)]
pub struct RepeatButtonProps {
    /// Called when pressed, and again and again while held.
    #[prop(default)]
    pub on_click: Callback,
    #[prop(default = "".into())]
    pub label: Str,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
    #[prop(default)]
    pub children: Children,
}

/// RepeatButton: repeats after half a second, about thirty times a second.
#[derive(Default)]
pub struct RepeatButton;

#[view]
impl View for RepeatButton {
    type Props = RepeatButtonProps;
    fn render(&self, props: Props<RepeatButtonProps>) -> Template {
        let held = Held::default();
        let (down, up, out) = (held.clone(), held.clone(), held);
        template! {
            <button
                label={props.label()} disabled={props.disabled()} style={[STANDARD, props.style()]}
                on:pointerdown={|_| {
                    let props = props.clone();
                    if !props.disabled() {
                        down.press(move || props.on_click().call(()));
                    }
                }}
                on:pointerup={|_| up.release()} on:pointerleave={|_| out.release()}
                on:click={|e| {
                    // The pointer has acted already; this is for the keyboard.
                    if e.clicks == 0 {
                        props.on_click().call(());
                    }
                }}
            >
                {props.children()}
            </button>
        }
    }
}

#[derive(Props)]
pub struct HyperlinkProps {
    pub text: Str,
    #[prop(default)]
    pub on_click: Callback,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// HyperlinkButton: text in the accent that does something.
#[derive(Default)]
pub struct HyperlinkButton;

#[view]
impl View for HyperlinkButton {
    type Props = HyperlinkProps;
    fn render(&self, props: Props<HyperlinkProps>) -> Template {
        template! {
            <button role="link" label={props.text()} disabled={props.disabled()} style={[LINK, props.style()]}
                on:click={|_| props.on_click().call(())}
            >
                {props.text()}
            </button>
        }
    }
}
const LINK: Style = css! {
    align-self: flex-start; height: $control-height; padding: 0 11px; border-radius: $radius; font-family: $sans;
    font-size: $text-size; color: $link; cursor: pointer;
    &:hover { background: $subtle-hover; } &:active { background: $subtle-press; color: $text-2; }
    &:disabled { opacity: 0.4; }
    &:focus-visible { outline: 2px solid $focus-outer; outline-offset: 1px; box-shadow: 0 0 0 1px $focus-inner; }
};

#[derive(Props)]
pub struct ToggleSwitchProps {
    pub header: Str,
    pub bind: Value<bool>,
    #[prop(default = "On".into())]
    pub on: Str,
    #[prop(default = "Off".into())]
    pub off: Str,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// ToggleSwitch with its header above and what it is now beside it.
#[derive(Default)]
pub struct ToggleSwitch;

#[view]
impl View for ToggleSwitch {
    type Props = ToggleSwitchProps;
    fn render(&self, props: Props<ToggleSwitchProps>) -> Template {
        template! {
            <box style={[COLUMN, props.style()]}>
                <text decorative style={BODY}>{props.header()}</text>
                <box style={LINE}>
                    <crate::Switch label={props.header()} bind={props.bind()} disabled={props.disabled()} />
                    <text decorative style={BODY}>{if props.bind().get() { props.on() } else { props.off() }}</text>
                </box>
            </box>
        }
    }
}
const COLUMN: Style = css! { display: flex; flex-direction: column; gap: 4px; };
const LINE: Style = css! { display: flex; align-items: center; gap: 12px; height: 32px; };
const BODY: Style = css! { font-family: $sans; font-size: $text-size; color: $ink; };

#[derive(Props)]
pub struct RatingProps {
    pub label: Str,
    /// Stars given, or 0 for none.
    pub bind: Value<u8>,
    #[prop(default = 5)]
    pub max: u8,
    #[prop(default = "".into())]
    pub caption: Str,
    /// Shown, and not to be changed.
    #[prop(default)]
    pub read_only: bool,
    /// What others gave, such as 3.5: shown while there is no rating of one's own. It is the
    /// `PlaceholderValue`.
    #[prop(default)]
    pub average: f32,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// RatingControl. Arrows change it; choosing the star it is at takes the rating away.
#[derive(Default)]
pub struct RatingControl;

const STAR: &str = "M12 3.5l2.6 5.4 5.9.8-4.3 4.1 1 5.8L12 16.8l-5.2 2.8 1-5.8-4.3-4.1 5.9-.8z";

#[view]
impl View for RatingControl {
    type Props = RatingProps;
    fn render(&self, props: Props<RatingProps>) -> Template {
        // What the pointer is over.
        let over = Value::new(None::<u8>);
        let can = {
            let props = props.clone();
            move || !props.disabled() && !props.read_only()
        };
        let keys = {
            let (props, can) = (props.clone(), can.clone());
            move |event: &Event| {
                let now = props.bind().get();
                let to = match &*event.key.key {
                    "ArrowRight" | "ArrowUp" => (now + 1).min(props.max()),
                    "ArrowLeft" | "ArrowDown" => now.saturating_sub(1),
                    "Home" | "Delete" | "Backspace" => 0,
                    "End" => props.max(),
                    _ => return,
                };
                if can() {
                    event.prevent_default();
                    props.bind().set(to);
                }
            }
        };
        let stars = {
            let props = props.clone();
            move || (1..=props.max()).collect::<Vec<_>>()
        };
        let star = {
            let (props, over, can) = (props.clone(), over.clone(), can.clone());
            move |i: u8| {
                // How much of the star is filled, and whether that is the average.
                let filled = {
                    let (props, over) = (props.clone(), over.clone());
                    move || {
                        let own = over.get().unwrap_or_else(|| props.bind().get());
                        if own > 0 || props.average() <= 0.0 {
                            (if i <= own { 1.0 } else { 0.0 }, false)
                        } else {
                            ((props.average() - f32::from(i - 1)).clamp(0.0, 1.0), true)
                        }
                    }
                };
                let (props, over, out, can) = (props.clone(), over.clone(), over.clone(), can.clone());
                let may = can.clone();
                // A rating that is only shown, such as the average, is in the text's colour.
                let ink = if props.read_only() { FULL_SHOWN } else { FULL };
                let drawn = move || {
                    let (part, is_average) = filled();
                    let ink = if is_average { FULL_SHOWN } else { ink.clone() };
                    if part >= 1.0 {
                        return template! { <icon path={STAR} style={[STAR_INK, ink]} /> };
                    }
                    let width = 16.0 * part;
                    template! {
                        <box style={[STAR_INK, BASE]}>
                            <icon path={STAR} stroke={1.4} style={STAR_INK} />
                            {(part > 0.0).then(|| {
                                let ink = ink.clone();
                                template! {
                                    <box style={[PART, css! { width: {width}px; }]}>
                                        <icon path={STAR} style={[STAR_INK, ink]} />
                                    </box>
                                }
                            })}
                        </box>
                    }
                };
                template! {
                    <box
                        style={STAR_BOX}
                        on:pointerenter={|_| {
                            if may() {
                                over.set(Some(i));
                            }
                        }}
                        on:pointerleave={|_| out.set(None)}
                        on:click={|_| {
                            if can() {
                                props.bind().set(if props.bind().get() == i { 0 } else { i });
                            }
                        }}
                    >
                        {drawn()}
                    </box>
                }
            }
        };
        template! {
            <box style={[LINE, props.style()]}>
                <box
                    role="slider" label={format!("{}, {} of {}", props.label(), props.bind().get(), props.max())}
                    focusable={!props.disabled() && !props.read_only()}
                    range={Range { now: props.bind().get().into(), min: 0.0, max: props.max().into() }}
                    style={[STARS, if props.disabled() { FADED } else { Style::NONE }]} on:keydown={|e| keys(e)}
                >
                    {repeat(stars(), |i| *i, star.clone())}
                </box>
                {(!props.caption().is_empty()).then(|| template! { <text style={CAPTION}>{props.caption()}</text> })}
            </box>
        }
    }
}
const STARS: Style = css! {
    display: flex; gap: 8px; border-radius: $radius;
    &:focus-visible { outline: 2px solid $focus-outer; outline-offset: 2px; }
};
const FADED: Style = css! { opacity: 0.4; };
const STAR_BOX: Style = css! { display: flex; align-items: center; justify-content: center; position: relative; width: 20px; height: 24px; };
const STAR_INK: Style = css! { flex-shrink: 0; width: 16px; height: 16px; color: $text-2; };
const BASE: Style = css! { display: flex; position: relative; };
const PART: Style = css! { position: absolute; left: 0; top: 0; height: 16px; overflow: hidden; display: flex; };
const FULL: Style = css! { color: $accent; };
const FULL_SHOWN: Style = css! { color: $ink; };
const CAPTION: Style = css! { font-family: $sans; font-size: $text-small; color: $text-2; };
