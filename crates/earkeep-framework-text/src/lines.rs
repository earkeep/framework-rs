//! The text of an editor with a layout for each of its lines, so that a key costs as much in a long text as in a short
//! one. Within a line the caret goes where Parley says. What is here is how it gets from one line to another.

use std::ops::Range;

use earkeep_framework_scene::{GlyphRun, Rect};
use earkeep_framework_style::Color;
use parley::{
    Affinity, AlignmentOptions, BoundingBox, Cluster, Cursor, Layout, Selection, StyleProperty, layout::Alignment,
};

use crate::paragraph::{SpanIndex, runs, with_fonts, with_pictures};

/// Up to and with the `\n` that ends it. The last one has none, and may be empty.
struct Line {
    len: usize,
    /// `None` until it is needed again.
    layout: Option<Box<Layout<SpanIndex>>>,
    broken_at: Option<f32>,
    /// Without the empty line that Parley has after a `\n`: that is the next one here.
    rows: usize,
    height: f64,
    width: f32,
    /// How high it would be in another width, which layout asks each time.
    elsewhere: Option<(f32, f64)>,
}

impl Line {
    fn new(len: usize) -> Self {
        Self { len, layout: None, broken_at: None, rows: 0, height: 0.0, width: 0.0, elsewhere: None }
    }

    fn layout(&self) -> &Layout<SpanIndex> {
        self.layout.as_ref().expect("laid out before it is asked")
    }

    fn break_at(&mut self, width: Option<f32>, is_last: bool) {
        let layout = self.layout.as_mut().expect("made before");
        // What fits on one row does so in any width that is not narrower than it, unless it is aligned to the other side.
        let fits = |width: Option<f32>| width.is_none_or(|w| self.width <= w);
        if self.rows != 1 || !fits(width) || !fits(self.broken_at) || layout.is_rtl() {
            layout.set_alignment(Alignment::Start, AlignmentOptions::default());
            layout.break_all_lines(width);
            self.rows = if is_last { layout.len() } else { layout.len() - 1 };
            self.height = layout.lines().take(self.rows).map(|row| f64::from(row.metrics().line_height)).sum();
            self.width = layout.full_width();
        }
        self.broken_at = width;
    }
}

/// A place between two letters, in bytes. At the end of a row that goes on in the next one, `side` says in which.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Place {
    index: usize,
    side: Affinity,
}

/// What the selection started from, and grows by.
#[derive(Clone, Copy, PartialEq)]
enum Start {
    Place,
    Word(Place, Place),
    Row(Place, Place),
}

/// What is next to a place, as far as moving by words asks.
struct Near {
    rtl: bool,
    starts_word: bool,
    is_space: bool,
}

pub(crate) struct Lines {
    text: String,
    lines: Vec<Line>,
    /// Some line has no layout, or one for another width.
    is_stale: bool,
    style: Vec<StyleProperty<'static, SpanIndex>>,
    font_size: f32,
    width: Option<f32>,
    anchor: Place,
    focus: Place,
    start: Start,
    /// Where the caret would like to be while it goes up and down.
    column: Option<f32>,
    composed: Option<Range<usize>>,
    shows_caret: bool,
}

impl Lines {
    pub fn new() -> Self {
        let start = Place { index: 0, side: Affinity::Downstream };
        Self {
            text: String::new(),
            lines: vec![Line::new(0)],
            is_stale: true,
            style: vec![StyleProperty::FontSize(14.0)],
            font_size: 14.0,
            width: None,
            anchor: start,
            focus: start,
            start: Start::Place,
            column: None,
            composed: None,
            shows_caret: true,
        }
    }

    pub fn set_style(&mut self, style: Vec<StyleProperty<'static, SpanIndex>>, font_size: f32) {
        (self.style, self.font_size) = (style, font_size);
        self.lines.iter_mut().for_each(|line| (line.layout, line.elsewhere) = (None, None));
        self.is_stale = true;
    }

