//! How each component that is built from the shared parts looks. Colours, sizes and fonts are all
//! tokens.

use earkeep_framework::prelude::*;
use earkeep_framework_kit::{
    calendar::CalendarLook,
    drawer::DrawerLook,
    looks::*,
    menu::MenuLook,
    menu_bar::MenuBarLook,
    number::NumberLook,
    suggest::{SuggestLook, TokensLook},
    time::{TimeFieldLook, TimeLook, WheelLook},
    toast::ToastLook,
};

use crate::{style::paths, theme::token};

const fn surface(base: Style, text: Style, icon: Style) -> Surface {
    Surface { base, text, icon }
}

/// The button that opens a menu: the small button in the four colour styles.
pub static BUTTON: ButtonLook = ButtonLook {
    base: css! {
        height: 40px; padding: 0 12px 0 16px; gap: 8px; border-radius: $radius-button; font-family: $sans;
        font-size: $text-size; font-weight: 500; letter-spacing: 0.1px; white-space: nowrap;
        transition: background 150ms ease, border-radius 350ms cubic-bezier(0.42, 1.67, 0.21, 0.9);
        &:active { border-radius: $radius; } &:focus-visible { outline: 3px solid $secondary; outline-offset: 2px; }
        &:disabled { opacity: 0.38; }
    },
    kinds: [
        surface(
            css! { background: $primary; color: $on-primary; &:hover { background: $primary-hover; } &:active { background: $primary-press; } },
            Style::NONE,
            css! { width: 20px; height: 20px; color: $on-primary; },
        ),
        surface(
            css! {
                background: $secondary-container; color: $on-secondary-container;
                &:hover { background: $secondary-container-hover; }
            },
            Style::NONE,
            css! { width: 20px; height: 20px; color: $on-secondary-container; },
        ),
        surface(
            css! { color: $primary; &:hover { background: $primary-state; } },
            Style::NONE,
            css! { width: 20px; height: 20px; color: $primary; },
        ),
        surface(
            css! { background: $danger; color: $on-danger; &:active { opacity: 0.9; } },
            Style::NONE,
            css! { width: 20px; height: 20px; color: $on-danger; },
        ),
    ],
};

const FIELD_COLUMN: Style = css! { display: flex; position: relative; flex-direction: column; gap: 4px; min-width: 0; };
// A field is higher than usual only where large text would run into its label.
const FILLED_INPUT: Style = css! {
    height: $field-height; min-height: em(3); padding: 16px 16px 0 16px; border: 0px solid transparent; border-radius: 0;
    border-top-left-radius: $radius-field; border-top-right-radius: $radius-field; border-bottom: 1px solid $text-2;
    background: $surface-highest;
    font-family: $sans; font-size: $text-large; color: $ink;
    &:hover { background: color-mix(in srgb, $surface-highest, $ink 8%); }
    &:focus { border-bottom: 2px solid $primary; background: $surface-highest; } &:disabled { opacity: 0.38; }
};
const OUTLINED_INPUT: Style = css! {
    height: $field-height; min-height: em(3); padding: 0 15px; border: 1px solid $outline; border-radius: $radius-field;
    background: transparent; font-family: $sans; font-size: $text-large; color: $ink; &:hover { border-color: $ink; }
    &:focus { border-color: $primary; outline: 2px solid $primary; outline-offset: -1px; } &:disabled { opacity: 0.38; }
};
const HINT: Style =
    css! { padding: 0 16px; font-family: $sans; font-size: $text-small; letter-spacing: 0.4px; color: $text-2; };

/// The filled text field.
pub static TEXT_FIELD: FieldLook = FieldLook {
    column: FIELD_COLUMN,
    label: css! {
        position: absolute; left: 16px; top: 17px; z-index: 1; font-family: $sans; font-size: $text-large;
        line-height: 22px; color: $text-2; pointer-events: none;
        transition: top 150ms cubic-bezier(0.2, 0, 0, 1), font-size 150ms cubic-bezier(0.2, 0, 0, 1), line-height 150ms cubic-bezier(0.2, 0, 0, 1), margin-left 150ms cubic-bezier(0.2, 0, 0, 1), color 150ms linear;
    },
    label_up: css! { top: 7px; font-size: $text-small; line-height: 16px; },
    label_focus: css! { color: $primary; },
    label_error: css! { color: $danger; },
    is_label_inside: true,
    input: FILLED_INPUT,
    input_error: css! { border-bottom: 2px solid $danger; &:focus { border-bottom: 2px solid $danger; } },
    hint: HINT,
    hint_error: css! { color: $danger; },
};

