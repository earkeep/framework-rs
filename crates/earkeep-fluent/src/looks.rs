//! How each component looks. Colours, sizes and fonts are all tokens.

use earkeep_framework::{
    prelude::*,
    scene::{Point, Rect, Shape},
    tree::Painter,
};
use earkeep_kit::looks::*;

use crate::theme::token;

const fn surface(base: Style, icon: Style) -> Surface {
    Surface { base, text: Style::NONE, icon }
}
const TEXT: Style = css! { font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; };

pub static BUTTON: ButtonLook = ButtonLook {
    base: css! {
        height: $control-height; padding: 0 $control-padding; gap: 8px; border: 1px solid transparent; border-radius: $radius; font-family: $sans;
        font-size: $text-size; font-weight: 400; white-space: nowrap; cursor: default; transition: background 83ms linear;
        &:focus-visible { outline: 2px solid $ink; outline-offset: 1px; } &:disabled { opacity: 0.4; }
    },
    kinds: [
        surface(
            css! { background: $accent; color: $on-accent; &:hover { background: $accent-hover; } &:active { background: $accent-press; } },
            css! { color: $on-accent; },
        ),
        surface(
            css! {
                background: $control; border-color: $control-edge; border-bottom-color: $control-edge-low; color: $ink;
                &:hover { background: $control-hover; } &:active { background: $control-press; color: $text-2; }
            },
            css! { color: $ink; },
        ),
        surface(
            css! { color: $accent; &:hover { background: $subtle-hover; } &:active { background: $subtle-press; } },
            css! { color: $accent; },
        ),
        surface(
            css! {
                background: $control; border-color: $control-edge; border-bottom-color: $control-edge-low; color: $danger;
                &:hover { background: $danger-back; }
            },
            css! { color: $danger; },
        ),
    ],
};

pub static ICON_BUTTON: IconButtonLook = IconButtonLook {
    base: css! {
        width: $control-height; height: $control-height; flex-shrink: 0; border-radius: $radius; cursor: default;
        &:hover { background: $subtle-hover; } &:active { background: $subtle-press; } &:disabled { opacity: 0.36; }
        &:focus-visible { outline: 2px solid $ink; outline-offset: 1px; }
    },
    on: css! { background: $accent; &:hover { background: $accent-hover; } &:active { background: $accent-press; } },
    icon: css! { width: 16px; height: 16px; color: $ink; },
    icon_on: css! { color: $on-accent; },
};

pub static SWITCH: SwitchLook = SwitchLook {
    track: css! {
        display: block; position: relative; flex-shrink: 0; width: 40px; height: 20px; border: 1px solid $strong-edge; border-radius: 10px;
        background: $control-alt; cursor: default; transition: background 83ms linear;
        &:focus-visible { outline: 2px solid $ink; outline-offset: 2px; } &:disabled { opacity: 0.4; }
    },
    track_on: css! { background: $accent; border-color: $accent; &:hover { background: $accent-hover; } },
    thumb: css! {
        position: absolute; left: 3px; top: 3px; width: 12px; height: 12px; border-radius: 6px; background: $text-2;
        transition: transform 160ms cubic-bezier(0, 0, 0, 1);
    },
    thumb_on: css! { background: $on-accent; transform: translate(20px, 0px); },
};

pub static CHECKBOX: CheckboxLook = CheckboxLook {
    row: css! {
        gap: 8px; justify-content: flex-start; cursor: default; border-radius: $radius; &:disabled { opacity: 0.4; }
        &:focus-visible { outline: 2px solid $ink; outline-offset: 3px; }
    },
    mark: css! {
        display: flex; align-items: center; justify-content: center; flex-shrink: 0; width: 20px; height: 20px;
        border: 1px solid $strong-edge; border-radius: $radius; background: $control-alt;
    },
    mark_on: css! { background: $accent; border-color: $accent; },
    check: css! { width: 14px; height: 14px; color: $on-accent; },
    text: TEXT,
};

pub static RADIO: ChoiceLook = ChoiceLook {
    group: css! { display: flex; flex-direction: column; align-items: flex-start; gap: 12px; },
    item: css! {
        gap: 8px; cursor: default; border-radius: 10px; &:disabled { opacity: 0.4; }
        &:focus-visible { outline: 2px solid $ink; outline-offset: 3px; }
    },
    item_on: Style::NONE,
    mark: Some(css! {
        flex-shrink: 0; width: 20px; height: 20px; border: 1px solid $strong-edge; border-radius: 10px; background: $control-alt;
    }),
    mark_on: css! { border: 5px solid $accent; background: $on-accent; },
    check: None,
    text: TEXT,
    text_on: Style::NONE,
};

