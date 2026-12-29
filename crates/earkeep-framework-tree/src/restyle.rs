//! From declarations to what layout and paint need.

use std::{cell::RefCell, collections::HashSet, rc::Rc};

use earkeep_framework_style::{
    AlignContent, AlignItems, Animation, AutoFlow, Breadth, ContainerType, Decl, Display, Env, Family, FlexDirection,
    FlexWrap, GridLine, Items, Keyframe, Length, LineHeight, Overflow, Position, Repeat, Sheet, State, Str, Style,
    Surroundings, TextDecoration, Theme, Track, TrackItem, Visibility, WhiteSpace, live,
};
use earkeep_framework_text::TextStyle;
use taffy::prelude::{FromLength, FromPercent, TaffyAuto, TaffyMaxContent, TaffyMinContent, TaffyZero};

use crate::{
    Covered, NodeId, Tag, TitlebarArea,
    animate::Look,
    motion::{Owner, Styled},
    pose::{Flow, Font, Leading, Pose},
    tree::Inner,
};

/// Says what is wrong with a style, once and only while developing.
fn tell_once(what: &str) {
    thread_local! {
        static TOLD: RefCell<HashSet<String>> = RefCell::default();
    }
    if cfg!(debug_assertions) && TOLD.with(|told| told.borrow_mut().insert(what.into())) {
        eprintln!("{what}");
    }
}

/// What the framework sets on its own elements, before the author's styles.
pub(crate) fn defaults(tag: Tag) -> Vec<Style> {
    thread_local! {
        static PARSED: RefCell<Vec<(Tag, Vec<Style>)>> = const { RefCell::new(Vec::new()) };
    }
    const FOCUS: &str = "&:focus-visible { outline: 2px solid $accent; outline-offset: 2px; }";
    let css: &[&str] = match tag {
        Tag::Button => &[
            "display: flex; align-items: center; justify-content: center; gap: 6px; cursor: pointer; font-weight: 500; &:disabled { cursor: default; }",
            FOCUS,
        ],
        Tag::Input | Tag::TextArea => &[
            "padding: 6px 10px; border: 1px solid $border; border-radius: $radius; background: $card; cursor: text",
            "&:focus { border-color: $accent; outline: 2px solid $accent-soft; } &:disabled { cursor: default; opacity: 0.6; }",
        ],
        Tag::Checkbox => &[
            "width: 16px; height: 16px; flex-shrink: 0; border: 1px solid $text-3; border-radius: 4px; background: $card; cursor: pointer",
            "&:checked { background: $accent; border-color: $accent; } &:disabled { cursor: default; opacity: 0.5; }",
            "&:indeterminate { background: $accent; border-color: $accent; }",
            FOCUS,
        ],
        Tag::Icon => &["width: 16px; height: 16px; flex-shrink: 0"],
        Tag::Embed | Tag::Canvas | Tag::WebView => &[],
        Tag::Layer => &["position: fixed; inset: 0"],
        Tag::Box | Tag::Text | Tag::Span | Tag::Image | Tag::Form | Tag::Chars => &[FOCUS],
    };
    PARSED.with(|parsed| {
        let mut parsed = parsed.borrow_mut();
        if let Some((_, styles)) = parsed.iter().find(|(t, _)| *t == tag) {
            return styles.clone();
        }
        let styles: Vec<_> = css.iter().map(|css| Style::parse(css).expect("the defaults are valid")).collect();
        parsed.push((tag, styles.clone()));
        styles
    })
}

/// What relative lengths refer to.
#[derive(Clone, Copy)]
pub(crate) struct Units<'a> {
    pub theme: &'a Theme,
    pub window: (f32, f32),
    pub titlebar: TitlebarArea,
    pub covered: Covered,
    pub font_size: f32,
    /// The system or the theme asks for less transparency.
    pub opaque: bool,
}

