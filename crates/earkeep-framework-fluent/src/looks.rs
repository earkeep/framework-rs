//! How each component looks. Colours, sizes and fonts are all tokens.

use earkeep_framework::{
    prelude::*,
    scene::{Point, Rect, Shape},
    tree::Painter,
};
use earkeep_framework_kit::{
    calendar::CalendarLook,
    looks::*,
    menu::MenuLook,
    menu_bar::MenuBarLook,
    number::NumberLook,
    outline::OutlineLook,
    sheet::PopoverLook,
    split::SplitLook,
    suggest::{SuggestLook, TokensLook},
    time::{TimeFieldLook, TimeLook, WheelLook},
};

use crate::theme::token;

const fn surface(base: Style, icon: Style) -> Surface {
    Surface { base, text: Style::NONE, icon }
}
const TEXT: Style = css! { font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; };

pub static BUTTON: ButtonLook = ButtonLook {
    base: css! {
        height: $control-height; padding: 0 $control-padding; gap: 8px; border: 1px solid transparent; border-radius: $radius; font-family: $sans;
        font-size: $text-size; font-weight: 400; white-space: nowrap; cursor: default; transition: background 83ms linear;
        &:focus-visible { outline: 2px solid $focus-outer; outline-offset: 1px; box-shadow: 0 0 0 1px $focus-inner; } &:disabled { opacity: 0.4; }
    },
    kinds: [
        surface(
            css! {
                background: $accent; color: $on-accent; &:hover { background: $accent-hover; } &:active { background: $accent-press; }
                // Faint as in WinUI; an opacity under 1 says to the contrast check that it is meant.
                &:disabled { opacity: 0.999; background: $accent-disabled; color: $on-accent-disabled; }
            },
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
        &:focus-visible { outline: 2px solid $focus-outer; outline-offset: 1px; box-shadow: 0 0 0 1px $focus-inner; }
    },
    on: css! { background: $accent; &:hover { background: $accent-hover; } &:active { background: $accent-press; } },
    icon: css! { width: 16px; height: 16px; color: $ink; },
    icon_on: css! { color: $on-accent; },
};

pub static SWITCH: SwitchLook = SwitchLook {
    track: css! {
        display: block; position: relative; flex-shrink: 0; width: 40px; height: 20px; border: 1px solid $strong-edge; border-radius: 10px;
        background: $control-alt; cursor: default; transition: background 83ms linear;
        &:focus-visible { outline: 2px solid $focus-outer; outline-offset: 1px; box-shadow: 0 0 0 1px $focus-inner; } &:disabled { opacity: 0.4; }
    },
    track_on: css! { background: $accent; border-color: $accent; &:hover { background: $accent-hover; } },
    thumb: css! {
        position: absolute; left: 3px; top: 3px; width: 12px; height: 12px; border-radius: 6px; background: $text-2;
        transition: transform 160ms cubic-bezier(0, 0, 0, 1), background 83ms linear;
    },
    thumb_on: css! { background: $on-accent; transform: translate(20px, 0px); },
};

pub static CHECKBOX: CheckboxLook = CheckboxLook {
    row: css! {
        gap: 8px; justify-content: flex-start; cursor: default; border-radius: $radius; &:disabled { opacity: 0.4; }
        &:focus-visible { outline: 2px solid $focus-outer; outline-offset: 1px; box-shadow: 0 0 0 1px $focus-inner; }
    },
    mark: css! {
        display: flex; align-items: center; justify-content: center; flex-shrink: 0; width: 20px; height: 20px;
        border: 1px solid $strong-edge; border-radius: $radius; background: $control-alt;
        transition: background 83ms linear, border-color 83ms linear;
    },
    mark_on: css! { background: $accent; border-color: $accent; },
    check: css! {
        width: 12px; height: 12px; color: $on-accent; transition: opacity 83ms linear, transform 167ms cubic-bezier(0, 0, 0, 1);
        @starting { opacity: 0; transform: scale(0.5); } @leaving { opacity: 0; }
    },
    text: TEXT,
};

pub static RADIO: ChoiceLook = ChoiceLook {
    group: css! { display: flex; flex-direction: column; align-items: flex-start; gap: 12px; },
    item: css! {
        gap: 8px; cursor: default; border-radius: 10px; &:disabled { opacity: 0.4; }
        &:focus-visible { outline: 2px solid $focus-outer; outline-offset: 1px; box-shadow: 0 0 0 1px $focus-inner; }
    },
    item_on: Style::NONE,
    mark: Some(css! {
        flex-shrink: 0; width: 20px; height: 20px; border: 1px solid $strong-edge; border-radius: 10px; background: $control-alt;
        transition: background 167ms cubic-bezier(0, 0, 0, 1), border-color 167ms cubic-bezier(0, 0, 0, 1), border-width 167ms cubic-bezier(0, 0, 0, 1);
    }),
    mark_on: css! { border: 4px solid $accent; background: $on-accent; },
    check: None,
    text: TEXT,
    text_on: Style::NONE,
};

pub static SEGMENTED: ChoiceLook = ChoiceLook {
    group: css! { display: flex; height: $control-height; border: 1px solid $control-edge; border-radius: $radius; background: $control-alt; },
    item: css! {
        position: relative; flex: 1; margin: -1px; padding: 0 12px; border: 1px solid transparent; border-radius: $radius; cursor: default;
        &:hover { background: $subtle-hover; } &:disabled { opacity: 0.4; }
        &:focus-visible { outline: 2px solid $focus-outer; outline-offset: 1px; box-shadow: 0 0 0 1px $focus-inner; }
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
        &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -3px; }
    },
    item_on: Style::NONE,
    mark: Some(css! {
        position: absolute; left: 50%; bottom: 3px; width: 16px; height: 3px; margin-left: -8px; border-radius: 2px; background: $accent;
        opacity: 0; transform: scale(0, 1); transition: transform 167ms cubic-bezier(0, 0, 0, 1), opacity 83ms linear;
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
        &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -3px; }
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
        transform: scale(1, 0); transition: transform 167ms cubic-bezier(0, 0, 0, 1), opacity 83ms linear;
    }),
    mark_on: css! { opacity: 1; transform: scale(1, 1); },
};

