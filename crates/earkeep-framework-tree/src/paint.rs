use std::rc::Rc;

use earkeep_framework_scene::{Affine, Clip, Fill, Group, Picture, Point, Prim, Rect, Scene, Shape};
use earkeep_framework_style::{Color, ColorToken, ObjectFit, Overflow, OverflowWrap, State, TextAlign, Theme, token};
use earkeep_framework_text::{Paragraph, Span};

use crate::{
    Next, NodeId, Tag,
    animate::{Look, color},
    frame::BLINK,
    node::{Embedded, Placed},
    tree::Inner,
};

const CHECK: &str = "M5 12.5l4.5 4.5L19 7.5";
const DASH: &str = "M6 12h12";
/// From Lucide.
const GLOBE: &str = "M12 2a10 10 0 1 0 0 20a10 10 0 1 0 0-20M12 2a14.5 14.5 0 0 0 0 20a14.5 14.5 0 0 0 0-20M2 12h20";

struct Brush<'a> {
    scene: &'a mut Scene,
    transform: Affine,
    clip: Clip,
    opacity: f32,
    moving: bool,
}

/// What a `canvas` draws with. Its coordinates start at the top left of the canvas.
pub struct Painter<'a, 'b> {
    brush: &'a mut Brush<'b>,
    size: (f32, f32),
    theme: &'a Theme,
    foreground: Color,
    now: f64,
    goes_on: &'a mut bool,
}

impl Painter<'_, '_> {
    pub fn size(&self) -> (f32, f32) {
        self.size
    }
    pub fn color(&self, token: &ColorToken) -> Color {
        self.theme.color(token)
    }
    /// The `color` of the canvas, as `currentColor` in CSS.
    pub fn foreground(&self) -> Color {
        self.foreground
    }
    /// For what never stops moving, such as a spinner: the seconds that have passed, and the
    /// promise of another frame right after this one.
    pub fn animate(&mut self) -> f64 {
        *self.goes_on = true;
        self.now
    }
    /// Draws turned around a point, by an angle in radians.
    pub fn turned(&mut self, around: Point, by: f32, f: impl FnOnce(&mut Self)) {
        let outer = self.brush.transform;
        self.brush.transform = outer
            .then_inner(&Affine::translate(around.x, around.y))
            .then_inner(&Affine::rotate(by))
            .then_inner(&Affine::translate(-around.x, -around.y));
        f(self);
        self.brush.transform = outer;
    }
    pub fn draw(&mut self, shape: Shape) {
        self.brush.draw(shape);
    }
    pub fn rect(&mut self, rect: Rect, color: Color, radius: f32) {
        self.brush.rect(rect, color, radius);
    }
}

impl Brush<'_> {
    fn draw(&mut self, shape: Shape) {
        self.scene.prims.push(Prim {
            shape,
            transform: self.transform,
            clip: self.clip,
            opacity: self.opacity,
            moving: self.moving,
        });
    }
    fn rect(&mut self, rect: Rect, color: Color, radius: f32) {
        self.draw(Shape::Quad {
            rect,
            radii: [radius; 4],
            fill: Fill::Solid(color),
            border: [0.0; 4],
            border_colors: [Color::TRANSPARENT; 4],
        });
    }
    /// `runs` as they come from the text crate, moved to `at`.
    fn text(&mut self, runs: (Vec<earkeep_framework_scene::GlyphRun>, Vec<(Rect, Color)>), at: Point) {
        let scale = self.scene.scale;
        for mut run in runs.0 {
            for glyph in &mut run.glyphs {
                glyph.x += at.x;
                glyph.y = ((glyph.y + at.y) * scale).round() / scale;
            }
            self.draw(Shape::Glyphs(run));
        }
        for (line, color) in runs.1 {
            let line = Rect::new(line.x + at.x, line.y + at.y, line.w, line.h);
            let snapped = line.snap(scale);
            self.rect(Rect::new(line.x, snapped.y, line.w, snapped.h.max(1.0 / scale)), color, 0.0);
        }
    }
}

