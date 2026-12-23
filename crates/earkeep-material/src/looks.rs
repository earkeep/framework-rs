//! How each component looks. Colours, sizes and fonts are all tokens.

use earkeep_framework::{
    prelude::*,
    scene::{Point, Rect, Shape},
    tree::Painter,
};
use earkeep_kit::looks::*;

use crate::theme::token;

const fn surface(base: Style, text: Style, icon: Style) -> Surface {
    Surface { base, text, icon }
}

pub static BUTTON: ButtonLook = ButtonLook {
    base: css! {
        height: $control-height; padding: 0 $control-padding; gap: 8px; border-radius: $radius-button; font-family: $sans;
        font-size: $text-size; font-weight: 500; letter-spacing: 0.1px; white-space: nowrap;
        transition: background 120ms ease, box-shadow 120ms ease; &:disabled { opacity: 0.38; }
    },
    kinds: [
        surface(
            css! {
                background: $primary; color: $on-primary; &:hover { background: $primary-hover; box-shadow: 0 1px 3px $shadow; }
                &:active { background: $primary-press; }
            },
            Style::NONE,
            css! { width: 18px; height: 18px; color: $on-primary; },
        ),
        surface(
            css! {
                background: $secondary-container; color: $on-secondary-container;
                &:hover { background: $secondary-container-hover; box-shadow: 0 1px 3px $shadow; }
            },
            Style::NONE,
            css! { width: 18px; height: 18px; color: $on-secondary-container; },
        ),
        surface(
            css! { padding: 0 12px; color: $primary; &:hover { background: $primary-state; } },
            Style::NONE,
            css! { width: 18px; height: 18px; color: $primary; },
        ),
        surface(
            css! { background: $danger; color: $on-danger; &:hover { box-shadow: 0 1px 3px $shadow; } &:active { opacity: 0.85; } },
            Style::NONE,
            css! { width: 18px; height: 18px; color: $on-danger; },
        ),
    ],
};

pub static ICON_BUTTON: IconButtonLook = IconButtonLook {
    base: css! {
        width: 40px; height: 40px; flex-shrink: 0; border-radius: 20px; transition: background 120ms ease;
        &:hover { background: $state-hover; } &:active { background: $state-press; } &:disabled { opacity: 0.38; }
    },
    on: css! { background: $secondary-container; &:hover { background: $secondary-container-hover; } },
    icon: css! { width: 24px; height: 24px; color: $text-2; },
    icon_on: css! { color: $on-secondary-container; },
};

pub static SWITCH: SwitchLook = SwitchLook {
    track: css! {
        display: block; position: relative; flex-shrink: 0; width: 52px; height: 32px; border: 2px solid $outline; border-radius: 16px;
        background: $surface-highest; transition: background 160ms ease, border-color 160ms ease; &:disabled { opacity: 0.38; }
    },
    track_on: css! { background: $primary; border-color: $primary; },
    // Always as large as when it is on, and scaled down when it is not: sizes do not animate.
    thumb: css! {
        position: absolute; left: 2px; top: 2px; width: 24px; height: 24px; border-radius: 12px; background: $outline;
        transform: scale(0.667); transition: transform 160ms ease, background 160ms ease;
    },
    thumb_on: css! { background: $on-primary; transform: translate(20px, 0px) scale(1); },
};

pub static CHECKBOX: CheckboxLook = CheckboxLook {
    row: css! { gap: 12px; justify-content: flex-start; border-radius: 4px; &:disabled { opacity: 0.38; } },
    mark: css! {
        display: flex; align-items: center; justify-content: center; flex-shrink: 0; width: 18px; height: 18px;
        border: 2px solid $text-2; border-radius: 2px;
    },
    mark_on: css! { background: $primary; border-color: $primary; },
    check: css! { width: 16px; height: 16px; color: $on-primary; },
    text: css! { font-family: $sans; font-size: $text-size; color: $ink; font-weight: 400; },
};

pub static RADIO: ChoiceLook = ChoiceLook {
    group: css! { display: flex; flex-direction: column; align-items: flex-start; gap: 14px; },
    item: css! { gap: 12px; border-radius: 10px; &:disabled { opacity: 0.38; } },
    item_on: Style::NONE,
    // The dot, with the ring as an outline around it.
    mark: Some(css! {
        flex-shrink: 0; width: 10px; height: 10px; margin: 5px; border-radius: 5px; outline: 2px solid $text-2; outline-offset: 3px;
    }),
    mark_on: css! { background: $primary; outline: 2px solid $primary; },
    check: None,
    text: css! { font-family: $sans; font-size: $text-size; color: $ink; font-weight: 400; },
    text_on: Style::NONE,
};

