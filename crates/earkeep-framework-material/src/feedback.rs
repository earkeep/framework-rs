//! Progress indicators, the loading indicator, badges, tooltips, the snackbar and the divider.

use earkeep_framework::{
    prelude::*,
    scene::{Point, Rect, Shape},
    style::Str,
    tree::{Draw, Painter, Range},
};
use earkeep_framework_kit::{
    ProgressProps, SpinnerProps, Tone, parts,
    toast::{self, ToasterProps},
};

use crate::{
    buttons::when,
    looks,
    macros::component,
    shapes::{AROUND, loading_shapes},
    theme::token,
};

/// How thick a track is, and the room between it and the active part.
const THICK: f32 = 4.0;
const GAP: f32 = 4.0;
/// Half the height of the wave, and how long one is.
const AMPLITUDE: f32 = 3.0;
const WAVE: f32 = 40.0;

fn tone_fill(tone: Tone) -> Style {
    match tone {
        Tone::Neutral | Tone::Accent => css! { color: $primary; },
        Tone::Success => css! { color: $success; },
        Tone::Warning => css! { color: $warning; },
        Tone::Danger => css! { color: $danger; },
    }
}

/// A line with round ends from `from` to `to`, flat or as a wave that runs.
fn line(p: &mut Painter, from: f32, to: f32, phase: f32, amplitude: f32) {
    let (color, middle) = (p.foreground(), p.size().1 / 2.0);
    if to - from < 0.5 {
        return;
    }
    if amplitude == 0.0 {
        return p.rect(Rect::new(from, middle - THICK / 2.0, to - from, THICK), color, THICK / 2.0);
    }
    let mut x = from + THICK / 2.0;
    while x <= to - THICK / 2.0 {
        let y = middle + amplitude * ((x / WAVE - phase) * std::f32::consts::TAU).sin();
        p.rect(Rect::new(x - THICK / 2.0, y - THICK / 2.0, THICK, THICK), color, THICK / 2.0);
        x += 0.75;
    }
}

fn linear(p: &mut Painter, value: Option<f32>, amplitude: f32) {
    let (w, h) = p.size();
    let track = p.color(&token::secondary_container);
    let rest = |p: &mut Painter, from: f32, to: f32| {
        if to - from >= THICK {
            p.rect(Rect::new(from, h / 2.0 - THICK / 2.0, to - from, THICK), track, THICK / 2.0);
        }
    };
    match value {
        Some(value) => {
            // The wave runs, and lies flat near the ends.
            let phase = if amplitude > 0.0 { p.animate() as f32 } else { 0.0 };
            let amplitude = if !(0.1..=0.95).contains(&value) { 0.0 } else { amplitude };
            let end = w * value;
            line(p, 0.0, end, phase, amplitude);
            rest(p, if value > 0.0 { end + GAP } else { 0.0 }, w);
            let color = p.foreground();
            p.rect(Rect::new(w - THICK, h / 2.0 - THICK / 2.0, THICK, THICK), color, THICK / 2.0);
        }
        None => {
            // Two bars that run after each other, with the track between them.
            let t = (p.animate() / 1.8).fract() as f32;
            let ease = |t: f32| t.clamp(0.0, 1.0) * t.clamp(0.0, 1.0) * (3.0 - 2.0 * t.clamp(0.0, 1.0));
            let bars = [(ease(t * 1.6 - 0.35), ease(t * 1.6)), (ease(t * 1.8 - 0.8), ease(t * 1.8 - 0.4))];
            let mut done = w;
            for (from, to) in bars {
                let (from, to) = (from * w, to * w);
                if to - from >= 0.5 {
                    rest(p, to + GAP, done);
                    line(p, from, to, t * 4.0, amplitude);
                    done = (from - GAP).max(0.0);
                }
            }
            rest(p, 0.0, done);
        }
    }
}

const LINEAR: Style = css! { flex-shrink: 0; width: 100%; min-width: 40px; height: 4px; color: $primary; };
const LINEAR_WAVY: Style = css! { height: 10px; };

fn range(props: &Props<ProgressProps>) -> Option<Range> {
    props.value().map(|now| Range { now: now.clamp(0.0, 1.0), min: 0.0, max: 1.0 })
}

