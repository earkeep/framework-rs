use std::{borrow::Cow, cell::RefCell, ops::Range, sync::Arc};

use earkeep_framework_scene::{Font, Glyph, GlyphRun, Rect};
use earkeep_framework_style::{Color, OverflowWrap, Str, TextAlign};
use parley::{
    Affinity, Alignment, AlignmentOptions, Cursor, FontContext, FontFamily, FontStyle, FontVariations, FontWeight,
    Layout, LayoutContext, LineHeight, PositionedLayoutItem, Selection, StyleProperty, TextWrapMode,
};

/// Which span a glyph came from. Colours stay out of shaping, so changing one is only a repaint.
pub(crate) type SpanIndex = u16;

pub(crate) struct Fonts {
    pub cx: FontContext,
    pub layout: LayoutContext<SpanIndex>,
}
thread_local! {
    static FONTS: RefCell<Fonts> = RefCell::new(Fonts { cx: FontContext::new(), layout: LayoutContext::new() });
}
pub(crate) fn with_fonts<R>(f: impl FnOnce(&mut Fonts) -> R) -> R {
    FONTS.with(|fonts| f(&mut fonts.borrow_mut()))
}

/// Makes the fonts of a TTF, OTF or TTC file available, and returns the names of their families.
pub fn register_font(data: impl AsRef<[u8]> + Send + Sync + 'static) -> Vec<String> {
    with_fonts(|fonts| {
        let blob = parley::fontique::Blob::new(Arc::new(data));
        let added = fonts.cx.collection.register_fonts(blob, None);
        added.iter().filter_map(|(id, _)| fonts.cx.collection.family_name(*id).map(str::to_owned)).collect()
    })
}

/// Parley looks for a letter that a font does not have in the ones for its script, and a sign such as ☂ has none. So the
/// fonts with signs come after those that are asked for. On Android the flags are signs of that kind, in a font of their
/// own. On Apple's systems a usual font goes before them, which has the letters if none that is asked for is there.
const SIGNS: &str = if cfg!(target_os = "android") {
    "sans-serif, Noto Color Emoji Flags, Noto Color Emoji"
} else if cfg!(target_vendor = "apple") {
    "sans-serif, Apple Symbols, Zapf Dingbats, Apple Color Emoji"
} else {
    ""
};
fn with_signs(families: &str) -> String {
    match families.trim() {
        named if SIGNS.is_empty() => named.to_owned(),
        "" => SIGNS.to_owned(),
        named => format!("{named}, {SIGNS}"),
    }
}