pub static SEGMENTED: ChoiceLook = ChoiceLook {
    group: css! { display: flex; height: $control-height; border: 1px solid $outline; border-radius: $radius-button; overflow: hidden; },
    item: css! {
        flex: 1; gap: 8px; padding: 0 12px; margin-left: -1px; border-left: 1px solid $outline; &:hover { background: $state-hover; }
        &:disabled { opacity: 0.38; }
    },
    item_on: css! { background: $secondary-container; &:hover { background: $secondary-container-hover; } },
    mark: None,
    mark_on: Style::NONE,
    check: Some(css! { width: 18px; height: 18px; color: $on-secondary-container; }),
    text: css! { font-family: $sans; font-size: $text-size; font-weight: 500; color: $ink; white-space: nowrap; },
    text_on: css! { color: $on-secondary-container; },
};

pub static TABS: ChoiceLook = ChoiceLook {
    group: css! { display: flex; border-bottom: 1px solid $outline-variant; },
    item: css! {
        position: relative; flex: 1; height: 48px; padding: 0 16px; &:hover { background: $state-hover; }
        &:focus-visible { outline: 3px solid $primary; outline-offset: -3px; } &:disabled { opacity: 0.38; }
    },
    item_on: Style::NONE,
    mark: Some(css! {
        position: absolute; left: 25%; right: 25%; bottom: 0; height: 3px; border-radius: 3px 3px 0 0; background: $primary;
        opacity: 0; transform: scale(0.4, 1); transition: opacity 160ms ease, transform 160ms ease;
    }),
    mark_on: css! { opacity: 1; transform: scale(1, 1); },
    check: None,
    text: css! { font-family: $sans; font-size: $text-size; font-weight: 500; color: $text-2; white-space: nowrap; },
    text_on: css! { color: $primary; },
};

/// A navigation rail.
pub static NAVIGATION: NavigationLook = NavigationLook {
    group: css! {
        display: flex; flex-direction: column; flex-shrink: 0; align-items: center; gap: 12px; width: 88px; padding: 20px 0;
        background: $surface-container;
    },
    item: css! { flex-direction: column; gap: 4px; width: 72px; border-radius: 12px; },
    item_on: Style::NONE,
    pill: css! {
        display: flex; align-items: center; justify-content: center; width: 56px; height: 32px; border-radius: 16px;
        transition: background 160ms ease; &:hover { background: $state-hover; }
    },
    pill_on: css! { background: $secondary-container; &:hover { background: $secondary-container-hover; } },
    icon: css! { width: 24px; height: 24px; color: $text-2; },
    icon_on: css! { color: $on-secondary-container; },
    text: css! { font-family: $sans; font-size: $text-small; font-weight: 500; color: $text-2; white-space: nowrap; },
    text_on: css! { color: $ink; font-weight: 700; },
    mark: None,
    mark_on: Style::NONE,
};

pub static SLIDER: SliderLook = SliderLook {
    area: css! { height: 40px; padding: 0 10px; border-radius: 20px; min-width: 120px; cursor: pointer; },
    disabled: css! { opacity: 0.38; },
    rail: css! { position: relative; height: 40px; },
    track: css! { position: absolute; left: 0; right: 0; top: 18px; height: 4px; border-radius: 2px; background: $surface-highest; },
    fill: css! { position: absolute; left: 0; top: 18px; height: 4px; border-radius: 2px; background: $primary; },
    thumb: css! {
        position: absolute; top: 10px; width: 20px; height: 20px; margin-left: -10px; border-radius: 10px; background: $primary;
        box-shadow: 0 1px 3px $shadow; transition: box-shadow 120ms ease; &:hover { box-shadow: 0 0 0 10px $primary-state; }
        &:active { box-shadow: 0 0 0 12px $primary-state; }
    },
};