impl Inner {
    pub fn paint(&mut self, now: f64) -> Scene {
        self.repaint = false;
        self.embedded_next.clear();
        let background = self.theme.color(&token::paper);
        let mut scene = Scene { prims: vec![], groups: vec![], size: self.size, scale: self.scale, background };
        self.paint_node(self.root, &mut scene, now);
        for layer in self.painted_layers() {
            self.paint_node(layer, &mut scene, now);
        }
        self.paint_grips(&mut scene);
        scene
    }

    fn paint_node(&mut self, id: NodeId, scene: &mut Scene, now: f64) {
        let start = scene.prims.len();
        self.paint_shapes(id, scene, now);
        let opacity = self.nodes[id].shown().opacity;
        // A single shape can fade by itself.
        if opacity < 1.0 && scene.prims.len() > start + 1 {
            scene.groups.push(Group { prims: start..scene.prims.len(), opacity });
        }
    }

    fn paint_shapes(&mut self, id: NodeId, scene: &mut Scene, now: f64) {
        let node = &self.nodes[id];
        let Placed { rect, transform, clip, opacity, visible, hidden, moving } = node.placed.clone();
        if !visible || opacity <= 0.0 {
            return;
        }
        let look = node.shown().clone();
        let around = look.shadows.iter().map(|(s, _)| s[0].abs().max(s[1].abs()) + s[2] + s[3]).fold(0.0, f32::max);
        let around = around.max(look.outline.0 + look.outline.1).max(0.0);
        let on_screen = !transform.bounds(rect.grow(around)).intersect(clip.rect).is_empty();
        let inside = node.inside;
        let mut brush = Brush { scene, transform, clip, opacity, moving };

        if on_screen && !hidden && node.tag != Tag::Chars {
            let borders = node.borders();
            paint_box(&mut brush, rect, borders, &look);
        }
        if on_screen && !hidden {
            brush.clip = inside;
            self.paint_content(id, &mut brush, &look, now);
        }
        if inside.rect.is_empty() {
            return;
        }
        for child in self.stacked(id) {
            self.paint_node(child, scene, now);
        }
        if on_screen && !hidden {
            let mut brush = Brush { scene, transform, clip: inside, opacity, moving };
            for vertical in [false, true] {
                if let Some(thumb) = self.scrollbar(id, vertical) {
                    let held = self.pointer.scrollbar.is_some_and(|(n, v, _)| n == id && v == vertical);
                    let own = self.nodes[id].sheet.scrollbar_color.as_ref();
                    let own = own.map(|c| [&c.thumb, &c.track].map(|paint| color(paint, &self.theme)));
                    let faint = self.theme.color(&token::text_3).fade(if held { 0.9 } else { 0.5 });
                    let fill = own.map_or(faint, |[thumb, _]| thumb);
                    if let Some([_, track]) = own {
                        let inner = self.inner_rect(id);
                        let track_rect = if vertical {
                            Rect::new(thumb.x, inner.y, thumb.w, inner.h)
                        } else {
                            Rect::new(inner.x, thumb.y, inner.w, thumb.h)
                        };
                        brush.rect(track_rect, track, 0.0);
                    }
                    let thumb = thumb.grow(-thumb.w.min(thumb.h) / 5.0);
                    brush.rect(thumb, fill, thumb.w.min(thumb.h) / 2.0);
                }
            }
            brush.clip = clip;
            let (width, offset, color) = look.outline;
            if width > 0.0 && color.a > 0 {
                let ring = rect.grow(offset + width);
                let corners =
                    look.corners(rect).map(|r| if r > 0.0 { (r + offset + width).max(0.0) } else { offset.max(0.0) });
                brush.draw(Shape::Quad {
                    rect: ring,
                    radii: corners,
                    fill: Fill::None,
                    border: [width; 4],
                    border_colors: [color; 4],
                });
            }
        }
    }