pub static SLIDER: SliderLook = SliderLook {
    area: css! {
        height: $control-height; padding: 0 9px; border-radius: $radius; min-width: 120px;
        &:focus-visible { outline: 2px solid $focus-outer; outline-offset: 1px; box-shadow: 0 0 0 1px $focus-inner; }
    },
    disabled: css! { opacity: 0.4; },
    rail: css! { position: relative; height: 100%; },
    track: css! { position: absolute; left: -9px; right: -9px; top: 14px; height: 4px; border-radius: 2px; background: $strong-edge; },
    fill: css! { position: absolute; left: -9px; top: 14px; height: 4px; padding-right: 9px; border-radius: 2px; background: $accent; },
    // The dot in a ring is one box: the ring is its thick border.
    thumb: css! {
        position: absolute; top: 7px; width: 18px; height: 18px; margin-left: -9px; border: 3px solid $knob; border-radius: 9px;
        background: $accent; box-shadow: 0 0 0 1px $control-edge-low; transition: border-width 167ms cubic-bezier(0, 0, 0, 1);
        &:hover { border-width: 2px; } &:active { border-width: 4px; }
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
        height: $control-height; padding: 0 10px; border: 1px solid $control-edge; border-bottom-color: $strong-edge;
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
        background: $acrylic; backdrop-filter: blur(30px) saturate(125%); @media (prefers-reduced-transparency: reduce) { backdrop-filter: none; background: $flyout; } box-shadow: 0 8px 16px $shadow; transition: opacity 83ms linear; @starting { opacity: 0; } @leaving { opacity: 0; }
    },
    item: css! {
        position: relative; flex-shrink: 0; justify-content: flex-start; gap: 12px; height: 32px; padding: 0 11px; border-radius: $radius; cursor: default;
        &:hover { background: $subtle-hover; } &:active { background: $subtle-press; } &:disabled { opacity: 0.4; }
        &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -3px; }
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
    item_height: 32.0,
    edges: 10.0,
    press: None,
};