pub static TEXT_FIELD: FieldLook = FieldLook {
    column: css! { display: flex; position: relative; flex-direction: column; gap: 4px; min-width: 0; },
    label: css! {
        position: absolute; left: 12px; top: 17px; z-index: 1; padding: 0 4px; background: $surface; font-family: $sans;
        font-size: $text-large; line-height: 22px; color: $text-2; pointer-events: none;
    },
    label_up: css! { top: -8px; font-size: $text-small; line-height: 16px; },
    label_focus: css! { color: $primary; },
    label_error: css! { color: $danger; },
    is_label_inside: true,
    input: css! {
        height: $field-height; padding: 0 15px; border: 1px solid $outline; border-radius: $radius-field;
        background: transparent; font-family: $sans; font-size: $text-large; color: $ink; &:hover { border-color: $ink; }
        &:focus { border-color: $primary; outline: 1px solid $primary; } &:disabled { opacity: 0.38; }
    },
    input_error: css! { border-color: $danger; &:focus { border-color: $danger; outline: 1px solid $danger; } },
    hint: css! { padding: 0 16px; font-family: $sans; font-size: $text-small; color: $text-2; },
    hint_error: css! { color: $danger; },
};

pub static POPUP: PopupLook = PopupLook {
    list: css! {
        display: flex; flex-direction: column; min-width: 112px; padding: 8px 0; border-radius: $radius-field; background: $surface-container;
        box-shadow: 0 1px 2px $shadow-strong, 0 2px 6px $shadow; transition: opacity 100ms ease; @starting { opacity: 0; }
    },
    item: css! {
        flex-shrink: 0; justify-content: flex-start; gap: 12px; height: 48px; padding: 0 12px;
        &:hover { background: $state-hover; } &:focus { background: $state-hover; outline: 0px solid $primary; } &:active { background: $state-press; }
        &:disabled { opacity: 0.38; }
    },
    item_on: css! { background: $secondary-container; },
    item_danger: Style::NONE,
    text: css! { flex: 1; font-family: $sans; font-size: $text-size; font-weight: 500; color: $ink; white-space: nowrap; },
    text_on: css! { color: $on-secondary-container; },
    text_danger: css! { color: $danger; },
    icon: css! { width: 24px; height: 24px; flex-shrink: 0; color: $text-2; },
    icon_on: css! { color: $on-secondary-container; },
    icon_danger: css! { color: $danger; },
    keys: css! { margin-left: 24px; font-family: $sans; font-size: $text-size; font-weight: 400; color: $text-2; },
    item_height: 48.0,
    edges: 16.0,
};

pub static SELECT: SelectLook = SelectLook {
    column: css! { display: flex; position: relative; flex-direction: column; min-width: 0; },
    label: css! {
        position: absolute; left: 12px; top: -8px; z-index: 1; padding: 0 4px; background: $surface; font-family: $sans;
        font-size: $text-small; line-height: 16px; color: $text-2; pointer-events: none;
    },
    button: css! {
        justify-content: space-between; height: $field-height; padding: 0 12px 0 15px; border: 1px solid $outline;
        border-radius: $radius-field; &:hover { border-color: $ink; }
        &:focus { border-color: $primary; outline: 1px solid $primary; } &:disabled { opacity: 0.38; }
    },
    text: css! { font-family: $sans; font-size: $text-large; font-weight: 400; color: $ink; white-space: nowrap; },
    chevron: css! { width: 24px; height: 24px; color: $text-2; },
    popup: &POPUP,
};

pub static PROGRESS: ProgressLook = ProgressLook {
    track: css! { height: 4px; border-radius: 2px; background: $secondary-container; overflow: hidden; },
    fill: css! { height: 100%; border-radius: 2px; background: $primary; },
    canvas: css! { width: 100%; height: 100%; color: $primary; },
};

fn arc(p: &mut Painter) {
    let ((w, h), color, turns) = (p.size(), p.foreground(), p.animate() * 0.75);
    let turn = (turns.fract() as f32) * std::f32::consts::TAU;
    let path = "M12 3a9 9 0 1 1 -8.2 5.3";
    p.turned(Point::new(w / 2.0, h / 2.0), turn, |p| {
        p.draw(Shape::Icon {
            path: path.into(),
            rect: Rect::new(0.0, 0.0, w, h),
            view_box: 24.0,
            stroke: Some(2.6),
            color,
        });
    });
}
pub static SPINNER: SpinnerLook =
    SpinnerLook { canvas: css! { width: 40px; height: 40px; color: $primary; }, draw: arc };