fn linear_progress(props: Props<ProgressProps>, amplitude: f32) -> Template {
    let draw = {
        let props = props.clone();
        let now = parts::gliding(move || props.value());
        move || {
            let value = now();
            Draw::new(move |p| linear(p, value, amplitude))
        }
    };
    let color = {
        let props = props.clone();
        move || tone_fill(props.tone())
    };
    template! {
        <box role="progressbar" label={props.label()} range={range(&props)} style={[LINEAR, when(amplitude > 0.0, &LINEAR_WAVY), props.style()]}>
            <canvas style={[css! { width: 100%; height: 100%; }, color()]} draw={draw()} />
        </box>
    }
}

/// Points of an arc, clockwise from the top, as round dots.
fn arc(p: &mut Painter, from: f32, to: f32, radius: f32, color: earkeep_framework::style::Color, ripple: (f32, f32)) {
    let (w, h) = p.size();
    let step = 0.75 / (radius * std::f32::consts::TAU);
    let mut at = from;
    while at <= to {
        let angle = at * std::f32::consts::TAU;
        // A wave of the circle is 15 pixels long, and a whole number of them go around.
        let waves = (radius * std::f32::consts::TAU / 15.0).round();
        let r = radius + ripple.0 * (angle * waves - ripple.1).sin();
        let (x, y) = (w / 2.0 + r * angle.sin(), h / 2.0 - r * angle.cos());
        p.rect(Rect::new(x - THICK / 2.0, y - THICK / 2.0, THICK, THICK), color, THICK / 2.0);
        at += step;
    }
}

fn circle(p: &mut Painter, value: Option<f32>, amplitude: f32) {
    let radius = p.size().0.min(p.size().1) / 2.0 - THICK / 2.0 - amplitude;
    // The room that the round ends and the gap take, in turns.
    let gap = (GAP + THICK) / (radius * std::f32::consts::TAU);
    let (active, track) = (p.foreground(), p.color(&token::secondary_container));
    let (start, sweep, phase) = match value {
        Some(value) => (0.0, value, if amplitude > 0.0 { p.animate() as f32 * 6.0 } else { 0.0 }),
        None => {
            let t = p.animate() as f32;
            let grow = 0.5 - 0.5 * (t * std::f32::consts::TAU / 1.6).cos();
            (t * 0.7, 0.1 + 0.65 * grow, t * 6.0)
        }
    };
    let flat = matches!(value, Some(v) if !(0.1..=0.95).contains(&v));
    let amplitude = if flat { 0.0 } else { amplitude };
    if sweep <= 0.0 {
        return arc(p, 0.0, 1.0, radius, track, (0.0, 0.0));
    }
    if 1.0 - sweep > 2.0 * gap {
        arc(p, start + sweep + gap, start + 1.0 - gap, radius, track, (0.0, 0.0));
    }
    arc(p, start, start + sweep, radius, active, (amplitude, phase));
}

const CIRCULAR: Style = css! { flex-shrink: 0; width: 40px; height: 40px; color: $primary; };
const CIRCULAR_WAVY: Style = css! { width: 48px; height: 48px; };

fn circular_progress(props: Props<ProgressProps>, amplitude: f32) -> Template {
    let draw = {
        let props = props.clone();
        let now = parts::gliding(move || props.value());
        move || {
            let value = now();
            Draw::new(move |p| circle(p, value, amplitude))
        }
    };
    let color = {
        let props = props.clone();
        move || tone_fill(props.tone())
    };
    template! {
        <box role="progressbar" label={props.label()} range={range(&props)} style={[CIRCULAR, when(amplitude > 0.0, &CIRCULAR_WAVY), props.style()]}>
            <canvas style={[css! { width: 100%; height: 100%; }, color()]} draw={draw()} />
        </box>
    }
}

component! {
    /// A linear progress indicator: how far something is, or that it is going on.
    Progress(ProgressProps) => |props| linear_progress(props, 0.0);
    /// The linear progress indicator with the wavy active part.
    WavyProgress(ProgressProps) => |props| linear_progress(props, AMPLITUDE);
    CircularProgress(ProgressProps) => |props| circular_progress(props, 0.0);
    CircularWavyProgress(ProgressProps) => |props| circular_progress(props, 1.6);
}

/// How many steps one shape takes into the next. Paths are kept, so there is a limit to them.
const STEPS: usize = 8;

