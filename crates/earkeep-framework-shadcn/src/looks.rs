//! How each component looks: the Tailwind classes of shadcn/ui's `new-york-v4` as styles. Colours, sizes
//! and fonts are all tokens.

use earkeep_framework::{
    prelude::*,
    scene::{Point, Rect, Shape},
    tree::Painter,
};
use earkeep_framework_kit::{
    calendar::CalendarLook,
    drawer::DrawerLook,
    looks::*,
    menu::MenuLook,
    menu_bar::MenuBarLook,
    number::NumberLook,
    outline::OutlineLook,
    sheet::PopoverLook,
    split::SplitLook,
    suggest::{SuggestLook, TokensLook},
    time::{TimeFieldLook, TimeLook, WheelLook},
    toast::ToastLook,
};

use crate::theme::token;

const fn surface(base: Style, icon: Style) -> Surface {
    Surface { base, text: Style::NONE, icon }
}
/// `text-sm`
pub(crate) const TEXT: Style =
    css! { font-family: $sans; font-size: $text-size; line-height: 20px; font-weight: 400; color: $ink; };
pub(crate) const MUTED_TEXT: Style =
    css! { font-family: $sans; font-size: $text-size; line-height: 20px; font-weight: 400; color: $text-2; };
/// `Label`
pub(crate) const LABEL: Style =
    css! { font-family: $sans; font-size: $text-size; line-height: 18px; font-weight: 500; color: $ink; };
const HINT: Style = MUTED_TEXT;
const DANGER_TEXT: Style = css! { color: $danger; };
const COLUMN: Style = css! { display: flex; flex-direction: column; gap: 8px; min-width: 0; };
const SMALL_ICON: Style = css! { width: 16px; height: 16px; flex-shrink: 0; color: $text-2; };

pub static BUTTON: ButtonLook = ButtonLook {
    base: css! {
        height: $control-height; padding: 0 16px; gap: 8px; border: 1px solid transparent; border-radius: $radius; font-family: $sans;
        font-size: $text-size; font-weight: 500; white-space: nowrap; cursor: default; transition: background 150ms ease;
        &:focus-visible { border-color: $ring; outline: 3px solid $focus-ring; outline-offset: 0px; } &:disabled { opacity: 0.5; }
    },
    kinds: [
        surface(
            css! { background: $accent; color: $on-accent; &:hover { background: $accent-hover; } },
            css! { width: 16px; height: 16px; color: $on-accent; },
        ),
        surface(
            css! {
                border-color: $input; background: $field; color: $ink; box-shadow: 0 1px 2px $shadow-low;
                &:hover { background: $field-hover; } &:focus-visible { border-color: $ring; }
            },
            css! { width: 16px; height: 16px; color: $ink; },
        ),
        surface(
            css! { color: $ink; &:hover { background: $ghost-hover; } },
            css! { width: 16px; height: 16px; color: $ink; },
        ),
        surface(
            css! {
                background: $danger-fill; color: $on-danger; &:hover { background: $danger-hover; }
                &:focus-visible { outline: 3px solid $danger-ring; }
            },
            css! { width: 16px; height: 16px; color: $on-danger; },
        ),
    ],
};
pub(crate) static SECONDARY: Surface = surface(
    css! { background: $secondary; color: $on-secondary; &:hover { background: $secondary-hover; } },
    css! { width: 16px; height: 16px; color: $on-secondary; },
);
pub(crate) static LINK: Surface = surface(
    css! { color: $accent; &:hover { text-decoration: underline; } },
    css! { width: 16px; height: 16px; color: $accent; },
);

pub static ICON_BUTTON: IconButtonLook = IconButtonLook {
    base: css! {
        width: $control-height; height: $control-height; flex-shrink: 0; border: 1px solid transparent; border-radius: $radius; cursor: default;
        transition: background 150ms ease; &:hover { background: $ghost-hover; } &:disabled { opacity: 0.5; }
        &:focus-visible { border-color: $ring; outline: 3px solid $focus-ring; outline-offset: 0px; }
    },
    on: css! { background: $hover; &:hover { background: $hover; } },
    icon: css! { width: 16px; height: 16px; color: $ink; },
    icon_on: Style::NONE,
};

pub static SWITCH: SwitchLook = SwitchLook {
    track: css! {
        display: block; position: relative; flex-shrink: 0; width: 32px; height: 18px; border: 1px solid transparent; border-radius: 9px;
        background: $input; box-shadow: 0 1px 2px $shadow-low; cursor: default; transition: background 150ms ease;
        &:focus-visible { border-color: $ring; outline: 3px solid $focus-ring; outline-offset: 0px; } &:disabled { opacity: 0.5; }
    },
    track_on: css! { background: $accent; },
    thumb: css! {
        position: absolute; left: 0px; top: 0px; width: 16px; height: 16px; border-radius: 8px; background: $knob; transition: transform 150ms ease;
    },
    thumb_on: css! { background: $on-accent; transform: translate(14px, 0px); },
};