pub static SEGMENTED: ChoiceLook = ChoiceLook {
    group: css! { display: flex; height: $control-height; border: 1px solid $control-edge; border-radius: $radius; background: $control-alt; },
    item: css! {
        position: relative; flex: 1; margin: -1px; padding: 0 12px; border: 1px solid transparent; border-radius: $radius; cursor: default;
        &:hover { background: $subtle-hover; } &:disabled { opacity: 0.4; }
        &:focus-visible { outline: 2px solid $ink; outline-offset: 1px; }
    },
    item_on: css! {
        background: $flyout; border-color: $control-edge; border-bottom-color: $control-edge-low; &:hover { background: $flyout; }
    },
    mark: Some(css! {
        position: absolute; left: 50%; bottom: 0px; width: 16px; height: 3px; margin-left: -8px; border-radius: 2px;
    }),
    mark_on: css! { background: $accent; },
    check: None,
    text: css! { font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; white-space: nowrap; },
    text_on: Style::NONE,
};

/// What WinUI calls a selector bar.
pub static TABS: ChoiceLook = ChoiceLook {
    group: css! { display: flex; gap: 4px; },
    item: css! {
        position: relative; height: 40px; padding: 0 12px; border-radius: $radius; cursor: default; &:disabled { opacity: 0.4; }
        &:focus-visible { outline: 2px solid $ink; outline-offset: -2px; }
    },
    item_on: Style::NONE,
    mark: Some(css! {
        position: absolute; left: 50%; bottom: 3px; width: 16px; height: 3px; margin-left: -8px; border-radius: 2px; background: $accent;
        opacity: 0; transform: scale(0, 1); transition: transform 160ms cubic-bezier(0, 0, 0, 1);
    }),
    mark_on: css! { opacity: 1; transform: scale(1, 1); },
    check: None,
    text: css! { font-family: $sans; font-size: $text-size; font-weight: 400; color: $text-2; white-space: nowrap; },
    text_on: css! { color: $ink; font-weight: 600; },
};

/// The pane of a NavigationView.
pub static NAVIGATION: NavigationLook = NavigationLook {
    group: css! { display: flex; flex-direction: column; flex-shrink: 0; gap: 4px; width: 220px; padding: 8px 4px; },
    item: css! {
        position: relative; justify-content: flex-start; gap: 14px; height: 36px; padding: 0 12px; border-radius: $radius; cursor: default;
        &:hover { background: $subtle-hover; } &:active { background: $subtle-press; }
        &:focus-visible { outline: 2px solid $ink; outline-offset: -1px; }
    },
    item_on: css! { background: $subtle-hover; },
    pill: Style::NONE,
    pill_on: Style::NONE,
    icon: css! { width: 16px; height: 16px; color: $ink; },
    icon_on: Style::NONE,
    text: css! { font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; white-space: nowrap; },
    text_on: Style::NONE,
    mark: Some(css! {
        position: absolute; left: 0; top: 10px; width: 3px; height: 16px; border-radius: 2px; background: $accent; opacity: 0;
        transform: scale(1, 0); transition: transform 160ms cubic-bezier(0, 0, 0, 1);
    }),
    mark_on: css! { opacity: 1; transform: scale(1, 1); },
};

pub static SLIDER: SliderLook = SliderLook {
    area: css! {
        height: $control-height; padding: 0 10px; border-radius: $radius; min-width: 120px;
        &:focus-visible { outline: 2px solid $ink; outline-offset: 1px; }
    },
    disabled: css! { opacity: 0.4; },
    rail: css! { position: relative; height: 100%; },
    track: css! { position: absolute; left: -10px; right: -10px; top: 14px; height: 4px; border-radius: 2px; background: $strong-edge; },
    fill: css! { position: absolute; left: -10px; top: 14px; height: 4px; padding-right: 10px; border-radius: 2px; background: $accent; },
    // The dot in a ring is one box: the ring is its thick border.
    thumb: css! {
        position: absolute; top: 6px; width: 20px; height: 20px; margin-left: -10px; border: 4px solid $knob; border-radius: 10px;
        background: $accent; box-shadow: 0 0 0 1px $control-edge-low; &:hover { border-width: 3px; } &:active { border-width: 5px; }
    },
};