pub static OUTLINED_TEXT_FIELD: FieldLook = FieldLook {
    column: FIELD_COLUMN,
    label: css! {
        position: absolute; left: 12px; top: 17px; z-index: 1; padding: 0 4px; background: $surface; font-family: $sans;
        font-size: $text-large; line-height: 22px; color: $text-2; pointer-events: none;
        transition: top 150ms cubic-bezier(0.2, 0, 0, 1), font-size 150ms cubic-bezier(0.2, 0, 0, 1), line-height 150ms cubic-bezier(0.2, 0, 0, 1), margin-left 150ms cubic-bezier(0.2, 0, 0, 1), color 150ms linear;
    },
    label_up: css! { top: -8px; margin-left: 0; font-size: $text-small; line-height: 16px; },
    label_focus: css! { color: $primary; },
    label_error: css! { color: $danger; },
    is_label_inside: true,
    input: OUTLINED_INPUT,
    input_error: css! { border-color: $danger; &:focus { border-color: $danger; outline: 2px solid $danger; } },
    hint: HINT,
    hint_error: css! { color: $danger; },
};

const LIST: Style = css! {
    display: flex; flex-direction: column; min-width: 112px; padding: 4px; border-radius: $radius-large;
    background: $surface-low; box-shadow: 0 1px 2px $shadow-strong, 0 2px 6px 2px $shadow;
    transition: opacity 150ms ease, transform 350ms cubic-bezier(0.42, 1.67, 0.21, 0.9);
    @starting { opacity: 0; transform: scale(0.92); } @leaving { opacity: 0; transform: scale(0.92); transition: opacity 150ms ease, transform 200ms cubic-bezier(0.3, 0, 0.8, 0.15); }
};
const ITEM: Style = css! {
    position: relative; overflow: hidden; flex-shrink: 0; justify-content: flex-start; gap: 12px; height: 44px; padding: 0 12px;
    border-radius: $radius-extra-small;
    &:hover { background: $state-hover; border-radius: $radius-medium; }
    &:focus { background: $state-hover; border-radius: $radius-medium; outline: 0px solid $primary; }
    &:active { background: $state-press; } &:disabled { opacity: 0.38; }
};
const ITEM_TEXT: Style =
    css! { flex: 1; font-family: $sans; font-size: $text-large; font-weight: 400; color: $ink; white-space: nowrap; };
const ITEM_ICON: Style = css! { width: 20px; height: 20px; flex-shrink: 0; color: $text-2; };
const KEYS: Style = css! { margin-left: 24px; font-family: $sans; font-size: 11px; font-weight: 500; color: $text-2; };

pub static POPUP: PopupLook = PopupLook {
    list: LIST,
    item: ITEM,
    item_on: css! {
        border-radius: $radius-medium; background: $tertiary-container;
        &:hover { background: color-mix(in srgb, $tertiary-container, $on-tertiary-container 8%); }
        &:focus { background: color-mix(in srgb, $tertiary-container, $on-tertiary-container 10%); }
    },
    item_danger: Style::NONE,
    text: ITEM_TEXT,
    text_on: css! { color: $on-tertiary-container; },
    text_danger: css! { color: $danger; },
    icon: ITEM_ICON,
    icon_on: css! { color: $on-tertiary-container; },
    icon_danger: css! { color: $danger; },
    keys: KEYS,
    item_height: 44.0,
    edges: 8.0,
    press: Some(crate::ripple::on_line),
};