    pub fn set_width(&mut self, width: Option<f32>) {
        self.is_stale |= width != self.width;
        self.width = width;
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn count(&self) -> usize {
        self.lines.len()
    }

    pub fn composed(&self) -> Option<Range<usize>> {
        self.composed.clone()
    }

    /// Anchor and focus.
    pub fn selection(&self) -> (usize, usize) {
        (self.anchor.index, self.focus.index)
    }

    fn range(&self) -> Range<usize> {
        self.anchor.index.min(self.focus.index)..self.anchor.index.max(self.focus.index)
    }

    pub fn selected_text(&self) -> Option<&str> {
        self.text.get(self.range()).filter(|text| !text.is_empty() && self.composed.is_none())
    }

    /// Lays out what changed.
    fn refresh(&mut self) {
        if !std::mem::take(&mut self.is_stale) {
            return;
        }
        let (mut at, last) = (0, self.lines.len() - 1);
        with_fonts(|fonts| {
            for (i, line) in self.lines.iter_mut().enumerate() {
                let range = at..at + line.len;
                at = range.end;
                if line.layout.is_none() {
                    let text = &self.text[range.clone()];
                    let mut builder = fonts.layout.ranged_builder(&mut fonts.cx, text, 1.0, true);
                    self.style.iter().for_each(|property| builder.push_default(with_pictures(property.clone(), text)));
                    if let Some(composed) = &self.composed {
                        let part = composed.start.max(range.start)..composed.end.min(range.end);
                        if part.start < part.end {
                            let part = part.start - range.start..part.end - range.start;
                            builder.push(StyleProperty::Underline(true), part);
                        }
                    }
                    line.layout = Some(Box::new(builder.build(text)));
                    line.rows = 0;
                } else if line.broken_at == self.width {
                    continue;
                }
                line.break_at(self.width, i == last);
            }
        });
    }

    /// The line of a place, and where it starts.
    fn line_of(&self, index: usize) -> (usize, usize) {
        let mut start = 0;
        for (i, line) in self.lines.iter().enumerate() {
            if index < start + line.len {
                return (i, start);
            }
            start += line.len;
        }
        let last = self.lines.len() - 1;
        (last, start - self.lines[last].len)
    }

    /// How far down a line is, on whole pixels as the rows in it.
    fn top_of(&self, line: usize) -> f32 {
        self.lines[..line].iter().map(|l| l.height).sum::<f64>().round() as f32
    }

    /// The line at a height, where it starts, and how far down it is.
    fn line_at(&self, y: f32) -> (usize, usize, f32) {
        let (mut start, mut top) = (0, 0.0_f64);
        let last = self.lines.len() - 1;
        for (i, line) in self.lines.iter().enumerate() {
            let next = top + line.height;
            if i == last || y < next.round() as f32 {
                return (i, start, top.round() as f32);
            }
            (start, top) = (start + line.len, next);
        }
        unreachable!("the last line takes the rest")
    }

    fn cursor(&self, place: Place) -> (usize, usize, Cursor) {
        let (line, start) = self.line_of(place.index);
        (line, start, Cursor::from_byte_index(self.lines[line].layout(), place.index - start, place.side))
    }

    /// After the `\n` of a line is the start of the next.
    fn place(&self, line: usize, start: usize, cursor: Cursor) -> Place {
        if cursor.index() >= self.lines[line].len && line + 1 < self.lines.len() {
            return Place { index: start + self.lines[line].len, side: Affinity::Downstream };
        }
        Place { index: start + cursor.index(), side: cursor.affinity() }
    }

    /// The nearest place to an index that the caret can be at: not within an emoji.
    fn place_at(&self, index: usize, side: Affinity) -> Place {
        let (line, start, cursor) = self.cursor(Place { index: index.min(self.text.len()), side });
        self.place(line, start, cursor)
    }

    fn place_near(&self, index: usize) -> Place {
        self.place_at(index, if index >= self.text.len() { Affinity::Upstream } else { Affinity::Downstream })
    }

    fn put(&mut self, focus: Place, extend: bool) {
        self.focus = focus;
        if !extend {
            self.anchor = focus;
        }
        (self.start, self.column) = (Start::Place, None);
    }

    pub fn select(&mut self, anchor: usize, focus: usize) {
        self.refresh();
        if self.text.is_char_boundary(anchor) && self.text.is_char_boundary(focus) {
            self.put(self.place_near(anchor), false);
            self.put(self.place_near(focus), true);
        }
    }

    /// With all of an emoji that starts or ends in it.
    pub fn whole(&mut self, range: Range<usize>) -> Range<usize> {
        self.refresh();
        let end = self.place_near(range.end).index;
        let end = if end == range.end {
            end
        } else {
            let (line, start) = self.line_of(end);
            Cluster::from_byte_index(self.lines[line].layout(), end - start)
                .map_or(range.end, |cluster| start + cluster.text_range().end)
        };
        self.place_near(range.start).index..end
    }

    /// Only the lines it is in are laid out again.
    fn replace(&mut self, range: Range<usize>, new: &str) {
        let ((first, start), (last, last_start)) = (self.line_of(range.start), self.line_of(range.end));
        let rest = last_start + self.lines[last].len - range.end;
        self.text.replace_range(range.clone(), new);
        let changed = &self.text[start..range.start + new.len() + rest];
        let mut lines: Vec<_> = changed.split_inclusive('\n').map(|line| Line::new(line.len())).collect();
        if last + 1 == self.lines.len() && (changed.is_empty() || changed.ends_with('\n')) {
            lines.push(Line::new(0));
        }
        self.lines.splice(first..=last, lines);
        self.is_stale = true;
    }

    /// Takes over another text, of which the lines that stay the same keep their layout.
    pub fn set_text(&mut self, text: &str) {
        self.composed = None;
        let (range, new) = difference(&self.text, text);
        self.replace(range, new);
        for place in [&mut self.anchor, &mut self.focus] {
            place.index = self.text.floor_char_boundary(place.index);
        }
        (self.start, self.column) = (Start::Place, None);
    }

    /// Writes instead of what is selected.
    pub fn insert(&mut self, new: &str) {
        let range = self.range();
        self.replace(range.clone(), new);
        self.refresh();
        let side =
            if new.ends_with(['\n', '\r', '\u{2028}', '\u{2029}']) { Affinity::Downstream } else { Affinity::Upstream };
        self.put(self.place_at(range.start + new.len(), side), false);
    }

    fn erase(&mut self, range: Range<usize>) {
        self.replace(range.clone(), "");
        self.refresh();
        self.put(self.place_at(range.start, Affinity::Downstream), false);
    }

    /// Deletes what is selected, or what is before the caret: all of an emoji, but only the accent of a letter.
    pub fn erase_back(&mut self) {
        if !self.range().is_empty() {
            return self.insert("");
        }
        self.refresh();
        let end = self.focus.index;
        let Some(before) = end.checked_sub(1) else { return };
        let (line, start) = self.line_of(before);
        let Some(cluster) = Cluster::from_byte_index(self.lines[line].layout(), before - start) else { return };
        let range = cluster.text_range();
        let text = &self.text[start + range.start..start + range.end];
        // The layout takes flags and keys for letters.
        let is_sign = text.contains(|c| matches!(c, '\u{1f1e6}'..='\u{1f1ff}' | '\u{20e3}'));
        let from = if cluster.is_hard_line_break() || cluster.is_emoji() || is_sign {
            start + range.start
        } else {
            self.text.floor_char_boundary(before)
        };
        self.erase(from..end);
    }

    pub fn erase_next(&mut self) {
        if !self.range().is_empty() {
            return self.insert("");
        }
        self.refresh();
        let at = self.focus.index;
        let (line, start) = self.line_of(at);
        if let Some(cluster) = Cluster::from_byte_index(self.lines[line].layout(), at - start) {
            let end = start + cluster.text_range().end;
            self.erase(at..end);
        }
    }

    pub fn erase_word(&mut self, is_next: bool) {
        if !self.range().is_empty() {
            return self.insert("");
        }
        self.refresh();
        let at = self.focus.index;
        let to = if is_next { self.next_word(at) } else { self.word_before(at) };
        self.erase(at.min(to)..at.max(to));
    }

    /// Where the word before a place starts, or the one it is in.
    fn word_before(&self, mut at: usize) -> usize {
        while at > 0 {
            let (line, start) = self.line_of(at - 1);
            let layout = self.lines[line].layout();
            let Some(mut cluster) = Cluster::from_byte_index(layout, at - 1 - start) else { return 0 };
            if !cluster.is_word_boundary() {
                match cluster.previous_logical_word() {
                    Some(word) => cluster = word,
                    None => return start,
                }
            }
            at = start + cluster.text_range().start;
            if !self.text[at..].starts_with(char::is_whitespace) {
                break;
            }
        }
        at
    }

    fn next_word(&self, mut at: usize) -> usize {
        while at < self.text.len() {
            let (line, start) = self.line_of(at);
            let layout = self.lines[line].layout();
            let next = Cluster::from_byte_index(layout, at - start).and_then(|c| c.next_logical_word());
            at = start + next.map_or(self.lines[line].len, |word| word.text_range().start);
            if !self.text[at..].starts_with(char::is_whitespace) {
                break;
            }
        }
        at
    }

    /// Text that an input method is not done with, instead of what is selected or what it had there before. The caret is
    /// in it, or not to be seen.
    pub fn compose(&mut self, text: &str, caret: Option<(usize, usize)>) {
        let range = self.composed.take().unwrap_or_else(|| self.range());
        self.composed = Some(range.start..range.start + text.len());
        self.replace(range.clone(), text);
        self.shows_caret = caret.is_some();
        let (anchor, focus) = caret.unwrap_or_default();
        self.refresh();
        self.put(self.place_near(range.start + anchor), false);
        self.put(self.place_near(range.start + focus), true);
    }

    /// What is composed goes.
    pub fn stop_composing(&mut self) {
        if let Some(range) = self.composed.take() {
            self.shows_caret = true;
            self.replace(range.clone(), "");
            self.refresh();
            self.put(self.place_near(range.start), false);
        }
    }

    /// What is composed stays.
    pub fn finish_composing(&mut self) {
        if let Some(range) = self.composed.take() {
            self.shows_caret = true;
            // No line under it any more.
            let ((first, _), (last, _)) = (self.line_of(range.start), self.line_of(range.end));
            self.lines[first..=last].iter_mut().for_each(|line| line.layout = None);
            self.is_stale = true;
        }
    }

    /// One letter to a side, as it is seen: a line may be written from the right.
    fn step(&self, from: Place, is_right: bool) -> Place {
        let (line, start, cursor) = self.cursor(from);
        let layout = self.lines[line].layout();
        let to = if is_right { cursor.next_visual(layout) } else { cursor.previous_visual(layout) };
        if to != cursor {
            return self.place(line, start, to);
        }
        if is_right != layout.is_rtl() {
            let next = start + self.lines[line].len;
            return if line + 1 < self.lines.len() { self.place_at(next, Affinity::Downstream) } else { from };
        }
        // Before the `\n` of the line above.
        start.checked_sub(1).map_or(from, |end| self.place_at(end, Affinity::Downstream))
    }

    /// What is to the left and to the right.
    fn near(&self, place: Place) -> [Option<Near>; 2] {
        let near = |cluster: Cluster<'_, SpanIndex>| Near {
            rtl: cluster.is_rtl(),
            starts_word: cluster.is_word_boundary(),
            is_space: cluster.is_space_or_nbsp(),
        };
        let (line, start, cursor) = self.cursor(place);
        let layout = self.lines[line].layout();
        let mut found = cursor.visual_clusters(layout).map(|cluster| cluster.map(near));
        // The line above ends on the side where this one starts.
        let side = usize::from(layout.is_rtl());
        if found[side].is_none() && start > 0 {
            let above = &self.lines[line - 1];
            found[side] = Cluster::from_byte_index(above.layout(), above.len - 1).map(near);
        }
        found
    }