pub static TEXT_FIELD: FieldLook = FieldLook {
    column: css! { display: flex; flex-direction: column; gap: 6px; min-width: 0; },
    label: TEXT,
    label_up: Style::NONE,
    label_focus: Style::NONE,
    label_error: Style::NONE,
    is_label_inside: false,
    input: css! {
        height: $control-height; padding: 0 11px; border: 1px solid $control-edge; border-bottom-color: $strong-edge;
        border-radius: $radius; background: $control; font-family: $sans; font-size: $text-size; color: $ink;
        &:hover { background: $control-hover; }
        &:focus { border-color: $control-edge; border-bottom: 2px solid $accent; background: $control-input; outline: 0px solid $accent; }
        &:disabled { opacity: 0.4; }
    },
    input_error: css! { border-bottom: 2px solid $danger; &:focus { border-bottom: 2px solid $danger; } },
    hint: css! { font-family: $sans; font-size: $text-small; color: $text-2; },
    hint_error: css! { color: $danger; },
};

pub static POPUP: PopupLook = PopupLook {
    list: css! {
        display: flex; flex-direction: column; padding: 4px; border: 1px solid $flyout-edge; border-radius: $radius-panel;
        background: $flyout; box-shadow: 0 8px 16px $shadow; transition: opacity 83ms linear; @starting { opacity: 0; }
    },
    item: css! {
        position: relative; flex-shrink: 0; justify-content: flex-start; gap: 12px; height: 34px; padding: 0 11px; border-radius: $radius; cursor: default;
        &:hover { background: $subtle-hover; } &:active { background: $subtle-press; } &:disabled { opacity: 0.4; }
        &:focus-visible { outline: 2px solid $ink; outline-offset: -2px; }
    },
    item_on: css! { background: $subtle-hover; },
    item_danger: Style::NONE,
    text: css! { flex: 1; font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; white-space: nowrap; },
    text_on: Style::NONE,
    text_danger: css! { color: $danger; },
    icon: css! { width: 16px; height: 16px; flex-shrink: 0; color: $ink; },
    icon_on: css! { color: $accent; },
    icon_danger: css! { color: $danger; },
    keys: css! { margin-left: 24px; font-family: $sans; font-size: $text-small; font-weight: 400; color: $text-2; },
    item_height: 34.0,
    edges: 10.0,
};

pub static SELECT: SelectLook = SelectLook {
    column: css! { display: flex; flex-direction: column; gap: 6px; min-width: 0; },
    label: TEXT,
    button: css! {
        justify-content: space-between; height: $control-height; padding: 0 10px 0 11px; border: 1px solid $control-edge;
        border-bottom-color: $control-edge-low; border-radius: $radius; background: $control; cursor: default;
        &:hover { background: $control-hover; } &:active { background: $control-press; } &:disabled { opacity: 0.4; }
        &:focus-visible { outline: 2px solid $ink; outline-offset: 1px; }
    },
    text: css! { font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; white-space: nowrap; },
    chevron: css! { width: 14px; height: 14px; color: $text-2; },
    popup: &POPUP,
};

pub static PROGRESS: ProgressLook = ProgressLook {
    track: css! { height: 3px; border-radius: 2px; background: $control-edge-low; overflow: hidden; },
    fill: css! { height: 100%; border-radius: 2px; background: $accent; },
    canvas: css! { width: 100%; height: 100%; color: $accent; },
};

fn arc(p: &mut Painter) {
    let ((w, h), color, turns) = (p.size(), p.foreground(), p.animate() * 0.9);
    let turn = (turns.fract() as f32) * std::f32::consts::TAU;
    p.turned(Point::new(w / 2.0, h / 2.0), turn, |p| {
        let path = "M12 3a9 9 0 0 1 7.8 13.5";
        p.draw(Shape::Icon {
            path: path.into(),
            rect: Rect::new(0.0, 0.0, w, h),
            view_box: 24.0,
            stroke: Some(2.4),
            color,
        });
    });
}
pub static SPINNER: SpinnerLook =
    SpinnerLook { canvas: css! { width: 32px; height: 32px; color: $accent; }, draw: arc };

