//! Where an element is and how its text is set, as far as that can change bit by bit. What is
//! only painted is in [`Look`].

use earkeep_framework_style::Channel;
use taffy::{CompactLength, Dimension, LengthPercentage, LengthPercentageAuto};

use crate::animate::{Look, lerp};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Font {
    pub size: f32,
    pub weight: f32,
    pub letter_spacing: f32,
    pub leading: Leading,
}
/// The height of a line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Leading {
    /// As the font says.
    Normal,
    /// This many times the font's size, also while that changes.
    Times(f32),
    Px(f32),
}
impl Default for Font {
    fn default() -> Self {
        Self { size: 14.0, weight: 400.0, letter_spacing: 0.0, leading: Leading::Normal }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Flow {
    pub taffy: taffy::Style,
    pub font: Font,
}

/// Everything about an element that can change bit by bit.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Pose {
    pub look: Look,
    pub flow: Flow,
}

trait Length: Copy + PartialEq {
    fn raw(self) -> CompactLength;
    fn px(v: f32) -> Self;
    fn part(v: f32) -> Self;

    /// `None` when there is nothing between them, as between `auto` and pixels.
    fn mix(self, to: Self, t: f32) -> Option<Self> {
        let (a, b) = (self.raw(), to.raw());
        let is =
            |l: CompactLength, tag: usize| l.tag() == tag || (l.tag() == CompactLength::LENGTH_TAG && l.value() == 0.0);
        if self == to {
            Some(to)
        } else if is(a, CompactLength::LENGTH_TAG) && is(b, CompactLength::LENGTH_TAG) {
            Some(Self::px(lerp(a.value(), b.value(), t)))
        } else if is(a, CompactLength::PERCENT_TAG) && is(b, CompactLength::PERCENT_TAG) {
            Some(Self::part(lerp(a.value(), b.value(), t)))
        } else {
            None
        }
    }
}
macro_rules! lengths {
    ($($t:ty)+) => { $(impl Length for $t {
        fn raw(self) -> CompactLength { self.into_raw() }
        fn px(v: f32) -> Self { <$t>::length(v) }
        fn part(v: f32) -> Self { <$t>::percent(v) }
    })+ };
}
lengths!(Dimension LengthPercentage LengthPercentageAuto);

/// Calls `$f!` with the place in a [`Flow`] that a channel stands for.
macro_rules! place {
    ($channel:expr, $length:ident, $number:ident, $other:expr) => {
        match $channel {
            Channel::Width => $length!(taffy.size.width),
            Channel::Height => $length!(taffy.size.height),
            Channel::MinWidth => $length!(taffy.min_size.width),
            Channel::MinHeight => $length!(taffy.min_size.height),
            Channel::MaxWidth => $length!(taffy.max_size.width),
            Channel::MaxHeight => $length!(taffy.max_size.height),
            Channel::Top => $length!(taffy.inset.top),
            Channel::Right => $length!(taffy.inset.right),
            Channel::Bottom => $length!(taffy.inset.bottom),
            Channel::Left => $length!(taffy.inset.left),
            Channel::MarginTop => $length!(taffy.margin.top),
            Channel::MarginRight => $length!(taffy.margin.right),
            Channel::MarginBottom => $length!(taffy.margin.bottom),
            Channel::MarginLeft => $length!(taffy.margin.left),
            Channel::PaddingTop => $length!(taffy.padding.top),
            Channel::PaddingRight => $length!(taffy.padding.right),
            Channel::PaddingBottom => $length!(taffy.padding.bottom),
            Channel::PaddingLeft => $length!(taffy.padding.left),
            Channel::RowGap => $length!(taffy.gap.height),
            Channel::ColumnGap => $length!(taffy.gap.width),
            Channel::FlexBasis => $length!(taffy.flex_basis),
            Channel::FlexGrow => $number!(taffy.flex_grow),
            Channel::FlexShrink => $number!(taffy.flex_shrink),
            Channel::FontSize => $number!(font.size),
            Channel::FontWeight => $number!(font.weight),
            Channel::LetterSpacing => $number!(font.letter_spacing),
            _ => $other,
        }
    };
}

impl Flow {
    pub fn is_same(&self, to: &Self, channel: Channel) -> bool {
        macro_rules! same {
            ($($part:ident).+) => { self.$($part).+ == to.$($part).+ };
        }
        place!(
            channel,
            same,
            same,
            match channel {
                Channel::BorderWidth => self.taffy.border == to.taffy.border,
                Channel::LineHeight => self.font.leading == to.font.leading,
                _ => true,
            }
        )
    }