    /// Where a scrollbar's thumb is, if there is something to scroll.
    pub fn scrollbar(&self, id: NodeId, vertical: bool) -> Option<Rect> {
        let node = &self.nodes[id];
        let overflow = if vertical { node.sheet.overflow_y } else { node.sheet.overflow_x };
        let wants = matches!(overflow, Overflow::Auto | Overflow::Scroll) || (node.tag == Tag::TextArea && vertical);
        let (limit, inner) = (node.scroll_limit(), self.inner_rect(id));
        let (limit, scroll, room) =
            if vertical { (limit.y, node.scroll.y, inner.h) } else { (limit.x, node.scroll.x, inner.w) };
        let thick = node.scrollbar();
        if !wants || thick == 0.0 || limit < 1.0 || room < 24.0 {
            return None;
        }
        let length = (room * room / (room + limit)).max(24.0);
        let at = scroll / limit * (room - length);
        Some(if vertical {
            Rect::new(inner.right() - thick, inner.y + at, thick, length)
        } else {
            Rect::new(inner.x + at, inner.bottom() - thick, length, thick)
        })
    }

    fn paint_content(&mut self, id: NodeId, brush: &mut Brush, look: &Look, now: f64) {
        let content = self.nodes[id].content_rect();
        match self.nodes[id].tag {
            Tag::Text | Tag::Chars => {
                let owner = self.paragraph_owner(id);
                let mut paragraph = self.take_paragraph(id);
                let node = &self.nodes[id];
                let insets = node.insets();
                // From layout, not from the rounded box, which could be too narrow by a hair.
                let width = node.layout.size.width - insets[1] - insets[3];
                let colors: Vec<_> = node.span_owners.iter().map(|o| self.nodes[*o].shown().color).collect();
                let color = |span: usize| colors.get(span).copied().unwrap_or(look.color);
                let at = Point::new(content.x, content.y);
                let moved = |r: Rect| Rect::new(r.x + at.x, r.y + at.y, r.w, r.h);
                let shown = if self.has_ellipsis(owner) { paragraph.with_ellipsis(width) } else { &mut paragraph };
                for (i, own) in node.span_owners.iter().enumerate() {
                    let around = self.path(*own).into_iter().take_while(|n| self.nodes[*n].tag != Tag::Text);
                    let around: Vec<_> = around.filter(|n| self.nodes[*n].tag == Tag::Span).collect();
                    for look in around.iter().rev().map(|n| self.nodes[*n].shown().clone()) {
                        if !matches!(look.background, Fill::None) {
                            shown.fit(Some(width));
                            shown.behind(i).into_iter().for_each(|r| paint_box(brush, moved(r), [0.0; 4], &look));
                        }
                    }
                }
                if let Some(range) = node.attrs.selected.clone() {
                    paragraph.fit(Some(width));
                    let behind = self.theme.color(&token::accent).fade(0.3);
                    paragraph.selection(range).into_iter().for_each(|part| brush.rect(moved(part), behind, 0.0));
                }
                if !paragraph.text().is_empty() {
                    let drawn = if self.has_ellipsis(owner) { paragraph.with_ellipsis(width) } else { &mut paragraph };
                    drawn.fit(Some(width));
                    brush.text(drawn.runs(color), at);
                }
                if let Some((_, offset)) = self.shown_caret().filter(|(text, _)| *text == id)
                    && self.caret_blinks_on(now)
                {
                    paragraph.fit(Some(width));
                    brush.rect(moved(paragraph.caret(offset)), look.caret, 0.0);
                }
                self.nodes[id].paragraph = Some(paragraph);
            }
            Tag::Input | Tag::TextArea => self.paint_input(id, brush, look, content, now),
            Tag::Checkbox if self.is(id, State::Checked) || self.is(id, State::Indeterminate) => {
                let size = content.w.min(content.h);
                let path = if self.is(id, State::Indeterminate) { DASH } else { CHECK };
                brush.draw(Shape::Icon {
                    path: path.into(),
                    rect: Rect::new(content.x, content.y, size, size),
                    view_box: 24.0,
                    stroke: Some(3.5),
                    color: self.theme.color(&token::on_accent),
                });
            }
            Tag::Icon => {
                let attrs = &self.nodes[id].attrs;
                if let Some(picture) = &attrs.image {
                    paint_picture(brush, picture, content, ObjectFit::Contain, [0.0; 4], look.color);
                } else if !attrs.path.is_empty() {
                    brush.draw(Shape::Icon {
                        path: (*attrs.path).into(),
                        rect: content,
                        view_box: attrs.view_box.unwrap_or(24.0),
                        stroke: attrs.stroke,
                        color: look.color,
                    });
                }
            }
            Tag::Embed => {
                let Some(inner) = self.nodes[id].attrs.tree.clone() else { return };
                if inner.size() != (content.w, content.h) || inner.read(|s| s.scale != self.scale) {
                    inner.resize((content.w, content.h), self.scale);
                }
                let is_due = match self.nodes[id].attrs.embedded.as_deref() {
                    None => true,
                    Some(Embedded { next: Next::At(time), .. }) => time.as_secs_f64() <= now,
                    Some(Embedded { next, .. }) => *next == Next::Now,
                };
                if is_due || inner.needs_frame() {
                    let frame = inner.frame();
                    let Scene { prims, groups, background, .. } = frame.scene;
                    let shown = Embedded { prims, groups, background, next: frame.next };
                    self.nodes[id].attrs.embedded = Some(Rc::new(shown));
                }
                let Some(shown) = self.nodes[id].attrs.embedded.clone() else { return };
                self.embedded_next.push(shown.next);
                let there = brush.transform.then_inner(&Affine::translate(content.x, content.y));
                let outer = brush.clip.and(Clip::new(brush.transform.bounds(content)));
                brush.rect(content, shown.background, 0.0);
                // Where each one is here.
                let mut places = Vec::with_capacity(shown.prims.len() + 1);
                for prim in &shown.prims {
                    places.push(brush.scene.prims.len());
                    let clip = outer.and(prim.clip.through(&there));
                    // Most of a story that is zoomed into is somewhere else.
                    if clip.rect.is_empty() {
                        continue;
                    }
                    brush.scene.prims.push(Prim {
                        shape: prim.shape.clone(),
                        transform: there.then_inner(&prim.transform),
                        clip,
                        opacity: prim.opacity * brush.opacity,
                        moving: prim.moving || brush.moving,
                    });
                }
                places.push(brush.scene.prims.len());
                for &Group { ref prims, opacity } in &shown.groups {
                    let prims = places[prims.start]..places[prims.end];
                    brush.scene.groups.push(Group { prims, opacity });
                }
            }
            Tag::Canvas => {
                if let Some(draw) = self.nodes[id].attrs.draw.clone() {
                    let outer = brush.transform;
                    brush.transform = outer.then_inner(&Affine::translate(content.x, content.y));
                    let mut goes_on = false;
                    draw.0(&mut Painter {
                        brush,
                        size: (content.w, content.h),
                        theme: &self.theme,
                        foreground: look.color,
                        now,
                        goes_on: &mut goes_on,
                    });
                    brush.transform = outer;
                    if goes_on {
                        self.embedded_next.push(Next::Now);
                    }
                }
            }
            Tag::WebView => {
                let node = &self.nodes[id];
                let Some(page) = &node.attrs.page else { return };
                let radii = if node.insets() == [0.0; 4] { look.corners(content) } else { [0.0; 4] };
                // Seen where the system draws no pages: in tests and in pictures, or while there is none yet.
                brush.draw(Shape::Quad {
                    rect: content,
                    radii,
                    fill: Fill::Solid(self.theme.color(&token::card)),
                    border: [0.0; 4],
                    border_colors: [Color::TRANSPARENT; 4],
                });
                let (size, center) = (content.w.min(content.h).min(32.0), content.center());
                brush.draw(Shape::Icon {
                    path: GLOBE.into(),
                    rect: Rect::new(center.x - size / 2.0, center.y - size / 2.0, size, size),
                    view_box: 24.0,
                    stroke: Some(1.5),
                    color: self.theme.color(&token::text_3),
                });
                brush.draw(Shape::Web { page: page.id(), rect: content, radii, picture: None });
            }
            Tag::Image => {
                let node = &self.nodes[id];
                if let Some(picture) = &node.attrs.image {
                    let radii = if node.insets() == [0.0; 4] { look.corners(content) } else { [0.0; 4] };
                    paint_picture(brush, picture, content, node.sheet.object_fit, radii, look.color);
                }
            }
            _ => {}
        }
    }