pub static CARD: Style = css! {
    display: flex; flex-direction: column; gap: 12px; padding: 16px; border: 1px solid $card-edge; border-radius: $radius-panel; background: $card;
};

/// Each row is a card of its own, as in the settings of Windows.
pub static ROWS: Style = css! { display: flex; flex-direction: column; gap: 3px; };
pub static ROW: RowLook = RowLook {
    row: css! {
        display: flex; align-items: center; justify-content: flex-start; gap: 16px; width: 100%; min-height: 60px; padding: 10px 16px;
        border: 1px solid $card-edge; border-radius: $radius; background: $card;
    },
    button: css! {
        cursor: default; &:hover { background: $control-hover; } &:active { background: $control-press; }
        &:focus-visible { outline: 2px solid $ink; outline-offset: -1px; }
    },
    icon: css! { width: 20px; height: 20px; color: $ink; },
    texts: css! { display: flex; flex-direction: column; align-items: flex-start; flex: 1; min-width: 0; },
    title: TEXT,
    detail: css! { font-family: $sans; font-size: $text-small; font-weight: 400; color: $text-2; },
};

pub static DIALOG: DialogLook = DialogLook {
    backdrop: css! {
        display: flex; align-items: center; justify-content: center; padding: 24px; background: $smoke;
        transition: opacity 83ms linear; @starting { opacity: 0; }
    },
    panel: css! {
        display: flex; flex-direction: column; width: 400px; max-width: 100%; padding: 24px 24px 0; border: 1px solid $flyout-edge;
        border-radius: $radius-panel; background: $flyout; box-shadow: 0 32px 64px $shadow-strong; overflow: hidden;
        transition: transform 167ms cubic-bezier(0, 0, 0, 1); @starting { transform: scale(1.05); }
    },
    title: css! { font-family: $sans; font-size: $title-size; font-weight: 600; color: $ink; },
    body: css! { margin-top: 12px; font-family: $sans; font-size: $text-size; color: $ink; },
    actions: css! {
        display: grid; grid-auto-flow: column; grid-auto-columns: 1fr; gap: 8px; margin: 24px -24px 0; padding: 24px;
        border-top: 1px solid $card-edge; background: $paper;
    },
};

pub static BADGE: BadgeLook = BadgeLook {
    base: css! {
        display: block; align-self: center; padding: 1px 8px; border-radius: 10px; font-family: $sans; font-size: $text-small; font-weight: 600;
        white-space: nowrap;
    },
    tones: [
        css! { background: $neutral-back; color: $text-2; },
        css! { background: $accent; color: $on-accent; },
        css! { background: $success-back; color: $success; },
        css! { background: $warning-back; color: $warning; },
        css! { background: $danger-back; color: $danger; },
    ],
};

/// What WinUI calls an info bar.
pub static BANNER: BannerLook = BannerLook {
    base: css! {
        display: flex; align-items: center; gap: 12px; min-height: 48px; padding: 8px 8px 8px 16px; border: 1px solid $card-edge;
        border-radius: $radius;
    },
    tones: [
        surface(css! { background: $neutral-back; }, css! { color: $text-2; }),
        surface(css! { background: $neutral-back; }, css! { color: $accent; }),
        surface(css! { background: $success-back; }, css! { color: $success; }),
        surface(css! { background: $warning-back; }, css! { color: $warning; }),
        surface(css! { background: $danger-back; }, css! { color: $danger; }),
    ],
    texts: css! { display: flex; flex-wrap: wrap; flex: 1; min-width: 0; gap: 0 12px; },
    title: css! { font-family: $sans; font-size: $text-size; font-weight: 600; color: $ink; },
    text: css! { font-family: $sans; font-size: $text-size; color: $ink; },
    close: css! { width: 32px; height: 32px; border-radius: $radius; cursor: default; &:hover { background: $subtle-hover; } },
    close_icon: css! { width: 14px; height: 14px; },
};

pub static TOOLTIP: TooltipLook = TooltipLook {
    bubble: css! {
        padding: 6px 9px 7px; border: 1px solid $flyout-edge; border-radius: $radius; background: $flyout; color: $ink; font-family: $sans;
        font-size: $text-small; white-space: nowrap; box-shadow: 0 4px 8px $shadow; transition: opacity 83ms linear 500ms;
        @starting { opacity: 0; }
    },
};