/// The vibrant menu of Material 3 Expressive, in the tertiary colours.
pub static VIBRANT_POPUP: PopupLook = PopupLook {
    list: css! {
        display: flex; flex-direction: column; min-width: 112px; padding: 4px; border-radius: $radius-large;
        background: $tertiary-container; box-shadow: 0 1px 2px $shadow-strong, 0 2px 6px 2px $shadow;
        transition: opacity 150ms ease, transform 350ms cubic-bezier(0.42, 1.67, 0.21, 0.9);
        @starting { opacity: 0; transform: scale(0.92); } @leaving { opacity: 0; transform: scale(0.92); transition: opacity 150ms ease, transform 200ms cubic-bezier(0.3, 0, 0.8, 0.15); }
    },
    item: css! {
        position: relative; overflow: hidden; justify-content: flex-start; gap: 12px; height: 44px; flex-shrink: 0; padding: 0 12px; border-radius: $radius-extra-small;
        &:hover { background: color-mix(in srgb, $tertiary-container, $on-tertiary-container 8%); }
        &:focus { background: color-mix(in srgb, $tertiary-container, $on-tertiary-container 10%); outline: 0px solid $tertiary; }
        &:disabled { opacity: 0.38; }
    },
    item_on: css! {
        border-radius: $radius-medium; background: $tertiary; &:hover { background: $tertiary; } &:focus { background: $tertiary; }
    },
    item_danger: Style::NONE,
    text: css! { flex: 1; text-align: left; font-family: $sans; font-size: $text-size; font-weight: 500; color: $on-tertiary-container; white-space: nowrap; },
    text_on: css! { color: $on-tertiary; },
    text_danger: css! { color: $danger; },
    icon: css! { width: 20px; height: 20px; flex-shrink: 0; color: $on-tertiary-container; },
    icon_on: css! { color: $on-tertiary; },
    icon_danger: css! { color: $danger; },
    keys: css! { font-family: $sans; font-size: $text-small; color: $on-tertiary-container; white-space: nowrap; },
    item_height: 44.0,
    edges: 8.0,
    press: Some(crate::ripple::on_line),
};

/// Menus of a menu bar and of the pointer's second button.
pub static MENU: MenuLook = MenuLook {
    backdrop: Style::NONE,
    list: LIST,
    item: ITEM,
    item_open: css! { background: $state-hover; },
    text: ITEM_TEXT,
    text_danger: css! { color: $danger; },
    icon: ITEM_ICON,
    icon_danger: css! { color: $danger; },
    radio: None,
    keys: KEYS,
    chevron: css! { width: 20px; height: 20px; flex-shrink: 0; color: $text-2; },
    separator: css! { flex-shrink: 0; height: 1px; margin: 4px 12px; background: $outline-variant; },
    header: css! { padding: 8px 12px 4px 12px; font-family: $sans; font-size: $text-size; font-weight: 500; color: $text-2; },
    item_height: 44.0,
    separator_height: 9.0,
    edges: 8.0,
    width: 224.0,
    press: Some(crate::ripple::on_line),
};

pub static MENU_BAR: MenuBarLook = MenuBarLook {
    bar: css! { display: flex; flex-shrink: 0; gap: 4px; padding: 4px; background: $surface-container; },
    title: css! {
        height: 32px; padding: 0 12px; border-radius: 16px; font-family: $sans; font-size: $text-size; font-weight: 500;
        color: $ink; &:hover { background: $state-hover; }
        &:focus-visible { outline: 3px solid $secondary; outline-offset: -3px; }
    },
    title_open: css! { background: $secondary-container; color: $on-secondary-container; },
    menu: &MENU,
};

pub static SELECT: SelectLook = SelectLook {
    column: FIELD_COLUMN,
    label: css! {
        position: absolute; left: 16px; top: 7px; z-index: 1; font-family: $sans; font-size: $text-small; line-height: 16px;
        color: $text-2; pointer-events: none;
    },
    button: css! {
        justify-content: space-between; gap: 8px; height: $field-height; min-height: em(3); padding: 16px 12px 0 16px; font-size: $text-large;
        border-top-left-radius: $radius-field; border-top-right-radius: $radius-field; border-bottom: 1px solid $text-2;
        background: $surface-highest; &:hover { background: color-mix(in srgb, $surface-highest, $ink 8%); }
        &:focus { border-bottom: 2px solid $primary; } &:disabled { opacity: 0.38; }
    },
    text: css! { font-family: $sans; font-size: $text-large; font-weight: 400; color: $ink; white-space: nowrap; },
    chevron: css! { width: 24px; height: 24px; margin-top: -16px; color: $text-2; },
    popup: &POPUP,
};

