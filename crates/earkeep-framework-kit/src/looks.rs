//! How components look: styles for their parts.
//!
//! A `_on` style is added while the part is chosen, and `error` while something is wrong.
//! States of the element itself, such as `&:hover`, are in the styles.

use earkeep_framework::{prelude::*, tree::Painter};

/// A surface, the text on it and the icon on it. Nothing is inherited, so each says its colour.
pub struct Surface {
    pub base: Style,
    pub text: Style,
    pub icon: Style,
}

pub struct ButtonLook {
    pub base: Style,
    /// In the order of [`Kind::ALL`](crate::Kind::ALL). The text is the button's own.
    pub kinds: [Surface; 4],
}

pub struct IconButtonLook {
    pub base: Style,
    pub on: Style,
    pub icon: Style,
    pub icon_on: Style,
}

pub struct SwitchLook {
    pub track: Style,
    pub track_on: Style,
    pub thumb: Style,
    pub thumb_on: Style,
}

pub struct CheckboxLook {
    /// The box and its label.
    pub row: Style,
    pub mark: Style,
    pub mark_on: Style,
    pub check: Style,
    pub text: Style,
}

/// For radio buttons, segments and tabs.
pub struct ChoiceLook {
    pub group: Style,
    pub item: Style,
    pub item_on: Style,
    /// The ring of a radio button or the line under a tab.
    pub mark: Option<Style>,
    pub mark_on: Style,
    /// A check in front of what is chosen.
    pub check: Option<Style>,
    pub text: Style,
    pub text_on: Style,
}

pub struct SliderLook {
    /// What the pointer can grab.
    pub area: Style,
    pub disabled: Style,
    /// As wide as the thumb's middle goes.
    pub rail: Style,
    pub track: Style,
    pub fill: Style,
    pub thumb: Style,
}

pub struct FieldLook {
    pub column: Style,
    pub label: Style,
    /// The label while the field has text or focus, for one that moves out of the way.
    pub label_up: Style,
    pub label_focus: Style,
    pub label_error: Style,
    /// Whether the label is in the way of the placeholder unless it is up.
    pub is_label_inside: bool,
    pub input: Style,
    pub input_error: Style,
    pub hint: Style,
    pub hint_error: Style,
}

pub struct PopupLook {
    pub list: Style,
    pub item: Style,
    pub item_on: Style,
    pub item_danger: Style,
    pub text: Style,
    pub text_on: Style,
    pub text_danger: Style,
    pub icon: Style,
    pub icon_on: Style,
    pub icon_danger: Style,
    pub keys: Style,
    /// To know whether it fits below: what an item and the edges take.
    pub item_height: f32,
    pub edges: f32,
    /// Drawn in it while it is pressed.
    pub press: Option<crate::press::Press>,
}

pub struct SelectLook {
    pub column: Style,
    pub label: Style,
    pub button: Style,
    pub text: Style,
    pub chevron: Style,
    pub popup: &'static PopupLook,
}

pub struct ProgressLook {
    pub track: Style,
    pub fill: Style,
    /// Its `color` is what moves while nobody knows how long it takes.
    pub canvas: Style,
}

pub struct SpinnerLook {
    pub canvas: Style,
    pub draw: fn(&mut Painter),
}

pub struct RowLook {
    pub row: Style,
    /// Added when it can be clicked.
    pub button: Style,
    pub icon: Style,
    pub texts: Style,
    pub title: Style,
    pub detail: Style,
    /// Drawn in it while it is pressed.
    pub press: Option<crate::press::Press>,
}

pub struct DialogLook {
    pub backdrop: Style,
    pub panel: Style,
    pub title: Style,
    pub body: Style,
    pub actions: Style,
}

pub struct BadgeLook {
    pub base: Style,
    /// In the order of [`Tone::ALL`](crate::Tone::ALL).
    pub tones: [Style; 5],
}

pub struct BannerLook {
    pub base: Style,
    /// In the order of [`Tone::ALL`](crate::Tone::ALL).
    pub tones: [Surface; 5],
    pub texts: Style,
    pub title: Style,
    pub text: Style,
    pub close: Style,
    pub close_icon: Style,
}

pub struct TooltipLook {
    /// It shows at once: `transition` with a delay makes it wait.
    pub bubble: Style,
}

pub struct NavigationLook {
    pub group: Style,
    pub item: Style,
    pub item_on: Style,
    /// Around the icon.
    pub pill: Style,
    pub pill_on: Style,
    pub icon: Style,
    pub icon_on: Style,
    pub text: Style,
    pub text_on: Style,
    /// A line at the chosen item.
    pub mark: Option<Style>,
    pub mark_on: Style,
}