impl Units<'_> {
    /// In pixels, or `None` for a percentage or keyword.
    pub fn px(&self, length: &Length) -> Option<f32> {
        Some(match length {
            Length::Px(v) => *v,
            Length::Em(v) => v * self.font_size,
            Length::Vw(v) => v * self.window.0,
            Length::Vh(v) => v * self.window.1,
            Length::Env(of, least) => least.max(match of {
                Env::TitlebarHeight => self.titlebar.height,
                Env::TitlebarInsetLeft => self.titlebar.left,
                Env::TitlebarInsetRight => self.titlebar.right,
                Env::SafeAreaInsetTop => self.covered.top,
                Env::SafeAreaInsetRight => self.covered.right,
                Env::SafeAreaInsetBottom => self.covered.bottom,
                Env::SafeAreaInsetLeft => self.covered.left,
                Env::KeyboardInsetHeight => self.covered.keyboard,
            }),
            Length::Token(t) => self.theme.length(t),
            _ => return None,
        })
    }
    pub fn px_or_zero(&self, length: &Length) -> f32 {
        self.px(length).unwrap_or(0.0)
    }
    fn dimension(&self, length: &Length) -> taffy::Dimension {
        match (self.px(length), length) {
            (Some(px), _) => taffy::Dimension::length(px),
            (_, Length::Percent(v)) => taffy::Dimension::percent(*v),
            (_, Length::MinContent) => taffy::Dimension::min_content(),
            (_, Length::MaxContent) => taffy::Dimension::max_content(),
            (_, Length::FitContent) => taffy::Dimension::fit_content(),
            _ => taffy::Dimension::AUTO,
        }
    }
    fn or_auto(&self, length: &Length) -> taffy::LengthPercentageAuto {
        match (self.px(length), length) {
            (Some(px), _) => taffy::LengthPercentageAuto::length(px),
            (_, Length::Percent(v)) => taffy::LengthPercentageAuto::percent(*v),
            _ => taffy::LengthPercentageAuto::AUTO,
        }
    }
    fn or_zero(&self, length: &Length) -> taffy::LengthPercentage {
        match (self.px(length), length) {
            (Some(px), _) => taffy::LengthPercentage::length(px),
            (_, Length::Percent(v)) => taffy::LengthPercentage::percent(*v),
            _ => taffy::LengthPercentage::ZERO,
        }
    }

    fn track(&self, track: &Track) -> taffy::TrackSizingFunction {
        use taffy::{MaxTrackSizingFunction as Max, MinTrackSizingFunction as Min};
        let min = |b: &Breadth| match b {
            // A minimum in `fr` is not valid CSS; `auto` is what `1fr` alone means.
            Breadth::Fr(_) => Min::AUTO,
            Breadth::Fixed(l) => match (self.px(l), l) {
                (Some(px), _) => Min::from_length(px),
                (_, Length::Percent(v)) => Min::from_percent(*v),
                (_, Length::MinContent) => Min::MIN_CONTENT,
                (_, Length::MaxContent) => Min::MAX_CONTENT,
                _ => Min::AUTO,
            },
        };
        let max = |b: &Breadth| match b {
            Breadth::Fr(v) => Max::fr(*v),
            Breadth::Fixed(l) => match (self.px(l), l) {
                (Some(px), _) => Max::from_length(px),
                (_, Length::Percent(v)) => Max::from_percent(*v),
                (_, Length::MinContent) => Max::MIN_CONTENT,
                (_, Length::MaxContent) => Max::MAX_CONTENT,
                _ => Max::AUTO,
            },
        };
        match track {
            Track::Single(b) => taffy::MinMax { min: min(b), max: max(b) },
            Track::MinMax(a, b) => taffy::MinMax { min: min(a), max: max(b) },
            Track::FitContent(l) => taffy::MinMax {
                min: Min::AUTO,
                max: match l {
                    Length::Percent(v) => Max::fit_content_percent(*v),
                    l => Max::fit_content_px(self.px_or_zero(l)),
                },
            },
        }
    }
    fn tracks(&self, items: &Items<TrackItem>) -> Vec<taffy::GridTemplateComponent<String>> {
        let one = |item: &TrackItem| match item {
            TrackItem::One(t) => taffy::GridTemplateComponent::Single(self.track(t)),
            TrackItem::Repeat(count, tracks) => taffy::GridTemplateComponent::Repeat(taffy::GridTemplateRepetition {
                count: match count {
                    Repeat::Count(n) => taffy::RepetitionCount::Count(*n),
                    Repeat::AutoFill => taffy::RepetitionCount::AutoFill,
                    Repeat::AutoFit => taffy::RepetitionCount::AutoFit,
                },
                tracks: tracks.iter().map(|t| self.track(t)).collect(),
                line_names: vec![],
            }),
        };
        items.iter().map(one).collect()
    }
}