pub static SELECT: SelectLook = SelectLook {
    column: css! { display: flex; flex-direction: column; gap: 6px; min-width: 0; },
    label: TEXT,
    button: css! {
        justify-content: space-between; min-width: 64px; height: $control-height; padding: 0 10px 0 12px; border: 1px solid $control-edge;
        border-bottom-color: $control-edge-low; border-radius: $radius; background: $control; cursor: default;
        &:hover { background: $control-hover; } &:active { background: $control-press; } &:disabled { opacity: 0.4; }
        &:focus-visible { outline: 2px solid $focus-outer; outline-offset: 1px; box-shadow: 0 0 0 1px $focus-inner; }
    },
    text: css! { font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; white-space: nowrap; },
    chevron: css! { width: 14px; height: 14px; color: $text-2; },
    popup: &POPUP,
};

pub static PROGRESS: ProgressLook = ProgressLook {
    track: css! { height: 1px; margin: 1px 0; border-radius: 1px; background: $strong-edge; },
    fill: css! { height: 3px; margin-top: -1px; border-radius: 2px; background: $accent; transition: width 167ms cubic-bezier(0, 0, 0, 1); },
    canvas: css! { width: 100%; height: 3px; margin-top: -1px; color: $accent; },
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
            stroke: Some(3.0),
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
        &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -3px; }
    },
    icon: css! { width: 20px; height: 20px; color: $ink; },
    texts: css! { display: flex; flex-direction: column; align-items: flex-start; flex: 1; min-width: 0; },
    title: TEXT,
    detail: css! { font-family: $sans; font-size: $text-small; font-weight: 400; color: $text-2; },
    press: None,
};