pub static CHECKBOX: CheckboxLook = CheckboxLook {
    row: css! {
        gap: 8px; justify-content: flex-start; min-height: 20px; cursor: default; border-radius: $radius-small; &:disabled { opacity: 0.5; }
        &:focus-visible { outline: 3px solid $focus-ring; outline-offset: 1px; }
    },
    mark: css! {
        display: flex; align-items: center; justify-content: center; flex-shrink: 0; width: 16px; height: 16px; border: 1px solid $input;
        border-radius: 4px; background: $field; box-shadow: 0 1px 2px $shadow-low;
    },
    mark_on: css! { background: $accent; border-color: $accent; },
    check: css! { width: 14px; height: 14px; color: $on-accent; },
    text: LABEL,
};

pub static RADIO: ChoiceLook = ChoiceLook {
    group: css! { display: flex; flex-direction: column; align-items: flex-start; gap: 12px; },
    item: css! {
        gap: 12px; min-height: 18px; cursor: default; border-radius: 9px; &:disabled { opacity: 0.5; }
        &:focus-visible { outline: 3px solid $focus-ring; outline-offset: 1px; }
    },
    item_on: Style::NONE,
    mark: Some(css! {
        position: relative; flex-shrink: 0; width: 16px; height: 16px; border: 1px solid $input; border-radius: 8px; background: $field;
        box-shadow: 0 1px 2px $shadow-low;
    }),
    // The dot in the ring is one box: what is between them is its thick, clear border.
    mark_on: css! { border: 4px solid $paper; background: $accent; box-shadow: 0 0 0 1px $input; width: 14px; height: 14px; margin: 1px; },
    check: None,
    text: LABEL,
    text_on: Style::NONE,
};

pub static SEGMENTED: ChoiceLook = ChoiceLook {
    group: css! {
        display: flex; align-self: flex-start; height: $control-height; border: 1px solid $input; border-radius: $radius; background: $field;
        box-shadow: 0 1px 2px $shadow-low; overflow: hidden;
    },
    item: css! {
        flex: 1; padding: 0 12px; cursor: default; transition: background 150ms ease; &:hover { background: $muted; } &:disabled { opacity: 0.5; }
        &:focus-visible { outline: 3px solid $focus-ring; outline-offset: -3px; }
    },
    item_on: css! { background: $hover; &:hover { background: $hover; } },
    mark: None,
    mark_on: Style::NONE,
    check: None,
    text: css! { font-family: $sans; font-size: $text-size; font-weight: 500; color: $text-2; white-space: nowrap; },
    text_on: css! { color: $ink; },
};

pub static TABS: ChoiceLook = ChoiceLook {
    group: css! {
        display: flex; align-self: flex-start; height: $control-height; padding: 3px; border-radius: $radius-panel; background: $muted;
    },
    item: css! {
        flex: 1; padding: 0 8px; border: 1px solid transparent; border-radius: $radius; cursor: default; transition: background 150ms ease;
        &:disabled { opacity: 0.5; } &:focus-visible { border-color: $ring; outline: 3px solid $focus-ring; outline-offset: 0px; }
    },
    item_on: css! { background: $tab; border-color: $tab-border; box-shadow: 0 1px 3px $shadow; },
    mark: None,
    mark_on: Style::NONE,
    check: None,
    text: css! { font-family: $sans; font-size: $text-size; font-weight: 500; color: $text-2; white-space: nowrap; },
    text_on: css! { color: $ink; },
};

/// `variant="line"`
pub static LINE_TABS: ChoiceLook = ChoiceLook {
    group: css! { display: flex; align-self: flex-start; gap: 4px; height: $control-height; },
    item: css! {
        position: relative; flex: 1; padding: 0 8px; border-radius: $radius; cursor: default; &:disabled { opacity: 0.5; }
        &:focus-visible { outline: 3px solid $focus-ring; outline-offset: -3px; }
    },
    item_on: Style::NONE,
    mark: Some(css! {
        position: absolute; left: 0; right: 0; bottom: 0; height: 2px; background: $ink; opacity: 0; transition: opacity 150ms ease;
    }),
    mark_on: css! { opacity: 1; },
    check: None,
    text: css! { font-family: $sans; font-size: $text-size; font-weight: 500; color: $text-2; white-space: nowrap; },
    text_on: css! { color: $ink; },
};

/// `Sidebar`, with the buttons of its menu.
pub static NAVIGATION: NavigationLook = NavigationLook {
    group: css! {
        display: flex; flex-direction: column; flex-shrink: 0; gap: 4px; width: 224px; padding: 8px; border-right: 1px solid $sidebar-border;
        background: $sidebar;
    },
    item: css! {
        justify-content: flex-start; flex-shrink: 0; gap: 8px; height: 32px; padding: 0 8px; border-radius: $radius; cursor: default;
        &:hover { background: $sidebar-hover; } &:focus-visible { outline: 2px solid $ring; outline-offset: -2px; }
    },
    item_on: css! { background: $sidebar-hover; },
    pill: Style::NONE,
    pill_on: Style::NONE,
    icon: css! { width: 16px; height: 16px; color: $ink; },
    icon_on: Style::NONE,
    text: css! { font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; white-space: nowrap; },
    text_on: css! { font-weight: 500; },
    mark: None,
    mark_on: Style::NONE,
};