pub static CARD: Style = css! {
    display: flex; flex-direction: column; gap: 16px; padding: 16px; border: 1px solid $outline-variant;
    border-radius: $radius-card; background: $surface;
};
pub static FILLED_CARD: Style = css! {
    display: flex; flex-direction: column; gap: 16px; padding: 16px; border-radius: $radius-card; background: $surface-highest;
};
pub static ELEVATED_CARD: Style = css! {
    display: flex; flex-direction: column; gap: 16px; padding: 16px; border-radius: $radius-card; background: $surface-low;
    box-shadow: 0 1px 2px $shadow-strong, 0 1px 3px 1px $shadow;
};

/// Lists as Material 3 Expressive draws them: each line a surface of its own, two pixels apart.
pub static ROWS: Style = css! { display: flex; flex-direction: column; gap: 2px; flex-shrink: 0; border-radius: $radius-large; overflow: hidden; };
pub static ROW: RowLook = RowLook {
    row: css! {
        display: flex; align-items: center; justify-content: flex-start; gap: 12px; width: 100%; min-height: 56px;
        padding: 10px 16px; border-radius: $radius-extra-small; background: $surface-container;
    },
    button: css! {
        position: relative; overflow: hidden; transition: border-radius 350ms cubic-bezier(0.42, 1.67, 0.21, 0.9), background 150ms ease;
        &:hover { background: color-mix(in srgb, $surface-container, $ink 8%); border-radius: $radius-medium; }
        &:active { background: color-mix(in srgb, $surface-container, $ink 10%); border-radius: $radius-large; }
        &:focus-visible { outline: 3px solid $secondary; outline-offset: -3px; }
    },
    icon: css! { width: 24px; height: 24px; color: $text-2; },
    texts: css! { display: flex; flex-direction: column; align-items: flex-start; flex: 1; min-width: 0; },
    title: css! { font-family: $sans; font-size: $text-large; font-weight: 400; letter-spacing: 0.5px; color: $ink; },
    detail: css! { font-family: $sans; font-size: $text-size; font-weight: 400; letter-spacing: 0.25px; color: $text-2; },
    press: Some(crate::ripple::on_line),
};

pub static DIALOG: DialogLook = DialogLook {
    backdrop: css! {
        display: flex; align-items: center; justify-content: center; padding: 24px; background: $scrim; padding-top: max(24px, env(safe-area-inset-top)); padding-bottom: max(24px, env(keyboard-inset-height));
        transition: opacity 200ms ease-out; @starting { opacity: 0; } @leaving { opacity: 0; }
    },
    panel: css! {
        display: flex; flex-direction: column; width: 360px; min-width: 280px; max-width: 100%; padding: 24px;
        border-radius: $radius-panel; background: $surface-high; box-shadow: 0 1px 3px $shadow-strong, 0 4px 8px 3px $shadow;
        transition: transform 500ms cubic-bezier(0.38, 1.21, 0.22, 1.0); @starting { transform: translate(0px, -24px); } @leaving { transform: translate(0px, -24px); transition: opacity 150ms ease, transform 200ms cubic-bezier(0.3, 0, 0.8, 0.15); }
    },
    title: css! { font-family: $brand; font-size: 24px; line-height: 32px; font-weight: 400; color: $ink; },
    body: css! { margin-top: 16px; font-family: $sans; font-size: $text-size; line-height: 20px; color: $text-2; },
    actions: css! { display: flex; justify-content: flex-end; gap: 8px; margin-top: 24px; },
};

