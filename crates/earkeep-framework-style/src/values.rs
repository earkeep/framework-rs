use std::fmt;

use crate::{
    ColorToken, Decl, FamilyToken, Items, LengthToken, Str, ToCode,
    code::{data, keywords},
};

/// An sRGB colour with alpha.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}
impl Color {
    pub const TRANSPARENT: Color = Color::hex(0);
    pub const BLACK: Color = Color::hex(0x0000_00ff);
    pub const WHITE: Color = Color::hex(0xffff_ffff);

    /// `0xrrggbbaa`
    pub const fn hex(rgba: u32) -> Self {
        let [r, g, b, a] = rgba.to_be_bytes();
        Self { r, g, b, a }
    }
    pub const fn to_u32(self) -> u32 {
        u32::from_be_bytes([self.r, self.g, self.b, self.a])
    }
    /// Multiplies the alpha.
    pub fn fade(self, by: f32) -> Self {
        Self { a: (self.a as f32 * by.clamp(0.0, 1.0)).round() as u8, ..self }
    }
    /// `t` of `other` and the rest of `self`, premultiplied, as CSS does.
    pub fn mix(self, other: Color, t: f32) -> Self {
        let (a, b) = (self.a as f32 * (1.0 - t), other.a as f32 * t);
        let alpha = a + b;
        if alpha <= 0.0 {
            return Color::TRANSPARENT;
        }
        let channel = |x: u8, y: u8| ((x as f32 * a + y as f32 * b) / alpha).round() as u8;
        Color {
            r: channel(self.r, other.r),
            g: channel(self.g, other.g),
            b: channel(self.b, other.b),
            a: alpha.round() as u8,
        }
    }
    /// WCAG contrast, from 1 to 21. Both are taken as opaque.
    pub fn contrast(self, other: Color) -> f32 {
        let light = |c: Color| {
            let channel = |v: u8| {
                let v = v as f32 / 255.0;
                if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
            };
            0.2126 * channel(c.r) + 0.7152 * channel(c.g) + 0.0722 * channel(c.b) + 0.05
        };
        let (a, b) = (light(self), light(other));
        a.max(b) / a.min(b)
    }
}
impl fmt::Debug for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}
/// `#rrggbb`, or `#rrggbbaa` when not opaque.
impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.r, self.g, self.b)?;
        if self.a < 255 { write!(f, "{:02x}", self.a) } else { Ok(()) }
    }
}
impl ToCode for Color {
    const NAME: &'static str = "Color";
    fn code(&self, out: &mut String) {
        // Not `Color::hex(…)`: a call is no constant to the compiler where a style is used in place.
        out.push_str(&format!("Color {{ r: {}, g: {}, b: {}, a: {} }}", self.r, self.g, self.b, self.a));
    }
}

data! {
    /// A colour as written: fixed, or a token that the theme answers.
    enum Paint {
        Fixed(c: Color),
        Token(t: ColorToken),
        /// `color-mix(in srgb, a 30%, b)`: both parts, and how much of the second.
        Mix(parts: Items<Paint>, second: f32),
    }
}
impl From<Color> for Paint {
    fn from(c: Color) -> Self {
        Paint::Fixed(c)
    }
}

data! {
    enum Length {
        Px(v: f32),
        /// Of the container's size; `1.0` is 100%.
        Percent(v: f32),
        Em(v: f32),
        Vw(v: f32),
        Vh(v: f32),
        /// What the system takes, such as `env(titlebar-height)`, or this many pixels if they are
        /// more: `max(16px, env(titlebar-inset-left))`.
        Env(of: Env, least: f32),
        Token(t: LengthToken),
        Auto,
        /// `none`, for `max-width` and the like
        None,
        MinContent,
        MaxContent,
        FitContent,
    }
}
impl Length {
    pub const ZERO: Length = Length::Px(0.0);
}