    fn paint_input(&mut self, id: NodeId, brush: &mut Brush, look: &Look, content: Rect, now: f64) {
        let focused = self.focused == Some(id);
        let placeholder = self.theme.color(&token::text_3);
        let selection = self.theme.color(&token::accent).fade(0.3);
        let style = self.text_style(id);
        let shows_caret = self.caret_blinks_on(now);
        let node = &mut self.nodes[id];
        let room = Rect::new(content.x - 1.0, content.y - 1.0, content.w + 2.0, content.h + 2.0);
        brush.clip = brush.clip.and(Clip::new(brush.transform.bounds(room)));
        let editor = node.editor.as_mut().expect("inputs have an editor");
        // One line sits in the middle however high the input is.
        let above = if node.tag == Tag::Input { ((content.h - editor.size().1) / 2.0).max(0.0) } else { 0.0 };
        let at = Point::new(content.x - node.scroll.x, content.y + above - node.scroll.y);
        // Only the lines that show: a field as high as its text may be cut off by what it is in. With a line more on
        // both sides, for letters that reach out of theirs.
        let shown = brush.transform.inverse().map_or(content, |back| back.bounds(brush.clip.rect));
        let more = style.size * 2.0;
        let seen = shown.y.max(content.y) - more - at.y..shown.bottom().min(content.bottom()) + more - at.y;
        if editor.is_blank() && !node.attrs.placeholder.is_empty() {
            let text = node.attrs.placeholder.to_string();
            let paragraph = node.paragraph.get_or_insert_with(|| {
                Paragraph::new(
                    vec![Span { text, style }],
                    (node.tag == Tag::TextArea).then_some(OverflowWrap::BreakWord),
                    TextAlign::Start,
                )
            });
            paragraph.fit(Some(content.w));
            brush.text(paragraph.runs(|_| placeholder), at);
        }
        let moved = |r: Rect| Rect::new(r.x + at.x, r.y + at.y, r.w, r.h);
        if focused {
            for part in editor.selection(seen.clone()) {
                brush.rect(moved(part), selection, 0.0);
            }
        }
        brush.text(editor.runs(look.color, seen), at);
        if focused
            && shows_caret
            && !node.attrs.read_only
            && let Some(caret) = editor.caret()
        {
            brush.rect(moved(caret), look.caret, 0.0);
        }
    }