pub static SLIDER: SliderLook = SliderLook {
    area: css! { height: 20px; padding: 0 8px; border-radius: 10px; min-width: 120px; &:focus-visible { outline: 3px solid $focus-ring; outline-offset: 0px; } },
    disabled: css! { opacity: 0.5; },
    rail: css! { position: relative; height: 100%; },
    track: css! { position: absolute; left: -8px; right: -8px; top: 7px; height: 6px; border-radius: 3px; background: $muted; },
    fill: css! { position: absolute; left: -8px; top: 7px; height: 6px; padding-right: 8px; border-radius: 3px; background: $accent; },
    thumb: css! {
        position: absolute; top: 2px; width: 16px; height: 16px; margin-left: -8px; border: 1px solid $accent; border-radius: 8px;
        background: $on-danger; box-shadow: 0 1px 3px $shadow; transition: box-shadow 150ms ease; &:hover { box-shadow: 0 0 0 4px $focus-ring; }
    },
};

/// `Input`: an edge, no surface in the light, and a ring while it has the focus.
const INPUT: Style = css! {
    height: $control-height; padding: 0 12px; border: 1px solid $input; border-radius: $radius; background: $field; font-family: $sans;
    font-size: $text-size; color: $ink; box-shadow: 0 1px 2px $shadow-low; transition: border-color 150ms ease;
    &:focus { border-color: $ring; outline: 3px solid $focus-ring; outline-offset: 0px; } &:disabled { opacity: 0.5; }
};
const INPUT_ERROR: Style = css! { border-color: $danger; &:focus { border-color: $danger; outline: 3px solid $danger-ring; outline-offset: 0px; } };

pub static TEXT_FIELD: FieldLook = FieldLook {
    column: COLUMN,
    label: LABEL,
    label_up: Style::NONE,
    label_focus: Style::NONE,
    label_error: DANGER_TEXT,
    is_label_inside: false,
    input: INPUT,
    input_error: INPUT_ERROR,
    hint: HINT,
    hint_error: DANGER_TEXT,
};

/// `DropdownMenuContent` and `SelectContent`
pub static POPUP: PopupLook = PopupLook {
    list: css! {
        display: flex; flex-direction: column; padding: 4px; border: 1px solid $border; border-radius: $radius; background: $popover;
        box-shadow: 0 4px 6px $shadow, 0 2px 4px $shadow; transition: opacity 100ms ease, transform 100ms ease; @starting { opacity: 0; transform: scale(0.95); } @leaving { opacity: 0; transform: scale(0.95); }
    },
    item: css! {
        flex-shrink: 0; justify-content: flex-start; gap: 8px; height: 32px; padding: 0 8px; border-radius: $radius-small; cursor: default;
        &:hover { background: $hover; } &:focus { background: $hover; outline: 0px solid $ring; } &:disabled { opacity: 0.5; }
    },
    item_on: Style::NONE,
    item_danger: css! { &:hover { background: $danger-soft; } &:focus { background: $danger-soft; } },
    text: css! { flex: 1; font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; white-space: nowrap; },
    text_on: Style::NONE,
    text_danger: DANGER_TEXT,
    icon: SMALL_ICON,
    icon_on: css! { color: $ink; },
    icon_danger: DANGER_TEXT,
    keys: css! { margin-left: 24px; font-family: $sans; font-size: $text-small; font-weight: 400; letter-spacing: 1.2px; color: $text-2; },
    item_height: 32.0,
    edges: 10.0,
    press: None,
};

pub static SELECT: SelectLook = SelectLook {
    column: COLUMN,
    label: LABEL,
    button: css! {
        justify-content: space-between; gap: 8px; min-width: 64px; height: $control-height; padding: 0 12px; border: 1px solid $input;
        border-radius: $radius; background: $field; box-shadow: 0 1px 2px $shadow-low; cursor: default; &:disabled { opacity: 0.5; }
        &:focus-visible { border-color: $ring; outline: 3px solid $focus-ring; outline-offset: 0px; }
    },
    text: css! { font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; white-space: nowrap; },
    chevron: SMALL_ICON,
    popup: &POPUP,
};

pub static PROGRESS: ProgressLook = ProgressLook {
    track: css! { height: 8px; border-radius: 4px; background: $accent-soft; overflow: hidden; },
    fill: css! { height: 8px; border-radius: 4px; background: $accent; transition: width 150ms ease; },
    canvas: css! { width: 100%; height: 8px; color: $accent; },
};

