use std::fmt::Write;

use crate::{
    code::{data, keywords},
    *,
};

/// One table for everything a property needs: its declaration, how it is parsed, its field in
/// [`Sheet`] and its initial value.
macro_rules! properties {
    ($($variant:ident $field:ident $css:literal: $ty:ty = $initial:expr;)+) => {
        /// One declaration, or a block of them that applies on a condition.
        #[derive(Clone, Debug, PartialEq)]
        pub enum Decl {
            $($variant($ty),)+
            /// `&:hover { … }`
            When(State, Items<Decl>),
            /// `@media (…) { … }` and `@container (…) { … }`
            If(Condition, Items<Decl>),
            /// `@starting { … }`: what an element that just appeared changes from
            Starting(Items<Decl>),
        }

        /// The value of every property for one element, as written: tokens and relative
        /// lengths are still open.
        #[derive(Clone, Debug, PartialEq)]
        pub struct Sheet { $(pub $field: $ty,)+ }

        impl Sheet {
            pub const INITIAL: Sheet = Sheet { $($field: $initial,)+ };

            pub(crate) fn set(&mut self, decl: &Decl) {
                match decl {
                    $(Decl::$variant(value) => self.$field = value.clone(),)+
                    Decl::When(..) | Decl::If(..) | Decl::Starting(..) => {}
                }
            }
        }

        impl ToCode for Decl {
            const NAME: &'static str = "Decl";
            fn code(&self, out: &mut String) {
                match self {
                    $(Decl::$variant(value) => {
                        out.push_str(concat!("Decl::", stringify!($variant), "("));
                        value.code(out);
                    })+
                    Decl::When(state, decls) => {
                        out.push_str("Decl::When(");
                        state.code(out);
                        out.push(',');
                        decls.code(out);
                    }
                    Decl::If(condition, decls) => {
                        out.push_str("Decl::If(");
                        condition.code(out);
                        out.push(',');
                        decls.code(out);
                    }
                    Decl::Starting(decls) => {
                        out.push_str("Decl::Starting(");
                        decls.code(out);
                    }
                }
                write!(out, ")").unwrap();
            }
        }

        /// The properties written with one value. Shorthands are in the parser.
        pub(crate) const LONGHANDS: &[&str] = &[$($css),+];
        pub(crate) fn longhand(name: &str, t: &mut Tokens) -> Option<Result<Decl, ParseError>> {
            Some(match name {
                $($css => <$ty as Parse>::parse(t).map(Decl::$variant),)+
                _ => return None,
            })
        }
    };
}