    fn step_word(&self, from: Place, is_right: bool) -> Place {
        let mut at = from;
        loop {
            let next = self.step(at, is_right);
            if next == at {
                return at;
            }
            at = next;
            let [Some(left), Some(right)] = self.near(at) else { return at };
            let is_there = match (left.rtl, is_right) {
                (true, true) => left.starts_word && !left.is_space,
                (true, false) => left.starts_word && (left.is_space || (right.starts_word && !right.is_space)),
                (false, true) => right.starts_word && !left.is_space,
                (false, false) => right.starts_word && !right.is_space,
            };
            if is_there {
                return at;
            }
        }
    }

    pub fn go(&mut self, is_right: bool, extend: bool) {
        self.refresh();
        let to = if self.range().is_empty() || extend {
            self.step(self.focus, is_right)
        } else {
            // To that end of the selection.
            let [a, b] = [self.anchor, self.focus].map(|place| self.caret_at(place, 0.0));
            if ((a.y0, a.x0) > (b.y0, b.x0)) == is_right { self.anchor } else { self.focus }
        };
        self.put(to, extend);
    }

    pub fn go_word(&mut self, is_right: bool, extend: bool) {
        self.refresh();
        self.put(self.step_word(self.focus, is_right), extend);
    }

    /// The row of a cursor in its line.
    fn row(&self, line: usize, cursor: Cursor) -> usize {
        let layout = self.lines[line].layout();
        let place = cursor.geometry(layout, 0.0);
        let middle = ((place.y0 + place.y1) / 2.0) as f32;
        let rows = self.lines[line].rows;
        let is_below = |row: parley::Line<'_, SpanIndex>| middle < row.metrics().block_max_coord;
        layout.lines().take(rows).position(is_below).unwrap_or(rows.saturating_sub(1))
    }