/// Lucide's `loader-circle`, once around in a second.
fn arc(p: &mut Painter) {
    let ((w, h), color, turns) = (p.size(), p.foreground(), p.animate());
    let turn = (turns.fract() as f32) * std::f32::consts::TAU;
    p.turned(Point::new(w / 2.0, h / 2.0), turn, |p| {
        p.draw(Shape::Icon {
            path: "M21 12a9 9 0 1 1-6.219-8.56".into(),
            rect: Rect::new(0.0, 0.0, w, h),
            view_box: 24.0,
            stroke: Some(2.0),
            color,
        });
    });
}
pub static SPINNER: SpinnerLook = SpinnerLook { canvas: css! { width: 16px; height: 16px; color: $ink; }, draw: arc };

pub static CARD: Style = css! {
    display: flex; flex-direction: column; gap: 24px; padding: 24px; border: 1px solid $border; border-radius: $radius-card; background: $card;
    box-shadow: 0 1px 3px $shadow;
};

/// `ItemGroup` with outlined items.
pub static ROWS: Style = css! { display: flex; flex-direction: column; gap: 8px; };
pub static ROW: RowLook = RowLook {
    row: css! {
        display: flex; align-items: center; justify-content: flex-start; gap: 16px; width: 100%; min-height: 54px; padding: 12px 16px;
        border: 1px solid $border; border-radius: $radius;
    },
    button: css! {
        cursor: default; transition: background 100ms ease; &:hover { background: $row-hover; }
        &:focus-visible { border-color: $ring; outline: 3px solid $focus-ring; outline-offset: 0px; }
    },
    icon: css! { width: 16px; height: 16px; flex-shrink: 0; color: $ink; },
    texts: css! { display: flex; flex-direction: column; align-items: flex-start; flex: 1; gap: 4px; min-width: 0; },
    title: LABEL,
    detail: MUTED_TEXT,
    press: None,
};

pub static DIALOG: DialogLook = DialogLook {
    backdrop: css! {
        display: flex; align-items: center; justify-content: center; padding: 16px; background: $scrim; transition: opacity 200ms ease;
        @starting { opacity: 0; } @leaving { opacity: 0; }
    },
    panel: css! {
        display: flex; flex-direction: column; width: 512px; max-width: 100%; padding: 24px; border: 1px solid $border;
        border-radius: $radius-panel; background: $paper; box-shadow: 0 10px 15px $shadow, 0 4px 6px $shadow;
        transition: transform 200ms ease; @starting { transform: scale(0.95); } @leaving { transform: scale(0.95); }
    },
    title: css! { font-family: $sans; font-size: $text-large; line-height: 18px; font-weight: 600; color: $ink; },
    body: css! { display: flex; flex-direction: column; gap: 16px; margin-top: 8px; font-family: $sans; font-size: $text-size; color: $text-2; },
    actions: css! { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: 8px; margin-top: 16px; },
};

pub static BADGE: BadgeLook = BadgeLook {
    base: css! {
        display: block; align-self: center; padding: 2px 8px; border: 1px solid transparent; border-radius: 11px; font-family: $sans;
        font-size: $text-small; line-height: 16px; font-weight: 500; white-space: nowrap;
    },
    tones: [
        css! { background: $secondary; color: $on-secondary; },
        css! { background: $accent; color: $on-accent; },
        css! { background: $success-soft; color: $success; },
        css! { background: $warning-soft; color: $warning; },
        css! { background: $danger-fill; color: $on-danger; },
    ],
};

/// `Alert`
pub static BANNER: BannerLook = BannerLook {
    base: css! {
        display: flex; align-items: center; gap: 12px; padding: 12px 16px; border: 1px solid $border; border-radius: $radius-panel; background: $card;
    },
    tones: [
        surface(Style::NONE, css! { color: $ink; }),
        surface(Style::NONE, css! { color: $ink; }),
        Surface { base: Style::NONE, text: Style::NONE, icon: css! { color: $success; } },
        Surface { base: Style::NONE, text: Style::NONE, icon: css! { color: $warning; } },
        Surface { base: Style::NONE, text: DANGER_TEXT, icon: DANGER_TEXT },
    ],
    texts: css! { display: flex; flex-direction: column; flex: 1; min-width: 0; gap: 2px; },
    title: LABEL,
    text: MUTED_TEXT,
    close: css! {
        width: 24px; height: 24px; border-radius: $radius-small; cursor: default; &:hover { background: $ghost-hover; }
        &:focus-visible { outline: 3px solid $focus-ring; outline-offset: 0px; }
    },
    close_icon: css! { width: 16px; height: 16px; },
};

pub static TOOLTIP: TooltipLook = TooltipLook {
    bubble: css! {
        max-width: 320px; padding: 6px 12px; border-radius: $radius; background: $ink; color: $paper; font-family: $sans;
        font-size: $text-small; line-height: 16px; transition: opacity 100ms ease; @starting { opacity: 0; } @leaving { opacity: 0; }
    },
};