pub static CARD: Style = css! {
    display: flex; flex-direction: column; gap: 16px; padding: 16px; border: 1px solid $outline-variant; border-radius: $radius-card;
    background: $surface;
};

pub static ROWS: Style = css! { display: flex; flex-direction: column; border-radius: $radius-card; background: $surface-container; overflow: hidden; };
pub static ROW: RowLook = RowLook {
    row: css! { display: flex; align-items: center; justify-content: flex-start; gap: 16px; width: 100%; min-height: 56px; padding: 8px 20px 8px 16px; },
    button: css! { &:hover { background: $state-hover; } &:active { background: $state-press; } &:focus-visible { outline: 3px solid $primary; outline-offset: -3px; } },
    icon: css! { width: 24px; height: 24px; color: $text-2; },
    texts: css! { display: flex; flex-direction: column; align-items: flex-start; flex: 1; min-width: 0; },
    title: css! { font-family: $sans; font-size: $text-large; font-weight: 400; color: $ink; },
    detail: css! { font-family: $sans; font-size: $text-size; font-weight: 400; color: $text-2; },
};

pub static DIALOG: DialogLook = DialogLook {
    backdrop: css! {
        display: flex; align-items: center; justify-content: center; padding: 24px; background: $scrim;
        transition: opacity 160ms ease-out; @starting { opacity: 0; }
    },
    panel: css! {
        display: flex; flex-direction: column; width: 360px; max-width: 100%; padding: 24px; border-radius: $radius-panel;
        background: $surface-high; box-shadow: 0 4px 16px $shadow-strong; transition: transform 200ms ease-out;
        @starting { transform: translate(0px, -16px); }
    },
    title: css! { font-family: $sans; font-size: $title-size; font-weight: 400; color: $ink; },
    body: css! { margin-top: 16px; font-family: $sans; font-size: $text-size; color: $text-2; },
    actions: css! { display: flex; justify-content: flex-end; gap: 8px; margin-top: 24px; },
};

pub static BADGE: BadgeLook = BadgeLook {
    base: css! {
        display: block; align-self: center; padding: 2px 8px; border-radius: 10px; font-family: $sans; font-size: 11px; font-weight: 500;
        letter-spacing: 0.3px; white-space: nowrap;
    },
    tones: [
        css! { background: $surface-highest; color: $text-2; },
        css! { background: $primary-container; color: $on-primary-container; },
        css! { background: $success-container; color: $success; },
        css! { background: $warning-container; color: $warning; },
        css! { background: $danger-container; color: $danger; },
    ],
};

pub static BANNER: BannerLook = BannerLook {
    base: css! { display: flex; align-items: center; gap: 16px; min-height: 56px; padding: 10px 12px 10px 16px; border-radius: $radius-card; },
    tones: [
        surface(
            css! { background: $surface-high; },
            css! { color: $ink; },
            css! { width: 24px; height: 24px; color: $text-2; },
        ),
        surface(
            css! { background: $primary-container; },
            css! { color: $on-primary-container; },
            css! { width: 24px; height: 24px; color: $on-primary-container; },
        ),
        surface(
            css! { background: $success-container; },
            css! { color: $ink; },
            css! { width: 24px; height: 24px; color: $success; },
        ),
        surface(
            css! { background: $warning-container; },
            css! { color: $ink; },
            css! { width: 24px; height: 24px; color: $warning; },
        ),
        surface(
            css! { background: $danger-container; },
            css! { color: $ink; },
            css! { width: 24px; height: 24px; color: $danger; },
        ),
    ],
    texts: css! { display: flex; flex-direction: column; flex: 1; min-width: 0; gap: 2px; },
    title: css! { font-family: $sans; font-size: $text-size; font-weight: 500; },
    text: css! { font-family: $sans; font-size: $text-size; },
    close: css! { width: 32px; height: 32px; border-radius: 16px; &:hover { background: $state-hover; } },
    close_icon: css! { width: 20px; height: 20px; },
};

pub static TOOLTIP: TooltipLook = TooltipLook {
    bubble: css! {
        padding: 4px 8px; border-radius: $radius-field; background: $inverse-surface; color: $inverse-ink; font-family: $sans;
        font-size: $text-small; white-space: nowrap; transition: opacity 100ms ease 500ms; @starting { opacity: 0; }
    },
};
