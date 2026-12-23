//! How an element looks, and the change from one look to another.

use earkeep_framework_scene::{Affine, Fill, Rect};
use earkeep_framework_style::{
    Animated, Background, Color, Filter, Glass, Items, Length, Paint, Sheet, Theme, TransformOp, Transition, token,
};

use crate::{node::Node, restyle::Units};

/// Pixels and a part of the element's own size.
type Mixed = (f32, f32);

/// `backdrop-filter` and `glass`, with all functions of a kind made one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Backdrop {
    pub blur: f32,
    pub saturate: f32,
    pub brightness: f32,
    pub refraction: f32,
    pub rim: f32,
}
impl Backdrop {
    const NONE: Backdrop = Backdrop { blur: 0.0, saturate: 1.0, brightness: 1.0, refraction: 0.0, rim: 0.0 };

    fn new(s: &Sheet, u: &Units) -> Self {
        let refraction = u.px_or_zero(&s.glass.refraction).max(0.0);
        let mut it = Backdrop { refraction, rim: s.glass.rim.min(1.0), ..Self::NONE };
        for filter in s.backdrop_filter.iter() {
            match filter {
                // Two Gaussians after each other are one: their variances add up.
                Filter::Blur(radius) => it.blur = it.blur.hypot(u.px_or_zero(radius)),
                Filter::Saturate(amount) => it.saturate *= amount,
                Filter::Brightness(amount) => it.brightness *= amount,
            }
        }
        it
    }
    /// Whether what is behind shows otherwise than it is.
    pub fn filters(&self) -> bool {
        Backdrop { rim: 0.0, ..*self } != Self::NONE
    }
    fn mix(self, to: Self, t: f32) -> Self {
        Backdrop {
            blur: lerp(self.blur, to.blur, t),
            saturate: lerp(self.saturate, to.saturate, t),
            brightness: lerp(self.brightness, to.brightness, t),
            refraction: lerp(self.refraction, to.refraction, t),
            rim: lerp(self.rim, to.rim, t),
        }
    }
}

