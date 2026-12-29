use std::{collections::HashMap, fmt::Write};

use crate::{Color, Length, Str, ToCode, hct};

macro_rules! token_type {
    ($(#[$doc:meta])* $name:ident { $($field:ident: $ty:ty),+ }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug)]
        pub struct $name { pub name: &'static str, $(pub $field: $ty),+ }
        impl PartialEq for $name {
            fn eq(&self, other: &Self) -> bool {
                self.name == other.name
            }
        }
        /// Written as a path into the `token` module in scope, so that a token nobody
        /// declared is an error of the compiler at that word (ST-6).
        impl ToCode for $name {
            const NAME: &'static str = stringify!($name);
            fn code(&self, out: &mut String) {
                write!(out, "token::{}", self.name.replace('-', "_")).unwrap();
            }
        }
    };
}
token_type!(
    /// A colour with a light and a dark value.
    ColorToken { light: Color, dark: Color, derived: Option<&'static Derived> }
);
token_type!(
    /// A length, such as the space between controls.
    LengthToken { px: f32 }
);
token_type!(
    /// A list of font families.
    FamilyToken { families: &'static str }
);

/// A colour worked out from others, so that a theme that changes those changes this one too.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Derived {
    /// The same as another.
    Same(ColorToken),
    /// Another with only a part of its alpha: how much in the light, and in the dark.
    Fade(ColorToken, [f32; 2]),
    /// The first with a part of the second mixed in: how much in the light, and in the dark.
    Mix(ColorToken, ColorToken, [f32; 2]),
    /// A tone of another's hue, as the tonal palettes of [`hct`] have it.
    Tone {
        of: ColorToken,
        /// Degrees added to the hue of `of`.
        turn: f32,
        chroma: f32,
        /// `chroma` is the least: a stronger colour keeps its own.
        at_least: bool,
        /// From 0, black, to 100, white: in the light, and in the dark.
        tone: [f32; 2],
    },
}

/// What tokens stand for in one window. Changing it repaints; no part of a view runs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Theme {
    pub dark: bool,
    /// As the system setting of that name: glass is opaque, and
    /// `@media (prefers-reduced-transparency: reduce)` holds.
    pub reduced_transparency: bool,
    /// Multiplies every font size and line height, on top of what the system's setting does.
    pub text_scale: Option<f32>,
    pub colors: HashMap<&'static str, Color>,
    /// Used for a colour that is not in `colors`.
    pub derived: HashMap<&'static str, Derived>,
    pub lengths: HashMap<&'static str, f32>,
    pub families: HashMap<&'static str, Str>,
}

impl Theme {
    pub fn light() -> Self {
        Self::default()
    }
    pub fn dark() -> Self {
        Self { dark: true, ..Self::default() }
    }
    pub fn with_reduced_transparency(mut self) -> Self {
        self.reduced_transparency = true;
        self
    }
    pub fn with_color(mut self, token: ColorToken, color: Color) -> Self {
        self.colors.insert(token.name, color);
        self
    }
    /// A colour that follows others. A later [`Theme::with_color`] fixes it.
    pub fn with_derived(mut self, token: ColorToken, from: Derived) -> Self {
        self.colors.remove(token.name);
        self.derived.insert(token.name, from);
        self
    }
    pub fn with_length(mut self, token: LengthToken, px: f32) -> Self {
        self.lengths.insert(token.name, px);
        self
    }
    pub fn with_families(mut self, token: FamilyToken, families: &str) -> Self {
        self.families.insert(token.name, families.into());
        self
    }
    pub fn color(&self, token: &ColorToken) -> Color {
        self.color_within(token, 8)
    }
    /// `depth` ends tokens that are derived from each other in a circle.
    fn color_within(&self, token: &ColorToken, depth: u8) -> Color {
        if let Some(color) = self.colors.get(token.name) {
            return *color;
        }
        match self.derived.get(token.name).or(token.derived) {
            Some(derived) if depth > 0 => {
                let of = |token: &ColorToken| self.color_within(token, depth - 1);
                match derived {
                    Derived::Same(a) => of(a),
                    Derived::Fade(a, part) => of(a).fade(part[self.dark as usize]),
                    Derived::Mix(a, b, part) => of(a).mix(of(b), part[self.dark as usize]),
                    Derived::Tone { of: a, turn, chroma, at_least, tone } => {
                        hct::toned(of(a), *turn, *chroma, *at_least, tone[self.dark as usize])
                    }
                }
            }
            _ if self.dark => token.dark,
            _ => token.light,
        }
    }
    pub fn length(&self, token: &LengthToken) -> f32 {
        self.lengths.get(token.name).copied().unwrap_or(token.px)
    }
    pub fn families(&self, token: &FamilyToken) -> Str {
        self.families.get(token.name).cloned().unwrap_or(Str::Fixed(token.families))
    }
}

/// A token by name, for styles parsed at run time.
#[derive(Clone, Copy, Debug)]
pub enum AnyToken {
    Color(ColorToken),
    Length(LengthToken),
    Family(FamilyToken),
}
impl From<ColorToken> for AnyToken {
    fn from(t: ColorToken) -> Self {
        AnyToken::Color(t)
    }
}
impl From<LengthToken> for AnyToken {
    fn from(t: LengthToken) -> Self {
        AnyToken::Length(t)
    }
}
impl From<FamilyToken> for AnyToken {
    fn from(t: FamilyToken) -> Self {
        AnyToken::Family(t)
    }
}
impl From<LengthToken> for Length {
    fn from(t: LengthToken) -> Self {
        Length::Token(t)
    }
}

macro_rules! default_tokens {
    ($($name:ident $css:literal = $light:literal, $dark:literal;)+) => {
        /// The framework's own tokens. An app adds to them or replaces them with `tokens!`.
        #[allow(non_upper_case_globals)]
        pub mod token {
            use super::*;
            $(pub const $name: ColorToken = ColorToken { name: $css, light: Color::hex($light), dark: Color::hex($dark), derived: None };)+
            pub const radius: LengthToken = LengthToken { name: "radius", px: 8.0 };
            pub const sans: FamilyToken = FamilyToken { name: "sans", families: "system-ui, sans-serif" };
            pub const mono: FamilyToken = FamilyToken { name: "mono", families: "ui-monospace, Menlo, Consolas, monospace" };

            pub fn light() -> Theme {
                Theme::light()
            }
            pub fn dark() -> Theme {
                Theme::dark()
            }
            /// A token by its CSS name.
            pub fn find(name: &str) -> Option<AnyToken> {
                Some(match name {
                    $($css => $name.into(),)+
                    "radius" => radius.into(),
                    "sans" => sans.into(),
                    "mono" => mono.into(),
                    _ => return None,
                })
            }
        }
    };
}
default_tokens! {
    paper "paper" = 0xfcfaf6ff, 0x1d1a17ff;
    card "card" = 0xffffffff, 0x272320ff;
    soft "soft" = 0xf3eee5ff, 0x302b27ff;
    ink "ink" = 0x2b2722ff, 0xece6dcff;
    text_2 "text-2" = 0x6b6358ff, 0xb8ae9fff;
    text_3 "text-3" = 0x948b7eff, 0x8a8175ff;
    border "border" = 0xe4dccfff, 0x3d3731ff;
    accent "accent" = 0x1a66d6ff, 0x5b9dffff;
    accent_strong "accent-strong" = 0x1252b0ff, 0x82b5ffff;
    accent_soft "accent-soft" = 0xdfebfcff, 0x1f3450ff;
    on_accent "on-accent" = 0xffffffff, 0x0e1a2bff;
    danger "danger" = 0xb3261eff, 0xff8f86ff;
    success "success" = 0x24794aff, 0x74cf9aff;
    shadow "shadow" = 0x3a2c1426, 0x00000080;
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIFTED: ColorToken = ColorToken { name: "lifted", light: Color::BLACK, dark: Color::BLACK, derived: None };

    #[test]
    fn derived_colours_follow_what_they_are_made_of() {
        let theme = Theme::light().with_derived(LIFTED, Derived::Mix(token::accent, token::on_accent, [0.5; 2]));
        let red = theme.clone().with_color(token::accent, Color::hex(0xff0000ff));
        assert_eq!(red.color(&LIFTED), Color::hex(0xff0000ff).mix(token::on_accent.light, 0.5));
        assert_ne!(red.color(&LIFTED), theme.color(&LIFTED));
        let own = red.with_color(LIFTED, Color::WHITE);
        assert_eq!(own.color(&LIFTED), Color::WHITE, "a theme can still say it outright");
    }

    #[test]
    fn a_circle_ends() {
        let theme = Theme::dark().with_derived(LIFTED, Derived::Same(LIFTED));
        assert_eq!(theme.color(&LIFTED), Color::BLACK);
    }
}