pub static DIALOG: DialogLook = DialogLook {
    backdrop: css! {
        display: flex; align-items: center; justify-content: center; padding: 24px; background: $smoke; padding-top: max(24px, env(safe-area-inset-top)); padding-bottom: max(24px, env(keyboard-inset-height));
        transition: opacity 83ms linear; @starting { opacity: 0; } @leaving { opacity: 0; }
    },
    panel: css! {
        display: flex; flex-direction: column; width: 400px; max-width: 100%; padding: 24px 24px 0; border: 1px solid $flyout-edge;
        border-radius: $radius-panel; background: $flyout; box-shadow: 0 32px 64px $shadow-strong; overflow: hidden;
        transition: transform 167ms cubic-bezier(0, 0, 0, 1); @starting { transform: scale(1.05); } @leaving { transform: scale(1.05); }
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
    close: css! { width: 38px; height: 38px; border-radius: $radius; cursor: default; &:hover { background: $subtle-hover; } },
    close_icon: css! { width: 16px; height: 16px; },
};

pub static TOOLTIP: TooltipLook = TooltipLook {
    bubble: css! {
        max-width: 320px; padding: 6px 9px 8px; border: 1px solid $flyout-edge; border-radius: $radius; background: $acrylic; backdrop-filter: blur(30px) saturate(125%); @media (prefers-reduced-transparency: reduce) { backdrop-filter: none; background: $flyout; } color: $ink; font-family: $sans;
        font-size: $text-small; box-shadow: 0 4px 8px $shadow; transition: opacity 83ms linear 500ms;
        @starting { opacity: 0; } @leaving { opacity: 0; transition-delay: 0ms; }
    },
};

/// A button: ControlFillColor with the elevation border, darker at the bottom.
pub(crate) const STANDARD: Style = css! {
    height: $control-height; padding: 0 $control-padding; gap: 8px; border: 1px solid $control-edge;
    border-bottom-color: $control-edge-low; border-radius: $radius; background: $control; font-family: $sans;
    font-size: $text-size; font-weight: 400; color: $ink; white-space: nowrap; cursor: default;
    transition: background 83ms linear;
    &:hover { background: $control-hover; } &:active { background: $control-press; color: $text-2; }
    &:disabled { opacity: 0.4; }
    &:focus-visible { outline: 2px solid $focus-outer; outline-offset: 1px; box-shadow: 0 0 0 1px $focus-inner; }
};
/// The surface of a flyout: OverlayCornerRadius, its stroke and the shadow of elevation 32.
pub(crate) const FLYOUT: Style = css! {
    display: flex; flex-direction: column; border: 1px solid $flyout-edge; border-radius: $radius-panel;
    background: $acrylic; backdrop-filter: blur(30px) saturate(125%); @media (prefers-reduced-transparency: reduce) { backdrop-filter: none; background: $flyout; } box-shadow: 0 8px 16px $shadow; transition: opacity 83ms linear; @starting { opacity: 0; } @leaving { opacity: 0; }
};
const LABEL: Style = css! { font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; };
const COLUMN: Style = css! { display: flex; flex-direction: column; gap: 8px; min-width: 0; };
const HINT: Style = css! { font-family: $sans; font-size: $text-small; color: $text-2; };
const SMALL_ICON: Style = css! { width: 12px; height: 12px; color: $text-2; };

/// A field with buttons inside its edge: the field runs under them, so that its border and the line
/// of the focus go round both.
const BOXED: Style = css! { display: flex; align-items: center; };
/// With room for two buttons.
const UNDER_TWO: Style = css! {
    flex: 1; min-width: 120px; height: $control-height; margin-right: -62px; padding: 0 68px 0 10px; border: 1px solid $control-edge;
    border-bottom-color: $strong-edge; border-radius: $radius; background: $control; font-family: $sans;
    font-size: $text-size; color: $ink;
    &:hover { background: $control-hover; }
    &:focus { border-bottom: 2px solid $accent; background: $control-input; outline: 0px solid $accent; }
    &:disabled { opacity: 0.4; }
};
const UNDER_ONE: Style = css! {
    flex: 1; min-width: 80px; height: $control-height; margin-right: -32px; padding: 0 38px 0 11px; border: 1px solid $control-edge;
    border-bottom-color: $strong-edge; border-radius: $radius; background: $control; font-family: $sans;
    font-size: $text-size; color: $ink;
    &:hover { background: $control-hover; }
    &:focus { border-bottom: 2px solid $accent; background: $control-input; outline: 0px solid $accent; }
    &:disabled { opacity: 0.4; }
};
const INSIDE: Style = css! {
    position: relative; width: 30px; height: 26px; margin-right: 1px; flex-shrink: 0; border-radius: $radius; cursor: default;
    &:hover { background: $subtle-hover; } &:active { background: $subtle-press; } &:disabled { opacity: 0.36; }
};

/// NumberBox with `SpinButtonPlacementMode` inline: up, then down, after the field.
pub static NUMBER_FIELD: NumberLook = NumberLook {
    column: COLUMN,
    label: LABEL,
    row: BOXED,
    row_error: Style::NONE,
    input: UNDER_TWO,
    input_error: css! { border-bottom: 2px solid $danger; &:focus { border-bottom: 2px solid $danger; } },
    button: INSIDE,
    icon: SMALL_ICON,
    hint: HINT,
    hint_error: css! { color: $danger; },
    down: "M5 9l7 7 7-7",
    up: "M5 15l7-7 7 7",
    has_buttons: true,
    up_first: true,
};

/// ComboBox with `IsEditable`.
pub static COMBO_BOX: SuggestLook = SuggestLook {
    column: COLUMN,
    label: LABEL,
    row: BOXED,
    input: UNDER_ONE,
    button: INSIDE,
    icon: SMALL_ICON,
    glyph: Some("M5 9l7 7 7-7"),
    is_toggle: true,
    popup: &POPUP,
};

/// AutoSuggestBox with its query button.
pub static AUTO_SUGGEST: SuggestLook = SuggestLook {
    column: COLUMN,
    label: LABEL,
    row: BOXED,
    input: UNDER_ONE,
    button: INSIDE,
    icon: css! { width: 14px; height: 14px; color: $text-2; },
    glyph: Some("M10.5 4a6.5 6.5 0 1 0 0 13a6.5 6.5 0 1 0 0-13M15.5 15.5L20 20"),
    is_toggle: false,
    popup: &POPUP,
};

/// TokenizingTextBox of the Community Toolkit; WinUI itself has none.
pub static TOKEN_FIELD: TokensLook = TokensLook {
    column: COLUMN,
    label: LABEL,
    field: css! {
        display: flex; flex-wrap: wrap; align-items: center; gap: 4px; min-height: $control-height; padding: 2px 4px;
        border: 1px solid $control-edge; border-bottom-color: $strong-edge; border-radius: $radius; background: $control;
        &:focus-within { border-bottom: 2px solid $accent; background: $control-input; }
    },
    token: css! {
        display: flex; align-items: center; height: 26px; padding: 0 2px 0 0; border: 1px solid $control-edge;
        border-radius: $radius; background: $control-hover;
    },
    text: css! {
        height: 24px; padding: 0 6px 0 8px; border-radius: $radius; font-family: $sans; font-size: $text-size; color: $ink;
        cursor: default; &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -2px; }
    },
    remove: css! {
        width: 24px; height: 24px; border-radius: $radius; cursor: default;
        &:hover { background: $subtle-hover; } &:disabled { opacity: 0.36; }
    },
    icon: SMALL_ICON,
    input: css! {
        flex: 1; min-width: 100px; height: 26px; padding: 0 6px; border: 0px solid $control; background: transparent;
        font-family: $sans; font-size: $text-size; color: $ink; &:focus { outline: 0px solid $accent; }
    },
    popup: &POPUP,
};