    pub fn go_row(&mut self, is_down: bool, extend: bool) {
        self.refresh();
        let (line, start, cursor) = self.cursor(self.focus);
        let row = self.row(line, cursor);
        let (line, start, row) = if is_down {
            if row + 1 < self.lines[line].rows {
                (line, start, row + 1)
            } else if line + 1 < self.lines.len() {
                (line + 1, start + self.lines[line].len, 0)
            } else {
                return self.go_row_end(true, extend);
            }
        } else if row > 0 {
            (line, start, row - 1)
        } else if line > 0 {
            (line - 1, start - self.lines[line - 1].len, self.lines[line - 1].rows - 1)
        } else {
            return self.go_row_end(false, extend);
        };
        let column = self.column.unwrap_or_else(|| self.caret_at(self.focus, 0.0).x0 as f32);
        let layout = self.lines[line].layout();
        let Some(metrics) = layout.get(row).map(|row| *row.metrics()) else { return };
        let middle = (metrics.block_min_coord + metrics.block_max_coord) / 2.0;
        self.put(self.place(line, start, Cursor::from_point(layout, column, middle)), extend);
        self.column = Some(column);
    }

    pub fn go_row_end(&mut self, is_end: bool, extend: bool) {
        self.refresh();
        let (line, start, cursor) = self.cursor(self.focus);
        let (layout, here) = (self.lines[line].layout(), Selection::from(cursor));
        let to = if is_end { here.line_end(layout, false) } else { here.line_start(layout, false) };
        self.put(self.place(line, start, to.focus()), extend);
    }

    pub fn go_end(&mut self, is_end: bool, extend: bool) {
        self.refresh();
        self.put(self.place_near(if is_end { self.text.len() } else { 0 }), extend);
    }

    fn place_at_point(&self, x: f32, y: f32) -> Place {
        let (line, start, top) = self.line_at(y);
        self.place(line, start, Cursor::from_point(self.lines[line].layout(), x, y - top))
    }

    /// Anchor and focus of what a function finds at a point in the layout of a line.
    fn part_at(&self, x: f32, y: f32, find: impl Fn(&Layout<SpanIndex>, f32, f32) -> Selection) -> (Place, Place) {
        let (line, start, top) = self.line_at(y);
        let found = find(self.lines[line].layout(), x, y - top);
        (self.place(line, start, found.anchor()), self.place(line, start, found.focus()))
    }