keywords! {
    Display { Block = "block", Flex = "flex", Grid = "grid", None = "none" }
    Position { Static = "static", Relative = "relative", Absolute = "absolute", Fixed = "fixed" }
    FlexDirection { Row = "row", Column = "column", RowReverse = "row-reverse", ColumnReverse = "column-reverse" }
    FlexWrap { NoWrap = "nowrap", Wrap = "wrap", WrapReverse = "wrap-reverse" }
    AutoFlow { Row = "row", Column = "column", RowDense = "dense", ColumnDense = "column-dense" }
    /// `transform` is for what moves or zooms right now: it is drawn fast, and sharp once it is
    /// `auto` again.
    WillChange { Auto = "auto", Transform = "transform" }
    /// For `align-items`, `justify-items`, `align-self` and `justify-self`.
    AlignItems {
        Auto = "auto", Normal = "normal", Start = "start", End = "end", FlexStart = "flex-start", FlexEnd = "flex-end",
        Center = "center", Baseline = "baseline", Stretch = "stretch",
    }
    /// For `align-content` and `justify-content`.
    AlignContent {
        Normal = "normal", Start = "start", End = "end", FlexStart = "flex-start", FlexEnd = "flex-end",
        Center = "center", Stretch = "stretch", SpaceBetween = "space-between", SpaceAround = "space-around",
        SpaceEvenly = "space-evenly",
    }
    Overflow { Visible = "visible", Hidden = "hidden", Clip = "clip", Auto = "auto", Scroll = "scroll" }
    TextAlign { Start = "start", End = "end", Left = "left", Right = "right", Center = "center", Justify = "justify" }
    WhiteSpace { Normal = "normal", NoWrap = "nowrap", PreWrap = "pre-wrap" }
    /// Where a word that is longer than its line is broken. With `anywhere` it also does not make a column wider.
    OverflowWrap { Normal = "normal", BreakWord = "break-word", Anywhere = "anywhere" }
    TextOverflow { Clip = "clip", Ellipsis = "ellipsis" }
    FontStyle { Normal = "normal", Italic = "italic" }
    /// What is in something hidden is hidden too, unless it is `visible` itself.
    Visibility { Inherit = "inherit", Visible = "visible", Hidden = "hidden" }
    ScrollbarWidth { Auto = "auto", Thin = "thin", None = "none" }
    PointerEvents { Auto = "auto", None = "none" }
    /// `drag`: a press moves the window, unless it is on a control inside.
    AppRegion { None = "none", Drag = "drag", NoDrag = "no-drag" }
    /// Of a window whose page goes up to its top edge. All are 0 in other windows.
    Env {
        TitlebarHeight = "titlebar-height",
        /// The room of macOS's round buttons.
        TitlebarInsetLeft = "titlebar-inset-left",
        /// The room of the buttons on Windows and Linux.
        TitlebarInsetRight = "titlebar-inset-right",
        /// What the bars of Android and the cutout cover.
        SafeAreaInsetTop = "safe-area-inset-top",
        SafeAreaInsetRight = "safe-area-inset-right",
        SafeAreaInsetBottom = "safe-area-inset-bottom",
        SafeAreaInsetLeft = "safe-area-inset-left",
        /// What the keyboard on the screen covers, if the window lets it lie over the page.
        KeyboardInsetHeight = "keyboard-inset-height",
    }
    ObjectFit { Fill = "fill", Contain = "contain", Cover = "cover" }
    ContainerType { Normal = "normal", InlineSize = "inline-size", Size = "size" }
    Cursor {
        Auto = "auto", Default = "default", Pointer = "pointer", Text = "text", Move = "move", Grab = "grab",
        Grabbing = "grabbing", NotAllowed = "not-allowed", Wait = "wait", Crosshair = "crosshair",
        ColResize = "col-resize", RowResize = "row-resize", EwResize = "ew-resize", NsResize = "ns-resize",
    }
    TextDecoration { None = "none", Underline = "underline", LineThrough = "line-through" }
}

data! {
    enum Family {
        /// As CSS writes it: `Inter, system-ui`.
        List(s: Str),
        Token(t: FamilyToken),
    }
}
data! {
    enum LineHeight { Normal, Times(v: f32), Fixed(v: Length) }
}

data! {
    /// One side of a track's size.
    enum Breadth { Fixed(v: Length), Fr(v: f32) }
}
data! {
    enum Track { Single(v: Breadth), MinMax(min: Breadth, max: Breadth), FitContent(v: Length) }
}
data! {
    enum Repeat { Count(n: u16), AutoFill, AutoFit }
}
data! {
    enum TrackItem { One(t: Track), Repeat(n: Repeat, t: Items<Track>) }
}
data! {
    enum GridLine { Auto, Line(n: i16), Span(n: u16), Area(s: Str) }
}