properties! {
    Display display "display": Display = Display::Block;
    Position position "position": Position = Position::Static;
    Top top "top": Length = Length::Auto;
    Right right "right": Length = Length::Auto;
    Bottom bottom "bottom": Length = Length::Auto;
    Left left "left": Length = Length::Auto;
    ZIndex z_index "z-index": i32 = 0;

    Width width "width": Length = Length::Auto;
    Height height "height": Length = Length::Auto;
    MinWidth min_width "min-width": Length = Length::Auto;
    MinHeight min_height "min-height": Length = Length::Auto;
    MaxWidth max_width "max-width": Length = Length::None;
    MaxHeight max_height "max-height": Length = Length::None;
    AspectRatio aspect_ratio "aspect-ratio": Option<f32> = None;

    MarginTop margin_top "margin-top": Length = Length::ZERO;
    MarginRight margin_right "margin-right": Length = Length::ZERO;
    MarginBottom margin_bottom "margin-bottom": Length = Length::ZERO;
    MarginLeft margin_left "margin-left": Length = Length::ZERO;
    PaddingTop padding_top "padding-top": Length = Length::ZERO;
    PaddingRight padding_right "padding-right": Length = Length::ZERO;
    PaddingBottom padding_bottom "padding-bottom": Length = Length::ZERO;
    PaddingLeft padding_left "padding-left": Length = Length::ZERO;

    BorderTopWidth border_top_width "border-top-width": Length = Length::ZERO;
    BorderRightWidth border_right_width "border-right-width": Length = Length::ZERO;
    BorderBottomWidth border_bottom_width "border-bottom-width": Length = Length::ZERO;
    BorderLeftWidth border_left_width "border-left-width": Length = Length::ZERO;
    BorderTopColor border_top_color "border-top-color": Option<Paint> = None;
    BorderRightColor border_right_color "border-right-color": Option<Paint> = None;
    BorderBottomColor border_bottom_color "border-bottom-color": Option<Paint> = None;
    BorderLeftColor border_left_color "border-left-color": Option<Paint> = None;
    RadiusTopLeft radius_top_left "border-top-left-radius": Length = Length::ZERO;
    RadiusTopRight radius_top_right "border-top-right-radius": Length = Length::ZERO;
    RadiusBottomRight radius_bottom_right "border-bottom-right-radius": Length = Length::ZERO;
    RadiusBottomLeft radius_bottom_left "border-bottom-left-radius": Length = Length::ZERO;

    FlexDirection flex_direction "flex-direction": FlexDirection = FlexDirection::Row;
    FlexWrap flex_wrap "flex-wrap": FlexWrap = FlexWrap::NoWrap;
    FlexGrow flex_grow "flex-grow": f32 = 0.0;
    FlexShrink flex_shrink "flex-shrink": f32 = 1.0;
    FlexBasis flex_basis "flex-basis": Length = Length::Auto;
    AlignItems align_items "align-items": AlignItems = AlignItems::Normal;
    AlignSelf align_self "align-self": AlignItems = AlignItems::Auto;
    AlignContent align_content "align-content": AlignContent = AlignContent::Normal;
    JustifyItems justify_items "justify-items": AlignItems = AlignItems::Normal;
    JustifySelf justify_self "justify-self": AlignItems = AlignItems::Auto;
    JustifyContent justify_content "justify-content": AlignContent = AlignContent::Normal;
    RowGap row_gap "row-gap": Length = Length::ZERO;
    ColumnGap column_gap "column-gap": Length = Length::ZERO;

    GridTemplateColumns grid_template_columns "grid-template-columns": Items<TrackItem> = Items::Fixed(&[]);
    GridTemplateRows grid_template_rows "grid-template-rows": Items<TrackItem> = Items::Fixed(&[]);
    GridTemplateAreas grid_template_areas "grid-template-areas": Items<Str> = Items::Fixed(&[]);
    GridAutoColumns grid_auto_columns "grid-auto-columns": Items<Track> = Items::Fixed(&[]);
    GridAutoRows grid_auto_rows "grid-auto-rows": Items<Track> = Items::Fixed(&[]);
    GridAutoFlow grid_auto_flow "grid-auto-flow": AutoFlow = AutoFlow::Row;
    GridRowStart grid_row_start "grid-row-start": GridLine = GridLine::Auto;
    GridRowEnd grid_row_end "grid-row-end": GridLine = GridLine::Auto;
    GridColumnStart grid_column_start "grid-column-start": GridLine = GridLine::Auto;
    GridColumnEnd grid_column_end "grid-column-end": GridLine = GridLine::Auto;

    OverflowX overflow_x "overflow-x": Overflow = Overflow::Visible;
    OverflowY overflow_y "overflow-y": Overflow = Overflow::Visible;
    ContainerType container_type "container-type": ContainerType = ContainerType::Normal;

    Color color "color": Paint = Paint::Token(token::ink);
    FontFamily font_family "font-family": Family = Family::Token(token::sans);
    FontSize font_size "font-size": Length = Length::Px(14.0);
    FontWeight font_weight "font-weight": f32 = 400.0;
    FontStyle font_style "font-style": FontStyle = FontStyle::Normal;
    LineHeight line_height "line-height": LineHeight = LineHeight::Times(1.4);
    LetterSpacing letter_spacing "letter-spacing": Length = Length::ZERO;
    TextAlign text_align "text-align": TextAlign = TextAlign::Start;
    TextDecoration text_decoration "text-decoration": TextDecoration = TextDecoration::None;
    WhiteSpace white_space "white-space": WhiteSpace = WhiteSpace::Normal;
    TextOverflow text_overflow "text-overflow": TextOverflow = TextOverflow::Clip;

    Background background "background": Background = Background::None;
    Opacity opacity "opacity": f32 = 1.0;
    BoxShadow box_shadow "box-shadow": Items<Shadow> = Items::Fixed(&[]);
    OutlineWidth outline_width "outline-width": Length = Length::ZERO;
    OutlineColor outline_color "outline-color": Paint = Paint::Token(token::accent);
    OutlineOffset outline_offset "outline-offset": Length = Length::ZERO;
    BackdropFilter backdrop_filter "backdrop-filter": Items<Filter> = Items::Fixed(&[]);
    Glass glass "glass": Glass = Glass::NONE;
    Transform transform "transform": Items<TransformOp> = Items::Fixed(&[]);
    WillChange will_change "will-change": WillChange = WillChange::Auto;
    Transition transition "transition": Items<Transition> = Items::Fixed(&[]);
    Visibility visibility "visibility": Visibility = Visibility::Visible;
    ObjectFit object_fit "object-fit": ObjectFit = ObjectFit::Fill;
    AccentColor accent_color "accent-color": Paint = Paint::Token(token::accent);
    CaretColor caret_color "caret-color": Option<Paint> = None;

    Cursor cursor "cursor": Cursor = Cursor::Auto;
    PointerEvents pointer_events "pointer-events": PointerEvents = PointerEvents::Auto;
    AppRegion app_region "app-region": AppRegion = AppRegion::None;
}