    /// One click sets the caret, two take the word, three the line.
    pub fn press(&mut self, x: f32, y: f32, clicks: u32) {
        self.refresh();
        if clicks < 2 {
            return self.put(self.place_at_point(x, y), false);
        }
        let (anchor, focus) = if clicks == 2 {
            self.part_at(x, y, Selection::word_from_point)
        } else {
            self.part_at(x, y, Selection::hard_line_from_point)
        };
        self.put(anchor, false);
        self.put(focus, true);
        self.start = if clicks == 2 { Start::Word(anchor, focus) } else { Start::Row(anchor, focus) };
    }

    /// Up to a point, by as much at a time as the selection started with.
    pub fn drag(&mut self, x: f32, y: f32) {
        self.refresh();
        let ((from, to), (start, end)) = match self.start {
            Start::Place => return self.put(self.place_at_point(x, y), true),
            Start::Word(start, end) => (self.part_at(x, y, Selection::word_from_point), (start, end)),
            Start::Row(start, end) => (self.part_at(x, y, Selection::line_from_point), (start, end)),
        };
        let (mut least, mut most) = (from, from);
        for place in [to, start, end] {
            if place.index < least.index {
                least = place;
            }
            if place.index > most.index {
                most = place;
            }
        }
        let is_forward = from.index >= start.index;
        (self.anchor, self.focus) = if is_forward { (least, most) } else { (most, least) };
        self.column = None;
    }

    /// A press with Shift: from the far side of what was selected.
    pub fn extend_to(&mut self, x: f32, y: f32) {
        self.refresh();
        let to = self.place_at_point(x, y);
        if let Start::Word(start, end) | Start::Row(start, end) = self.start {
            self.anchor = if to.index < start.index { end } else { start };
        }
        (self.focus, self.column) = (to, None);
    }

    pub fn ends(&mut self) -> [BoundingBox; 2] {
        self.refresh();
        let (a, b) = (self.anchor, self.focus);
        [if a.index <= b.index { a } else { b }, if a.index <= b.index { b } else { a }]
            .map(|at| self.caret_at(at, 0.0))
    }
    pub fn turn(&mut self) {
        (self.anchor, self.focus, self.start) = (self.focus, self.anchor, Start::Place);
    }
    pub fn lead(&mut self, x: f32, y: f32, extends: bool) {
        self.refresh();
        let to = self.place_at_point(x, y);
        if !extends || to.index != self.anchor.index {
            self.start = Start::Place;
            self.put(to, extends);
        }
    }

    fn caret_at(&self, place: Place, width: f32) -> BoundingBox {
        let (line, _, cursor) = self.cursor(place);
        moved(cursor.geometry(self.lines[line].layout(), width), self.top_of(line))
    }

    pub fn caret(&mut self, width: f32) -> Option<BoundingBox> {
        self.refresh();
        self.shows_caret.then(|| self.caret_at(self.focus, width))
    }

    /// What is behind a part of the text between two heights, row by row.
    fn behind(&self, range: Range<usize>, seen: Range<f32>) -> Vec<BoundingBox> {
        let mut found = vec![];
        let (mut start, mut top) = (0, 0.0_f64);
        for line in &self.lines {
            let (own, y) = (start..start + line.len, top.round() as f32);
            (start, top) = (own.end, top + line.height);
            if own.start >= range.end || y > seen.end {
                break;
            }
            if own.end <= range.start || (top.round() as f32) < seen.start {
                continue;
            }
            let layout = line.layout();
            let at = |index: usize| {
                Cursor::from_byte_index(layout, index.clamp(own.start, own.end) - own.start, Affinity::Downstream)
            };
            let parts = Selection::new(at(range.start), at(range.end)).geometry(layout);
            let parts = parts.into_iter().filter(|(part, row)| *row < line.rows && part.x1 > part.x0);
            found.extend(parts.map(|(part, _)| moved(part, y)));
        }
        found
    }

    /// What is behind the selection between two heights.
    pub fn selected(&mut self, seen: Range<f32>) -> Vec<BoundingBox> {
        self.refresh();
        self.behind(self.range(), seen)
    }

    pub fn place_of(&mut self, start: usize, end: usize) -> Option<BoundingBox> {
        self.refresh();
        self.behind(self.place_near(start).index..self.place_near(end).index, f32::MIN..f32::MAX).into_iter().next()
    }

    /// Around what is composed, or around what is selected in the row with the caret, with a few letters on both sides.
    pub fn ime_area(&mut self) -> BoundingBox {
        self.refresh();
        let everywhere = f32::MIN..f32::MAX;
        let area = if let Some(composed) = self.composed.clone() {
            let end = self.caret_at(self.place_near(composed.end), 0.0);
            self.behind(composed, everywhere).into_iter().reduce(|a, b| a.union(b)).unwrap_or(end)
        } else {
            let caret = self.caret_at(self.focus, 0.0);
            let row = self.behind(self.range(), caret.y0 as f32..caret.y1 as f32);
            row.into_iter().filter(|part| part.y0 == caret.y0).fold(caret, |a, b| a.union(b))
        };
        let around = 3.0 * 0.6 * f64::from(self.font_size);
        let width = self.width.map_or(f64::INFINITY, f64::from);
        BoundingBox::new((area.x0 - around).max(0.0), area.y0, (area.x1 + around).min(width), area.y1)
    }