fn align(v: AlignItems) -> taffy::AlignItems {
    use taffy::AlignItems as T;
    match v {
        AlignItems::Auto | AlignItems::Normal => T::NORMAL,
        AlignItems::Start => T::START,
        AlignItems::End => T::END,
        AlignItems::FlexStart => T::FLEX_START,
        AlignItems::FlexEnd => T::FLEX_END,
        AlignItems::Center => T::CENTER,
        AlignItems::Baseline => T::BASELINE,
        AlignItems::Stretch => T::STRETCH,
    }
}
fn align_content(v: AlignContent) -> taffy::AlignContent {
    use taffy::AlignContent as T;
    match v {
        AlignContent::Normal => T::NORMAL,
        AlignContent::Start => T::START,
        AlignContent::End => T::END,
        AlignContent::FlexStart => T::FLEX_START,
        AlignContent::FlexEnd => T::FLEX_END,
        AlignContent::Center => T::CENTER,
        AlignContent::Stretch => T::STRETCH,
        AlignContent::SpaceBetween => T::SPACE_BETWEEN,
        AlignContent::SpaceAround => T::SPACE_AROUND,
        AlignContent::SpaceEvenly => T::SPACE_EVENLY,
    }
}
/// An edge of an area is a line named after it: `side` means `side-start` or `side-end`.
fn line(v: &GridLine) -> taffy::GridPlacement<String> {
    match v {
        GridLine::Auto => taffy::GridPlacement::Auto,
        GridLine::Line(n) => taffy::GridPlacement::Line((*n).into()),
        GridLine::Span(n) => taffy::GridPlacement::Span(*n),
        GridLine::Area(name) => taffy::GridPlacement::NamedLine(name.to_string(), 1),
    }
}

fn areas(rows: &Items<Str>) -> Option<taffy::GridTemplateAreas<String>> {
    let cells: Vec<Vec<&str>> = rows.iter().map(|r| r.split_whitespace().collect()).collect();
    let columns = cells.first()?.len();
    let mut areas: Vec<taffy::GridTemplateArea<String>> = Vec::new();
    for (y, row) in cells.iter().enumerate() {
        for (x, name) in row.iter().enumerate().filter(|(_, n)| !n.chars().all(|c| c == '.')) {
            let (x, y) = (x as u16 + 1, y as u16 + 1);
            match areas.iter_mut().find(|a| a.name == *name) {
                Some(area) => {
                    area.column_end = area.column_end.max(x + 1);
                    area.row_end = area.row_end.max(y + 1);
                }
                None => areas.push(taffy::GridTemplateArea {
                    name: name.to_string(),
                    row_start: y,
                    row_end: y + 1,
                    column_start: x,
                    column_end: x + 1,
                }),
            }
        }
    }
    Some(taffy::GridTemplateAreas { areas, row_count: cells.len() as u16, column_count: columns as u16 })
}