/// MenuFlyout_themeresources, for the mouse.
pub static MENU: MenuLook = MenuLook {
    backdrop: Style::NONE,
    list: css! {
        display: flex; flex-direction: column; width: 220px; padding: 2px 0; border: 1px solid $flyout-edge; outline: 0px solid $accent;
        border-radius: $radius-panel; background: $acrylic; backdrop-filter: blur(30px) saturate(125%); @media (prefers-reduced-transparency: reduce) { backdrop-filter: none; background: $flyout; } box-shadow: 0 8px 16px $shadow;
        transition: opacity 83ms linear; @starting { opacity: 0; } @leaving { opacity: 0; }
    },
    item: css! {
        flex-shrink: 0; justify-content: flex-start; gap: 12px; height: 30px; margin: 2px 4px; padding: 0 11px;
        border-radius: $radius; cursor: default;
        &:hover { background: $subtle-hover; } &:focus { background: $subtle-hover; }
        &:active { background: $subtle-press; } &:disabled { opacity: 0.4; }
        &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -2px; }
    },
    item_open: css! { background: $subtle-hover; },
    text: css! { flex: 1; font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; white-space: nowrap; },
    text_danger: css! { color: $danger; },
    icon: css! { display: flex; align-items: center; justify-content: center; width: 16px; height: 16px; flex-shrink: 0; color: $ink; },
    icon_danger: css! { color: $danger; },
    radio: Some(css! { width: 6px; height: 6px; border-radius: 3px; background: $ink; }),
    keys: css! { font-family: $sans; font-size: $text-small; font-weight: 400; color: $text-2; white-space: nowrap; },
    chevron: css! { width: 12px; height: 12px; flex-shrink: 0; color: $text-2; },
    separator: css! { height: 1px; margin: 1px 0; background: $divider; },
    header: css! { padding: 6px 15px 4px; font-family: $sans; font-size: $text-small; font-weight: 600; color: $text-2; },
    item_height: 34.0,
    separator_height: 3.0,
    edges: 6.0,
    width: 220.0,
    press: None,
};

/// MenuBar_themeresources.
pub static MENU_BAR: MenuBarLook = MenuBarLook {
    bar: css! { display: flex; align-items: center; height: 40px; },
    title: css! {
        height: 32px; margin: 4px; padding: 0 10px; border-radius: $radius; font-family: $sans; font-size: $text-size;
        font-weight: 400; color: $ink; cursor: default;
        &:hover { background: $subtle-hover; } &:active { background: $subtle-press; }
        &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -2px; }
    },
    title_open: css! { background: $subtle-press; },
    menu: &MENU,
};

