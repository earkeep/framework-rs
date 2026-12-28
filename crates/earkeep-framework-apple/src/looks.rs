//! How each component looks. Colours, sizes and fonts are all tokens.

use earkeep_framework::{
    prelude::*,
    scene::{Point, Rect},
    tree::Painter,
};
use earkeep_framework_kit::{
    calendar::CalendarLook,
    looks::*,
    menu::MenuLook,
    menu_bar::MenuBarLook,
    number::NumberLook,
    outline::OutlineLook,
    sheet::{PopoverLook, SheetLook},
    split::SplitLook,
    suggest::{SuggestLook, TokensLook},
    time::{TimeFieldLook, TimeLook, WheelLook},
};

use crate::{segmented::SegmentedLook, slider::GlassSliderLook, switch::GlassSwitchLook, theme::token};

const fn surface(base: Style, icon: Style) -> Surface {
    Surface { base, text: Style::NONE, icon }
}

/// A push button. Heights and corners of the other sizes are in [`size`](crate::size).
pub static BUTTON: ButtonLook = ButtonLook {
    base: css! {
        height: $control-height; padding: 0 $control-padding; border-radius: $radius; font-family: $sans;
        font-size: $text-size; font-weight: 400; white-space: nowrap; cursor: default;
        transition: transform 120ms ease;
        &:active { transform: scale(0.97); } &:disabled { opacity: 0.4; }
    },
    kinds: [
        surface(
            css! { background: $accent; color: $on-accent; &:active { background: $accent-strong; } },
            css! { color: $on-accent; },
        ),
        surface(
            css! { background: $control; color: $ink; &:active { background: $control-press; } },
            css! { color: $ink; },
        ),
        surface(css! { color: $accent; &:hover { background: $well; } }, css! { color: $accent; }),
        surface(
            css! { background: $danger-soft; color: $danger-ink; &:active { opacity: 0.7; } },
            css! { color: $danger-ink; },
        ),
    ],
};

pub static ICON_BUTTON: IconButtonLook = IconButtonLook {
    base: css! {
        width: 28px; height: $control-height; border-radius: $radius; cursor: default;
        &:hover { background: $well; } &:active { background: $well; transform: scale(0.94); }
        &:disabled { opacity: 0.35; }
    },
    on: css! { background: $well; },
    icon: css! { width: 16px; height: 16px; color: $text-2; },
    icon_on: css! { color: $accent; },
};

/// A button of a toolbar, round, on the glass of its [`ToolbarGroup`](crate::ToolbarGroup).
pub static TOOLBAR_BUTTON: IconButtonLook = IconButtonLook {
    base: css! {
        width: 34px; height: $toolbar-item; border-radius: 15px; cursor: default; transition: transform 120ms ease;
        &:hover { background: $well; } &:active { background: $well; transform: scale(1.08); }
        &:disabled { opacity: 0.35; }
    },
    on: css! { background: $well; },
    icon: css! { width: 17px; height: 17px; color: $ink; },
    icon_on: css! { color: $accent; },
};

/// The knob is a capsule, and turns into glass while it is held.
pub static SWITCH: GlassSwitchLook = GlassSwitchLook {
    track: css! {
        display: block; flex-shrink: 0; width: 54px; height: 24px; padding: 2px; border-radius: 12px; background: $well;
        cursor: default; transition: background 180ms ease; &:disabled { opacity: 0.45; }
    },
    track_on: css! { background: $accent; },
    thumb: css! {
        width: 32px; height: 20px; border-radius: 10px; background: $knob; box-shadow: 0 1px 3px $shadow-strong;
        transition: transform 260ms cubic-bezier(0.3, 1.5, 0.6, 1);
    },
    thumb_on: css! { transform: translate(18px, 0px); },
    thumb_held: css! {
        background: $glass-knob; backdrop-filter: blur(1px) saturate(160%); glass: refraction(7px) rim(0.9); transform: scale(1.3);
        box-shadow: 0 0 0 0.5px $glass-rim, 0 0 0 1px $glass-edge, 0 4px 14px $shadow-strong;
    },
    thumb_held_on: css! {
        background: $glass-knob; backdrop-filter: blur(1px) saturate(160%); glass: refraction(7px) rim(0.9); transform: translate(18px, 0px) scale(1.3);
        box-shadow: 0 0 0 0.5px $glass-rim, 0 0 0 1px $glass-edge, 0 4px 14px $shadow-strong;
    },
};

