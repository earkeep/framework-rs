//! How each component looks. Colours, sizes and fonts are all tokens.

use earkeep_framework::{
    prelude::*,
    scene::{Point, Rect},
    tree::Painter,
};
use earkeep_kit::looks::*;

use crate::theme::token;

const fn surface(base: Style, icon: Style) -> Surface {
    Surface { base, text: Style::NONE, icon }
}

pub static BUTTON: ButtonLook = ButtonLook {
    base: css! {
        height: $control-height; padding: 0 $control-padding; border-radius: $radius; font-family: $sans;
        font-size: $text-size; font-weight: 500; white-space: nowrap; cursor: default;
        &:disabled { opacity: 0.4; }
    },
    kinds: [
        surface(
            css! { background: $accent; color: $on-accent; &:active { background: $accent-strong; } },
            css! { color: $on-accent; },
        ),
        surface(
            css! {
                background: $control; color: $ink; box-shadow: 0 0 0 0.5px $border, 0 1px 2px $shadow;
                &:active { background: $control-press; }
            },
            css! { color: $text-2; },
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
        &:hover { background: $well; } &:disabled { opacity: 0.35; }
    },
    on: css! { background: $well; },
    icon: css! { width: 16px; height: 16px; color: $text-2; },
    icon_on: css! { color: $accent; },
};

pub static SWITCH: SwitchLook = SwitchLook {
    track: css! {
        display: block; flex-shrink: 0; width: 38px; height: 22px; padding: 2px; border-radius: 11px; background: $well;
        cursor: default; transition: background 180ms ease; &:disabled { opacity: 0.45; }
    },
    track_on: css! { background: $accent; },
    thumb: css! {
        width: 18px; height: 18px; border-radius: 9px; background: $knob; box-shadow: 0 1px 3px $shadow-strong;
        transition: transform 180ms ease;
    },
    thumb_on: css! { transform: translate(16px, 0px); },
};

pub static CHECKBOX: CheckboxLook = CheckboxLook {
    row: css! { gap: 7px; justify-content: flex-start; cursor: default; border-radius: $radius-small; &:disabled { opacity: 0.45; } },
    mark: css! {
        display: flex; align-items: center; justify-content: center; flex-shrink: 0; width: 16px; height: 16px;
        border-radius: $radius-small; background: $control; box-shadow: 0 0 0 0.5px $text-3, 0 1px 1px $shadow;
    },
    mark_on: css! { background: $accent; box-shadow: 0 0 0 0.5px $accent; },
    check: css! { width: 13px; height: 13px; color: $on-accent; },
    text: css! { font-family: $sans; font-size: $text-size; color: $ink; font-weight: 400; },
};

pub static RADIO: ChoiceLook = ChoiceLook {
    group: css! { display: flex; flex-direction: column; align-items: flex-start; gap: 8px; },
    item: css! { gap: 7px; cursor: default; border-radius: 8px; &:disabled { opacity: 0.45; } },
    item_on: Style::NONE,
    mark: Some(css! {
        flex-shrink: 0; width: 16px; height: 16px; border: 0px solid $accent; border-radius: 8px; background: $control;
        box-shadow: 0 0 0 0.5px $text-3, 0 1px 1px $shadow;
    }),
    mark_on: css! { border-width: 5px; background: $on-accent; box-shadow: 0 0 0 0px $accent; },
    check: None,
    text: css! { font-family: $sans; font-size: $text-size; color: $ink; font-weight: 400; },
    text_on: Style::NONE,
};

pub static SEGMENTED: ChoiceLook = ChoiceLook {
    group: css! { display: flex; padding: 2px; border-radius: $radius; background: $well; },
    item: css! {
        flex: 1; height: 22px; padding: 0 12px; border-radius: $radius-small; cursor: default; &:disabled { opacity: 0.45; }
    },
    item_on: css! { background: $thumb; box-shadow: 0 1px 3px $shadow; },
    mark: None,
    mark_on: Style::NONE,
    check: None,
    text: css! { font-family: $sans; font-size: $text-size; font-weight: 500; color: $ink; white-space: nowrap; },
    text_on: Style::NONE,
};

/// On a Mac, tabs are segments in the middle of the top edge.
pub static TABS: ChoiceLook = ChoiceLook {
    group: css! { display: flex; align-self: center; padding: 3px; border-radius: 14px; background: $well; },
    item: css! { height: 22px; padding: 0 16px; border-radius: 11px; cursor: default; &:disabled { opacity: 0.45; } },
    item_on: css! { background: $thumb; box-shadow: 0 1px 3px $shadow; },
    mark: None,
    mark_on: Style::NONE,
    check: None,
    text: css! { font-family: $sans; font-size: $text-size; font-weight: 500; color: $ink; white-space: nowrap; },
    text_on: Style::NONE,
};

/// A sidebar.
pub static NAVIGATION: NavigationLook = NavigationLook {
    group: css! {
        display: flex; flex-direction: column; flex-shrink: 0; gap: 2px; width: 190px; padding: 12px 10px;
        background: $sidebar; border-right: 1px solid $border;
    },
    item: css! {
        justify-content: flex-start; gap: 8px; height: 28px; padding: 0 8px; border-radius: $radius; cursor: default;
    },
    item_on: css! { background: $accent; },
    pill: Style::NONE,
    pill_on: Style::NONE,
    icon: css! { width: 16px; height: 16px; color: $accent; },
    icon_on: css! { color: $on-accent; },
    text: css! { font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; white-space: nowrap; },
    text_on: css! { color: $on-accent; font-weight: 500; },
    mark: None,
    mark_on: Style::NONE,
};

pub static SLIDER: SliderLook = SliderLook {
    area: css! { height: 22px; padding: 0 9px; border-radius: 11px; min-width: 100px; },
    disabled: css! { opacity: 0.45; },
    rail: css! { position: relative; height: 22px; },
    track: css! { position: absolute; left: -9px; right: -9px; top: 9px; height: 4px; border-radius: 2px; background: $well; },
    fill: css! { position: absolute; left: -9px; top: 9px; height: 4px; padding-right: 9px; border-radius: 2px; background: $accent; },
    thumb: css! {
        position: absolute; top: 2px; width: 18px; height: 18px; margin-left: -9px; border-radius: 9px; background: $knob;
        box-shadow: 0 0 0 0.5px $border, 0 1px 4px $shadow-strong;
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
        height: $control-height; padding: 0 8px; border: 0.5px solid $text-3; border-radius: $radius; background: $card;
        font-family: $sans; font-size: $text-size; color: $ink;
        &:focus { border-color: $accent; outline: 3px solid $accent-soft; } &:disabled { opacity: 0.5; }
    },
    input_error: css! { border-color: $danger; &:focus { border-color: $danger; outline: 3px solid $danger-soft; } },
    hint: css! { font-family: $sans; font-size: $text-small; color: $text-2; },
    hint_error: css! { color: $danger-ink; },
};

pub static POPUP: PopupLook = PopupLook {
    list: css! {
        display: flex; flex-direction: column; padding: 5px; border-radius: 10px; background: $menu;
        box-shadow: 0 0 0 0.5px $border, 0 8px 28px $shadow-strong;
    },
    item: css! {
        flex-shrink: 0; justify-content: flex-start; gap: 6px; height: 24px; padding: 0 10px 0 6px; border-radius: $radius-small;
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
    keys: css! { margin-left: 24px; font-family: $sans; font-size: $text-size; font-weight: 400; color: $text-3; },
    item_height: 24.0,
    edges: 10.0,
};

pub static SELECT: SelectLook = SelectLook {
    column: css! { display: flex; flex-direction: column; gap: 5px; min-width: 0; },
    label: css! { font-family: $sans; font-size: $text-size; color: $ink; },
    button: css! {
        justify-content: space-between; height: $control-height; padding: 0 6px 0 10px; border-radius: $radius;
        background: $control; box-shadow: 0 0 0 0.5px $border, 0 1px 2px $shadow; cursor: default;
        &:active { background: $control-press; } &:disabled { opacity: 0.4; }
    },
    text: css! { font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; white-space: nowrap; },
    chevron: css! { width: 14px; height: 14px; color: $accent; },
    popup: &POPUP,
};

pub static PROGRESS: ProgressLook = ProgressLook {
    track: css! { height: 6px; border-radius: 3px; background: $well; overflow: hidden; },
    fill: css! { height: 100%; border-radius: 3px; background: $accent; },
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
    SpinnerLook { canvas: css! { width: 18px; height: 18px; color: $text-2; }, draw: spokes };

pub static CARD: Style = css! {
    display: flex; flex-direction: column; gap: 12px; padding: 16px; border-radius: $radius-card; background: $card;
    box-shadow: 0 0 0 0.5px $border;
};

pub static ROWS: Style = css! {
    display: flex; flex-direction: column; border-radius: $radius-card; background: $card; box-shadow: 0 0 0 0.5px $border;
    overflow: hidden;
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
};

pub static DIALOG: DialogLook = DialogLook {
    backdrop: css! {
        display: flex; align-items: center; justify-content: center; padding: 20px; background: $scrim;
        transition: opacity 140ms ease-out; @starting { opacity: 0; }
    },
    panel: css! {
        display: flex; flex-direction: column; width: 300px; max-width: 100%; padding: 20px; border-radius: $radius-panel;
        background: $menu; box-shadow: 0 0 0 0.5px $border, 0 20px 60px $shadow-strong;
        transition: transform 180ms ease-out; @starting { transform: scale(1.06); }
    },
    title: css! { font-family: $sans; font-size: $text-size; font-weight: 700; color: $ink; text-align: center; },
    body: css! { margin-top: 6px; font-family: $sans; font-size: $text-small; color: $ink; },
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
        padding: 3px 8px; border-radius: $radius-small; background: $menu; color: $ink; font-family: $sans;
        font-size: $text-small; white-space: nowrap; box-shadow: 0 0 0 0.5px $border, 0 3px 10px $shadow-strong;
        transition: opacity 120ms ease 700ms; @starting { opacity: 0; }
    },
};