data! {
    /// `scrollbar-color: thumb track`
    struct ScrollbarColors { thumb: Paint, track: Paint }
}
data! {
    struct Shadow { x: Length, y: Length, blur: Length, spread: Length, color: Paint, inset: bool }
}
data! {
    /// A function of `backdrop-filter`.
    enum Filter {
        /// The standard deviation of a Gaussian.
        Blur(radius: Length),
        /// `1.0` leaves it as it is.
        Saturate(amount: f32),
        /// `1.0` leaves it as it is.
        Brightness(amount: f32),
    }
}
data! {
    /// `glass`, which CSS does not have: the edge of a pane of glass, for what is behind it.
    struct Glass {
        /// How wide the bent edge is, and how far the backdrop moves there.
        refraction: Length,
        /// How bright the highlight on the edge is, from 0 to 1.
        rim: f32,
    }
}
impl Glass {
    pub const NONE: Glass = Glass { refraction: Length::ZERO, rim: 0.0 };
}
data! {
    struct Stop { color: Paint, at: Option<f32> }
}
data! {
    enum Background {
        None,
        Color(p: Paint),
        /// The angle in radians; `0` points up, as in CSS.
        Linear(angle: f32, stops: Items<Stop>),
    }
}
data! {
    enum TransformOp { Translate(x: Length, y: Length), Scale(x: f32, y: f32), Rotate(radians: f32) }
}
data! {
    /// How a change goes from its start to its end.
    enum Timing {
        Bezier(x1: f32, y1: f32, x2: f32, y2: f32),
        Steps(n: u16, jump: Jump),
        /// `linear()`: straight lines between points. For springs and bounces.
        Linear(points: Items<LinearPoint>),
    }
}
data! {
    /// How far the change is (`value`) after the part `at` of its time.
    struct LinearPoint { value: f32, at: f32 }
}
keywords! {
    /// Where `steps()` jumps.
    Jump {
        End = "jump-end", Start = "jump-start", None = "jump-none", Both = "jump-both",
        EndShort = "end", StartShort = "start",
    }
}
impl Timing {
    pub const LINEAR: Timing = Timing::Bezier(0.0, 0.0, 1.0, 1.0);
    pub const EASE: Timing = Timing::Bezier(0.25, 0.1, 0.25, 1.0);
    pub const EASE_IN: Timing = Timing::Bezier(0.42, 0.0, 1.0, 1.0);
    pub const EASE_OUT: Timing = Timing::Bezier(0.0, 0.0, 0.58, 1.0);
    pub const EASE_IN_OUT: Timing = Timing::Bezier(0.42, 0.0, 0.58, 1.0);

    /// How far along the change is after the part `t` of its time.
    pub fn at(&self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Timing::Steps(n, jump) => {
                let (n, step) = (*n as f32, (t * *n as f32).floor());
                let (step, all) = match jump {
                    Jump::End | Jump::EndShort => (step, n),
                    Jump::Start | Jump::StartShort => (step + 1.0, n),
                    Jump::None => (step, (n - 1.0).max(1.0)),
                    Jump::Both => (step + 1.0, n + 1.0),
                };
                (step / all).min(1.0)
            }
            Timing::Linear(points) => {
                let after = points.iter().position(|p| p.at > t).unwrap_or(points.len());
                match (after.checked_sub(1).and_then(|i| points.get(i)), points.get(after)) {
                    (Some(a), Some(b)) => a.value + (b.value - a.value) * (t - a.at) / (b.at - a.at),
                    (Some(only), None) | (None, Some(only)) => only.value,
                    (None, None) => t,
                }
            }
            // Exact, and what most changes that never end use.
            Timing::Bezier(x1, y1, x2, y2) if x1 == y1 && x2 == y2 => t,
            Timing::Bezier(x1, y1, x2, y2) => {
                let curve = |a: f32, b: f32, s: f32| {
                    let r = 1.0 - s;
                    3.0 * r * r * s * a + 3.0 * r * s * s * b + s * s * s
                };
                // x(s) only grows, so halving finds the s whose x is t.
                let (mut low, mut high) = (0.0f32, 1.0f32);
                for _ in 0..20 {
                    let middle = (low + high) / 2.0;
                    if curve(*x1, *x2, middle) < t { low = middle } else { high = middle }
                }
                curve(*y1, *y2, (low + high) / 2.0)
            }
        }
    }
}