fn layout_style(s: &Sheet, tag: Tag, u: &Units) -> taffy::Style {
    let overflow = |v: Overflow| match v {
        Overflow::Visible => taffy::Overflow::Visible,
        Overflow::Clip => taffy::Overflow::Clip,
        Overflow::Hidden => taffy::Overflow::Hidden,
        Overflow::Auto | Overflow::Scroll => taffy::Overflow::Scroll,
    };
    taffy::Style {
        display: match s.display {
            Display::Block => taffy::Display::Block,
            Display::Flex => taffy::Display::Flex,
            Display::Grid => taffy::Display::Grid,
            Display::None => taffy::Display::None,
        },
        item_is_replaced: tag == Tag::Image,
        box_sizing: taffy::BoxSizing::BorderBox,
        overflow: taffy::Point { x: overflow(s.overflow_x), y: overflow(s.overflow_y) },
        position: match s.position {
            Position::Static => taffy::Position::Static,
            Position::Relative => taffy::Position::Relative,
            Position::Absolute => taffy::Position::Absolute,
            Position::Fixed => taffy::Position::Fixed,
        },
        inset: taffy::Rect {
            left: u.or_auto(&s.left),
            right: u.or_auto(&s.right),
            top: u.or_auto(&s.top),
            bottom: u.or_auto(&s.bottom),
        },
        size: taffy::Size { width: u.dimension(&s.width), height: u.dimension(&s.height) },
        min_size: taffy::Size { width: u.or_auto(&s.min_width), height: u.or_auto(&s.min_height) },
        max_size: taffy::Size { width: u.or_auto(&s.max_width), height: u.or_auto(&s.max_height) },
        aspect_ratio: s.aspect_ratio,
        margin: taffy::Rect {
            left: u.or_auto(&s.margin_left),
            right: u.or_auto(&s.margin_right),
            top: u.or_auto(&s.margin_top),
            bottom: u.or_auto(&s.margin_bottom),
        },
        padding: taffy::Rect {
            left: u.or_zero(&s.padding_left),
            right: u.or_zero(&s.padding_right),
            top: u.or_zero(&s.padding_top),
            bottom: u.or_zero(&s.padding_bottom),
        },
        border: taffy::Rect {
            left: u.or_zero(&s.border_left_width),
            right: u.or_zero(&s.border_right_width),
            top: u.or_zero(&s.border_top_width),
            bottom: u.or_zero(&s.border_bottom_width),
        },
        align_items: align(s.align_items),
        align_self: (s.align_self != AlignItems::Auto).then(|| align(s.align_self)),
        justify_items: align(s.justify_items),
        justify_self: (s.justify_self != AlignItems::Auto).then(|| align(s.justify_self)),
        align_content: align_content(s.align_content),
        justify_content: align_content(s.justify_content),
        gap: taffy::Size { width: u.or_zero(&s.column_gap), height: u.or_zero(&s.row_gap) },
        flex_direction: match s.flex_direction {
            FlexDirection::Row => taffy::FlexDirection::Row,
            FlexDirection::Column => taffy::FlexDirection::Column,
            FlexDirection::RowReverse => taffy::FlexDirection::RowReverse,
            FlexDirection::ColumnReverse => taffy::FlexDirection::ColumnReverse,
        },
        flex_wrap: match s.flex_wrap {
            FlexWrap::NoWrap => taffy::FlexWrap::NoWrap,
            FlexWrap::Wrap => taffy::FlexWrap::Wrap,
            FlexWrap::WrapReverse => taffy::FlexWrap::WrapReverse,
        },
        flex_basis: u.dimension(&s.flex_basis),
        flex_grow: s.flex_grow,
        flex_shrink: s.flex_shrink,
        grid_template_columns: u.tracks(&s.grid_template_columns),
        grid_template_rows: u.tracks(&s.grid_template_rows),
        grid_auto_columns: s.grid_auto_columns.iter().map(|t| u.track(t)).collect(),
        grid_auto_rows: s.grid_auto_rows.iter().map(|t| u.track(t)).collect(),
        grid_auto_flow: match s.grid_auto_flow {
            AutoFlow::Row => taffy::GridAutoFlow::Row,
            AutoFlow::Column => taffy::GridAutoFlow::Column,
            AutoFlow::RowDense => taffy::GridAutoFlow::RowDense,
            AutoFlow::ColumnDense => taffy::GridAutoFlow::ColumnDense,
        },
        grid_template_areas: areas(&s.grid_template_areas),
        grid_row: taffy::Line { start: line(&s.grid_row_start), end: line(&s.grid_row_end) },
        grid_column: taffy::Line { start: line(&s.grid_column_start), end: line(&s.grid_column_end) },
        ..taffy::Style::default()
    }
}