    pub fn size(&mut self) -> (f32, f32) {
        self.refresh();
        let width = self.lines.iter().map(|line| line.width).fold(0.0, f32::max);
        (width, self.lines.iter().map(|line| line.height).sum::<f64>() as f32)
    }

    /// How high it would be in a width, which it does not take over.
    pub fn height_in(&mut self, width: f32) -> f32 {
        self.refresh();
        let (own, last) = (self.width, self.lines.len() - 1);
        let mut height = 0.0;
        for (i, line) in self.lines.iter_mut().enumerate() {
            height += if own == Some(width) {
                line.height
            } else if let Some((_, height)) = line.elsewhere.filter(|(w, _)| *w == width) {
                height
            } else {
                line.break_at(Some(width), i == last);
                let there = line.height;
                line.break_at(own, i == last);
                line.elsewhere = Some((width, there));
                there
            };
        }
        height as f32
    }

    pub fn first_baseline(&mut self) -> f32 {
        self.refresh();
        self.lines[0].layout().first_baseline().unwrap_or(0.0)
    }

    /// What to draw between two heights.
    pub fn runs(&mut self, color: Color, seen: Range<f32>) -> (Vec<GlyphRun>, Vec<(Rect, Color)>) {
        self.refresh();
        let (mut all, mut under) = (vec![], vec![]);
        let (mut line, mut start, mut y) = self.line_at(seen.start);
        let mut top = self.lines[..line].iter().map(|l| l.height).sum::<f64>();
        while line < self.lines.len() && y <= seen.end {
            let own = &self.lines[line];
            let (mut found, mut lines) = runs(own.layout(), &self.text[start..start + own.len], |_| color);
            found.iter_mut().flat_map(|run| &mut run.glyphs).for_each(|glyph| glyph.y += y);
            lines.iter_mut().for_each(|(rect, _)| rect.y += y);
            all.append(&mut found);
            under.append(&mut lines);
            (line, start, top) = (line + 1, start + own.len, top + own.height);
            y = top.round() as f32;
        }
        (all, under)
    }
}

fn moved(b: BoundingBox, down: f32) -> BoundingBox {
    BoundingBox::new(b.x0, b.y0 + f64::from(down), b.x1, b.y1 + f64::from(down))
}

/// What of the old text is another in the new one, and what is there instead.
pub(crate) fn difference<'a>(old: &str, new: &'a str) -> (Range<usize>, &'a str) {
    let same =
        |a: &mut dyn Iterator<Item = u8>, b: &mut dyn Iterator<Item = u8>| a.zip(b).take_while(|(a, b)| a == b).count();
    let start = old.floor_char_boundary(same(&mut old.bytes(), &mut new.bytes()));
    let mut end = same(&mut old[start..].bytes().rev(), &mut new[start..].bytes().rev());
    while !old.is_char_boundary(old.len() - end) {
        end -= 1;
    }
    (start..old.len() - end, &new[start..new.len() - end])
}

#[cfg(test)]
mod tests {
    use parley::{PlainEditor, PlainEditorDriver};

    use super::*;

    /// The same text in one layout, as Parley's own editor has it.
    struct Whole(PlainEditor<SpanIndex>);
    impl Whole {
        fn drive<R>(&mut self, f: impl FnOnce(&mut PlainEditorDriver<'_, SpanIndex>) -> R) -> R {
            with_fonts(|fonts| f(&mut self.0.driver(&mut fonts.cx, &mut fonts.layout)))
        }
    }

    /// Always the same numbers, one after another.
    struct Dice(u64);
    impl Dice {
        fn roll(&mut self, sides: usize) -> usize {
            self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (self.0 >> 33) as usize % sides
        }
    }

    fn style(size: f32) -> Vec<StyleProperty<'static, SpanIndex>> {
        vec![StyleProperty::FontSize(size), StyleProperty::LineHeight(parley::LineHeight::Absolute(20.0))]
    }

    fn pair(text: &str, width: f32) -> (Lines, Whole) {
        let (mut lines, mut whole) = (Lines::new(), Whole(PlainEditor::new(14.0)));
        for property in style(14.0) {
            whole.0.edit_styles().insert(property);
        }
        lines.set_style(style(14.0), 14.0);
        whole.0.set_width(Some(width));
        lines.set_width(Some(width));
        whole.0.set_text(text);
        lines.set_text(text);
        lines.refresh();
        whole.drive(|d| d.refresh_layout());
        (lines, whole)
    }

    fn near(a: BoundingBox, b: BoundingBox) -> bool {
        [a.x0 - b.x0, a.y0 - b.y0, a.x1 - b.x1, a.y1 - b.y1].iter().all(|d| d.abs() < 0.1)
    }