/// The mini switch for a row of a grouped form.
pub static MINI_SWITCH: GlassSwitchLook = GlassSwitchLook {
    track: css! {
        display: block; flex-shrink: 0; width: 36px; height: 16px; padding: 2px; border-radius: 8px; background: $well;
        cursor: default; transition: background 180ms ease; &:disabled { opacity: 0.45; }
    },
    track_on: css! { background: $accent; },
    thumb: css! {
        width: 21px; height: 12px; border-radius: 6px; background: $knob; box-shadow: 0 1px 2px $shadow-strong;
        transition: transform 260ms cubic-bezier(0.3, 1.5, 0.6, 1);
    },
    thumb_on: css! { transform: translate(11px, 0px); },
    thumb_held: css! {
        background: $glass-knob; backdrop-filter: blur(1px) saturate(160%); glass: refraction(7px) rim(0.9); transform: scale(1.3);
        box-shadow: 0 0 0 0.5px $glass-rim, 0 0 0 1px $glass-edge, 0 2px 8px $shadow-strong;
    },
    thumb_held_on: css! {
        background: $glass-knob; backdrop-filter: blur(1px) saturate(160%); glass: refraction(7px) rim(0.9); transform: translate(11px, 0px) scale(1.3);
        box-shadow: 0 0 0 0.5px $glass-rim, 0 0 0 1px $glass-edge, 0 2px 8px $shadow-strong;
    },
};

pub static CHECKBOX: CheckboxLook = CheckboxLook {
    row: css! { gap: 6px; justify-content: flex-start; cursor: default; border-radius: $radius-small; &:disabled { opacity: 0.45; } },
    mark: css! {
        display: flex; align-items: center; justify-content: center; flex-shrink: 0; width: 16px; height: 16px;
        border-radius: 5px; background: $card; box-shadow: 0 0 0 0.5px $text-3, 0 1px 1px $shadow; transition: background 120ms ease;
    },
    mark_on: css! { background: $accent; box-shadow: 0 0 0 0.5px $accent; },
    check: css! {
        width: 13px; height: 13px; color: $on-accent; transition: opacity 120ms ease, transform 120ms ease;
        @starting { opacity: 0; transform: scale(0.6); } @leaving { opacity: 0; transform: scale(0.6); }
    },
    text: css! { font-family: $sans; font-size: $text-size; color: $ink; font-weight: 400; },
};

pub static RADIO: ChoiceLook = ChoiceLook {
    group: css! { display: flex; flex-direction: column; align-items: flex-start; gap: 8px; },
    item: css! { gap: 7px; cursor: default; border-radius: 8px; &:disabled { opacity: 0.45; } },
    item_on: Style::NONE,
    mark: Some(css! {
        flex-shrink: 0; width: 16px; height: 16px; border: 0px solid $accent; border-radius: 8px; background: $card;
        box-shadow: 0 0 0 0.5px $text-3, 0 1px 1px $shadow; transition: border-width 120ms ease, background 120ms ease;
    }),
    mark_on: css! { border-width: 5px; background: $on-accent; box-shadow: 0 0 0 0px $accent; },
    check: None,
    text: css! { font-family: $sans; font-size: $text-size; color: $ink; font-weight: 400; },
    text_on: Style::NONE,
};

/// The chosen segment is marked by a pill of the accent that slides to it.
pub static SEGMENTED: SegmentedLook = SegmentedLook {
    group: css! {
        display: grid; grid-auto-flow: column; grid-auto-columns: 1fr; position: relative; border-radius: $radius;
        background: $control;
    },
    large: css! { border-radius: 999px; },
    // Positioned, to lie above the pill.
    item: css! {
        position: relative; gap: 5px; height: $control-height; padding: 0 12px; border-radius: $radius; cursor: default;
        &:disabled { opacity: 0.45; }
    },
    // Comes under the text once the pill is there, so that the text has its ground without the pill.
    item_on: css! { background: $accent; transition: background 1ms linear 270ms; },
    pill: css! {
        position: absolute; left: 0px; top: 0px; bottom: 0px; border-radius: $radius; background: $accent; pointer-events: none;
        transition: transform 280ms cubic-bezier(0.3, 1.25, 0.5, 1);
    },
    item_held: css! {
        background: $glass-clear; backdrop-filter: blur(1px) saturate(160%); glass: refraction(7px) rim(0.9);
        box-shadow: 0 0 0 0.5px $glass-rim, 0 0 0 1px $glass-edge, 0 4px 12px $shadow-strong;
    },
    text: css! {
        font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; white-space: nowrap;
    },
    // Gets light as the pill comes under it. Dark again it is at once: glass over it is light.
    text_on: css! { color: $on-accent; transition: color 150ms linear; },
    icon: css! { width: 15px; height: 15px; color: $ink; },
    icon_on: css! { color: $on-accent; transition: color 150ms linear; },
};

/// The switch between the panes of a tab view: a capsule in the middle of the top edge.
pub static TABS: ChoiceLook = ChoiceLook {
    group: css! { display: flex; align-self: center; padding: 3px; border-radius: 16px; background: $well; },
    item: css! {
        height: 24px; padding: 0 16px; border-radius: 12px; cursor: default; transition: background 180ms ease, box-shadow 180ms ease;
        &:disabled { opacity: 0.45; }
    },
    item_on: css! { background: $thumb; box-shadow: 0 0 0 0.5px $glass-edge, 0 1px 3px $shadow; },
    mark: None,
    mark_on: Style::NONE,
    check: None,
    text: css! { font-family: $sans; font-size: $text-size; font-weight: 500; color: $ink; white-space: nowrap; },
    text_on: Style::NONE,
};