/// `InputGroup`: the edge goes around the field and its buttons.
const GROUP: Style = css! {
    display: flex; align-items: center; height: $control-height; padding-right: 4px; border: 1px solid $input; border-radius: $radius;
    background: $field; box-shadow: 0 1px 2px $shadow-low; &:focus-within { border-color: $ring; outline: 3px solid $focus-ring; outline-offset: 0px; }
};
const IN_GROUP: Style = css! {
    flex: 1; min-width: 40px; height: 34px; padding: 0 12px; border: 0px solid transparent; background: transparent; font-family: $sans;
    font-size: $text-size; color: $ink; &:focus { outline: 0px solid transparent; } &:disabled { opacity: 0.5; }
};
const GROUP_BUTTON: Style = css! {
    width: 26px; height: 26px; flex-shrink: 0; border-radius: $radius-small; cursor: default; &:hover { background: $ghost-hover; }
    &:focus-visible { outline: 3px solid $focus-ring; outline-offset: -1px; } &:disabled { opacity: 0.5; }
};

pub static NUMBER_FIELD: NumberLook = NumberLook {
    column: COLUMN,
    label: LABEL,
    row: GROUP,
    row_error: css! { border-color: $danger; &:focus-within { border-color: $danger; outline: 3px solid $danger-ring; } },
    input: IN_GROUP,
    input_error: Style::NONE,
    button: GROUP_BUTTON,
    icon: SMALL_ICON,
    hint: HINT,
    hint_error: DANGER_TEXT,
    down: "M5 12h14",
    up: "M5 12h14M12 5v14",
    has_buttons: true,
    up_first: false,
};

pub static COMBO_BOX: SuggestLook = SuggestLook {
    column: COLUMN,
    label: LABEL,
    row: GROUP,
    input: IN_GROUP,
    button: GROUP_BUTTON,
    icon: SMALL_ICON,
    glyph: Some("M7 15l5 5 5-5M7 9l5-5 5 5"),
    is_toggle: true,
    popup: &POPUP,
};

pub static TOKEN_FIELD: TokensLook = TokensLook {
    column: COLUMN,
    label: LABEL,
    field: css! {
        display: flex; flex-wrap: wrap; align-items: center; gap: 4px; min-height: $control-height; padding: 4px; border: 1px solid $input;
        border-radius: $radius; background: $field; box-shadow: 0 1px 2px $shadow-low;
        &:focus-within { border-color: $ring; outline: 3px solid $focus-ring; outline-offset: 0px; }
    },
    token: css! { display: flex; align-items: center; height: 24px; border-radius: $radius-small; background: $secondary; },
    text: css! {
        height: 24px; padding: 0 2px 0 8px; border-radius: $radius-small; font-family: $sans; font-size: $text-small; font-weight: 500;
        color: $on-secondary; cursor: default; &:focus-visible { outline: 3px solid $focus-ring; outline-offset: 0px; }
    },
    remove: css! { width: 22px; height: 24px; border-radius: $radius-small; cursor: default; &:hover { background: $secondary-hover; } &:disabled { opacity: 0.5; } },
    icon: css! { width: 12px; height: 12px; color: $text-2; },
    input: css! {
        flex: 1; min-width: 100px; height: 26px; padding: 0 8px; border: 0px solid transparent; background: transparent; font-family: $sans;
        font-size: $text-size; color: $ink; &:focus { outline: 0px solid transparent; }
    },
    popup: &POPUP,
};

/// `ContextMenuContent`, `MenubarContent` and their submenus.
pub static MENU: MenuLook = MenuLook {
    backdrop: Style::NONE,
    list: css! {
        display: flex; flex-direction: column; width: 208px; padding: 4px; border: 1px solid $border; outline: 0px solid $ring;
        border-radius: $radius; background: $popover; box-shadow: 0 4px 6px $shadow, 0 2px 4px $shadow; transition: opacity 100ms ease, transform 100ms ease;
        @starting { opacity: 0; transform: scale(0.95); } @leaving { opacity: 0; transform: scale(0.95); }
    },
    item: css! {
        flex-shrink: 0; justify-content: flex-start; gap: 8px; height: 32px; padding: 0 8px; border-radius: $radius-small; cursor: default;
        &:hover { background: $hover; } &:focus { background: $hover; outline: 0px solid $ring; } &:disabled { opacity: 0.5; }
    },
    item_open: css! { background: $hover; },
    text: css! { flex: 1; font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; white-space: nowrap; },
    text_danger: DANGER_TEXT,
    icon: css! { display: flex; align-items: center; justify-content: center; width: 16px; height: 16px; flex-shrink: 0; color: $ink; },
    icon_danger: DANGER_TEXT,
    radio: Some(css! { width: 8px; height: 8px; border-radius: 4px; background: $ink; }),
    keys: css! { font-family: $sans; font-size: $text-small; font-weight: 400; letter-spacing: 1.2px; color: $text-2; white-space: nowrap; },
    chevron: SMALL_ICON,
    separator: css! { height: 1px; flex-shrink: 0; margin: 4px -4px; background: $border; },
    header: css! { padding: 6px 8px; font-family: $sans; font-size: $text-size; font-weight: 500; color: $ink; },
    item_height: 32.0,
    separator_height: 9.0,
    edges: 10.0,
    width: 208.0,
    press: None,
};