/// A large badge. [`Dot`](crate::Dot) is the small one.
pub static BADGE: BadgeLook = BadgeLook {
    base: css! {
        display: block; align-self: center; min-width: 16px; padding: 0 4px; border-radius: 8px; font-family: $sans; font-size: 11px;
        line-height: 16px; font-weight: 500; letter-spacing: 0.5px; white-space: nowrap; text-align: center;
    },
    tones: [
        css! { background: $surface-highest; color: $text-2; },
        css! { background: $primary; color: $on-primary; },
        css! { background: $success-container; color: $success; },
        css! { background: $warning-container; color: $warning; },
        css! { background: $danger; color: $on-danger; },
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

/// The plain tooltip.
pub static TOOLTIP: TooltipLook = TooltipLook {
    bubble: css! {
        max-width: 320px; min-height: 24px; padding: 4px 8px; border-radius: $radius-field; background: $inverse-surface;
        color: $inverse-ink; font-family: $sans; font-size: $text-small; line-height: 16px; letter-spacing: 0.4px;
        white-space: nowrap; transition: opacity 150ms ease 500ms; @starting { opacity: 0; } @leaving { opacity: 0; transition-delay: 0ms; }
    },
};

/// The snackbar.
pub static SNACKBAR: ToastLook = ToastLook {
    area: css! { display: flex; flex-direction: column; justify-content: flex-end; align-items: center; gap: 8px; padding: 16px; padding-bottom: max(16px, env(safe-area-inset-bottom)); },
    toast: css! {
        display: flex; align-items: center; gap: 4px; width: 344px; max-width: 100%; min-height: 48px; padding: 0 4px 0 16px;
        border-radius: $radius-field; background: $inverse-surface; box-shadow: 0 1px 3px $shadow-strong, 0 4px 8px 3px $shadow;
        transition: transform 500ms cubic-bezier(0.38, 1.21, 0.22, 1.0), opacity 150ms ease;
        @starting { opacity: 0; transform: translate(0px, 16px) scale(0.9); } @leaving { opacity: 0; height: 0; min-height: 0; padding-top: 0; padding-bottom: 0; margin-bottom: -8px; transition: opacity 100ms ease, height 200ms ease, min-height 200ms ease, padding 200ms ease, margin 200ms ease; }
    },
    icon: css! { width: 24px; height: 24px; flex-shrink: 0; margin-right: 8px; color: $inverse-ink; },
    texts: css! { display: flex; flex-direction: column; flex: 1; min-width: 0; padding: 14px 0; },
    text: css! { font-family: $sans; font-size: $text-size; line-height: 20px; color: $inverse-ink; },
    detail: css! { font-family: $sans; font-size: $text-size; line-height: 20px; color: $inverse-ink; },
    action: css! {
        flex-shrink: 0; height: 40px; padding: 0 12px; border-radius: 20px;
        &:hover { background: color-mix(in srgb, transparent, $inverse-primary 8%); }
        &:focus-visible { outline: 3px solid $inverse-primary; outline-offset: -3px; }
    },
    action_text: css! { font-family: $sans; font-size: $text-size; font-weight: 500; color: $inverse-primary; white-space: nowrap; },
    close: css! {
        flex-shrink: 0; width: 40px; height: 40px; border-radius: 20px;
        &:hover { background: color-mix(in srgb, transparent, $inverse-ink 8%); }
        &:focus-visible { outline: 3px solid $inverse-primary; outline-offset: -3px; }
    },
    close_icon: css! { width: 24px; height: 24px; color: $inverse-ink; },
    tones: [Style::NONE, Style::NONE, Style::NONE, Style::NONE, Style::NONE],
};

const NAV_BUTTON: Style = css! {
    width: 40px; height: 40px; flex-shrink: 0; border-radius: 20px; &:hover { background: $state-hover; }
    &:focus-visible { outline: 3px solid $secondary; outline-offset: -3px; } &:disabled { opacity: 0.38; }
};
const DAY_CELL: Style =
    css! { display: flex; align-items: center; justify-content: center; width: 40px; height: 40px; };
const DAY: Style = css! { position: relative; overflow: hidden;
    width: 40px; height: 40px; border-radius: 20px; &:hover { background: $state-hover; }
    &:focus-visible { outline: 3px solid $secondary; outline-offset: -3px; } &:disabled { opacity: 0.38; }
};
const DAY_TEXT: Style = css! { font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; };

pub static CALENDAR: CalendarLook = CalendarLook {
    base: css! { display: flex; flex-direction: column; flex-shrink: 0; width: 296px; gap: 0; padding: 4px 8px 8px 8px; },
    header: css! { display: flex; align-items: center; height: 48px; },
    title: css! {
        height: 40px; padding: 0 8px; gap: 4px; border-radius: 20px; margin-right: auto; &:hover { background: $state-hover; }
        &:focus-visible { outline: 3px solid $secondary; outline-offset: -3px; }
    },
    title_text: css! { font-family: $sans; font-size: $text-size; font-weight: 500; color: $text-2; white-space: nowrap; },
    title_icon: css! { width: 18px; height: 18px; color: $text-2; },
    nav: NAV_BUTTON,
    nav_icon: css! { width: 24px; height: 24px; color: $text-2; },
    week: css! { display: flex; justify-content: space-between; },
    weekday: DAY_CELL,
    weekday_text: css! { font-family: $sans; font-size: $text-large; font-weight: 400; color: $ink; },
    cell: DAY_CELL,
    cell_in_range: css! { background: $secondary-container; },
    cell_start: css! { background: $secondary-container; border-top-left-radius: 20px; border-bottom-left-radius: 20px; },
    cell_end: css! { background: $secondary-container; border-top-right-radius: 20px; border-bottom-right-radius: 20px; },
    day: DAY,
    day_today: css! { border: 1px solid $primary; },
    day_in_range: Style::NONE,
    day_selected: css! { border: 0px solid transparent; background: $primary; &:hover { background: $primary-hover; } },
    day_outside: None,
    text: DAY_TEXT,
    text_today: css! { color: $primary; },
    text_in_range: css! { color: $on-secondary-container; },
    text_selected: css! { color: $on-primary; },
    text_outside: css! { color: $text-2; },
    years: css! { display: flex; flex-wrap: wrap; gap: 8px 16px; padding: 8px 12px; },
    year: css! {
        width: 72px; height: 36px; border-radius: 18px; &:hover { background: $state-hover; }
        &:focus-visible { outline: 3px solid $secondary; outline-offset: -3px; }
    },
    year_selected: css! { background: $primary; &:hover { background: $primary-hover; } },
    year_text: css! { font-family: $sans; font-size: $text-large; color: $text-2; },
    year_text_selected: css! { color: $on-primary; },
    press: Some(crate::ripple::on_day),
};

/// The navigation drawer and the side sheet: from a side, or from below.
pub static DRAWER: DrawerLook = DrawerLook {
    backdrop: css! { display: flex; background: $scrim; transition: opacity 200ms ease; @starting { opacity: 0; } @leaving { opacity: 0; } },
    panels: [
        css! {
            display: flex; flex-direction: column; width: 360px; max-width: 80%; height: 100%; overflow-y: auto; padding-top: env(safe-area-inset-top); padding-bottom: env(safe-area-inset-bottom);
            background: $surface-low; border-top-right-radius: $radius-large; border-bottom-right-radius: $radius-large;
            box-shadow: 0 1px 3px $shadow-strong, 0 4px 8px 3px $shadow;
            transition: transform 500ms cubic-bezier(0.38, 1.21, 0.22, 1.0); @starting { transform: translate(-100%, 0px); } @leaving { transform: translate(-100%, 0px); transition: opacity 150ms ease, transform 200ms cubic-bezier(0.3, 0, 0.8, 0.15); }
        },
        css! {
            display: flex; flex-direction: column; width: 400px; max-width: 80%; height: 100%; margin-left: auto; overflow-y: auto; padding-top: env(safe-area-inset-top); padding-bottom: env(safe-area-inset-bottom);
            background: $surface-low; border-top-left-radius: $radius-large; border-bottom-left-radius: $radius-large;
            box-shadow: 0 1px 3px $shadow-strong, 0 4px 8px 3px $shadow;
            transition: transform 500ms cubic-bezier(0.38, 1.21, 0.22, 1.0); @starting { transform: translate(100%, 0px); } @leaving { transform: translate(100%, 0px); transition: opacity 150ms ease, transform 200ms cubic-bezier(0.3, 0, 0.8, 0.15); }
        },
        css! {
            display: flex; flex-direction: column; width: 640px; max-width: 100%; max-height: 90%; margin: auto auto 0 auto; padding-bottom: env(safe-area-inset-bottom);
            overflow-y: auto; background: $surface-low; border-top-left-radius: $radius-extra-large;
            border-top-right-radius: $radius-extra-large; box-shadow: 0 1px 3px $shadow-strong, 0 4px 8px 3px $shadow;
            transition: transform 500ms cubic-bezier(0.38, 1.21, 0.22, 1.0); @starting { transform: translate(0px, 100%); } @leaving { transform: translate(0px, 100%); transition: opacity 150ms ease, transform 200ms cubic-bezier(0.3, 0, 0.8, 0.15); }
        },
    ],
    standard: [
        css! { display: flex; flex-direction: column; flex-shrink: 0; width: 360px; background: $surface; border-right: 1px solid $outline-variant; transition: margin 500ms cubic-bezier(0.2, 0, 0, 1); @starting { margin-left: -360px; } @leaving { margin-left: -360px; transition: margin 200ms cubic-bezier(0.3, 0, 0.8, 0.15); } },
        css! { display: flex; flex-direction: column; flex-shrink: 0; width: 320px; background: $surface; border-left: 1px solid $outline-variant; transition: margin 500ms cubic-bezier(0.2, 0, 0, 1); @starting { margin-right: -320px; } @leaving { margin-right: -320px; transition: margin 200ms cubic-bezier(0.3, 0, 0.8, 0.15); } },
        css! { display: flex; flex-direction: column; flex-shrink: 0; background: $surface-low; border-top: 1px solid $outline-variant; },
    ],
};

const SMALL_BUTTON: Style = css! {
    width: 40px; height: 40px; flex-shrink: 0; border-radius: 20px; &:hover { background: $state-hover; }
    &:focus-visible { outline: 3px solid $secondary; outline-offset: -3px; } &:disabled { opacity: 0.38; }
};
const SMALL_ICON: Style = css! { width: 24px; height: 24px; color: $text-2; };
const LABEL: Style =
    css! { font-family: $sans; font-size: $text-small; font-weight: 400; letter-spacing: 0.4px; color: $text-2; };
const COLUMN: Style = css! { display: flex; flex-direction: column; gap: 4px; min-width: 0; };
/// The outline of a field with its buttons inside it.
const FRAMED: Style = css! {
    display: flex; align-items: center; height: 56px; padding-right: 4px; border: 1px solid $outline; border-radius: $radius-field;
    &:hover { border-color: $ink; } &:focus-within { border-color: $primary; outline: 2px solid $primary; outline-offset: -1px; }
};
const IN_FRAME: Style = css! {
    flex: 1; min-width: 0; height: 54px; padding: 0 15px; border: 0px solid transparent; background: transparent;
    font-family: $sans; font-size: $text-large; color: $ink; &:focus { outline: 0px solid transparent; } &:disabled { opacity: 0.38; }
};

pub static NUMBER: NumberLook = NumberLook {
    column: COLUMN,
    label: LABEL,
    row: FRAMED,
    row_error: css! { border-color: $danger; &:focus-within { border-color: $danger; outline: 2px solid $danger; outline-offset: -1px; } },
    input: IN_FRAME,
    input_error: Style::NONE,
    button: SMALL_BUTTON,
    icon: SMALL_ICON,
    hint: LABEL,
    hint_error: css! { color: $danger; },
    down: "M5 12h14",
    up: paths::PLUS,
    has_buttons: true,
    up_first: false,
};

pub static COMBO: SuggestLook = SuggestLook {
    column: COLUMN,
    label: LABEL,
    row: FRAMED,
    input: IN_FRAME,
    button: SMALL_BUTTON,
    icon: SMALL_ICON,
    glyph: Some(paths::DOWN),
    is_toggle: true,
    popup: &POPUP,
};

pub static TOKENS: TokensLook = TokensLook {
    column: COLUMN,
    label: LABEL,
    field: css! {
        display: flex; flex-wrap: wrap; align-items: center; gap: 8px; min-height: 56px; padding: 8px 15px;
        border: 1px solid $outline; border-radius: $radius-field;
    },
    token: css! {
        display: flex; align-items: center; gap: 4px; height: 32px; padding: 0 4px 0 12px; border: 1px solid $outline-variant;
        border-radius: $radius; &:focus { background: $secondary-container; outline: 2px solid $secondary; }
    },
    text: css! { font-family: $sans; font-size: $text-size; font-weight: 500; color: $ink; white-space: nowrap; },
    remove: css! { width: 24px; height: 24px; border-radius: 12px; &:hover { background: $state-hover; } },
    icon: css! { width: 18px; height: 18px; color: $text-2; },
    input: css! { flex: 1; min-width: 80px; height: 32px; border: 0px solid transparent; background: transparent; font-family: $sans; font-size: $text-large; color: $ink; },
    popup: &POPUP,
};

const SEGMENT: Style = css! {
    display: flex; align-items: center; justify-content: center; min-width: 56px; height: 56px; padding: 0 8px;
    border-radius: $radius; background: $surface-highest; &:focus { background: $primary-container; outline: 2px solid $primary; }
};

/// The time input: typed hours and minutes.
pub static TIME_FIELD: TimeFieldLook = TimeFieldLook {
    column: COLUMN,
    label: LABEL,
    field: css! { display: flex; align-items: center; gap: 6px; },
    disabled: css! { opacity: 0.38; },
    segment: SEGMENT,
    text: css! { font-family: $brand; font-size: 32px; line-height: 40px; color: $ink; },
    placeholder: css! { color: $text-2; },
    separator: css! { font-family: $brand; font-size: 32px; color: $ink; },
};

pub static TIME: TimeLook = TimeLook {
    column: COLUMN,
    label: LABEL,
    button: css! {
        display: flex; align-items: center; justify-content: center; width: 240px; height: 56px; padding: 0; border: 1px solid $outline;
        border-radius: $radius-field; &:hover { border-color: $ink; }
        &:focus-visible { outline: 2px solid $primary; outline-offset: -1px; } &:disabled { opacity: 0.38; }
    },
    part: css! { flex: 1; display: flex; justify-content: center; },
    text: css! { font-family: $sans; font-size: $text-large; color: $ink; },
    placeholder: css! { color: $text-2; },
    divider: css! { width: 1px; height: 32px; background: $outline-variant; },
    backdrop: Style::NONE,
    flyout: css! {
        display: flex; flex-direction: column; border-radius: $radius-extra-large; background: $surface-high;
        box-shadow: 0 1px 3px $shadow-strong, 0 4px 8px 3px $shadow; overflow: hidden;
        transition: opacity 150ms ease; @starting { opacity: 0; } @leaving { opacity: 0; }
    },
    columns: css! { display: flex; padding: 8px; gap: 8px; },
    wheel: WheelLook {
        column: css! { display: flex; flex-direction: column; flex: 1; overflow: hidden; },
        item: css! { height: 40px; border-radius: 20px; &:hover { background: $state-hover; } },
        item_on: css! { background: $primary; &:hover { background: $primary-hover; } },
        text: css! { font-family: $sans; font-size: $text-large; color: $ink; },
        text_on: css! { color: $on-primary; },
        visible: 5,
    },
    actions: css! { display: flex; justify-content: flex-end; gap: 8px; padding: 8px; border-top: 1px solid $outline-variant; },
    action: css! { width: 64px; height: 40px; border-radius: 20px; &:hover { background: $state-hover; } },
    icon: css! { width: 24px; height: 24px; color: $primary; },
    middle: 108.0,
    width: 240.0,
};