keywords! {
    /// What can change bit by bit. What is only painted costs little; a size, a distance or a font
    /// lays the page out on every frame.
    Channel {
        All = "all", Color = "color", Background = "background", BackgroundColor = "background-color",
        BorderColor = "border-color", BorderRadius = "border-radius", BoxShadow = "box-shadow", Opacity = "opacity",
        Outline = "outline", OutlineColor = "outline-color", OutlineOffset = "outline-offset",
        OutlineWidth = "outline-width", Transform = "transform",
        /// `backdrop-filter` and `glass`.
        BackdropFilter = "backdrop-filter", Glass = "glass", Visibility = "visibility",
        Width = "width", Height = "height", MinWidth = "min-width", MinHeight = "min-height",
        MaxWidth = "max-width", MaxHeight = "max-height",
        Inset = "inset", Top = "top", Right = "right", Bottom = "bottom", Left = "left",
        Margin = "margin", MarginTop = "margin-top", MarginRight = "margin-right", MarginBottom = "margin-bottom",
        MarginLeft = "margin-left",
        Padding = "padding", PaddingTop = "padding-top", PaddingRight = "padding-right",
        PaddingBottom = "padding-bottom", PaddingLeft = "padding-left",
        BorderWidth = "border-width", Gap = "gap", RowGap = "row-gap", ColumnGap = "column-gap",
        Flex = "flex", FlexGrow = "flex-grow", FlexShrink = "flex-shrink", FlexBasis = "flex-basis",
        FontSize = "font-size", FontWeight = "font-weight", LetterSpacing = "letter-spacing",
        LineHeight = "line-height",
    }
}
impl Channel {
    /// Those that no other one is a part of.
    pub const PAINT: &[Channel] = &[
        Channel::Color,
        Channel::Background,
        Channel::BorderColor,
        Channel::BorderRadius,
        Channel::BoxShadow,
        Channel::Opacity,
        Channel::Outline,
        Channel::Transform,
        Channel::BackdropFilter,
        Channel::Visibility,
    ];
    /// As [`Channel::PAINT`], for what changes where things are.
    pub const LAYOUT: &[Channel] = &[
        Channel::Width,
        Channel::Height,
        Channel::MinWidth,
        Channel::MinHeight,
        Channel::MaxWidth,
        Channel::MaxHeight,
        Channel::Top,
        Channel::Right,
        Channel::Bottom,
        Channel::Left,
        Channel::MarginTop,
        Channel::MarginRight,
        Channel::MarginBottom,
        Channel::MarginLeft,
        Channel::PaddingTop,
        Channel::PaddingRight,
        Channel::PaddingBottom,
        Channel::PaddingLeft,
        Channel::BorderWidth,
        Channel::RowGap,
        Channel::ColumnGap,
        Channel::FlexGrow,
        Channel::FlexShrink,
        Channel::FlexBasis,
        Channel::FontSize,
        Channel::FontWeight,
        Channel::LetterSpacing,
        Channel::LineHeight,
    ];