pub static MENU_BAR: MenuBarLook = MenuBarLook {
    bar: css! {
        display: flex; align-items: center; align-self: flex-start; gap: 4px; height: 36px; padding: 3px; border: 1px solid $border;
        border-radius: $radius; background: $paper; box-shadow: 0 1px 2px $shadow-low;
    },
    title: css! {
        height: 28px; padding: 0 8px; border-radius: $radius-small; font-family: $sans; font-size: $text-size; font-weight: 500; color: $ink;
        cursor: default; &:hover { background: $hover; } &:focus-visible { background: $hover; outline: 0px solid $ring; }
    },
    title_open: css! { background: $hover; },
    menu: &MENU,
};

pub static TIME_FIELD: TimeFieldLook = TimeFieldLook {
    column: COLUMN,
    label: LABEL,
    field: css! {
        display: flex; align-items: center; align-self: flex-start; height: $control-height; padding: 0 8px; border: 1px solid $input;
        border-radius: $radius; background: $field; box-shadow: 0 1px 2px $shadow-low;
        &:focus-within { border-color: $ring; outline: 3px solid $focus-ring; outline-offset: 0px; }
    },
    disabled: css! { opacity: 0.5; },
    segment: css! {
        display: flex; align-items: center; justify-content: center; min-width: 26px; height: 24px; padding: 0 3px; border-radius: 4px;
        cursor: default; &:focus { background: $hover; outline: 0px solid $ring; }
    },
    text: TEXT,
    placeholder: css! { color: $text-2; },
    separator: TEXT,
};

pub static TIME_PICKER: TimeLook = TimeLook {
    column: COLUMN,
    label: LABEL,
    button: css! {
        display: flex; align-items: center; align-self: flex-start; min-width: 200px; height: $control-height; border: 1px solid $input;
        border-radius: $radius; background: $field; box-shadow: 0 1px 2px $shadow-low; cursor: default; &:hover { background: $field-hover; }
        &:disabled { opacity: 0.5; } &:focus-visible { border-color: $ring; outline: 3px solid $focus-ring; outline-offset: 0px; }
    },
    part: css! { display: flex; flex: 1; justify-content: center; },
    text: TEXT,
    placeholder: css! { color: $text-2; },
    divider: css! { width: 1px; align-self: stretch; background: $border; },
    backdrop: Style::NONE,
    flyout: css! {
        display: flex; flex-direction: column; border: 1px solid $border; border-radius: $radius; background: $popover;
        box-shadow: 0 4px 6px $shadow, 0 2px 4px $shadow; transition: opacity 100ms ease; @starting { opacity: 0; } @leaving { opacity: 0; }
    },
    columns: css! { display: flex; padding: 4px 0; },
    wheel: WheelLook {
        column: css! {
            display: flex; flex-direction: column; flex: 1; min-width: 0; padding: 0 4px; border-radius: $radius-small;
            &:focus { outline: 0px solid $ring; } &:focus-visible { outline: 3px solid $focus-ring; outline-offset: -3px; }
        },
        item: css! { height: 32px; flex-shrink: 0; border-radius: $radius-small; cursor: default; &:hover { background: $hover; } &:disabled { opacity: 0.0; } },
        item_on: css! { background: $accent; &:hover { background: $accent-hover; } },
        text: css! { font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; white-space: nowrap; },
        text_on: css! { color: $on-accent; },
        visible: 7,
    },
    actions: css! { display: grid; grid-template-columns: 1fr 1fr; gap: 4px; padding: 4px; border-top: 1px solid $border; },
    action: css! {
        height: 32px; border-radius: $radius-small; cursor: default; &:hover { background: $hover; }
        &:focus-visible { outline: 3px solid $focus-ring; outline-offset: -3px; }
    },
    icon: css! { width: 16px; height: 16px; color: $ink; },
    middle: 117.0,
    width: 200.0,
};