/// The sidebar: a pane of glass that floats over the content, inset from the window's edges.
pub static NAVIGATION: NavigationLook = NavigationLook {
    group: css! {
        display: flex; flex-direction: column; flex-shrink: 0; gap: 2px; width: 200px; margin: 8px; padding: 10px 8px;
        border-radius: $radius-sidebar; background: $glass-thick; backdrop-filter: blur($glass-blur) saturate(180%); glass: refraction(14px) rim(0.6); box-shadow: 0 0 0 0.5px $glass-edge, 0 6px 24px $shadow;
    },
    item: css! {
        justify-content: flex-start; gap: 8px; height: 28px; padding: 0 8px; border-radius: 10px; cursor: default;
        &:hover { background: $soft; }
    },
    item_on: css! { background: $well; },
    pill: Style::NONE,
    pill_on: Style::NONE,
    icon: css! { width: 16px; height: 16px; color: $accent; },
    icon_on: css! { color: $accent-ink; },
    text: css! { font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; white-space: nowrap; },
    text_on: css! { color: $accent-ink; font-weight: 600; },
    mark: None,
    mark_on: Style::NONE,
};

/// A tab bar: a capsule of glass with the places side by side.
pub static TAB_BAR: NavigationLook = NavigationLook {
    group: css! {
        display: flex; align-self: center; gap: 2px; padding: 4px; border-radius: 30px; background: $glass; backdrop-filter: blur($glass-blur) saturate(180%); glass: refraction(14px) rim(0.6);
        box-shadow: 0 0 0 0.5px $glass-rim, 0 0 0 1px $glass-edge, 0 8px 28px $shadow;
    },
    item: css! {
        display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 2px; min-width: 76px;
        height: 48px; padding: 0 10px; border-radius: 24px; cursor: default; transition: transform 140ms ease, background 200ms ease;
        &:hover { background: $soft; } &:active { transform: scale(1.06); }
    },
    item_on: css! { background: $well; },
    pill: Style::NONE,
    pill_on: Style::NONE,
    icon: css! { width: 20px; height: 20px; color: $ink; },
    icon_on: css! { color: $accent; },
    text: css! { font-family: $sans; font-size: 10px; font-weight: 500; color: $ink; white-space: nowrap; },
    text_on: css! { color: $accent-ink; font-weight: 600; },
    mark: None,
    mark_on: Style::NONE,
};

pub static SLIDER: GlassSliderLook = GlassSliderLook {
    area: css! { height: 22px; padding: 0 10px; border-radius: 11px; min-width: 100px; },
    disabled: css! { opacity: 0.45; },
    rail: css! { position: relative; height: 22px; },
    track: css! { position: absolute; left: -10px; right: -10px; top: 8px; height: 6px; border-radius: 3px; background: $well; },
    fill: css! { position: absolute; left: -10px; top: 8px; height: 6px; padding-right: 10px; border-radius: 3px; background: $accent; },
    tick: css! { position: absolute; top: 17px; width: 3px; height: 3px; margin-left: -1px; border-radius: 2px; background: $text-3; },
    tick_text: css! { font-family: $sans; font-size: 10px; color: $text-2; white-space: nowrap; },
    ticks: css! { display: flex; justify-content: space-between; margin-top: 2px; },
    thumb: css! {
        position: absolute; top: 3px; width: 20px; height: 16px; margin-left: -10px; border-radius: 8px; background: $knob;
        box-shadow: 0 0 0 0.5px $border, 0 1px 4px $shadow-strong; transition: transform 260ms cubic-bezier(0.3, 1.5, 0.6, 1);
    },
    thumb_held: css! {
        background: $glass-knob; backdrop-filter: blur(1px) saturate(160%); glass: refraction(7px) rim(0.9); transform: scale(1.35);
        box-shadow: 0 0 0 0.5px $glass-rim, 0 0 0 1px $glass-edge, 0 4px 14px $shadow-strong;
    },
};

pub static TEXT_FIELD: FieldLook = FieldLook {
    column: css! { display: flex; flex-direction: column; gap: 5px; min-width: 0; },
    label: css! { font-family: $sans; font-size: $text-size; color: $ink; },
    label_up: Style::NONE,
    label_focus: Style::NONE,
    label_error: Style::NONE,
    is_label_inside: false,
    input: css! {
        height: $control-height; padding: 0 8px; border: 0.5px solid $text-3; border-radius: 6px; background: $card;
        font-family: $sans; font-size: $text-size; color: $ink;
        &:focus { border-color: $accent; outline: 3px solid $accent-soft; } &:disabled { opacity: 0.5; }
    },
    input_error: css! { border-color: $danger; &:focus { border-color: $danger; outline: 3px solid $danger-soft; } },
    hint: css! { font-family: $sans; font-size: $text-small; color: $text-2; },
    hint_error: css! { color: $danger-ink; },
};

