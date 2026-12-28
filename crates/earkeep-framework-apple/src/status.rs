//! Gauges, level indicators, ratings and a circular progress.

use earkeep_framework::{
    prelude::*,
    scene::{Rect, Shape},
    style::{Color, Str},
    tree::{Draw, Painter, Range},
};

use crate::theme::token;

/// An arc of a ring from `from` to `to`, in turns clockwise from the top.
pub(crate) fn arc(p: &mut Painter, from: f32, to: f32, width: f32, color: Color) {
    let (w, h) = p.size();
    let side = w.min(h);
    let (middle, radius) = (side / 2.0, side / 2.0 - width / 2.0);
    if to <= from || radius <= 0.0 {
        return;
    }
    let point = |turn: f32| {
        let at = std::f32::consts::TAU * turn;
        (middle + radius * at.sin(), middle - radius * at.cos())
    };
    // In halves, so that a whole ring is one too.
    let halfway = from + (to - from) / 2.0;
    let ((x0, y0), (x1, y1), (x2, y2)) = (point(from), point(halfway), point(to));
    let path = format!("M{x0} {y0}A{radius} {radius} 0 0 1 {x1} {y1}A{radius} {radius} 0 0 1 {x2} {y2}");
    p.draw(Shape::Icon {
        path: path.into(),
        rect: Rect::new(0.0, 0.0, side, side),
        view_box: side,
        stroke: Some(width),
        color,
    });
}

#[derive(Props)]
pub struct GaugeProps {
    pub label: Str,
    pub value: f32,
    #[prop(default = 0.0)]
    pub min: f32,
    #[prop(default = 1.0)]
    pub max: f32,
    /// What the middle says, such as "72 °". Empty for the percentage.
    #[prop(default = "".into())]
    pub text: Str,
    /// Texts at the two ends.
    #[prop(default = "".into())]
    pub low: Str,
    #[prop(default = "".into())]
    pub high: Str,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

fn part(value: f32, min: f32, max: f32) -> f32 {
    if max > min { ((value - min) / (max - min)).clamp(0.0, 1.0) } else { 0.0 }
}

/// A value in a range as a ring that is open at the bottom.
#[derive(Default)]
pub struct Gauge;

#[view]
impl View for Gauge {
    type Props = GaugeProps;
    fn render(&self, props: Props<GaugeProps>) -> Template {
        let at = {
            let props = props.clone();
            move || part(props.value(), props.min(), props.max())
        };
        let shown = {
            let (props, at) = (props.clone(), at.clone());
            move || {
                if props.text().is_empty() { format!("{}%", (at() * 100.0).round()) } else { props.text().to_string() }
            }
        };
        let draw = {
            let at = at.clone();
            move || {
                let at = at();
                Draw::new(move |p| {
                    // Three quarters of the ring, from the lower left.
                    let (track, fill) = (p.color(&token::well), p.color(&token::accent));
                    arc(p, 0.625, 1.375, 6.0, track);
                    arc(p, 0.625, 0.625 + 0.75 * at, 6.0, fill);
                })
            }
        };
        template! {
            <box
                role="progressbar" label={props.label()} range={Some(Range { now: props.value(), min: props.min(), max: props.max() })}
                style={[GAUGE, props.style()]}
            >
                <canvas style={RING} draw={draw()} />
                <text decorative style={MIDDLE}>{shown()}</text>
                <box style={ENDS}>
                    <text decorative style={END_TEXT}>{props.low()}</text>
                    <text decorative style={END_TEXT}>{props.high()}</text>
                </box>
            </box>
        }
    }
}
const GAUGE: Style = css! { position: relative; width: 64px; height: 64px; };
const RING: Style = css! { width: 64px; height: 64px; };
const MIDDLE: Style = css! {
    position: absolute; left: 0px; right: 0px; top: 22px; text-align: center; font-family: $sans; font-size: $title-size;
    font-weight: 700; color: $ink;
};
const ENDS: Style =
    css! { display: flex; justify-content: space-between; position: absolute; left: 8px; right: 8px; bottom: -2px; };
const END_TEXT: Style = css! { font-family: $sans; font-size: 9px; color: $text-2; };

/// A determinate progress as a ring, for where a bar has no room.
#[derive(Default)]
pub struct CircularProgress;

#[view]
impl View for CircularProgress {
    type Props = earkeep_framework_kit::ProgressProps;
    fn render(&self, props: Props<earkeep_framework_kit::ProgressProps>) -> Template {
        let draw = {
            let props = props.clone();
            let now = earkeep_framework_kit::parts::gliding(move || props.value());
            move || {
                let at = now();
                Draw::new(move |p| {
                    let (track, fill) = (p.color(&token::well), p.color(&token::accent));
                    arc(p, 0.0, 1.0, 3.0, track);
                    match at {
                        Some(at) => arc(p, 0.0, at.clamp(0.0, 1.0), 3.0, fill),
                        None => {
                            let turn = p.animate().fract() as f32;
                            arc(p, turn, turn + 0.25, 3.0, fill);
                        }
                    }
                })
            }
        };
        template! {
            <box
                role="progressbar" label={props.label()}
                range={props.value().map(|now| Range { now: now.clamp(0.0, 1.0), min: 0.0, max: 1.0 })}
                style={props.style()}
            >
                <canvas style={SMALL_RING} draw={draw()} />
            </box>
        }
    }
}
const SMALL_RING: Style = css! { width: 18px; height: 18px; };

/// How a level indicator shows the value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Level {
    /// A bar that fills.
    #[default]
    Continuous,
    /// Segments that fill whole.
    Discrete,
    /// Thin upright bars, for how relevant something is.
    Relevance,
}