keywords! {
    /// A state of the element itself, the only kind of selector there is (ST-4).
    State {
        Hover = "hover", Active = "active", Focus = "focus", FocusVisible = "focus-visible",
        FocusWithin = "focus-within", Disabled = "disabled", Checked = "checked",
        Indeterminate = "indeterminate",
    }
}

data! {
    /// `width >= 480px and prefers-color-scheme: dark`
    struct Condition { container: bool, all: Items<Feature> }
}
data! {
    enum Feature {
        MinWidth(v: f32),
        MaxWidth(v: f32),
        MinHeight(v: f32),
        MaxHeight(v: f32),
        /// Strictly less, as in `width < 480px`.
        UnderWidth(v: f32),
        UnderHeight(v: f32),
        Dark(v: bool),
        ReducedMotion(v: bool),
        ReducedTransparency(v: bool),
    }
}

/// What conditions are asked about.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Surroundings {
    pub window: (f32, f32),
    /// The nearest ancestor with a `container-type`.
    pub container: (f32, f32),
    pub dark: bool,
    pub reduced_motion: bool,
    pub reduced_transparency: bool,
}

impl Condition {
    pub fn holds(&self, s: &Surroundings) -> bool {
        let (width, height) = if self.container { s.container } else { s.window };
        self.all.iter().all(|f| match *f {
            Feature::MinWidth(v) => width >= v,
            Feature::MaxWidth(v) => width <= v,
            Feature::MinHeight(v) => height >= v,
            Feature::MaxHeight(v) => height <= v,
            Feature::UnderWidth(v) => width < v,
            Feature::UnderHeight(v) => height < v,
            Feature::Dark(v) => s.dark == v,
            Feature::ReducedMotion(v) => s.reduced_motion == v,
            Feature::ReducedTransparency(v) => s.reduced_transparency == v,
        })
    }
}

impl Sheet {
    /// Applies declarations in order. Blocks apply where they stand, so a later plain
    /// declaration still wins over an earlier `&:hover`.
    pub fn apply(&mut self, decls: &[Decl], is: &dyn Fn(State) -> bool, around: &Surroundings) {
        for decl in decls {
            match decl {
                Decl::When(state, inner) if is(*state) => self.apply(inner, is, around),
                Decl::If(condition, inner) if condition.holds(around) => self.apply(inner, is, around),
                decl => self.set(decl),
            }
        }
    }

    /// Applies the `@starting` blocks.
    pub fn apply_starting(&mut self, decls: &[Decl]) {
        for decl in decls {
            if let Decl::Starting(inner) = decl {
                inner.iter().for_each(|d| self.set(d));
            }
        }
    }
}

impl Decl {
    /// Calls `f` with this and every declaration inside it.
    pub fn visit(&self, f: &mut dyn FnMut(&Decl)) {
        f(self);
        if let Decl::When(_, inner) | Decl::If(_, inner) | Decl::Starting(inner) = self {
            inner.iter().for_each(|d| d.visit(f));
        }
    }
}