pub static POPUP: PopupLook = PopupLook {
    list: css! {
        display: flex; flex-direction: column; padding: 5px; border-radius: $radius-menu; background: $glass-thick; backdrop-filter: blur($glass-blur) saturate(180%); glass: refraction(14px) rim(0.6);
        box-shadow: 0 0 0 0.5px $glass-rim, 0 0 0 1px $glass-edge, 0 10px 32px $shadow-strong;
        transition: opacity 120ms ease-out; @starting { opacity: 0; } @leaving { opacity: 0; }
    },
    item: css! {
        flex-shrink: 0; justify-content: flex-start; gap: 6px; height: 24px; padding: 0 10px 0 6px; border-radius: 8px;
        cursor: default;
        &:hover { background: $accent-soft; } &:focus { background: $accent-soft; outline: 0px solid $accent; }
        &:disabled { opacity: 0.4; }
    },
    item_on: Style::NONE,
    item_danger: css! { &:hover { background: $danger-soft; } &:focus { background: $danger-soft; } },
    text: css! { flex: 1; font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; white-space: nowrap; },
    text_on: Style::NONE,
    text_danger: css! { color: $danger-ink; },
    icon: css! { width: 14px; height: 14px; flex-shrink: 0; color: $ink; },
    icon_on: Style::NONE,
    icon_danger: css! { color: $danger-ink; },
    keys: css! { margin-left: 24px; font-family: $sans; font-size: $text-size; font-weight: 400; color: $text-2; },
    item_height: 24.0,
    edges: 10.0,
    press: None,
};

pub static SELECT: SelectLook = SelectLook {
    column: css! { display: flex; flex-direction: column; gap: 5px; min-width: 0; },
    label: css! { font-family: $sans; font-size: $text-size; color: $ink; },
    button: css! {
        justify-content: space-between; gap: 8px; height: $control-height; padding: 0 6px 0 10px; border-radius: $radius;
        background: $control; cursor: default;
        &:active { background: $control-press; } &:disabled { opacity: 0.4; }
    },
    text: css! { font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; white-space: nowrap; },
    chevron: css! { width: 14px; height: 14px; color: $ink; },
    popup: &POPUP,
};

pub static PROGRESS: ProgressLook = ProgressLook {
    track: css! { height: 6px; border-radius: 3px; background: $well; overflow: hidden; },
    fill: css! { height: 100%; border-radius: 3px; background: $accent; transition: width 200ms ease; },
    canvas: css! { width: 100%; height: 100%; color: $accent; },
};

/// Eight spokes that light up one after another.
fn spokes(p: &mut Painter) {
    const COUNT: usize = 8;
    let ((w, h), color) = (p.size(), p.foreground());
    let now = (p.animate() * 10.0) as usize;
    let (middle, thick) = (Point::new(w / 2.0, h / 2.0), w * 0.11);
    for i in 0..COUNT {
        let age = (now + COUNT - i % COUNT) % COUNT;
        let color = color.fade(1.0 - age as f32 / COUNT as f32 * 0.8);
        p.turned(middle, std::f32::consts::TAU * i as f32 / COUNT as f32, |p| {
            p.rect(Rect::new(middle.x - thick / 2.0, 0.0, thick, h * 0.3), color, thick / 2.0);
        });
    }
}
pub static SPINNER: SpinnerLook =
    SpinnerLook { canvas: css! { width: 32px; height: 32px; color: $text-2; }, draw: spokes };

pub static CARD: Style = css! {
    display: flex; flex-direction: column; gap: 12px; padding: 16px; border-radius: $radius-card; background: $card;
    box-shadow: 0 0 0 0.5px $border;
};

pub static ROWS: Style = css! {
    display: flex; flex-direction: column; border-radius: $radius-card; background: $card; box-shadow: 0 0 0 0.5px $border;
    // It is cut off at its corners, not at the end of what scrolls it.
    overflow: hidden; flex-shrink: 0;
};
pub static ROW: RowLook = RowLook {
    row: css! {
        display: flex; align-items: center; justify-content: flex-start; gap: 10px; width: 100%; min-height: 40px;
        margin-top: -1px; padding: 7px 14px; border-top: 1px solid $border;
    },
    button: css! { cursor: default; &:active { background: $well; } },
    icon: css! { width: 18px; height: 18px; color: $accent; },
    texts: css! { display: flex; flex-direction: column; align-items: flex-start; flex: 1; min-width: 0; gap: 1px; },
    title: css! { font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; },
    detail: css! { font-family: $sans; font-size: $text-small; font-weight: 400; color: $text-2; },
    press: None,
};

pub static DIALOG: DialogLook = DialogLook {
    backdrop: css! {
        display: flex; align-items: center; justify-content: center; padding: 20px; background: $scrim; padding-top: max(20px, env(safe-area-inset-top)); padding-bottom: max(20px, env(keyboard-inset-height));
        transition: opacity 140ms ease-out; @starting { opacity: 0; } @leaving { opacity: 0; }
    },
    panel: css! {
        display: flex; flex-direction: column; width: 260px; max-width: 100%; padding: 20px 16px 16px; border-radius: $radius-panel;
        background: $glass-thick; backdrop-filter: blur($glass-blur) saturate(180%); glass: refraction(14px) rim(0.6);
        box-shadow: 0 0 0 0.5px $glass-rim, 0 0 0 1px $glass-edge, 0 20px 60px $shadow-strong;
        transition: transform 180ms ease-out; @starting { transform: scale(1.06); } @leaving { transform: scale(1.06); }
    },
    title: css! { padding: 0 4px; font-family: $sans; font-size: $text-size; font-weight: 700; color: $ink; },
    body: css! { margin-top: 10px; padding: 0 4px; font-family: $sans; font-size: $text-size; color: $ink; },
    actions: css! { display: grid; grid-auto-flow: column; grid-auto-columns: 1fr; gap: 8px; margin-top: 18px; },
};