impl Inner {
    pub fn units(&self, font_size: f32) -> Units<'_> {
        let opaque = self.reduced_transparency || self.theme.reduced_transparency;
        Units {
            theme: &self.theme,
            window: self.size,
            titlebar: self.titlebar,
            covered: self.covered,
            font_size,
            opaque,
        }
    }

    pub fn text_style(&self, id: NodeId) -> TextStyle {
        let node = &self.nodes[id];
        let s = &node.sheet;
        TextStyle {
            families: match &s.font_family {
                Family::List(list) => list.clone(),
                Family::Token(token) => self.theme.families(token),
            },
            size: node.font.size,
            weight: node.font.weight,
            italic: s.font_style == earkeep_framework_style::FontStyle::Italic,
            line_height: match node.font.leading {
                Leading::Normal => None,
                Leading::Times(v) => Some(v * node.font.size),
                Leading::Px(v) => Some(v),
            },
            letter_spacing: node.font.letter_spacing,
            underline: s.text_decoration == TextDecoration::Underline,
            line_through: s.text_decoration == TextDecoration::LineThrough,
        }
    }

    fn container_size(&self, id: NodeId) -> (f32, f32) {
        let mut at = self.nodes[id].parent;
        while let Some(up) = at {
            let node = &self.nodes[up];
            if node.sheet.container_type != ContainerType::Normal {
                let r = node.content_rect();
                return (r.w, r.h);
            }
            at = node.parent;
        }
        self.size
    }

    /// How many times larger than its style says a text is.
    fn text_scale(&self) -> f32 {
        self.text_scale * self.theme.text_scale.unwrap_or(1.0)
    }

    /// What a sheet comes to in pixels and colours. `base_size` is what `em` in a font size means.
    fn pose(&self, sheet: &Sheet, tag: Tag, base_size: f32) -> Pose {
        let scale = self.text_scale();
        let size = match &sheet.font_size {
            Length::Em(v) => v * base_size,
            Length::Percent(v) => v * base_size,
            other => self.units(base_size).px(other).map_or(base_size, |px| px * scale),
        };
        let units = self.units(size);
        let font = Font {
            size,
            weight: sheet.font_weight,
            letter_spacing: units.px_or_zero(&sheet.letter_spacing),
            leading: match &sheet.line_height {
                LineHeight::Normal => Leading::Normal,
                LineHeight::Times(v) | LineHeight::Fixed(Length::Percent(v)) => Leading::Times(*v),
                // Those have the scale from the font size.
                LineHeight::Fixed(l @ Length::Em(_)) => units.px(l).map_or(Leading::Normal, Leading::Px),
                LineHeight::Fixed(l) => units.px(l).map_or(Leading::Normal, |px| Leading::Px(px * scale)),
            },
        };
        Pose { look: Look::new(sheet, &units), flow: Flow { taffy: layout_style(sheet, tag, &units), font } }
    }

    /// Works out one element's style.
    pub fn restyle(&mut self, id: NodeId, now: f64) {
        let Some(node) = self.nodes.get(id) else { return };
        if node.tag == Tag::Chars {
            return;
        }
        if !node.styled {
            self.note_questions(id);
        }
        let around = Surroundings {
            window: self.size,
            container: if self.nodes[id].asks_surroundings { self.container_size(id) } else { self.size },
            dark: self.theme.dark,
            reduced_motion: self.reduced_motion,
            reduced_transparency: self.reduced_transparency || self.theme.reduced_transparency,
        };
        let node = &self.nodes[id];
        let mut sheet = Sheet::INITIAL;
        let mut base_size = 14.0 * self.text_scale();
        // ST-3: a span takes what it does not set from its text, since they are one paragraph.
        if node.tag == Tag::Span
            && let Some(parent) = node.parent.map(|p| &self.nodes[p])
        {
            let p = &parent.sheet;
            sheet.color = p.color.clone();
            sheet.font_family = p.font_family.clone();
            sheet.font_weight = p.font_weight;
            sheet.font_style = p.font_style;
            sheet.line_height = p.line_height.clone();
            sheet.letter_spacing = p.letter_spacing.clone();
            sheet.text_decoration = p.text_decoration;
            sheet.font_size = Length::Em(1.0);
            base_size = parent.font.size;
        }
        let (is, first) = (node.is, !node.styled);
        let styles: Vec<Style> = defaults(node.tag).into_iter().chain(node.styles.iter().cloned()).collect();
        let decls: Vec<_> = styles.iter().map(live::decls).collect();
        let asks = |state| is.has(state);
        decls.iter().for_each(|d| sheet.apply(d, &asks, &around));
        // An element that just appeared may start from somewhere else.
        let starting = (first && decls.iter().any(|d| d.iter().any(|d| matches!(d, Decl::Starting(_))))).then(|| {
            let mut start = sheet.clone();
            decls.iter().for_each(|d| start.apply_starting(d, &asks, &around));
            self.pose(&start, node.tag, base_size)
        });
        if node.is_leaving {
            decls.iter().for_each(|d| sheet.apply_leaving(d, &asks, &around));
        }
        let pose = self.pose(&sheet, node.tag, base_size);

        let mut plays = Vec::new();
        let mut unplayable = Vec::new();
        if !sheet.animation.is_empty() || !node.played.is_empty() {
            let mut add = |all: &Items<Animation>, decls: &[Items<Decl>], owner: Option<&Rc<Owner>>| {
                let keyframes = Inner::keyframes(decls);
                let mut any = false;
                for animation in all.iter().filter(|a| !a.name.is_empty()) {
                    let Some(frames) = keyframes.get(&*animation.name) else {
                        tell_once(&format!("there are no `@keyframes {}` in the styles of an element", animation.name));
                        continue;
                    };
                    let stop = |frame: &Keyframe| {
                        let mut sheet = sheet.clone();
                        sheet.apply(&frame.decls, &asks, &around);
                        Inner::stop(frame, self.pose(&sheet, node.tag, base_size))
                    };
                    plays.push((animation.clone(), frames.iter().map(stop).collect(), owner.cloned()));
                    any = true;
                }
                any
            };
            add(&sheet.animation, &decls, None);
            for owner in &node.played {
                let own = [live::decls(&owner.style)];
                let mut played = Sheet::INITIAL;
                played.apply(&own[0], &asks, &around);
                if !add(&played.animation, &own, Some(owner)) {
                    unplayable.push(owner.id);
                }
            }
        }

        let old_text = (!first).then(|| self.text_style(id));
        let old = &self.nodes[id].sheet;
        let rules = |s: &Sheet| (s.white_space, s.overflow_wrap, s.text_align, s.text_overflow);
        let text_rules = rules(old) != rules(&sheet);
        let styled = Styled {
            pose,
            starting,
            transitions: sheet.transition.clone(),
            plays,
            first,
            at_once: self.reduced_motion || (self.theme_changed && !first),
            reduced: self.reduced_motion,
        };
        let node = &mut self.nodes[id];
        // Nobody waits for what cannot be played.
        node.played.retain(|o| !unplayable.contains(&o.id));
        node.styled = true;
        node.sheet = sheet;
        let (relayout, _) = self.go_to(id, styled, now);

        let reshape = old_text.is_none_or(|old| old != self.text_style(id)) || text_rules || self.fonts_changed;
        if reshape {
            self.reshape(id);
            let spans: Vec<_> = self.nodes[id].children.clone();
            self.restyle.extend(spans.into_iter().filter(|c| self.nodes[*c].tag == Tag::Span));
        } else if self.nodes[id].is_inline() || self.nodes[id].tag == Tag::Text {
            // A span may only have taken a new colour from here.
            let spans: Vec<_> = self.nodes[id].children.clone();
            self.restyle.extend(spans.into_iter().filter(|c| self.nodes[*c].tag == Tag::Span));
        }
        if relayout {
            self.dirty_layout(id);
        }
    }

    pub fn restyle_dirty(&mut self, now: f64) {
        if std::mem::take(&mut self.restyle_all) {
            let all: Vec<_> = self.nodes.keys().collect();
            all.iter().for_each(|id| self.note_questions(*id));
            self.restyle.extend(all);
        }
        while !self.restyle.is_empty() {
            let dirty = std::mem::take(&mut self.restyle);
            // Parents first, since a span looks at its text.
            let mut order: Vec<(usize, NodeId)> = dirty
                .into_iter()
                .filter(|id| self.nodes.contains_key(*id))
                .map(|id| (self.path(id).len(), id))
                .collect();
            order.sort_unstable();
            order.into_iter().for_each(|(_, id)| self.restyle(id, now));
        }
        self.theme_changed = false;
        self.fonts_changed = false;
    }

    /// Elements whose `@container` conditions now have another answer.
    pub fn check_containers(&mut self) {
        let ids: Vec<_> = self.nodes.iter().filter(|(_, n)| n.asks_surroundings).map(|(id, _)| id).collect();
        self.restyle.extend(ids);
    }

    /// Whether `visibility` hides it, or will once a transition has ended.
    pub fn is_hidden(&self, id: NodeId) -> bool {
        let own = self.path(id).into_iter().map(|id| self.nodes[id].sheet.visibility);
        own.into_iter().find(|v| *v != Visibility::Inherit) == Some(Visibility::Hidden)
    }

    pub fn wraps(&self, id: NodeId) -> bool {
        self.nodes[id].sheet.white_space != WhiteSpace::NoWrap
    }

    pub fn is(&self, id: NodeId, state: State) -> bool {
        self.nodes.get(id).is_some_and(|n| n.is.has(state))
    }
}