    #[test]
    fn a_word_of_one_letter_goes_alone() {
        let mut lines = pair("and a", 150.0).0;
        lines.select(5, 5);
        lines.erase_word(false);
        assert_eq!(lines.text(), "and ");
        lines.erase_word(false);
        assert_eq!(lines.text(), "");
    }

    fn assert_same(lines: &mut Lines, whole: &mut Whole, after: &str) {
        whole.drive(|d| d.refresh_layout());
        assert_eq!(lines.text(), whole.0.raw_text(), "text after {after}");
        let selection = whole.0.raw_selection();
        let expected = (selection.anchor().index(), selection.focus().index());
        assert_eq!(lines.selection(), expected, "selection after {after} in {:?}", lines.text());
        let (own, expected) = (lines.caret(1.5), whole.0.cursor_geometry(1.5));
        assert!(
            own.zip(expected).map_or(own.is_none() && expected.is_none(), |(a, b)| near(a, b)),
            "caret after {after}: {own:?}, not {expected:?}, in {:?} {:?}",
            lines.text(),
            lines.selection()
        );
        let own = lines.selected(f32::MIN..f32::MAX);
        let expected: Vec<_> = whole.0.selection_geometry().into_iter().map(|(b, _)| b).collect();
        let expected: Vec<_> = expected.into_iter().filter(|b| b.x1 > b.x0).collect();
        assert!(
            own.len() == expected.len() && own.iter().zip(&expected).all(|(a, b)| near(*a, *b)),
            "selected after {after}: {own:?}, not {expected:?}"
        );
        assert!(near(lines.ime_area(), whole.0.ime_cursor_area()), "the area after {after}");
        let size = whole.drive(|d| (d.layout().full_width(), d.layout().height()));
        let own = lines.size();
        assert!((own.0 - size.0).abs() < 0.1 && (own.1 - size.1).abs() < 0.1, "size after {after}: {own:?} {size:?}");
        let glyphs = |runs: Vec<GlyphRun>| -> Vec<(u32, i32, i32)> {
            let place = |g: &earkeep_framework_scene::Glyph| (g.id, (g.x * 4.0).round() as i32, g.y.round() as i32);
            runs.iter().flat_map(|run| run.glyphs.iter().map(place)).collect()
        };
        let text = whole.0.raw_text().to_owned();
        let expected = whole.drive(|d| runs(d.layout(), &text, |_| Color::BLACK));
        let own = lines.runs(Color::BLACK, f32::MIN..f32::MAX);
        assert_eq!(own.1.len(), expected.1.len(), "lines under the text after {after}");
        // Parley gives a `\n` a glyph that shows nothing, or none.
        assert_eq!(glyphs(own.0), glyphs(expected.0), "what is drawn after {after}");
    }

    fn compare(text: &str, seed: u64, rounds: usize) {
        let mut dice = Dice(seed);
        let (mut lines, mut whole) = pair(text, 150.0);
        assert_same(&mut lines, &mut whole, "the start");
        let new = ["x", " ", "\n", "two words", "a\nb\n\nc", "👍🏽", "é", "", "\n\n"];
        for round in 0..rounds {
            let (extend, side) = (dice.roll(3) == 0, dice.roll(2) == 0);
            let height = lines.size().1;
            let (x, y) = (dice.roll(170) as f32 - 5.0, dice.roll(height as usize + 40) as f32 - 10.0);
            let did = match dice.roll(17) {
                0 | 1 => {
                    let new = new[dice.roll(new.len())];
                    lines.insert(new);
                    whole.drive(|d| d.insert_or_replace_selection(new));
                    format!("insert {new:?}")
                }
                2 | 3 => {
                    lines.go(side, extend);
                    whole.drive(|d| match (side, extend) {
                        (true, true) => d.select_right(),
                        (true, false) => d.move_right(),
                        (false, true) => d.select_left(),
                        (false, false) => d.move_left(),
                    });
                    format!("a letter, right {side}, extend {extend}")
                }
                4 | 5 => {
                    lines.go_row(side, extend);
                    whole.drive(|d| match (side, extend) {
                        (true, true) => d.select_down(),
                        (true, false) => d.move_down(),
                        (false, true) => d.select_up(),
                        (false, false) => d.move_up(),
                    });
                    format!("a row, down {side}, extend {extend}")
                }
                6 | 7 => {
                    lines.go_word(side, extend);
                    whole.drive(|d| match (side, extend) {
                        (true, true) => d.select_word_right(),
                        (true, false) => d.move_word_right(),
                        (false, true) => d.select_word_left(),
                        (false, false) => d.move_word_left(),
                    });
                    format!("a word, right {side}, extend {extend}")
                }
                8 => {
                    lines.go_row_end(side, extend);
                    whole.drive(|d| match (side, extend) {
                        (true, true) => d.select_to_line_end(),
                        (true, false) => d.move_to_line_end(),
                        (false, true) => d.select_to_line_start(),
                        (false, false) => d.move_to_line_start(),
                    });
                    format!("the end of a row {side}, extend {extend}")
                }
                9 => {
                    lines.erase_back();
                    whole.drive(|d| d.backdelete());
                    "Backspace".into()
                }
                10 => {
                    lines.erase_next();
                    whole.drive(|d| d.delete());
                    // Parley keeps the side of the caret.
                    let at = lines.selection().1;
                    lines.select(at, at);
                    whole.drive(|d| d.move_to_byte(at));
                    "Delete".into()
                }
                // At the end, Parley takes the word before a word of one letter as well.
                11 if side || lines.selection().1 < lines.text().len() => {
                    lines.erase_word(side);
                    whole.drive(|d| if side { d.delete_word() } else { d.backdelete_word() });
                    format!("a word away, next {side}")
                }
                12 | 13 => {
                    let clicks = 1 + dice.roll(3) as u32;
                    lines.press(x, y, clicks);
                    whole.drive(|d| match clicks {
                        1 => d.move_to_point(x, y),
                        2 => d.select_word_at_point(x, y),
                        _ => d.select_hard_line_at_point(x, y),
                    });
                    format!("{clicks} clicks at {x} {y}")
                }
                14 => {
                    lines.drag(x, y);
                    whole.drive(|d| d.extend_selection_to_point(x, y));
                    format!("a drag to {x} {y}")
                }
                15 => {
                    lines.extend_to(x, y);
                    whole.drive(|d| d.shift_click_extension(x, y));
                    format!("Shift and a click at {x} {y}")
                }
                _ => {
                    lines.compose("にほ", Some((3, 3)));
                    whole.drive(|d| d.set_compose("にほ", Some((3, 3))));
                    assert_same(&mut lines, &mut whole, "composing");
                    if side {
                        lines.finish_composing();
                        whole.drive(|d| d.finish_compose());
                    } else {
                        lines.stop_composing();
                        whole.drive(|d| d.clear_compose());
                    }
                    format!("composed, kept {side}")
                }
            };
            assert_same(&mut lines, &mut whole, &format!("{did}, round {round} of {seed}"));
        }
    }