    /// Whether what is said of this one goes for `other`, one of the two lists above.
    pub fn covers(self, other: Channel) -> bool {
        use Channel as C;
        self == other
            || match self {
                C::All => true,
                C::BackgroundColor => other == C::Background,
                C::OutlineColor | C::OutlineOffset | C::OutlineWidth => other == C::Outline,
                C::Glass => other == C::BackdropFilter,
                C::Inset => matches!(other, C::Top | C::Right | C::Bottom | C::Left),
                C::Margin => matches!(other, C::MarginTop | C::MarginRight | C::MarginBottom | C::MarginLeft),
                C::Padding => matches!(other, C::PaddingTop | C::PaddingRight | C::PaddingBottom | C::PaddingLeft),
                C::Gap => matches!(other, C::RowGap | C::ColumnGap),
                C::Flex => matches!(other, C::FlexGrow | C::FlexShrink | C::FlexBasis),
                _ => false,
            }
    }
}
data! {
    struct Transition { what: Channel, seconds: f32, delay: f32, timing: Timing }
}
impl Transition {
    pub const NONE: Transition = Transition { what: Channel::All, seconds: 0.0, delay: 0.0, timing: Timing::EASE };
}
data! {
    enum Count { Times(n: f32), Infinite }
}
keywords! {
    Direction {
        Normal = "normal", Reverse = "reverse", Alternate = "alternate", AlternateReverse = "alternate-reverse",
    }
    /// What an animation does to the element before it starts and after it ended.
    Fill { None = "none", Forwards = "forwards", Backwards = "backwards", Both = "both" }
    PlayState { Running = "running", Paused = "paused" }
}
data! {
    /// One of `animation`. Its `@keyframes` are in the same style or in another one of the element.
    struct Animation {
        name: Str,
        seconds: f32,
        delay: f32,
        timing: Timing,
        count: Count,
        direction: Direction,
        fill: Fill,
        state: PlayState,
    }
}
impl Animation {
    pub const NONE: Animation = Animation {
        name: Str::Fixed(""),
        seconds: 0.0,
        delay: 0.0,
        timing: Timing::EASE,
        count: Count::Times(1.0),
        direction: Direction::Normal,
        fill: Fill::None,
        state: PlayState::Running,
    };
}
data! {
    /// One part of `transition` for all in the list, as `transition-duration` sets it.
    enum TransitionPart {
        Properties(v: Items<Channel>),
        Durations(v: Items<f32>),
        Delays(v: Items<f32>),
        Timings(v: Items<Timing>),
    }
}
data! {
    /// One part of `animation` for all in the list, as `animation-delay` sets it.
    enum AnimationPart {
        Names(v: Items<Str>),
        Durations(v: Items<f32>),
        Delays(v: Items<f32>),
        Timings(v: Items<Timing>),
        Counts(v: Items<Count>),
        Directions(v: Items<Direction>),
        Fills(v: Items<Fill>),
        States(v: Items<PlayState>),
    }
}
/// Sets one field of all in a list. A shorter list of values starts again, as in CSS; only
/// `names` makes the list longer or shorter.
fn spread<T: Clone + 'static, V: Clone>(
    list: &mut Items<T>,
    none: &T,
    values: &[V],
    names: bool,
    set: impl Fn(&mut T, V),
) {
    let mut all: Vec<T> = list.to_vec();
    if names || all.is_empty() {
        // Each starts as the one that was in its place, or as the first did.
        let old = all.clone();
        let at = |i: usize| old.get(i % old.len().max(1)).unwrap_or(none).clone();
        all = (0..values.len()).map(at).collect();
    }
    if !values.is_empty() {
        all.iter_mut().zip(values.iter().cycle()).for_each(|(item, value)| set(item, value.clone()));
    }
    *list = all.into();
}
impl TransitionPart {
    pub(crate) fn apply(&self, to: &mut Items<Transition>) {
        let none = &Transition::NONE;
        match self {
            Self::Properties(v) => spread(to, none, v, true, |t, v| t.what = v),
            Self::Durations(v) => spread(to, none, v, false, |t, v| t.seconds = v),
            Self::Delays(v) => spread(to, none, v, false, |t, v| t.delay = v),
            Self::Timings(v) => spread(to, none, v, false, |t, v| t.timing = v),
        }
    }
}
impl AnimationPart {
    pub(crate) fn apply(&self, to: &mut Items<Animation>) {
        let none = &Animation::NONE;
        match self {
            Self::Names(v) => spread(to, none, v, true, |a, v| a.name = v),
            Self::Durations(v) => spread(to, none, v, false, |a, v| a.seconds = v),
            Self::Delays(v) => spread(to, none, v, false, |a, v| a.delay = v),
            Self::Timings(v) => spread(to, none, v, false, |a, v| a.timing = v),
            Self::Counts(v) => spread(to, none, v, false, |a, v| a.count = v),
            Self::Directions(v) => spread(to, none, v, false, |a, v| a.direction = v),
            Self::Fills(v) => spread(to, none, v, false, |a, v| a.fill = v),
            Self::States(v) => spread(to, none, v, false, |a, v| a.state = v),
        }
    }
}
data! {
    /// `50% { … }` of `@keyframes`.
    struct Keyframe {
        /// From 0 to 1.
        at: f32,
        /// How it goes from here to the next one, if not as the animation says.
        timing: Option<Timing>,
        decls: Items<Decl>,
    }
}
data! {
    /// `transform-origin`: the point that stays where it is.
    struct Origin { x: Length, y: Length }
}
impl Origin {
    pub const CENTER: Origin = Origin { x: Length::Percent(0.5), y: Length::Percent(0.5) };
}