    /// Sets one channel to what is between two flows. Returns false, and jumps halfway, if there is
    /// nothing between them.
    pub fn mix(&mut self, from: &Self, to: &Self, channel: Channel, t: f32) -> bool {
        macro_rules! length {
            ($($part:ident).+) => {{
                let (a, b) = (from.$($part).+, to.$($part).+);
                let mixed = a.mix(b, t);
                self.$($part).+ = mixed.unwrap_or(if t < 0.5 { a } else { b });
                mixed.is_some()
            }};
        }
        macro_rules! number {
            ($($part:ident).+) => {{
                self.$($part).+ = lerp(from.$($part).+, to.$($part).+, t);
                true
            }};
        }
        let done = place!(
            channel,
            length,
            number,
            match channel {
                Channel::BorderWidth => {
                    let (a, b) = (from.taffy.border, to.taffy.border);
                    let sides = [(a.top, b.top), (a.right, b.right), (a.bottom, b.bottom), (a.left, b.left)];
                    let [top, right, bottom, left] = sides.map(|(a, b)| a.mix(b, t).unwrap_or(b));
                    self.taffy.border = taffy::Rect { top, right, bottom, left };
                    true
                }
                Channel::LineHeight => {
                    let (a, b) = (from.font.leading, to.font.leading);
                    let mixed = match (a, b) {
                        (Leading::Times(a), Leading::Times(b)) => Some(Leading::Times(lerp(a, b, t))),
                        (Leading::Px(a), Leading::Px(b)) => Some(Leading::Px(lerp(a, b, t))),
                        _ => None,
                    };
                    self.font.leading = mixed.unwrap_or(if t < 0.5 { a } else { b });
                    mixed.is_some() || a == b
                }
                _ => true,
            }
        );
        // A curve that goes past its end must not take these below nothing.
        if !(0.0..=1.0).contains(&t) {
            self.keep_valid();
        }
        done
    }

    fn keep_valid(&mut self) {
        fn least<T: Length>(l: &mut T) {
            if l.raw().is_length_or_percentage() && l.raw().value() < 0.0 {
                *l = T::px(0.0);
            }
        }
        let s = &mut self.taffy;
        [&mut s.size.width, &mut s.size.height, &mut s.flex_basis].into_iter().for_each(least);
        [&mut s.min_size.width, &mut s.min_size.height, &mut s.max_size.width, &mut s.max_size.height]
            .into_iter()
            .for_each(least);
        let (p, b, g) = (&mut s.padding, &mut s.border, &mut s.gap);
        [&mut p.top, &mut p.right, &mut p.bottom, &mut p.left, &mut b.top, &mut b.right, &mut b.bottom, &mut b.left]
            .into_iter()
            .chain([&mut g.width, &mut g.height])
            .for_each(least);
        s.flex_grow = s.flex_grow.max(0.0);
        s.flex_shrink = s.flex_shrink.max(0.0);
        self.font.size = self.font.size.max(0.0);
        self.font.weight = self.font.weight.clamp(1.0, 1000.0);
    }

    pub fn set_side(&mut self, channel: Channel, px: f32) {
        let side = Dimension::length(px.max(0.0));
        match channel {
            Channel::Width => self.taffy.size.width = side,
            _ => self.taffy.size.height = side,
        }
    }
    /// The width or the height if it is in pixels.
    pub fn side(&self, channel: Channel) -> Option<f32> {
        let side = if channel == Channel::Width { self.taffy.size.width } else { self.taffy.size.height };
        (side.tag() == CompactLength::LENGTH_TAG).then(|| side.value())
    }
}

impl Pose {
    pub fn is_same(&self, to: &Self, channel: Channel) -> bool {
        if Channel::PAINT.contains(&channel) {
            self.look.is_same(&to.look, channel)
        } else {
            self.flow.is_same(&to.flow, channel)
        }
    }
    pub fn mix(&mut self, from: &Self, to: &Self, channel: Channel, t: f32) -> bool {
        if Channel::PAINT.contains(&channel) {
            self.look.mix(&from.look, &to.look, channel, t);
            true
        } else {
            self.flow.mix(&from.flow, &to.flow, channel, t)
        }
    }
}