    #[test]
    fn many_layouts_are_as_one() {
        let texts = [
            "",
            "one line",
            "The first line is long enough to wrap a few times.\n\n  Then some, 👨‍👩‍👧 and a👍🏽b.\nlast\n",
            "short\nwords and\nlines\n\n\nand empty ones between them, which wrap as well\nend",
        ];
        for (i, text) in texts.into_iter().enumerate() {
            for seed in 0..6 {
                compare(text, seed * 10 + i as u64, 120);
            }
        }
    }

    #[test]
    fn a_line_from_the_right_leads_to_the_next() {
        let mut lines = pair("אבג\nדה\nab", 150.0).0;
        lines.select(0, 0);
        // To the left is on in it, and then to the next line.
        let mut seen = vec![];
        for _ in 0..6 {
            lines.go(false, false);
            seen.push(lines.selection().1);
        }
        assert_eq!(seen, [2, 4, 6, 7, 9, 11]);
        for _ in 0..6 {
            lines.go(true, false);
        }
        assert_eq!(lines.selection().1, 0);
    }

    #[test]
    fn another_width_breaks_the_rows_anew() {
        let text = "Some words that wrap in a narrow box, and not in a wide one.\nshort\n\nmore of them here";
        let (mut lines, mut whole) = pair(text, 400.0);
        for width in [80.0, 200.0, 30.0, 400.0] {
            lines.set_width(Some(width));
            whole.0.set_width(Some(width));
            assert_same(&mut lines, &mut whole, &format!("the width {width}"));
            for other in [120.0, 60.0, 120.0] {
                whole.0.set_width(Some(other));
                assert_eq!(lines.height_in(other), whole.drive(|d| d.layout().height()));
            }
            whole.0.set_width(Some(width));
            assert_same(&mut lines, &mut whole, "asking how high it would be");
        }
    }

    #[test]
    fn only_what_changed_is_laid_out_again() {
        let mut lines = pair(&"a line\n".repeat(50), 150.0).0;
        let undone = |lines: &Lines| lines.lines.iter().filter(|line| line.layout.is_none()).count();
        lines.select(75, 75);
        assert_eq!(undone(&lines), 0);
        lines.replace(75..75, "x");
        assert_eq!((undone(&lines), lines.lines.len()), (1, 51));
        lines.refresh();
        lines.set_text(&lines.text().replacen('x', "yy\n", 1));
        assert_eq!((undone(&lines), lines.lines.len()), (2, 52));
        lines.refresh();
        assert!(lines.runs(Color::BLACK, 100.0..200.0).0.len() < 10, "only what is seen is drawn");
    }

    #[test]
    fn what_differs_is_found_between_whole_letters() {
        assert_eq!(difference("abc", "abc"), (3..3, ""));
        assert_eq!(difference("abcabc", "abc"), (3..6, ""));
        assert_eq!(difference("aéb", "aèb"), (1..3, "è"));
        assert_eq!(difference("a😀b", "a😁b"), (1..5, "😁"));
        assert_eq!(difference("aa", "aaa"), (2..2, "a"));
    }
}