    fn caret_blinks_on(&self, now: f64) -> bool {
        (((now - self.caret_since.as_secs_f64()).max(0.0) / BLINK) as u64).is_multiple_of(2)
    }

    /// The `text` with a caret, if the focus is on it or on what it is in.
    pub fn shown_caret(&self) -> Option<(NodeId, usize)> {
        let (focused, id) = (self.focused?, self.caret_in?);
        let offset = self.nodes.get(id)?.attrs.caret?;
        self.path(id).contains(&focused).then_some((id, offset))
    }

    /// Calls `f` with the paragraph of a `text`, broken as it is drawn, where it starts before
    /// transforms, and what undoes those.
    pub fn in_paragraph<R>(&mut self, id: NodeId, f: impl FnOnce(&Paragraph, Point, Affine) -> R) -> Option<R> {
        if self.nodes.get(id)?.tag != Tag::Text {
            return None;
        }
        let mut paragraph = self.take_paragraph(id);
        let node = &self.nodes[id];
        let insets = node.insets();
        paragraph.fit(Some(node.layout.size.width - insets[1] - insets[3]));
        let content = node.content_rect();
        let inverse = node.placed.transform.inverse().unwrap_or(Affine::IDENTITY);
        let result = f(&paragraph, Point::new(content.x, content.y), inverse);
        self.nodes[id].paragraph = Some(paragraph);
        Some(result)
    }

    /// In the window.
    pub fn text_caret(&mut self, id: NodeId, offset: usize) -> Option<Rect> {
        let transform = self.nodes.get(id)?.placed.transform;
        self.in_paragraph(id, |paragraph, at, _| {
            let r = paragraph.caret(offset);
            transform.bounds(Rect::new(r.x + at.x, r.y + at.y, r.w, r.h))
        })
    }

    pub fn caret_rect(&mut self) -> Option<Rect> {
        if let Some((id, offset)) = self.shown_caret() {
            return self.text_caret(id, offset);
        }
        let node = &mut self.nodes[self.focused?];
        if node.attrs.read_only {
            return None;
        }
        let content = node.content_rect();
        let area = node.editor.as_mut()?.ime_area();
        let rect = Rect::new(content.x + area.x - node.scroll.x, content.y + area.y - node.scroll.y, area.w, area.h);
        Some(node.placed.transform.bounds(rect))
    }
}