/// The outline between shape `from` and the next, in a box of 48. The widest one is 38 across.
fn blob(from: usize, step: usize) -> String {
    thread_local!(static SHAPES: [[f32; AROUND]; 7] = loading_shapes());
    let t = step as f32 / STEPS as f32;
    SHAPES.with(|shapes| {
        let (a, b) = (&shapes[from], &shapes[(from + 1) % shapes.len()]);
        let points = (0..AROUND).map(|i| {
            let angle = i as f32 / AROUND as f32 * std::f32::consts::TAU;
            let r = 38.0 * (a[i] * (1.0 - t) + b[i] * t);
            format!("{:.2} {:.2}", 24.0 + r * angle.cos(), 24.0 + r * angle.sin())
        });
        format!("M{}Z", points.collect::<Vec<_>>().join("L"))
    })
}

fn loading(p: &mut Painter) {
    let t = p.animate();
    let ((w, h), color) = (p.size(), p.foreground());
    let beat = t / 0.65;
    let from = (beat as usize) % 7;
    // Each morph springs into place and then rests.
    let into = (beat.fract() as f32 * 1.4).min(1.0);
    let into = into * into * (3.0 - 2.0 * into);
    let step = (into * STEPS as f32).round() as usize;
    let turn = ((beat as f32 + into) * 1.9) % std::f32::consts::TAU;
    let turn = (turn / 0.05).round() * 0.05;
    p.turned(Point::new(w / 2.0, h / 2.0), turn, |p| {
        p.draw(Shape::Icon {
            path: blob(from, step).into(),
            rect: Rect::new(0.0, 0.0, w, h),
            view_box: 48.0,
            stroke: None,
            color,
        });
    });
}

const LOADING: Style = css! { flex-shrink: 0; width: 48px; height: 48px; color: $primary; };
const CONTAINED: Style = css! { border-radius: 24px; background: $primary-container; color: $on-primary-container; };

fn loading_indicator(props: Props<SpinnerProps>, container: Style) -> Template {
    template! {
        <canvas role="progressbar" label={props.label()} style={[LOADING, container.clone(), props.style()]} draw={Draw::new(loading)} />
    }
}

component! {
    /// The loading indicator: a shape that turns and changes while something is going on.
    Spinner(SpinnerProps) => |props| loading_indicator(props, Style::NONE);
    /// The loading indicator on a surface of its own, for use on top of content.
    ContainedSpinner(SpinnerProps) => |props| loading_indicator(props, CONTAINED);
}

component! {
    /// The snackbar: a short message at the bottom, one at a time.
    Toaster(ToasterProps) => |props| toast::toaster(props, &looks::SNACKBAR);
    Badge(earkeep_framework_kit::BadgeProps) => |props| parts::badge(props, &looks::BADGE);
    Banner(earkeep_framework_kit::BannerProps) => |props| parts::banner(props, &looks::BANNER);
    /// A plain tooltip: says more about what is in it.
    Tooltip(earkeep_framework_kit::TooltipProps) => |props| parts::tooltip(props, &looks::TOOLTIP);
    Dialog(earkeep_framework_kit::DialogProps) => |props| parts::dialog(props, &looks::DIALOG);
}