/// Days of `--cell-size`, 32.
pub static CALENDAR: CalendarLook = CalendarLook {
    base: css! {
        display: flex; flex-direction: column; flex-shrink: 0; gap: 4px; width: 250px; padding: 12px; border: 1px solid $border;
        border-radius: $radius; background: $paper;
    },
    header: css! { display: flex; align-items: center; height: 32px; margin-bottom: 8px; },
    title: css! {
        flex: 1; justify-content: flex-start; gap: 4px; height: 32px; padding: 0 8px; border-radius: $radius; cursor: default;
        &:hover { background: $ghost-hover; } &:focus-visible { outline: 3px solid $focus-ring; outline-offset: 0px; }
    },
    title_text: LABEL,
    title_icon: css! { width: 14px; height: 14px; color: $text-2; },
    nav: css! {
        width: 32px; height: 32px; border-radius: $radius; cursor: default; &:hover { background: $ghost-hover; } &:disabled { opacity: 0.5; }
        &:focus-visible { outline: 3px solid $focus-ring; outline-offset: 0px; }
    },
    nav_icon: css! { width: 16px; height: 16px; color: $ink; },
    week: css! { display: flex; },
    weekday: css! { display: flex; align-items: center; justify-content: center; width: 32px; height: 20px; },
    weekday_text: css! { font-family: $sans; font-size: 12.8px; font-weight: 400; color: $text-2; },
    cell: css! { display: flex; align-items: center; justify-content: center; width: 32px; height: 32px; },
    cell_in_range: css! { background: $hover; },
    cell_start: css! { border-top-left-radius: $radius; border-bottom-left-radius: $radius; },
    cell_end: css! { border-top-right-radius: $radius; border-bottom-right-radius: $radius; },
    day: css! {
        width: 32px; height: 32px; border-radius: $radius; cursor: default; &:hover { background: $hover; } &:disabled { opacity: 0.5; }
        &:focus-visible { outline: 3px solid $focus-ring; outline-offset: 0px; }
    },
    day_today: css! { background: $hover; },
    day_in_range: Style::NONE,
    day_selected: css! { background: $accent; &:hover { background: $accent; } },
    day_outside: Some(Style::NONE),
    text: TEXT,
    text_today: Style::NONE,
    text_in_range: Style::NONE,
    text_selected: css! { color: $on-accent; },
    text_outside: css! { color: $text-2; },
    years: css! { display: grid; grid-template-columns: 1fr 1fr 1fr; gap: 4px; height: 212px; overflow-y: auto; },
    year: css! {
        height: 32px; border-radius: $radius; cursor: default; &:hover { background: $hover; }
        &:focus-visible { outline: 3px solid $focus-ring; outline-offset: -3px; }
    },
    year_selected: css! { background: $accent; &:hover { background: $accent; } },
    year_text: TEXT,
    year_text_selected: css! { color: $on-accent; },
    press: None,
};

/// `Table`: lines between rows and nothing around it.
pub static TABLE: OutlineLook = OutlineLook {
    frame: css! { display: flex; flex-direction: column; min-height: 0; border: 1px solid $border; border-radius: $radius; overflow: hidden; },
    header: css! { display: flex; flex-shrink: 0; border-bottom: 1px solid $border; },
    head: css! {
        justify-content: flex-start; gap: 6px; height: 40px; padding: 0 8px; cursor: default; &:hover { background: $row-hover; }
        &:focus-visible { outline: 3px solid $focus-ring; outline-offset: -3px; }
    },
    head_text: css! { font-family: $sans; font-size: $text-size; font-weight: 500; color: $ink; white-space: nowrap; },
    head_text_sorted: Style::NONE,
    sort_icon: css! { width: 14px; height: 14px; color: $text-2; },
    handle: css! { width: 16px; margin: 0 -8px; cursor: col-resize; },
    // Not seen, but it makes the handle as high as a pointer needs.
    handle_line: css! { width: 1px; height: 20px; },
    body: css! { display: flex; flex-direction: column; overflow-y: auto; min-height: 0; },
    row: css! {
        display: flex; align-items: center; flex-shrink: 0; height: 37px; border-bottom: 1px solid $border; cursor: default;
        &:hover { background: $row-hover; } &:focus-visible { outline: 3px solid $focus-ring; outline-offset: -3px; }
    },
    row_alt: Style::NONE,
    row_on: css! { background: $muted; &:hover { background: $muted; } },
    row_on_idle: css! { background: $muted; &:hover { background: $muted; } },
    cell: css! { display: flex; align-items: center; gap: 8px; padding: 0 8px; min-width: 0; },
    cell_end: css! { justify-content: flex-end; },
    text: css! { font-family: $sans; font-size: $text-size; color: $ink; white-space: nowrap; text-overflow: ellipsis; overflow: hidden; },
    text_on: Style::NONE,
    icon: css! { width: 16px; height: 16px; flex-shrink: 0; color: $text-2; },
    icon_on: Style::NONE,
    disclosure: css! { width: 24px; height: 24px; flex-shrink: 0; border-radius: $radius-small; &:hover { background: $hover; } },
    disclosure_icon: css! { width: 14px; height: 14px; color: $text-2; },
    disclosure_icon_on: Style::NONE,
    indent: 16.0,
};

pub static POPOVER: PopoverLook = PopoverLook {
    bubble: css! {
        display: flex; flex-direction: column; gap: 12px; width: 288px; padding: 16px; overflow-y: auto; border: 1px solid $border;
        border-radius: $radius; background: $popover; box-shadow: 0 4px 6px $shadow, 0 2px 4px $shadow; transition: opacity 100ms ease, transform 100ms ease;
        @starting { opacity: 0; transform: scale(0.95); } @leaving { opacity: 0; transform: scale(0.95); }
    },
    arrow: None,
    width: 288.0,
    room: 200.0,
    apart: 4.0,
};