/// The colours as they look over `paper`, with nothing showing through.
fn opaque(fill: Fill, paper: Color) -> Fill {
    let over = |c: Color| Color { a: 255, ..paper }.mix(Color { a: 255, ..c }, c.a as f32 / 255.0);
    match fill {
        Fill::None => Fill::Solid(over(Color::TRANSPARENT)),
        Fill::Solid(c) => Fill::Solid(over(c)),
        Fill::Linear { angle, stops } => {
            Fill::Linear { angle, stops: stops.into_iter().map(|(c, at)| (over(c), at)).collect() }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Look {
    pub background: Fill,
    pub color: Color,
    pub borders: [Color; 4],
    pub radii: [Mixed; 4],
    pub opacity: f32,
    /// x, y, blur, spread, colour
    pub shadows: Vec<([f32; 4], Color)>,
    pub inset_shadows: Vec<([f32; 4], Color)>,
    pub backdrop: Backdrop,
    pub outline: (f32, f32, Color),
    pub accent: Color,
    pub caret: Color,
    translate: (Mixed, Mixed),
    scale: (f32, f32),
    rotate: f32,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            background: Fill::None,
            color: Color::BLACK,
            borders: [Color::TRANSPARENT; 4],
            radii: [(0.0, 0.0); 4],
            opacity: 1.0,
            shadows: vec![],
            inset_shadows: vec![],
            backdrop: Backdrop::NONE,
            outline: (0.0, 0.0, Color::TRANSPARENT),
            accent: Color::BLACK,
            caret: Color::BLACK,
            translate: ((0.0, 0.0), (0.0, 0.0)),
            scale: (1.0, 1.0),
            rotate: 0.0,
        }
    }
}

pub(crate) fn color(paint: &Paint, theme: &Theme) -> Color {
    match paint {
        Paint::Fixed(c) => *c,
        Paint::Token(t) => theme.color(t),
        Paint::Mix(parts, second) => match &parts[..] {
            [a, b] => color(a, theme).mix(color(b, theme), *second),
            _ => Color::TRANSPARENT,
        },
    }
}

impl Look {
    pub fn new(s: &Sheet, u: &Units) -> Self {
        let paint = |p: &Paint| color(p, u.theme);
        let mixed = |l: &Length| if let Length::Percent(v) = l { (0.0, *v) } else { (u.px_or_zero(l), 0.0) };
        let text = paint(&s.color);
        let shadows = |inset: bool| {
            let of = s.box_shadow.iter().filter(|s| s.inset == inset);
            of.map(|s| ([&s.x, &s.y, &s.blur, &s.spread].map(|l| u.px_or_zero(l)), paint(&s.color))).collect()
        };
        let line = |p: &Option<Paint>| p.as_ref().map_or(text, paint);
        let mut look = Look {
            background: match &s.background {
                Background::None => Fill::None,
                Background::Color(p) => Fill::Solid(paint(p)),
                Background::Linear(angle, stops) => {
                    let last = stops.len().saturating_sub(1).max(1) as f32;
                    let place = |(i, stop): (usize, &earkeep_framework_style::Stop)| {
                        (paint(&stop.color), stop.at.unwrap_or(i as f32 / last))
                    };
                    Fill::Linear { angle: *angle, stops: stops.iter().enumerate().map(place).collect() }
                }
            },
            color: text,
            borders: [
                line(&s.border_top_color),
                line(&s.border_right_color),
                line(&s.border_bottom_color),
                line(&s.border_left_color),
            ],
            radii: [
                mixed(&s.radius_top_left),
                mixed(&s.radius_top_right),
                mixed(&s.radius_bottom_right),
                mixed(&s.radius_bottom_left),
            ],
            opacity: s.opacity.clamp(0.0, 1.0),
            shadows: shadows(false),
            inset_shadows: shadows(true),
            backdrop: Backdrop::new(s, u),
            outline: (u.px_or_zero(&s.outline_width), u.px_or_zero(&s.outline_offset), paint(&s.outline_color)),
            accent: paint(&s.accent_color),
            caret: line(&s.caret_color),
            ..Look::default()
        };
        // Each kind is added up. That is what CSS does for the usual `translate() scale()`; for
        // a rotation before a translation it differs.
        for op in s.transform.iter() {
            match op {
                TransformOp::Translate(x, y) => {
                    let (x, y) = (mixed(x), mixed(y));
                    look.translate.0 = (look.translate.0.0 + x.0, look.translate.0.1 + x.1);
                    look.translate.1 = (look.translate.1.0 + y.0, look.translate.1.1 + y.1);
                }
                TransformOp::Scale(x, y) => look.scale = (look.scale.0 * x, look.scale.1 * y),
                TransformOp::Rotate(r) => look.rotate += r,
            }
        }
        // A backdrop filter alone may be a dimming scrim, which stays as CSS has it. What says it
        // is glass becomes a plain surface.
        if u.opaque && s.glass != Glass::NONE && look.backdrop.filters() {
            look.background = opaque(look.background, u.theme.color(&token::paper));
            look.backdrop = Backdrop::NONE;
        }
        look
    }

    /// Around the middle of the element, as CSS does by default.
    pub fn transform(&self, rect: Rect) -> Option<Affine> {
        let ((xp, xf), (yp, yf)) = self.translate;
        if (xp, xf, yp, yf, self.scale, self.rotate) == (0.0, 0.0, 0.0, 0.0, (1.0, 1.0), 0.0) {
            return None;
        }
        let center = rect.center();
        Some(
            Affine::translate(center.x + xp + xf * rect.w, center.y + yp + yf * rect.h)
                .then_inner(&Affine::rotate(self.rotate))
                .then_inner(&Affine::scale(self.scale.0, self.scale.1))
                .then_inner(&Affine::translate(-center.x, -center.y)),
        )
    }

    /// Corner radii in pixels, made smaller together when they would overlap.
    pub fn corners(&self, rect: Rect) -> [f32; 4] {
        let r = self.radii.map(|(px, part)| px + part * rect.w.min(rect.h));
        let most = (r[0] + r[1]).max(r[2] + r[3]) / rect.w.max(0.001);
        let most = most.max((r[0] + r[3]).max(r[1] + r[2]) / rect.h.max(0.001));
        r.map(|v| if most > 1.0 { v / most } else { v })
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn lerp2(a: Mixed, b: Mixed, t: f32) -> Mixed {
    (lerp(a.0, b.0, t), lerp(a.1, b.1, t))
}
fn fill(a: &Fill, b: &Fill, t: f32) -> Fill {
    let solid = |f: &Fill| match f {
        Fill::None => Some(Color::TRANSPARENT),
        Fill::Solid(c) => Some(*c),
        Fill::Linear { .. } => None,
    };
    match (solid(a), solid(b)) {
        (Some(a), Some(b)) => Fill::Solid(a.mix(b, t)),
        // CSS does not blend gradients either.
        _ => {
            if t < 0.5 {
                a.clone()
            } else {
                b.clone()
            }
        }
    }
}

/// A change that is under way.
#[derive(Clone, Debug)]
pub(crate) struct Animation {
    from: Look,
    start: f64,
    transitions: Items<Transition>,
    end: f64,
}

impl Animation {
    fn progress(&self, what: &[Animated], now: f64) -> f32 {
        let found = self.transitions.iter().rev().find(|t| t.what == Animated::All || what.contains(&t.what));
        let Some(t) = found else { return 1.0 };
        let passed = (now - self.start) as f32 - t.delay;
        if passed <= 0.0 {
            0.0
        } else if passed >= t.seconds {
            1.0
        } else {
            t.timing.at(passed / t.seconds)
        }
    }

    fn at(&self, to: &Look, now: f64) -> Look {
        use Animated as A;
        let t = |what: &[Animated]| self.progress(what, now);
        let from = &self.from;
        let border = t(&[A::BorderColor]);
        let radius = t(&[A::BorderRadius]);
        let transform = t(&[A::Transform]);
        let shadow = t(&[A::BoxShadow]);
        let outline = t(&[A::Outline]);
        let backdrop = t(&[A::BackdropFilter]);
        let clear = |s: &([f32; 4], Color)| (s.0, Color { a: 0, ..s.1 });
        let shadows = |from: &[([f32; 4], Color)], to: &[([f32; 4], Color)]| {
            (0..from.len().max(to.len()))
                .map(|i| {
                    let (a, b) = (from.get(i), to.get(i));
                    let a = a.copied().unwrap_or_else(|| clear(b.expect("one of them")));
                    let b = b.copied().unwrap_or_else(|| clear(&a));
                    (std::array::from_fn(|n| lerp(a.0[n], b.0[n], shadow)), a.1.mix(b.1, shadow))
                })
                .collect()
        };
        Look {
            background: fill(&from.background, &to.background, t(&[A::Background, A::BackgroundColor])),
            color: from.color.mix(to.color, t(&[A::Color])),
            borders: std::array::from_fn(|i| from.borders[i].mix(to.borders[i], border)),
            radii: std::array::from_fn(|i| lerp2(from.radii[i], to.radii[i], radius)),
            opacity: lerp(from.opacity, to.opacity, t(&[A::Opacity])),
            shadows: shadows(&from.shadows, &to.shadows),
            inset_shadows: shadows(&from.inset_shadows, &to.inset_shadows),
            backdrop: from.backdrop.mix(to.backdrop, backdrop),
            outline: (
                lerp(from.outline.0, to.outline.0, outline),
                lerp(from.outline.1, to.outline.1, outline),
                from.outline.2.mix(to.outline.2, outline),
            ),
            accent: to.accent,
            caret: to.caret,
            translate: (
                lerp2(from.translate.0, to.translate.0, transform),
                lerp2(from.translate.1, to.translate.1, transform),
            ),
            scale: lerp2(from.scale, to.scale, transform),
            rotate: lerp(from.rotate, to.rotate, transform),
        }
    }
}

impl Node {
    /// How the element looks at this moment.
    pub fn look_at(&self, now: f64) -> Look {
        match &self.animation {
            Some(animation) if now < animation.end => animation.at(&self.look, now),
            _ => self.look.clone(),
        }
    }

    pub fn is_animating(&self, now: f64) -> bool {
        self.animation.as_ref().is_some_and(|a| now < a.end)
    }

    pub fn animate(&mut self, from: Look, to: Look, transitions: &Items<Transition>, now: f64, speed: f32) {
        if self.look == to && self.animation.is_some() {
            // Restyled on the way: keep going.
            return;
        }
        let longest = transitions.iter().map(|t| t.seconds + t.delay).fold(0.0, f32::max) * speed;
        self.animation = (from != to && longest > 0.0).then(|| Animation {
            from,
            start: now,
            transitions: transitions.clone(),
            end: now + longest as f64,
        });
        self.look = to;
    }
}