#[derive(Props)]
pub struct LevelIndicatorProps {
    pub label: Str,
    pub value: f32,
    #[prop(default = 10.0)]
    pub max: f32,
    #[prop(default)]
    pub level: Level,
    /// From here on the fill warns, and from `critical` on it alarms.
    #[prop(default = f32::INFINITY)]
    pub warning: f32,
    #[prop(default = f32::INFINITY)]
    pub critical: f32,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// Capacity or relevance, as `NSLevelIndicator`.
#[derive(Default)]
pub struct LevelIndicator;

fn tone(value: f32, warning: f32, critical: f32) -> Style {
    if value >= critical {
        css! { background: $danger; }
    } else if value >= warning {
        css! { background: $highlight; }
    } else {
        css! { background: $success; }
    }
}

#[view]
impl View for LevelIndicator {
    type Props = LevelIndicatorProps;
    fn render(&self, props: Props<LevelIndicatorProps>) -> Template {
        let segments = {
            let props = props.clone();
            move || match props.level() {
                Level::Continuous => Vec::new(),
                Level::Discrete => (0..props.max().round() as usize).collect(),
                Level::Relevance => (0..20).collect(),
            }
        };
        let filled = {
            let props = props.clone();
            move |i: usize| {
                let lit = match props.level() {
                    Level::Relevance => (i as f32 + 0.5) / 20.0 < part(props.value(), 0.0, props.max()),
                    _ => (i as f32) < props.value().round(),
                };
                let tone = match props.level() {
                    Level::Relevance => css! { background: $text-2; },
                    _ => tone(props.value(), props.warning(), props.critical()),
                };
                if lit { tone } else { Style::NONE }
            }
        };
        let bar = {
            let props = props.clone();
            move || css! { width: {part(props.value(), 0.0, props.max()) * 100.0}%; }
        };
        let filled_tone = {
            let props = props.clone();
            move || tone(props.value(), props.warning(), props.critical())
        };
        let fill = {
            let (bar, filled_tone) = (bar.clone(), filled_tone.clone());
            move || {
                let (bar, filled_tone) = (bar.clone(), filled_tone.clone());
                template! { <box style={[FILL, bar(), filled_tone()]} /> }
            }
        };
        let kind = {
            let props = props.clone();
            move || match props.level() {
                Level::Relevance => RELEVANCE,
                Level::Discrete => DISCRETE,
                Level::Continuous => CONTINUOUS,
            }
        };
        let segment = {
            let (props, filled) = (props.clone(), filled.clone());
            move |i: usize| {
                let filled = filled.clone();
                let thin = if props.level() == Level::Relevance { THIN } else { SEGMENT };
                template! { <box style={[thin.clone(), filled(i)]} /> }
            }
        };
        template! {
            <box
                role="progressbar" label={props.label()} range={Some(Range { now: props.value(), min: 0.0, max: props.max() })}
                style={[kind(), props.style()]}
            >
                {(props.level() == Level::Continuous).then(&fill)}
                {repeat(segments(), |i| *i, segment.clone())}
            </box>
        }
    }
}
const CONTINUOUS: Style =
    css! { display: flex; height: 12px; border-radius: 3px; background: $well; overflow: hidden; };
const FILL: Style = css! { height: 100%; };
const DISCRETE: Style = css! { display: flex; gap: 2px; height: 12px; };
const SEGMENT: Style = css! { flex: 1; min-width: 4px; border-radius: 2px; background: $well; };
const RELEVANCE: Style = css! { display: flex; gap: 2px; height: 10px; width: 80px; };
const THIN: Style = css! { flex: 1; background: $well; };

#[derive(Props)]
pub struct RatingProps {
    pub label: Str,
    pub bind: Value<u8>,
    #[prop(default = 5)]
    pub max: u8,
    /// Shows a rating that cannot be changed.
    #[prop(default)]
    pub readonly: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

const STAR: &str = "M12 2.6l2.9 5.9 6.5.9-4.7 4.6 1.1 6.5-5.8-3.1-5.8 3.1 1.1-6.5L2.6 9.4l6.5-.9z";

/// Stars. A click chooses, and so do the arrow keys; only whole stars show.
#[derive(Default)]
pub struct RatingIndicator;

fn star(props: Props<RatingProps>, i: u8) -> Template {
    let filled = {
        let props = props.clone();
        move || props.bind().get() >= i
    };
    let on = filled.clone();
    let click = {
        let props = props.clone();
        move || {
            if !props.readonly() {
                // Once more on the last one takes it away.
                let bind = props.bind();
                bind.set(if bind.get() == i { i - 1 } else { i });
            }
        }
    };
    template! {
        <box style={STAR_HIT} on:click={|_| click()}>
            {if on() {
                template! { <icon path={STAR} style={[STAR_ICON, css! { color: $text-2; }]} /> }
            } else {
                template! { <icon path={STAR} stroke={1.4} style={STAR_ICON} /> }
            }}
        </box>
    }
}

#[view]
impl View for RatingIndicator {
    type Props = RatingProps;
    fn render(&self, props: Props<RatingProps>) -> Template {
        let stars = {
            let props = props.clone();
            move || (1..=props.max()).collect::<Vec<_>>()
        };
        let keys = {
            let props = props.clone();
            move |event: &Event| {
                if props.readonly() {
                    return;
                }
                let bind = props.bind();
                let to = match &*event.key.key {
                    "ArrowRight" | "ArrowUp" => (bind.get() + 1).min(props.max()),
                    "ArrowLeft" | "ArrowDown" => bind.get().saturating_sub(1),
                    "Home" => 0,
                    "End" => props.max(),
                    _ => return,
                };
                event.prevent_default();
                bind.set(to);
            }
        };
        let one = {
            let props = props.clone();
            move |i: u8| star(props.clone(), i)
        };
        template! {
            <box
                role="slider" label={props.label()} focusable={!props.readonly()}
                range={Some(Range { now: f32::from(props.bind().get()), min: 0.0, max: f32::from(props.max()) })}
                style={[STARS, props.style()]} on:keydown={|e| keys(e)}
            >
                {repeat(stars(), |i| *i, one.clone())}
            </box>
        }
    }
}
const STARS: Style = css! { display: flex; gap: 2px; border-radius: 4px; height: 18px; &:focus-visible { outline: 3px solid $accent-soft; } };
const STAR_HIT: Style =
    css! { width: 18px; height: 18px; display: flex; align-items: center; justify-content: center; cursor: default; };
const STAR_ICON: Style = css! { width: 16px; height: 16px; color: $text-3; };