fn paint_box(brush: &mut Brush, rect: Rect, borders: [f32; 4], look: &Look) {
    let radii = look.corners(rect);
    let glass = look.backdrop;
    // Before the shadows, which would else be blurred too.
    if glass.filters() {
        brush.draw(Shape::Backdrop {
            rect,
            radii,
            blur: glass.blur,
            saturate: glass.saturate,
            brightness: glass.brightness,
            refraction: glass.refraction.min(rect.w.min(rect.h) / 2.0),
        });
    }
    let rounder = |radii: [f32; 4], by: f32| radii.map(|r| if r > 0.0 { (r + by).max(0.0) } else { 0.0 });
    // The first shadow is the one on top. Each is cut to what is around the box: under one that
    // fades, or that has no ground, it would darken what shows through.
    for ([x, y, blur, spread], color) in look.shadows.iter().rev() {
        if color.a > 0 {
            let moved = Rect::new(rect.x + x, rect.y + y, rect.w, rect.h).grow(*spread);
            let (blur, color, round) = (*blur, *color, rounder(radii, *spread));
            let (edge, edge_radii) = (rect, radii);
            brush.draw(Shape::CutShadow { rect: moved, radii: round, edge, edge_radii, blur, color, inset: false });
        }
    }
    let filled = match &look.background {
        Fill::None => false,
        Fill::Solid(c) => c.a > 0,
        Fill::Linear { .. } => true,
    };
    let bordered = borders.iter().zip(&look.borders).any(|(w, c)| *w > 0.0 && c.a > 0);
    if filled || bordered {
        brush.draw(Shape::Quad {
            rect,
            radii,
            fill: if filled { look.background.clone() } else { Fill::None },
            border: borders,
            border_colors: look.borders,
        });
    }
    if !look.inset_shadows.is_empty() {
        let edge = rect.inset(borders);
        let edge_radii = std::array::from_fn(|i| (radii[i] - borders[i].max(borders[(i + 3) % 4])).max(0.0));
        for ([x, y, blur, spread], color) in look.inset_shadows.iter().rev() {
            if color.a > 0 {
                let hole = Rect::new(edge.x + x, edge.y + y, edge.w, edge.h).grow(-spread);
                let (blur, color, radii) = (*blur, *color, rounder(edge_radii, -spread));
                brush.draw(Shape::CutShadow { rect: hole, radii, edge, edge_radii, blur, color, inset: true });
            }
        }
    }
    if glass.rim > 0.0 {
        brush.draw(Shape::Rim { rect, radii, strength: glass.rim });
    }
}

fn paint_picture(brush: &mut Brush, picture: &Picture, room: Rect, how: ObjectFit, radii: [f32; 4], color: Color) {
    let (rect, source) = fit(picture.size(), room, how);
    brush.draw(match picture.clone() {
        Picture::Bitmap(image) => Shape::Image { image, rect, source, radii },
        Picture::Svg(svg) => Shape::Svg { svg, rect, source, radii, color },
    });
}

/// Where an image goes in its box, and which part of it is seen.
fn fit((w, h): (f32, f32), rect: Rect, how: ObjectFit) -> (Rect, Rect) {
    let whole = Rect::new(0.0, 0.0, 1.0, 1.0);
    let (w, h) = (w.max(0.01), h.max(0.01));
    let (least, most) = ((rect.w / w).min(rect.h / h), (rect.w / w).max(rect.h / h));
    let zoom = match how {
        ObjectFit::Fill => return (rect, whole),
        ObjectFit::Contain => least,
        ObjectFit::Cover => most,
    };
    let center = rect.center();
    let full = Rect::new(center.x - w * zoom / 2.0, center.y - h * zoom / 2.0, w * zoom, h * zoom);
    let seen = full.intersect(rect);
    let part = Rect::new((seen.x - full.x) / full.w, (seen.y - full.y) / full.h, seen.w / full.w, seen.h / full.h);
    (seen, part)
}
