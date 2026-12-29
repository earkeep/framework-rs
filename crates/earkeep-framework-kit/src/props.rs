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

/// How large a control is, where a kit has several sizes. Kits that have one size ignore it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ControlSize {
    ExtraSmall,
    #[default]
    Small,
    Medium,
    Large,
    ExtraLarge,
}

/// The shape of a control's corners, where a kit has both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Corners {
    #[default]
    Round,
    Square,
}

#[derive(Props)]
pub struct ButtonProps {
    /// `None` for the kit's usual one.
    /// Material and Apple have sizes. The Windows kit has one and ignores it.
    #[prop(default)]
    pub size: Option<ControlSize>,
    /// Material and Apple draw it. The Windows kit has one shape.
    #[prop(default)]
    pub corners: Option<Corners>,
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
    /// `None` for the kit's usual one.
    /// Material and Apple have sizes. The Windows kit has one and ignores it.
    #[prop(default)]
    pub size: Option<ControlSize>,
    /// Material and Apple draw it. The Windows kit has one shape.
    #[prop(default)]
    pub corners: Option<Corners>,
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
    /// A checkbox that stands for things of which only some are on. A click turns all of them on.
    #[prop(default)]
    pub indeterminate: Value<bool>,
    /// Told after a click or a key has changed `bind`, for a state that a ViewModel holds.
    #[prop(default)]
    pub on_change: Callback<bool>,
    /// A checkbox without its text on show, as at the start of a line that says it already.
    #[prop(default)]
    pub bare: bool,
    /// A tick or a cross in the handle of a switch, where the kit has them: Material. Apple's kit does not:
    /// the switch of macOS has a plain knob.
    /// The Windows kit does not either: the knob of a ToggleSwitch is plain.
    #[prop(default)]
    pub icons: bool,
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
    /// Told after someone has chosen, for a choice that a ViewModel holds.
    #[prop(default)]
    pub on_change: Callback<usize>,
    #[prop(default)]
    pub disabled: bool,
    /// One for each option, where the kit shows them: Material's tabs and Apple's `Segmented`. Apple's `Tabs`
    /// does not: the tabs of macOS are text.
    /// The Windows kit's `Tabs` shows them too.
    #[prop(default)]
    pub icons: Vec<Picture>,
    /// As wide as they are, in a row that scrolls, where the kit does that: Material's tabs. Apple's kit
    /// does not: the tabs of macOS do not scroll.
    /// The Windows kit's `Tabs` scrolls too.
    #[prop(default)]
    pub scrollable: bool,
    /// A list that is down from the start, where the choice has one, as for a picture of it: a `Select`.
    #[prop(default)]
    pub open: bool,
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
    /// How thick, where the kit has sizes: Material's slider, and Apple's control sizes, of which extra
    /// large is as large.
    /// The Windows kit does not draw it: the WinUI Slider comes in one size.
    #[prop(default)]
    pub size: Option<ControlSize>,
    /// Up and down, where the kit does that: the sliders of Material and Apple.
    /// The Windows kit draws it too.
    #[prop(default)]
    pub vertical: bool,
    /// Filled from the middle, for a value that goes both ways: the sliders of Material and Apple.
    /// The Windows kit does not: WinUI has no such Slider.
    #[prop(default)]
    pub centered: bool,
    /// Inside the track, where the kit has room for it: Material's slider from the medium size. Apple's
    /// slider puts it before the track, or under an upright one.
    /// The Windows kit does not draw it: the WinUI Slider has none.
    #[prop(default)]
    pub icon: Option<Picture>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

#[derive(Props)]
pub struct TextFieldProps {
    pub label: Str,
    pub bind: Value<String>,
    /// Dots in place of the text, with a button that shows it. Not for `multiline`.
    #[prop(default)]
    pub password: bool,
    /// Whether the text of a password is on show.
    #[prop(default)]
    pub shown: Value<bool>,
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
    /// Several lines.
    #[prop(default)]
    pub multiline: bool,
    /// An icon at the start, inside the field.
    #[prop(default)]
    pub leading: Option<Picture>,
    /// At the end, inside the field, such as a button that clears it. Not with `password`.
    #[prop(default)]
    pub trailing: Option<Children>,
    /// Before the text, such as a currency.
    #[prop(default = "".into())]
    pub prefix: Str,
    /// After the text, such as a unit.
    #[prop(default = "".into())]
    pub suffix: Str,
    /// How many characters fit, counted below the field. Nothing keeps more from being typed.
    #[prop(default)]
    pub counter: Option<usize>,
    /// The label is only told, not shown: the place or the placeholder says it already.
    #[prop(default)]
    pub bare: bool,
    /// What it takes, for the keyboard on the screen: an address, a number, a phone number.
    #[prop(default)]
    pub inputmode: InputMode,
    /// Where that keyboard starts with a capital. Without it, where a sentence starts, and nowhere in an address.
    #[prop(default)]
    pub autocapitalize: Option<Capitals>,
    /// Whether that keyboard corrects words. Without it, it does except in an address or a number.
    #[prop(default)]
    pub autocorrect: Option<bool>,
    /// Takes the focus when it appears.
    #[prop(default)]
    pub autofocus: bool,
    /// `cmd+n`: takes the focus from anywhere in the window.
    #[prop(default = "".into())]
    pub shortcut: Str,
    /// The text once it is done with: on Enter, or when the focus leaves it changed.
    #[prop(default)]
    pub on_change: Callback<String>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

#[derive(Props)]
pub struct ProgressProps {
    pub label: Str,
    /// From 0 to 1, or `None` while nobody knows.
    #[prop(default)]
    pub value: Option<f32>,
    /// What the filled part is about, such as `Danger` for a disk with little room left.
    #[prop(default)]
    pub tone: Tone,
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
    /// Added to the title's style, such as a line through what is done.
    #[prop(default = Style::NONE)]
    pub title_style: Style,
    /// At the start of the row, such as a checkbox.
    #[prop(default)]
    pub leading: Children,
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
    /// Told when Escape or a click beside it has closed it.
    #[prop(default)]
    pub on_dismiss: Callback,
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
    /// A second line that says more.
    pub detail: String,
    /// Marked as the one that is in force.
    pub is_chosen: bool,
    /// The first of a group, which a line or a gap sets apart from those before it.
    pub starts_group: bool,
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
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = detail.into();
        self
    }
    pub fn chosen(mut self, is_chosen: bool) -> Self {
        self.is_chosen = is_chosen;
        self
    }
    pub fn group(mut self) -> Self {
        self.starts_group = true;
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
    /// Whether the menu is open, for what goes with it.
    #[prop(default)]
    pub open: Option<Value<bool>>,
    /// Added to the button and to its chevron while the menu is open.
    #[prop(default = Style::NONE)]
    pub opened: Style,
    #[prop(default = Style::NONE)]
    pub opened_chevron: Style,
    /// The name of the button and of its menu, where the text does not say enough.
    #[prop(default = "".into())]
    pub label: Str,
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
    /// Shown from the start, as for a picture of it.
    #[prop(default)]
    pub open: bool,
    #[prop(default)]
    pub children: Children,
}

/// A place to go to.
#[derive(Clone, PartialEq)]
pub struct Place {
    pub label: String,
    pub icon: Picture,
    /// Shown at the end of its line, such as how many are there.
    pub count: Option<usize>,
}
impl Place {
    pub fn new(label: impl Into<String>, icon: impl Into<Picture>) -> Self {
        Self { label: label.into(), icon: icon.into(), count: None }
    }
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }
}

/// The main places of an app: a sidebar, a navigation bar or a pane, whichever the platform has.
#[derive(Props)]
pub struct NavigationProps {
    pub label: Str,
    pub places: Vec<Place>,
    pub bind: Value<usize>,
    /// Told after someone has gone to another place, for a place that a ViewModel holds.
    #[prop(default)]
    pub on_change: Callback<usize>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}