pub static SPLIT: SplitLook = SplitLook {
    frame: css! { display: flex; min-width: 0; min-height: 0; },
    first: css! { display: flex; flex-direction: column; min-width: 0; min-height: 0; overflow: hidden; },
    second: css! { display: flex; flex-direction: column; flex: 1; min-width: 0; min-height: 0; overflow: hidden; },
    divider: css! {
        display: flex; justify-content: center; flex-shrink: 0; width: 17px; margin: 0 -8px; cursor: col-resize; z-index: 1;
        &:focus-visible { outline: 3px solid $focus-ring; outline-offset: -5px; }
    },
    divider_stacked: css! {
        display: flex; flex-direction: column; justify-content: center; flex-shrink: 0; height: 17px; margin: -8px 0; cursor: row-resize;
        z-index: 1; &:focus-visible { outline: 3px solid $focus-ring; outline-offset: -5px; }
    },
    line: css! { width: 1px; align-self: stretch; background: $border; },
    line_stacked: css! { height: 1px; background: $border; },
    line_held: css! { background: $ring; },
};

const SHEET: Style = css! {
    display: flex; flex-direction: column; gap: 16px; padding: 16px; background: $paper; overflow-y: auto;
    box-shadow: 0 10px 15px $shadow, 0 4px 6px $shadow; transition: transform 300ms ease;
};
/// `Sheet` from the sides, and `Drawer` from below.
pub(crate) static DRAWER: std::sync::LazyLock<DrawerLook> = std::sync::LazyLock::new(|| {
    DrawerLook {
    backdrop: css! { display: flex; background: $scrim; transition: opacity 200ms ease; @starting { opacity: 0; } @leaving { opacity: 0; } },
    panels: [
        SHEET.then(&css! { width: 384px; max-width: 75%; height: 100%; border-right: 1px solid $border; @starting { transform: translate(-100%, 0px); } @leaving { transform: translate(-100%, 0px); } }),
        SHEET.then(&css! { width: 384px; max-width: 75%; height: 100%; margin-left: auto; border-left: 1px solid $border; @starting { transform: translate(100%, 0px); } @leaving { transform: translate(100%, 0px); } }),
        SHEET.then(&css! {
            width: 100%; max-height: 80%; margin-top: auto; border-top: 1px solid $border; border-top-left-radius: $radius-panel;
            border-top-right-radius: $radius-panel; @starting { transform: translate(0px, 100%); } @leaving { transform: translate(0px, 100%); }
        }),
    ],
    standard: [
        css! { display: flex; flex-direction: column; gap: 16px; flex-shrink: 0; width: 320px; padding: 16px; background: $paper; border-right: 1px solid $border; transition: margin 200ms ease; @starting { margin-left: -320px; } @leaving { margin-left: -320px; } },
        css! { display: flex; flex-direction: column; gap: 16px; flex-shrink: 0; width: 320px; padding: 16px; background: $paper; border-left: 1px solid $border; transition: margin 200ms ease; @starting { margin-right: -320px; } @leaving { margin-right: -320px; } },
        css! { display: flex; flex-direction: column; gap: 16px; flex-shrink: 0; padding: 16px; background: $paper; border-top: 1px solid $border; },
    ],
}
});

/// `Sonner`, in the corner where it puts them.
pub static TOAST: ToastLook = ToastLook {
    area: css! { display: flex; flex-direction: column; justify-content: flex-end; align-items: flex-end; gap: 14px; padding: 24px; },
    toast: css! {
        display: flex; align-items: center; gap: 8px; width: 356px; max-width: 100%; min-height: 54px; padding: 12px 16px; border: 1px solid $border;
        border-radius: $radius; background: $popover; box-shadow: 0 4px 12px $shadow; transition: transform 300ms ease, opacity 300ms ease;
        @starting { opacity: 0; transform: translate(0px, 24px); } @leaving { opacity: 0; height: 0; min-height: 0; padding-top: 0; padding-bottom: 0; margin-bottom: -14px; transition: opacity 120ms ease, height 200ms ease, min-height 200ms ease, padding 200ms ease, margin 200ms ease; }
    },
    icon: css! { width: 16px; height: 16px; flex-shrink: 0; color: $ink; },
    texts: css! { display: flex; flex-direction: column; flex: 1; min-width: 0; gap: 2px; },
    text: css! { font-family: $sans; font-size: 13px; line-height: 20px; font-weight: 500; color: $ink; },
    detail: css! { font-family: $sans; font-size: 13px; line-height: 18px; color: $text-2; },
    action: css! {
        flex-shrink: 0; height: 24px; padding: 0 8px; border-radius: 4px; background: $accent; &:hover { background: $accent-hover; }
        &:focus-visible { outline: 3px solid $focus-ring; outline-offset: 0px; }
    },
    action_text: css! { font-family: $sans; font-size: $text-small; font-weight: 500; color: $on-accent; white-space: nowrap; },
    close: css! {
        flex-shrink: 0; width: 24px; height: 24px; border-radius: $radius-small; &:hover { background: $ghost-hover; }
        &:focus-visible { outline: 3px solid $focus-ring; outline-offset: 0px; }
    },
    close_icon: css! { width: 14px; height: 14px; color: $text-2; },
    tones: [Style::NONE, Style::NONE, Style::NONE, Style::NONE, css! { border-color: $danger; }],
};