const TAG: Style = css! {
    display: block; align-self: center; padding: 2px 8px; border-radius: 9px; font-family: $sans; font-size: $text-small;
    font-weight: 600; white-space: nowrap;
};
pub static BADGE: BadgeLook = BadgeLook {
    base: TAG,
    tones: [
        css! { background: $well; color: $ink; },
        css! { background: $accent-soft; color: $accent-ink; },
        css! { background: $success-soft; color: $success-ink; },
        css! { background: $warning-soft; color: $warning-ink; },
        css! { background: $danger-soft; color: $danger-ink; },
    ],
};

pub static BANNER: BannerLook = BannerLook {
    base: css! {
        display: flex; align-items: center; gap: 10px; padding: 10px 12px; border-radius: $radius-card; background: $card;
        box-shadow: 0 0 0 0.5px $border;
    },
    tones: [
        surface(Style::NONE, css! { width: 18px; height: 18px; color: $text-2; }),
        surface(Style::NONE, css! { width: 18px; height: 18px; color: $accent; }),
        surface(Style::NONE, css! { width: 18px; height: 18px; color: $success; }),
        surface(Style::NONE, css! { width: 18px; height: 18px; color: $warning; }),
        surface(Style::NONE, css! { width: 18px; height: 18px; color: $danger; }),
    ],
    texts: css! { display: flex; flex-direction: column; flex: 1; min-width: 0; gap: 1px; },
    title: css! { font-family: $sans; font-size: $text-size; font-weight: 600; color: $ink; },
    text: css! { font-family: $sans; font-size: $text-small; color: $text-2; },
    close: css! { width: 20px; height: 20px; border-radius: 10px; cursor: default; &:hover { background: $well; } },
    close_icon: css! { width: 12px; height: 12px; },
};

pub static TOOLTIP: TooltipLook = TooltipLook {
    bubble: css! {
        padding: 3px 8px; border-radius: 8px; background: $glass-thick; backdrop-filter: blur($glass-blur) saturate(180%); glass: refraction(14px) rim(0.6); color: $ink; font-family: $sans;
        font-size: $text-small; white-space: nowrap; box-shadow: 0 0 0 0.5px $border, 0 3px 10px $shadow-strong;
        transition: opacity 120ms ease 700ms; @starting { opacity: 0; } @leaving { opacity: 0; transition-delay: 0ms; }
    },
};

pub static SHEET: SheetLook = SheetLook {
    backdrop: css! {
        display: flex; align-items: center; justify-content: center; padding: 24px; background: $scrim; padding-top: max(24px, env(safe-area-inset-top)); padding-bottom: max(24px, env(keyboard-inset-height));
        transition: opacity 160ms ease-out; @starting { opacity: 0; } @leaving { opacity: 0; }
    },
    panel: css! {
        display: flex; flex-direction: column; gap: 14px; width: 440px; max-width: 100%; max-height: 100%; padding: 22px;
        border-radius: $radius-panel; background: $glass-thick; backdrop-filter: blur($glass-blur) saturate(180%); glass: refraction(14px) rim(0.6);
        box-shadow: 0 0 0 0.5px $glass-rim, 0 0 0 1px $glass-edge, 0 24px 64px $shadow-strong;
        transition: transform 220ms ease-out; @starting { transform: translate(0px, -16px); } @leaving { transform: translate(0px, -16px); }
    },
    title: css! { font-family: $sans; font-size: $title-size; font-weight: 700; color: $ink; },
    body: css! { display: flex; flex-direction: column; gap: 10px; min-height: 0; overflow-y: auto; },
    actions: css! { display: flex; justify-content: flex-end; gap: 8px; },
};

pub static POPOVER: PopoverLook = PopoverLook {
    bubble: css! {
        display: flex; flex-direction: column; gap: 10px; width: 260px; padding: 14px; border-radius: $radius-popover;
        background: $glass-thick; backdrop-filter: blur($glass-blur) saturate(180%); glass: refraction(14px) rim(0.6); overflow-y: auto;
        box-shadow: 0 0 0 0.5px $glass-rim, 0 0 0 1px $glass-edge, 0 10px 36px $shadow-strong;
        transition: opacity 140ms ease-out; @starting { opacity: 0; } @leaving { opacity: 0; }
    },
    arrow: Some(css! {
        width: 12px; height: 12px; background: $glass-thick; transform: rotate(45deg); z-index: -1; @media (prefers-reduced-transparency: reduce) { background: $card; }
        box-shadow: 0 0 0 1px $glass-edge; transition: opacity 140ms ease-out; @starting { opacity: 0; } @leaving { opacity: 0; }
    }),
    width: 260.0,
    room: 180.0,
    apart: 10.0,
};