#[derive(Props)]
pub struct DotProps {
    /// What there is, such as "New messages".
    pub label: Str,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

component! {
    /// The small badge: a dot that says that there is something new.
    Dot(DotProps) => |props| template! {
        <box role="status" label={props.label()} style={[css! { flex-shrink: 0; width: 6px; height: 6px; border-radius: 3px; background: $danger; }, props.style()]} />
    };
}

#[derive(Props)]
pub struct DividerProps {
    #[prop(default)]
    pub vertical: bool,
    /// Leaves 16 pixels free at both ends.
    #[prop(default)]
    pub inset: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

component! {
    Divider(DividerProps) => |props| {
        let line = if props.vertical() {
            [css! { flex-shrink: 0; align-self: stretch; width: 1px; min-height: 16px; background: $outline-variant; }, when(props.inset(), &css! { margin: 16px 0; })]
        } else {
            [css! { flex-shrink: 0; align-self: stretch; height: 1px; background: $outline-variant; }, when(props.inset(), &css! { margin: 0 16px; })]
        };
        template! { <box role="separator" style={[line[0].clone(), line[1].clone(), props.style()]} /> }
    };
}

#[derive(Props)]
pub struct RichTooltipProps {
    /// What the button that shows it is called.
    pub label: Str,
    pub text: Str,
    #[prop(default = "".into())]
    pub title: Str,
    /// A button in the tooltip.
    #[prop(default = "".into())]
    pub action: Str,
    #[prop(default)]
    pub on_action: Callback,
    /// The button's icon, instead of an "i".
    #[prop(default)]
    pub icon: Option<Picture>,
    /// Shown from the start, as after a press.
    #[prop(default)]
    pub open: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

const RICH: Style = css! {
    position: absolute; left: 0; top: 100%; z-index: 20; display: flex; flex-direction: column; align-items: flex-start;
    width: 312px; margin-top: 4px; padding: 12px 16px 8px 16px; border-radius: $radius-medium; background: $surface-container;
    box-shadow: 0 1px 2px $shadow-strong, 0 2px 6px 2px $shadow; transition: opacity 150ms ease; @starting { opacity: 0; } @leaving { opacity: 0; }
};
const RICH_TITLE: Style = css! { margin-bottom: 4px; font-family: $sans; font-size: $text-size; line-height: 20px; font-weight: 500; color: $text-2; };
const RICH_TEXT: Style =
    css! { padding-bottom: 4px; font-family: $sans; font-size: $text-size; line-height: 20px; color: $text-2; };
const RICH_ACTION: Style = css! {
    height: 40px; margin-left: -12px; padding: 0 12px; border-radius: 20px; font-family: $sans; font-size: $text-size; font-weight: 500;
    color: $primary; &:hover { background: $primary-state; } &:focus-visible { outline: 3px solid $secondary; }
};
const RICH_TRIGGER: Style = css! {
    width: 40px; height: 40px; border-radius: 20px; &:hover { background: $state-hover; } &:focus-visible { outline: 3px solid $secondary; }
};
const INFO: &str = "M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18M12 11v5M12 7.6v.2";

component! {
    /// A tooltip with a title and an action, on a button of its own. It shows while the pointer is
    /// over it or the button has the focus, and stays after a press until Escape or another one.
    RichTooltip(RichTooltipProps) => |props| {
        let (hovered, focused, pinned) =
            (Value::new(false), Value::new(false), Value::new(earkeep_framework::reactive::untracked(|| props.open())));
        let shown = {
            let (hovered, focused, pinned) = (hovered.clone(), focused.clone(), pinned.clone());
            move || hovered.get() || focused.get() || pinned.get()
        };
        let bubble = {
            let (props, hovered, focused, pinned) = (props.clone(), hovered.clone(), focused.clone(), pinned.clone());
            move || rich_bubble(props.clone(), hovered.clone(), focused.clone(), pinned.clone())
        };
        let (enter, leave, focus, blur, press) = (hovered.clone(), hovered.clone(), focused.clone(), focused.clone(), pinned.clone());
        let keys = move |event: &Event| {
            if &*event.key.key == "Escape" && (hovered.get() || focused.get() || pinned.get()) {
                event.prevent_default();
                hovered.set(false);
                focused.set(false);
                pinned.set(false);
            }
        };
        template! {
            <box
                style={[css! { display: flex; position: relative; flex-shrink: 0; }, props.style()]}
                on:pointerenter={|_| enter.set(true)} on:pointerleave={|_| leave.set(false)} on:keydown={|e| keys(e)}
            >
                <button
                    label={props.label()} style={RICH_TRIGGER} on:click={|_| press.update(|on| *on = !*on)}
                    on:focus={|_| focus.set(true)} on:blur={|_| blur.set(false)}
                >
                    {match props.icon() {
                        Some(picture) => template! { <icon src={picture.clone()} style={css! { width: 24px; height: 24px; color: $text-2; }} /> },
                        None => template! { <icon path={INFO} stroke={2.0} style={css! { width: 24px; height: 24px; color: $text-2; }} /> },
                    }}
                </button>
                {shown().then(&bubble)}
            </box>
        }
    };
}

fn rich_bubble(
    props: Props<RichTooltipProps>,
    hovered: Value<bool>,
    focused: Value<bool>,
    pinned: Value<bool>,
) -> Template {
    let act = props.clone();
    template! {
        <box role="group" label={props.text()} style={RICH}>
            {(!props.title().is_empty()).then(|| template! { <text style={RICH_TITLE}>{props.title()}</text> })}
            <text style={RICH_TEXT}>{props.text()}</text>
            {(!act.action().is_empty()).then(|| template! {
                <button
                    style={RICH_ACTION}
                    on:click={|_| { hovered.set(false); focused.set(false); pinned.set(false); act.on_action().call(()) }}
                >{act.action()}</button>
            })}
        </box>
    }
}