pub static TIME_FIELD: TimeFieldLook = TimeFieldLook {
    column: COLUMN,
    label: LABEL,
    field: css! {
        display: flex; align-items: center; height: $control-height; padding: 0 4px; border: 1px solid $control-edge;
        border-bottom-color: $strong-edge; border-radius: $radius; background: $control;
        &:focus-within { border-bottom: 2px solid $accent; background: $control-input; }
    },
    disabled: css! { opacity: 0.4; },
    segment: css! {
        display: flex; align-items: center; justify-content: center; min-width: 26px; height: 24px; padding: 0 3px;
        border-radius: 3px; cursor: default; &:focus { background: $accent-soft; outline: 0px solid $accent; }
        &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -1px; }
    },
    text: LABEL,
    placeholder: css! { color: $text-2; },
    separator: LABEL,
};

/// DateTimePickerFlyout_themeresources: items of 40, a row of 41 to accept or dismiss. The chosen
/// row is filled with the accent.
const fn wheel() -> WheelLook {
    WheelLook {
        column: css! {
            display: flex; flex-direction: column; flex: 1; min-width: 0; padding: 0 4px; border-radius: $radius;
            &:focus { outline: 0px solid $accent; }
            &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -2px; }
        },
        item: css! {
            height: 40px; flex-shrink: 0; border-radius: $radius; cursor: default;
            &:hover { background: $subtle-hover; } &:disabled { opacity: 0.0; }
        },
        item_on: css! { background: $accent; &:hover { background: $accent-hover; } },
        text: css! { font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; white-space: nowrap; },
        text_on: css! { color: $on-accent; },
        visible: 7,
    }
}

pub static TIME_PICKER: TimeLook = TimeLook {
    column: COLUMN,
    label: LABEL,
    button: css! {
        display: flex; align-items: center; min-width: 242px; height: $control-height; border: 1px solid $control-edge;
        border-bottom-color: $control-edge-low; border-radius: $radius; background: $control; cursor: default;
        &:hover { background: $control-hover; } &:active { background: $control-press; } &:disabled { opacity: 0.4; }
        &:focus-visible { outline: 2px solid $focus-outer; outline-offset: 1px; box-shadow: 0 0 0 1px $focus-inner; }
    },
    part: css! { display: flex; flex: 1; justify-content: center; },
    text: LABEL,
    placeholder: css! { color: $text-2; },
    divider: css! { width: 1px; align-self: stretch; background: $divider; },
    backdrop: Style::NONE,
    flyout: FLYOUT,
    columns: css! { display: flex; padding: 4px 0; },
    wheel: wheel(),
    actions: css! { display: grid; grid-template-columns: 1fr 1fr; gap: 4px; height: 41px; padding: 4px; border-top: 1px solid $divider; },
    action: css! {
        height: 32px; border-radius: $radius; cursor: default; &:hover { background: $subtle-hover; }
        &:active { background: $subtle-press; }
        &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -2px; }
    },
    icon: css! { width: 16px; height: 16px; color: $ink; },
    middle: 146.0,
    width: 242.0,
};