/// Tables and outline views.
pub static OUTLINE: OutlineLook = OutlineLook {
    frame: css! {
        display: flex; flex-direction: column; min-height: 0; min-width: 0; border-radius: $radius-card; background: $card;
        box-shadow: 0 0 0 0.5px $border; overflow: hidden;
    },
    header: css! { display: flex; flex-shrink: 0; padding: 0 8px; border-bottom: 1px solid $border; },
    head: css! {
        flex: 1; justify-content: flex-start; gap: 4px; min-width: 0; height: 28px; padding: 0 6px; border-radius: 6px;
        cursor: default; &:hover { background: $soft; }
    },
    head_text: css! { font-family: $sans; font-size: $text-small; font-weight: 500; color: $text-2; white-space: nowrap; },
    head_text_sorted: css! { color: $ink; font-weight: 600; },
    sort_icon: css! { width: 12px; height: 12px; color: $text-2; },
    handle: css! {
        display: flex; justify-content: center; align-items: center; position: absolute; right: -8px; top: 0px; width: 16px;
        height: 28px; z-index: 1; cursor: col-resize;
    },
    handle_line: css! { width: 1px; height: 14px; background: $border; },
    body: css! { display: flex; flex-direction: column; flex: 1; min-height: 0; padding: 4px 8px 8px; overflow-y: auto; },
    row: css! { display: flex; flex-shrink: 0; align-items: center; height: 24px; border-radius: 6px; cursor: default; },
    row_alt: css! { background: $stripe; },
    row_on: css! { background: $selection; },
    row_on_idle: css! { background: $selection-idle; },
    cell: css! { display: flex; align-items: center; gap: 4px; min-width: 0; padding: 0 6px; overflow: hidden; },
    cell_end: css! { justify-content: flex-end; },
    text: css! { font-family: $sans; font-size: $text-size; color: $ink; white-space: nowrap; text-overflow: ellipsis; },
    text_on: css! { color: $on-accent; },
    icon: css! { width: 16px; height: 16px; flex-shrink: 0; color: $accent; },
    icon_on: css! { color: $on-accent; },
    disclosure: css! {
        display: flex; flex-shrink: 0; align-items: center; justify-content: center; width: 16px; height: 16px; cursor: default;
    },
    disclosure_icon: css! { width: 12px; height: 12px; color: $text-2; transition: transform 140ms ease; },
    disclosure_icon_on: css! { color: $on-accent; },
    indent: 13.0,
};

pub static SPLIT: SplitLook = SplitLook {
    frame: css! { align-items: stretch; },
    first: css! { display: flex; flex-direction: column; min-width: 0; min-height: 0; overflow: hidden; },
    second: css! { display: flex; flex-direction: column; flex: 1; min-width: 0; min-height: 0; overflow: hidden; },
    divider: css! {
        display: flex; flex-shrink: 0; justify-content: center; width: 17px; margin: 0 -8px; z-index: 1; cursor: col-resize;
    },
    divider_stacked: css! {
        display: flex; flex-shrink: 0; flex-direction: column; justify-content: center; height: 17px; margin: -8px 0;
        z-index: 1; cursor: row-resize;
    },
    line: css! { width: 1px; height: 100%; background: $border; },
    line_stacked: css! { height: 1px; width: 100%; background: $border; },
    line_held: css! { background: $accent; },
};

pub static MENU: MenuLook = MenuLook {
    backdrop: Style::NONE,
    list: css! {
        display: flex; flex-direction: column; padding: 5px; border-radius: $radius-menu; background: $glass-thick; backdrop-filter: blur($glass-blur) saturate(180%); glass: refraction(14px) rim(0.6);
        box-shadow: 0 0 0 0.5px $glass-rim, 0 0 0 1px $glass-edge, 0 10px 32px $shadow-strong;
        transition: opacity 120ms ease-out; @starting { opacity: 0; } @leaving { opacity: 0; }
    },
    item: css! {
        flex-shrink: 0; justify-content: flex-start; gap: 6px; height: 24px; padding: 0 10px 0 6px; border-radius: 8px;
        cursor: default;
        &:hover { background: $accent-soft; } &:focus { background: $accent-soft; outline: 0px solid $accent; }
        &:disabled { opacity: 0.4; }
    },
    item_open: css! { background: $accent-soft; },
    text: css! { flex: 1; font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; white-space: nowrap; },
    text_danger: css! { color: $danger-ink; },
    icon: css! { width: 14px; height: 14px; flex-shrink: 0; color: $ink; },
    icon_danger: css! { color: $danger-ink; },
    radio: None,
    keys: css! { margin-left: 24px; font-family: $sans; font-size: $text-size; font-weight: 400; color: $text-2; },
    chevron: css! { width: 12px; height: 12px; flex-shrink: 0; color: $text-2; },
    separator: css! { flex-shrink: 0; height: 1px; margin: 5px 10px; background: $border; },
    header: css! {
        padding: 4px 10px 2px 26px; font-family: $sans; font-size: $text-small; font-weight: 600; color: $text-2;
    },
    item_height: 24.0,
    separator_height: 11.0,
    edges: 10.0,
    width: 220.0,
    press: None,
};

