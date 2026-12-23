//! What the components of every kit take.

use earkeep_framework::{prelude::*, style::Str};

/// How much a button asks for attention.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    /// The one thing most people came to do. One per window or dialog.
    Primary,
    #[default]
    Normal,
    /// Without a surface, for the least important ones.
    Plain,
    /// It destroys something.
    Danger,
}
impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Primary, Kind::Normal, Kind::Plain, Kind::Danger];
}

/// What a message or a badge is about.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Neutral,
    Accent,
    Success,
    Warning,
    Danger,
}
impl Tone {
    pub const ALL: [Tone; 5] = [Tone::Neutral, Tone::Accent, Tone::Success, Tone::Warning, Tone::Danger];
}

#[derive(Props)]
pub struct ButtonProps {
    #[prop(default)]
    pub kind: Kind,
    #[prop(default)]
    pub icon: Option<Picture>,
    #[prop(default)]
    pub disabled: bool,
    /// `cmd+s`: a click from anywhere in the window.
    #[prop(default = "".into())]
    pub shortcut: Str,
    /// Where the text does not say enough.
    #[prop(default = "".into())]
    pub label: Str,
    #[prop(default)]
    pub on_click: Callback,
    /// Added after the kit's own.
    #[prop(default = Style::NONE)]
    pub style: Style,
    #[prop(default)]
    pub children: Children,
}

#[derive(Props)]
pub struct IconButtonProps {
    pub icon: Picture,
    /// It has no text, so it has to say what it does.
    pub label: Str,
    /// For one that stays pressed.
    #[prop(default)]
    pub chosen: bool,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default = "".into())]
    pub shortcut: Str,
    #[prop(default)]
    pub on_click: Callback,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// A switch or a checkbox. A checkbox shows its label, a switch only tells it.
#[derive(Props)]
pub struct ToggleProps {
    pub label: Str,
    pub bind: Value<bool>,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// One of several: radio buttons, segments, tabs or a select.
#[derive(Props)]
pub struct ChoiceProps {
    pub label: Str,
    pub options: Vec<String>,
    /// Which of the options.
    pub bind: Value<usize>,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

#[derive(Props)]
pub struct SliderProps {
    pub label: Str,
    pub bind: Value<f32>,
    #[prop(default = 0.0)]
    pub min: f32,
    #[prop(default = 1.0)]
    pub max: f32,
    /// `0` for any value.
    #[prop(default = 0.0)]
    pub step: f32,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

#[derive(Props)]
pub struct TextFieldProps {
    pub label: Str,
    pub bind: Value<String>,
    #[prop(default = "".into())]
    pub placeholder: Str,
    /// Below the field.
    #[prop(default = "".into())]
    pub hint: Str,
    /// Takes the place of the hint, and marks the field.
    #[prop(default)]
    pub error: Option<String>,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

#[derive(Props)]
pub struct ProgressProps {
    pub label: Str,
    /// From 0 to 1, or `None` while nobody knows.
    #[prop(default)]
    pub value: Option<f32>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

#[derive(Props)]
pub struct SpinnerProps {
    #[prop(default = "Loading".into())]
    pub label: Str,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// A surface with something on it.
#[derive(Props)]
pub struct CardProps {
    #[prop(default = Style::NONE)]
    pub style: Style,
    #[prop(default)]
    pub children: Children,
}

/// Rows that belong together.
#[derive(Props)]
pub struct RowsProps {
    pub label: Str,
    #[prop(default = Style::NONE)]
    pub style: Style,
    #[prop(default)]
    pub children: Children,
}

#[derive(Props)]
pub struct RowProps {
    pub title: Str,
    #[prop(default = "".into())]
    pub detail: Str,
    #[prop(default)]
    pub icon: Option<Picture>,
    /// Makes the row a button.
    #[prop(default)]
    pub on_click: Callback,
    #[prop(default = Style::NONE)]
    pub style: Style,
    /// At the end of the row, such as a switch.
    #[prop(default)]
    pub children: Children,
}

#[derive(Props)]
pub struct DialogProps {
    pub title: Str,
    pub open: Value<bool>,
    /// Buttons at the bottom.
    #[prop(default)]
    pub actions: Children,
    #[prop(default = Style::NONE)]
    pub style: Style,
    #[prop(default)]
    pub children: Children,
}

/// A line of a menu.
#[derive(Clone, Default, PartialEq)]
pub struct MenuItem {
    pub label: String,
    pub icon: Option<Picture>,
    /// Shown at the end of the line. It does not listen for the keys.
    pub keys: String,
    pub is_disabled: bool,
    pub is_danger: bool,
    pub action: Callback,
}
impl MenuItem {
    pub fn new<R>(label: impl Into<String>, action: impl Fn() -> R + 'static) -> Self {
        Self { label: label.into(), action: Callback::new(move |()| action()), ..Default::default() }
    }
    pub fn icon(mut self, icon: impl Into<Picture>) -> Self {
        self.icon = Some(icon.into());
        self
    }
    pub fn keys(mut self, keys: &str) -> Self {
        self.keys = keys.into();
        self
    }
    pub fn danger(mut self) -> Self {
        self.is_danger = true;
        self
    }
    pub fn disabled(mut self, is_disabled: bool) -> Self {
        self.is_disabled = is_disabled;
        self
    }
}

/// A button that opens a menu.
#[derive(Props)]
pub struct MenuButtonProps {
    pub text: Str,
    pub items: Vec<MenuItem>,
    #[prop(default)]
    pub kind: Kind,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

#[derive(Props)]
pub struct BadgeProps {
    pub text: Str,
    #[prop(default)]
    pub tone: Tone,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// A message in the page.
#[derive(Props)]
pub struct BannerProps {
    pub title: Str,
    #[prop(default = "".into())]
    pub text: Str,
    #[prop(default)]
    pub tone: Tone,
    /// Shows a button that closes it.
    #[prop(default)]
    pub on_close: Callback,
    #[prop(default = Style::NONE)]
    pub style: Style,
    /// Buttons at the end.
    #[prop(default)]
    pub children: Children,
}

/// Says more about what is in it while the pointer rests there or it has the focus.
#[derive(Props)]
pub struct TooltipProps {
    pub text: Str,
    #[prop(default)]
    pub children: Children,
}

/// A place to go to.
#[derive(Clone, PartialEq)]
pub struct Place {
    pub label: String,
    pub icon: Picture,
}
impl Place {
    pub fn new(label: impl Into<String>, icon: impl Into<Picture>) -> Self {
        Self { label: label.into(), icon: icon.into() }
    }
}

/// The main places of an app: a sidebar, a navigation bar or a pane, whichever the platform has.
#[derive(Props)]
pub struct NavigationProps {
    pub label: Str,
    pub places: Vec<Place>,
    pub bind: Value<usize>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}