/// CalendarView_themeresources: round days of 40, today filled with the accent, the chosen one ringed.
pub static CALENDAR: CalendarLook = CalendarLook {
    base: css! {
        display: flex; flex-direction: column; gap: 4px; width: 296px; padding: 0 7px 7px; border: 1px solid $card-edge;
        border-radius: $radius; background: $card;
    },
    header: css! { display: flex; align-items: center; gap: 6px; height: 44px; border-bottom: 1px solid $divider; },
    title: css! {
        flex: 1; justify-content: flex-start; gap: 6px; height: 32px; padding: 0 8px; border-radius: $radius; cursor: default;
        &:hover { background: $subtle-hover; }
        &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -2px; }
    },
    title_text: css! { font-family: $sans; font-size: $text-size; font-weight: 600; color: $ink; },
    title_icon: SMALL_ICON,
    nav: css! {
        width: 32px; height: 32px; border-radius: $radius; cursor: default; &:hover { background: $subtle-hover; }
        &:active { background: $subtle-press; } &:disabled { opacity: 0.36; }
        &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -2px; }
    },
    nav_icon: css! { width: 14px; height: 14px; color: $text-2; },
    week: css! { display: flex; justify-content: space-between; },
    weekday: css! { display: flex; align-items: center; justify-content: center; width: 40px; height: 36px; },
    weekday_text: css! { font-family: $sans; font-size: $text-small; font-weight: 600; color: $ink; },
    cell: css! { display: flex; align-items: center; justify-content: center; width: 40px; height: 40px; },
    cell_in_range: css! { background: $accent-soft; },
    cell_start: css! { border-top-left-radius: 20px; border-bottom-left-radius: 20px; },
    cell_end: css! { border-top-right-radius: 20px; border-bottom-right-radius: 20px; },
    day: css! {
        width: 36px; height: 36px; border: 1px solid transparent; border-radius: 18px; cursor: default;
        &:hover { background: $subtle-hover; } &:disabled { opacity: 0.4; }
        &:focus-visible { outline: 2px solid $focus-outer; outline-offset: 1px; }
    },
    day_today: css! { background: $accent; &:hover { background: $accent-hover; } },
    day_in_range: Style::NONE,
    day_selected: css! { border-color: $accent; },
    day_outside: Some(Style::NONE),
    text: LABEL,
    text_today: css! { color: $on-accent; font-weight: 600; },
    text_in_range: LABEL,
    text_selected: LABEL,
    text_outside: css! { color: $text-2; },
    years: css! { display: grid; grid-template-columns: 1fr 1fr 1fr 1fr; gap: 4px; height: 240px; padding: 8px 0; overflow-y: auto; },
    year: css! {
        height: 40px; border-radius: 20px; cursor: default; &:hover { background: $subtle-hover; }
        &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -2px; }
    },
    year_selected: css! { background: $accent; &:hover { background: $accent-hover; } },
    year_text: LABEL,
    year_text_selected: css! { color: $on-accent; },
    press: None,
};

/// TreeView_themeresources: rows of 32 with the pill of the chosen one.
pub static TREE: OutlineLook = OutlineLook {
    frame: css! { display: flex; flex-direction: column; min-height: 0; },
    header: Style::NONE,
    head: Style::NONE,
    head_text: Style::NONE,
    head_text_sorted: Style::NONE,
    sort_icon: Style::NONE,
    handle: Style::NONE,
    handle_line: Style::NONE,
    body: css! { display: flex; flex-direction: column; gap: 4px; padding: 2px 4px; overflow-y: auto; min-height: 0; },
    row: css! {
        display: flex; align-items: center; flex-shrink: 0; height: 28px; border-radius: $radius; cursor: default;
        &:hover { background: $subtle-hover; }
        &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -2px; }
    },
    row_alt: Style::NONE,
    row_on: css! { background: $subtle-hover; },
    row_on_idle: css! { background: $subtle-hover; },
    cell: css! { display: flex; align-items: center; gap: 8px; flex: 1; min-width: 0; padding: 0 8px 0 4px; },
    cell_end: Style::NONE,
    text: css! { font-family: $sans; font-size: $text-size; color: $ink; white-space: nowrap; text-overflow: ellipsis; overflow: hidden; },
    text_on: Style::NONE,
    icon: css! { width: 16px; height: 16px; flex-shrink: 0; color: $ink; },
    icon_on: Style::NONE,
    disclosure: css! { width: 24px; height: 24px; flex-shrink: 0; border-radius: $radius; &:hover { background: $subtle-hover; } },
    disclosure_icon: css! { width: 10px; height: 10px; color: $text-2; },
    disclosure_icon_on: Style::NONE,
    indent: 16.0,
};