/// For a window without a menu bar of the system above it.
pub static MENU_BAR: MenuBarLook = MenuBarLook {
    bar: css! {
        display: flex; align-items: center; gap: 2px; height: 30px; padding: 0 8px; background: $glass; backdrop-filter: blur($glass-blur) saturate(180%);
        border-bottom: 1px solid $border;
    },
    title: css! {
        height: 22px; padding: 0 10px; border-radius: 8px; font-family: $sans; font-size: $text-size; font-weight: 500;
        color: $ink; white-space: nowrap; cursor: default; &:hover { background: $soft; }
    },
    title_open: css! { background: $well; },
    menu: &MENU,
};

pub static COMBO_BOX: SuggestLook = SuggestLook {
    column: css! { display: flex; flex-direction: column; gap: 5px; min-width: 0; },
    label: css! { font-family: $sans; font-size: $text-size; color: $ink; },
    row: css! { display: flex; align-items: center; gap: 3px; },
    input: css! {
        flex: 1; min-width: 0; height: $control-height; padding: 0 8px; border: 0.5px solid $text-3; border-radius: 6px;
        background: $card; font-family: $sans; font-size: $text-size; color: $ink;
        &:focus { border-color: $accent; outline: 3px solid $accent-soft; } &:disabled { opacity: 0.5; }
    },
    button: css! {
        flex-shrink: 0; width: 22px; height: $control-height; border-radius: $radius; background: $control; cursor: default; &:active { background: $control-press; }
    },
    icon: css! { width: 14px; height: 14px; color: $ink; },
    glyph: Some("M6 9l6 6 6-6"),
    is_toggle: true,
    popup: &POPUP,
};

pub static TOKEN_FIELD: TokensLook = TokensLook {
    column: css! { display: flex; flex-direction: column; gap: 5px; min-width: 0; },
    label: css! { font-family: $sans; font-size: $text-size; color: $ink; },
    field: css! {
        display: flex; flex-wrap: wrap; align-items: center; gap: 4px; min-height: $control-height; padding: 3px 6px;
        border: 0.5px solid $text-3; border-radius: 8px; background: $card;
    },
    token: css! {
        display: flex; align-items: center; gap: 3px; height: 18px; padding: 0 3px 0 8px; border-radius: 9px;
        background: $accent-soft; &:focus { background: $accent-soft; outline: 2px solid $accent; }
    },
    text: css! { font-family: $sans; font-size: $text-size; color: $ink; white-space: nowrap; },
    remove: css! { width: 16px; height: 16px; border-radius: 8px; cursor: default; &:hover { background: $well; } },
    icon: css! { width: 9px; height: 9px; color: $ink; },
    input: css! {
        flex: 1; min-width: 80px; height: 20px; border: 0px solid transparent; background: transparent; font-family: $sans;
        font-size: $text-size; color: $ink;
    },
    popup: &POPUP,
};

/// A text field with a stepper beside it.
pub static NUMBER_FIELD: NumberLook = NumberLook {
    column: css! { display: flex; flex-direction: column; gap: 5px; min-width: 0; },
    label: css! { font-family: $sans; font-size: $text-size; color: $ink; },
    // A grid, so that the two buttons come to lie one above the other beside the field.
    row: css! {
        display: grid; grid-auto-flow: column; grid-template-rows: 12px 12px; column-gap: 4px; justify-content: start;
    },
    row_error: Style::NONE,
    input: css! {
        grid-row: span 2; min-width: 0; width: 72px; height: $control-height; padding: 0 8px; border: 0.5px solid $text-3;
        border-radius: 6px; background: $card; font-family: $sans; font-size: $text-size; color: $ink; text-align: right;
        &:focus { border-color: $accent; outline: 3px solid $accent-soft; } &:disabled { opacity: 0.5; }
    },
    input_error: css! { border-color: $danger; },
    button: css! {
        width: 20px; height: 11.5px; align-self: center; border-radius: 4px; background: $control; cursor: default;
        &:active { background: $control-press; } &:disabled { opacity: 0.35; }
    },
    icon: css! { width: 12px; height: 12px; color: $ink; },
    hint: css! { font-family: $sans; font-size: $text-small; color: $text-2; },
    hint_error: css! { color: $danger-ink; },
    down: crate::extras::DOWN,
    up: crate::extras::UP,
    has_buttons: true,
    up_first: true,
};