/// A sign may be followed by a mark that asks for its picture, as in ❤️. A text with such a mark takes all signs from the
/// emoji first.
pub(crate) fn with_pictures(
    property: StyleProperty<'static, SpanIndex>,
    text: &str,
) -> StyleProperty<'static, SpanIndex> {
    match property {
        StyleProperty::FontFamily(FontFamily::Source(families))
            if cfg!(target_vendor = "apple") && text.contains('\u{fe0f}') =>
        {
            let families = families.replace(SIGNS, "sans-serif, Apple Color Emoji, Apple Symbols, Zapf Dingbats");
            StyleProperty::FontFamily(FontFamily::Source(Cow::Owned(families)))
        }
        property => property,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextStyle {
    /// As CSS writes it.
    pub families: Str,
    pub size: f32,
    pub weight: f32,
    pub italic: bool,
    /// In pixels; `None` for the font's own.
    pub line_height: Option<f32>,
    pub letter_spacing: f32,
    pub underline: bool,
    pub line_through: bool,
}

impl TextStyle {
    pub(crate) fn properties(&self) -> [StyleProperty<'static, SpanIndex>; 9] {
        [
            StyleProperty::FontFamily(FontFamily::Source(Cow::Owned(with_signs(&self.families)))),
            StyleProperty::FontSize(self.size),
            StyleProperty::FontWeight(FontWeight::new(self.weight)),
            StyleProperty::FontStyle(if self.italic { FontStyle::Italic } else { FontStyle::Normal }),
            StyleProperty::LineHeight(self.line_height.map_or(LineHeight::MetricsRelative(1.0), LineHeight::Absolute)),
            StyleProperty::LetterSpacing(self.letter_spacing),
            // `font-optical-sizing: auto`: fonts with this axis are drawn for the size they have.
            StyleProperty::FontVariations(FontVariations::Source(Cow::Owned(format!("\"opsz\" {}", self.size)))),
            StyleProperty::Underline(self.underline),
            StyleProperty::Strikethrough(self.line_through),
        ]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Span {
    pub text: String,
    pub style: TextStyle,
}

/// Shaped text that can be broken into lines again and again, which is cheap.
pub struct Paragraph {
    spans: Vec<Span>,
    text: String,
    layout: Layout<SpanIndex>,
    wrap: bool,
    align: Alignment,
    broken_at: Option<Option<f32>>,
    content_widths: Option<(f32, f32)>,
    /// The paragraph cut short to end in `…`, and the width that was for.
    short: Option<(f32, Box<Paragraph>)>,
}

pub(crate) const CARET_WIDTH: f32 = 1.5;

pub(crate) fn rect(b: parley::BoundingBox) -> Rect {
    Rect::new(b.x0 as f32, b.y0 as f32, (b.x1 - b.x0) as f32, (b.y1 - b.y0) as f32)
}

/// Rounding up keeps a line that fits exactly from wrapping because of the last bit.
fn up(v: f32) -> f32 {
    (v * 64.0).ceil() / 64.0
}

impl Paragraph {
    /// `wrap` says how lines are broken, and `None` that they are not.
    pub fn new(spans: Vec<Span>, wrap: Option<OverflowWrap>, align: TextAlign) -> Self {
        let text: String = spans.iter().map(|s| s.text.as_str()).collect();
        let layout = with_fonts(|fonts| {
            let mut builder = fonts.layout.ranged_builder(&mut fonts.cx, &text, 1.0, false);
            if let Some(first) = spans.first() {
                let text = &first.text;
                first.style.properties().into_iter().for_each(|p| builder.push_default(with_pictures(p, text)));
            }
            builder.push_default(match wrap {
                None => StyleProperty::TextWrapMode(TextWrapMode::NoWrap),
                Some(OverflowWrap::Normal) => StyleProperty::OverflowWrap(parley::OverflowWrap::Normal),
                Some(OverflowWrap::BreakWord) => StyleProperty::OverflowWrap(parley::OverflowWrap::BreakWord),
                Some(OverflowWrap::Anywhere) => StyleProperty::OverflowWrap(parley::OverflowWrap::Anywhere),
            });
            let mut at = 0;
            for (i, span) in spans.iter().enumerate() {
                let range = at..at + span.text.len();
                at = range.end;
                if i > 0 && !range.is_empty() {
                    let properties = span.style.properties().into_iter();
                    properties.for_each(|p| builder.push(with_pictures(p, &span.text), range.clone()));
                    builder.push(StyleProperty::Brush(i as SpanIndex), range);
                }
            }
            builder.build(&text)
        });
        let align = match align {
            TextAlign::Start => Alignment::Start,
            TextAlign::End => Alignment::End,
            TextAlign::Left => Alignment::Left,
            TextAlign::Right => Alignment::Right,
            TextAlign::Center => Alignment::Center,
            TextAlign::Justify => Alignment::Justify,
        };
        Self { spans, text, layout, wrap: wrap.is_some(), align, broken_at: None, content_widths: None, short: None }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// The narrowest and the widest it can sensibly be.
    pub fn content_widths(&mut self) -> (f32, f32) {
        let layout = &self.layout;
        *self.content_widths.get_or_insert_with(|| {
            let widths = layout.calculate_content_widths();
            (up(widths.min), up(widths.max))
        })
    }

    /// Breaks lines to fit `width` and returns the size.
    pub fn fit(&mut self, width: Option<f32>) -> (f32, f32) {
        if self.broken_at != Some(width) {
            // Breaking places the lines too, so it has to know.
            self.layout.set_alignment(self.align, AlignmentOptions::default());
            self.layout.break_all_lines(width.filter(|_| self.wrap));
            self.broken_at = Some(width);
        }
        (up(self.layout.width()), self.layout.height())
    }

    /// Whether a line is wider than `width`.
    pub fn overflows(&mut self, width: f32) -> bool {
        self.fit(Some(width)).0 > width + 0.5
    }

    pub fn first_baseline(&self) -> f32 {
        self.layout.first_baseline().unwrap_or(0.0)
    }

    /// The paragraph to draw in `width` if what does not fit is to end in `…`.
    pub fn with_ellipsis(&mut self, width: f32) -> &mut Paragraph {
        if !self.overflows(width) {
            return self;
        }
        if self.short.as_ref().is_none_or(|(w, _)| *w != width) {
            let ends: Vec<usize> = self.text.char_indices().map(|(i, _)| i).collect();
            let cut = |count: usize| {
                let mut left = ends[count];
                let mut spans = Vec::new();
                for span in &self.spans {
                    let take = left.min(span.text.len());
                    spans.push(Span { text: span.text[..take].into(), style: span.style.clone() });
                    left -= take;
                    if left == 0 {
                        break;
                    }
                }
                if let Some(last) = spans.last_mut() {
                    last.text.truncate(last.text.trim_end().len());
                    last.text.push('…');
                }
                let mut short = Paragraph::new(spans, None, TextAlign::Start);
                short.fit(None);
                short
            };
            let (mut low, mut high) = (0, ends.len().saturating_sub(1));
            while low < high {
                let middle = (low + high).div_ceil(2);
                if cut(middle).fit(None).0 <= width { low = middle } else { high = middle - 1 }
            }
            self.short = Some((width, Box::new(cut(low))));
        }
        &mut self.short.as_mut().expect("just made").1
    }

    /// The offset nearest to a point.
    pub fn offset_at(&self, x: f32, y: f32) -> usize {
        Cursor::from_point(&self.layout, x, y).index().min(self.text.len())
    }

    /// The caret before the character at `offset`.
    pub fn caret(&self, offset: usize) -> Rect {
        let offset = self.text.floor_char_boundary(offset.min(self.text.len()));
        rect(Cursor::from_byte_index(&self.layout, offset, Affinity::Downstream).geometry(&self.layout, CARET_WIDTH))
    }

    /// What is behind the text of a span, line by line, as high as its letters and not as the line.
    pub fn behind(&self, span: usize) -> Vec<Rect> {
        let Some(own) = self.spans.get(span) else { return vec![] };
        let start = self.spans[..span].iter().map(|s| s.text.len()).sum::<usize>();
        let height = own.style.size * 1.3;
        let parts = self.selection(start..start + own.text.len());
        parts.into_iter().map(|r| Rect::new(r.x, r.y + (r.h - height) / 2.0, r.w, height)).collect()
    }

    /// What is behind a selected range, line by line.
    pub fn selection(&self, range: Range<usize>) -> Vec<Rect> {
        let at = |i: usize| {
            let i = self.text.floor_char_boundary(i.min(self.text.len()));
            Cursor::from_byte_index(&self.layout, i, Affinity::Downstream)
        };
        let parts = Selection::new(at(range.start), at(range.end)).geometry(&self.layout);
        parts.into_iter().map(|(b, _)| rect(b)).collect()
    }

    /// The runs to draw, from the paragraph's top left corner. `color` gives a span's colour.
    pub fn runs(&self, color: impl Fn(usize) -> Color) -> (Vec<GlyphRun>, Vec<(Rect, Color)>) {
        runs(&self.layout, &self.text, color)
    }
}

/// Glyph runs, and the lines under and through them.
pub(crate) fn runs(
    layout: &Layout<SpanIndex>,
    text: &str,
    color: impl Fn(usize) -> Color,
) -> (Vec<GlyphRun>, Vec<(Rect, Color)>) {
    let (mut runs, mut lines) = (Vec::new(), Vec::new());
    for line in layout.lines() {
        for item in line.items() {
            let PositionedLayoutItem::GlyphRun(glyphs) = item else { continue };
            let run = glyphs.run();
            let style = glyphs.style();
            let color = color(style.brush as usize);
            let metrics = run.font_metrics();
            for (on, offset, size) in [
                (style.underline.is_some(), metrics.underline_offset, metrics.underline_size),
                (style.strikethrough.is_some(), metrics.strikethrough_offset, metrics.strikethrough_size),
            ] {
                if on {
                    let y = glyphs.baseline() - offset;
                    lines.push((Rect::new(glyphs.offset(), y, glyphs.advance(), size.max(1.0)), color));
                }
            }
            let (data, id) = run.font().data.clone().into_raw_parts();
            let synthesis = run.synthesis();
            runs.push(GlyphRun {
                font: Font { id, data, index: run.font().index },
                size: run.font_size(),
                coords: run.normalized_coords().iter().map(|c| c.to_bits()).collect(),
                embolden: synthesis.embolden(),
                skew: synthesis.skew(),
                color,
                glyphs: glyphs.positioned_glyphs().map(|g| Glyph { id: g.id, x: g.x, y: g.y }).collect(),
                text: text.get(run.text_range()).unwrap_or_default().into(),
            });
        }
    }
    (runs, lines)
}