/// A table in the manner of TableView, which is experimental in WinUI.
pub static TABLE: OutlineLook = OutlineLook {
    frame: css! { display: flex; flex-direction: column; min-height: 0; border: 1px solid $card-edge; border-radius: $radius; background: $card; },
    header: css! { display: flex; flex-shrink: 0; border-bottom: 1px solid $divider; },
    head: css! {
        justify-content: flex-start; gap: 6px; height: 32px; padding: 0 12px; cursor: default;
        &:hover { background: $subtle-hover; }
        &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -2px; }
    },
    head_text: css! { font-family: $sans; font-size: $text-small; color: $text-2; white-space: nowrap; },
    head_text_sorted: css! { color: $ink; },
    sort_icon: SMALL_ICON,
    handle: css! { width: 16px; margin: 0 -8px; cursor: col-resize; },
    handle_line: css! { width: 1px; height: 16px; background: $divider; },
    body: css! { display: flex; flex-direction: column; gap: 2px; padding: 4px; overflow-y: auto; min-height: 0; },
    row: css! {
        display: flex; align-items: center; flex-shrink: 0; height: 36px; border-radius: $radius; cursor: default;
        &:hover { background: $subtle-hover; }
        &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -2px; }
    },
    row_alt: Style::NONE,
    row_on: css! { background: $subtle-hover; },
    row_on_idle: css! { background: $subtle-hover; },
    cell: css! { display: flex; align-items: center; gap: 8px; padding: 0 12px; min-width: 0; },
    cell_end: css! { justify-content: flex-end; },
    text: css! { font-family: $sans; font-size: $text-size; color: $ink; white-space: nowrap; text-overflow: ellipsis; overflow: hidden; },
    text_on: Style::NONE,
    icon: css! { width: 16px; height: 16px; flex-shrink: 0; color: $ink; },
    icon_on: Style::NONE,
    disclosure: css! { width: 24px; height: 24px; flex-shrink: 0; border-radius: $radius; &:hover { background: $subtle-hover; } },
    disclosure_icon: css! { width: 10px; height: 10px; color: $text-2; },
    disclosure_icon_on: Style::NONE,
    indent: 16.0,
};

/// FlyoutPresenter_themeresources: padding 16,15,16,17 and the overlay corner.
pub static FLYOUT_LOOK: PopoverLook = PopoverLook {
    bubble: css! {
        display: flex; flex-direction: column; gap: 12px; width: 320px; padding: 15px 16px 17px; overflow-y: auto;
        border: 1px solid $flyout-edge; border-radius: $radius-panel; background: $acrylic; backdrop-filter: blur(30px) saturate(125%); @media (prefers-reduced-transparency: reduce) { backdrop-filter: none; background: $flyout; } box-shadow: 0 8px 16px $shadow;
        transition: opacity 83ms linear; @starting { opacity: 0; } @leaving { opacity: 0; }
    },
    arrow: None,
    width: 320.0,
    room: 200.0,
    apart: 4.0,
};

/// TeachingTip_themeresources: 320 to 336 wide, padding 12, a tail of 8.
pub static TEACHING_TIP: PopoverLook = PopoverLook {
    bubble: css! {
        width: 320px; padding: 12px; border: 1px solid $flyout-edge; border-radius: $radius-panel; background: $flyout;
        box-shadow: 0 8px 16px $shadow; transition: opacity 167ms cubic-bezier(0, 0, 0, 1); @starting { opacity: 0; } @leaving { opacity: 0; }
    },
    arrow: Some(
        css! { width: 12px; height: 12px; background: $flyout; border: 1px solid $flyout-edge; transform: rotate(45deg); z-index: -1; },
    ),
    width: 320.0,
    room: 160.0,
    apart: 10.0,
};

pub static SPLIT: SplitLook = SplitLook {
    frame: css! { display: flex; min-width: 0; min-height: 0; },
    first: css! { display: flex; flex-direction: column; min-width: 0; min-height: 0; overflow: hidden; },
    second: css! { display: flex; flex-direction: column; flex: 1; min-width: 0; min-height: 0; overflow: hidden; },
    divider: css! {
        display: flex; justify-content: center; flex-shrink: 0; width: 16px; margin: 0 -7px; cursor: col-resize; z-index: 1;
        &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -3px; }
    },
    divider_stacked: css! {
        display: flex; flex-direction: column; justify-content: center; flex-shrink: 0; height: 16px; margin: -7px 0; cursor: row-resize; z-index: 1;
        &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -3px; }
    },
    line: css! { width: 1px; align-self: stretch; background: $divider; },
    line_stacked: css! { height: 1px; background: $divider; },
    line_held: css! { background: $accent; },
};