/// The textual date and time picker.
pub static TIME_FIELD: TimeFieldLook = TimeFieldLook {
    column: css! { display: flex; flex-direction: column; align-items: flex-start; gap: 5px; },
    label: css! { font-family: $sans; font-size: $text-size; color: $ink; },
    field: css! {
        display: flex; align-items: center; height: $control-height; padding: 0 6px; border: 0.5px solid $text-3;
        border-radius: 6px; background: $card;
    },
    disabled: css! { opacity: 0.45; },
    segment: css! {
        display: flex; align-items: center; justify-content: center; min-width: 22px; height: 18px; padding: 0 2px;
        border-radius: $radius-small; &:focus { background: $accent-soft; outline: 0px solid $accent; }
    },
    text: css! { font-family: $sans; font-size: $text-size; color: $ink; },
    placeholder: css! { color: $text-2; },
    separator: css! { font-family: $sans; font-size: $text-size; color: $ink; },
};

pub static TIME_PICKER: TimeLook = TimeLook {
    column: css! { display: flex; flex-direction: column; align-items: flex-start; gap: 5px; },
    label: css! { font-family: $sans; font-size: $text-size; color: $ink; },
    button: css! {
        display: flex; align-items: center; gap: 6px; height: $control-height; padding: 0 10px; border-radius: $radius;
        background: $control; cursor: default;
        &:disabled { opacity: 0.4; }
    },
    part: css! { display: flex; justify-content: center; min-width: 20px; },
    text: css! { font-family: $sans; font-size: $text-size; color: $ink; },
    placeholder: css! { color: $text-2; },
    divider: css! { width: 1px; height: 12px; background: $border; },
    backdrop: Style::NONE,
    flyout: css! {
        display: flex; flex-direction: column; border-radius: $radius-popover; background: $glass-thick; backdrop-filter: blur($glass-blur) saturate(180%); glass: refraction(14px) rim(0.6); padding: 8px;
        box-shadow: 0 0 0 0.5px $glass-rim, 0 0 0 1px $glass-edge, 0 10px 36px $shadow-strong;
        transition: opacity 140ms ease-out; @starting { opacity: 0; } @leaving { opacity: 0; }
    },
    columns: css! { display: flex; gap: 4px; },
    wheel: WheelLook {
        column: css! { display: flex; flex-direction: column; flex: 1; overflow: hidden; },
        item: css! { justify-content: center; height: 28px; border-radius: 8px; cursor: default; &:hover { background: $soft; } },
        item_on: css! { background: $accent; },
        text: css! { font-family: $sans; font-size: $text-size; color: $ink; },
        text_on: css! { color: $on-accent; font-weight: 600; },
        visible: 5,
    },
    actions: css! { display: flex; justify-content: flex-end; gap: 6px; padding-top: 6px; border-top: 1px solid $border; },
    action: css! { width: 40px; height: $control-height; border-radius: $radius; cursor: default; &:hover { background: $well; } },
    icon: css! { width: 14px; height: 14px; color: $ink; },
    middle: 78.0,
    width: 220.0,
};

/// The graphical date picker.
pub static CALENDAR: CalendarLook = CalendarLook {
    base: css! { display: flex; flex-direction: column; gap: 4px; width: 224px; },
    header: css! { display: flex; align-items: center; gap: 2px; },
    title: css! {
        flex: 1; justify-content: flex-start; gap: 4px; height: 24px; padding: 0 6px; border-radius: $radius;
        cursor: default; &:hover { background: $soft; }
    },
    title_text: css! { font-family: $sans; font-size: $text-size; font-weight: 700; color: $ink; white-space: nowrap; },
    title_icon: css! { width: 14px; height: 14px; color: $text-2; },
    nav: css! { width: 22px; height: 22px; border-radius: 11px; cursor: default; &:hover { background: $well; } },
    nav_icon: css! { width: 14px; height: 14px; color: $ink; },
    week: css! { display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); },
    weekday: css! { display: flex; justify-content: center; },
    weekday_text: css! { font-family: $sans; font-size: 10px; font-weight: 600; color: $text-2; },
    cell: css! { display: flex; justify-content: center; },
    cell_in_range: css! { background: $accent-soft; },
    cell_start: css! { border-radius: 13px 0 0 13px; background: $accent-soft; },
    cell_end: css! { border-radius: 0 13px 13px 0; background: $accent-soft; },
    day: css! { width: 26px; height: 26px; border-radius: 13px; cursor: default; &:hover { background: $well; } },
    day_today: Style::NONE,
    day_in_range: Style::NONE,
    day_selected: css! { background: $accent; &:hover { background: $accent; } },
    day_outside: Some(Style::NONE),
    text: css! { font-family: $sans; font-size: $text-size; color: $ink; },
    text_today: css! { color: $accent; font-weight: 700; },
    text_in_range: Style::NONE,
    text_selected: css! { color: $on-accent; font-weight: 600; },
    text_outside: css! { color: $text-3; },
    years: css! {
        display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 4px; max-height: 176px; overflow-y: auto;
    },
    year: css! { height: 26px; border-radius: 13px; cursor: default; &:hover { background: $well; } },
    year_selected: css! { background: $accent; },
    year_text: css! { font-family: $sans; font-size: $text-size; color: $ink; },
    year_text_selected: css! { color: $on-accent; },
    press: None,
};
