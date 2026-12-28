//! What says how things are: badges, rings, pictures of people, pages, and the flyouts that teach.

use earkeep_framework::{
    prelude::*,
    scene::{Rect, Shape},
    style::Str,
    tree::{Draw, Painter, Range},
};
use earkeep_framework_kit::PopoverProps;

use crate::{looks::STANDARD, theme::token};

#[derive(Props)]
pub struct InfoBadgeProps {
    /// A count; above 99 it says "99+".
    #[prop(default)]
    pub value: Option<u32>,
    #[prop(default)]
    pub icon: Option<Picture>,
    /// What it means, such as "3 new messages". Without a value or an icon it is a dot.
    pub label: Str,
    #[prop(default)]
    pub tone: crate::Tone,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// InfoBadge: a dot, a number or an icon that draws the eye.
#[derive(Default)]
pub struct InfoBadge;

#[view]
impl View for InfoBadge {
    type Props = InfoBadgeProps;
    fn render(&self, props: Props<InfoBadgeProps>) -> Template {
        let back = {
            let props = props.clone();
            move || match props.tone() {
                crate::Tone::Neutral => NEUTRAL,
                crate::Tone::Accent => ACCENT,
                crate::Tone::Success => SUCCESS,
                crate::Tone::Warning => WARNING,
                crate::Tone::Danger => DANGER,
            }
        };
        let is_dot = {
            let props = props.clone();
            move || props.value().is_none() && props.icon().is_none()
        };
        let count = {
            let props = props.clone();
            move || props.value().map(|v| if v > 99 { "99+".to_owned() } else { v.to_string() })
        };
        template! {
            <box role="status" label={props.label()} style={[BADGE, back(), if is_dot() { DOT } else { Style::NONE }, props.style()]}>
                {props.icon().filter(|_| props.value().is_none()).map(|icon| template! { <icon src={icon.clone()} style={BADGE_ICON} /> })}
                {count().map(|count| template! { <text decorative style={BADGE_TEXT}>{count.clone()}</text> })}
            </box>
        }
    }
}
const BADGE: Style = css! {
    display: flex; align-items: center; justify-content: center; align-self: center; flex-shrink: 0; min-width: 16px; height: 16px;
    padding: 0 4px; border-radius: 8px;
};
const DOT: Style = css! { min-width: 4px; width: 4px; height: 4px; padding: 0; border-radius: 2px; };
const NEUTRAL: Style = css! { background: $text-2; };
const ACCENT: Style = css! { background: $accent; };
const SUCCESS: Style = css! { background: $success; };
const WARNING: Style = css! { background: $warning; };
const DANGER: Style = css! { background: $danger; };
const BADGE_TEXT: Style =
    css! { font-family: $sans; font-size: 11px; line-height: 14px; font-weight: 600; color: $on-accent; };
const BADGE_ICON: Style = css! { width: 9px; height: 9px; color: $on-accent; };

#[derive(Props)]
pub struct ProgressRingProps {
    pub label: Str,
    /// From 0 to 1, or `None` while nobody knows: then it turns.
    #[prop(default)]
    pub value: Option<f32>,
    #[prop(default = 32.0)]
    pub size: f32,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// ProgressRing, of a known or an unknown amount. Its stroke is 4 at 32.
#[derive(Default)]
pub struct ProgressRing;

/// A part of a circle from the top, clockwise.
fn ring(p: &mut Painter, from: f32, turns: f32) {
    let ((w, h), color) = (p.size(), p.foreground());
    let turns = turns.clamp(0.0, 0.9999);
    if turns <= 0.0 {
        return;
    }
    let at = |t: f32| {
        let angle = (t - 0.25) * std::f32::consts::TAU;
        (12.0 + 10.5 * angle.cos(), 12.0 + 10.5 * angle.sin())
    };
    let ((x0, y0), (x1, y1)) = (at(from), at(from + turns));
    let large = u8::from(turns > 0.5);
    p.draw(Shape::Icon {
        path: format!("M{x0:.3} {y0:.3}A10.5 10.5 0 {large} 1 {x1:.3} {y1:.3}").into(),
        rect: Rect::new(0.0, 0.0, w, h),
        view_box: 24.0,
        stroke: Some(3.0),
        color,
    });
}

#[view]
impl View for ProgressRing {
    type Props = ProgressRingProps;
    fn render(&self, props: Props<ProgressRingProps>) -> Template {
        let range = {
            let props = props.clone();
            move || props.value().map(|now| Range { now: now.clamp(0.0, 1.0), min: 0.0, max: 1.0 })
        };
        let drawn = {
            let props = props.clone();
            let now = earkeep_framework_kit::parts::gliding(move || props.value());
            move || match now() {
                Some(value) => Draw::new(move |p| ring(p, 0.0, value)),
                None => Draw::new(|p| {
                    let t = (p.animate() / 2.0).fract() as f32;
                    // It grows and shrinks while it goes round, twice as fast at the end.
                    let length = 0.02 + 0.45 * (t * std::f32::consts::PI).sin();
                    ring(p, t * 2.0, length);
                }),
            }
        };
        template! {
            <box role="progressbar" label={props.label()} range={range()} style={props.style()}>
                <canvas draw={drawn()} style={[RING, css! { width: {props.size()}px; height: {props.size()}px; }]} />
            </box>
        }
    }
}
const RING: Style = css! { color: $accent; };

#[derive(Props)]
pub struct PersonPictureProps {
    /// Whose it is. Its initials stand in for a picture.
    pub name: Str,
    #[prop(default)]
    pub picture: Option<Picture>,
    /// A count at the corner.
    #[prop(default)]
    pub badge: Option<u32>,
    #[prop(default = 96.0)]
    pub size: f32,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// The first letters of the first and last word.
pub fn initials(name: &str) -> String {
    let mut words = name.split_whitespace();
    let first = words.next().and_then(|w| w.chars().next());
    let last = words.next_back().and_then(|w| w.chars().next());
    first.into_iter().chain(last).flat_map(char::to_uppercase).collect()
}

/// PersonPicture: a round picture of a person, or their initials.
#[derive(Default)]
pub struct PersonPicture;

#[view]
impl View for PersonPicture {
    type Props = PersonPictureProps;
    fn render(&self, props: Props<PersonPictureProps>) -> Template {
        let size = {
            let props = props.clone();
            move || {
                let size = props.size();
                css! { width: {size}px; height: {size}px; border-radius: {size / 2.0}px; }
            }
        };
        let letters = {
            let props = props.clone();
            move || {
                // 40% of the picture, as in PersonPicture's template.
                let font = props.size() * 0.4;
                css! { font-size: {font}px; }
            }
        };
        let (faced, pictured) = (size.clone(), size);
        template! {
            <box style={[PERSON, props.style()]}>
                <box role="img" label={props.name()} style={[FACE, faced()]}>
                    {match props.picture() {
                        Some(picture) => {
                            let style = pictured();
                            template! { <icon src={picture.clone()} style={style.clone()} /> }
                        }
                        None => {
                            let style = letters();
                            template! { <text decorative style={[INITIALS, style.clone()]}>{initials(&props.name())}</text> }
                        }
                    }}
                </box>
                {props.badge().map(|count| template! {
                    <InfoBadge value={Some(count)} label={format!("{count} new")} tone={crate::Tone::Accent} style={CORNER} />
                })}
            </box>
        }
    }
}
const PERSON: Style = css! { display: flex; position: relative; align-self: flex-start; flex-shrink: 0; };
const FACE: Style = css! { display: flex; align-items: center; justify-content: center; overflow: hidden; border: 1px solid $card-edge; background: $control-alt-hover; };
const INITIALS: Style = css! { font-family: $sans; font-weight: 600; color: $ink; };
const CORNER: Style = css! { position: absolute; top: -4px; right: -4px; };

#[derive(Props)]
pub struct PipsPagerProps {
    pub label: Str,
    pub pages: usize,
    pub bind: Value<usize>,
    /// How many dots show at once.
    #[prop(default = 5)]
    pub visible: usize,
    /// Whether it has buttons for the page before and after.
    #[prop(default = true)]
    pub buttons: bool,
    #[prop(default)]
    pub vertical: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// The first of the `visible` dots that show, with the chosen one in the middle where it can be.
fn first_shown(chosen: usize, pages: usize, visible: usize) -> usize {
    chosen.saturating_sub(visible / 2).min(pages.saturating_sub(visible))
}

/// PipsPager: a dot for each page, the chosen one larger. Arrows go between them.
#[derive(Default)]
pub struct PipsPager;

#[view]
impl View for PipsPager {
    type Props = PipsPagerProps;
    fn render(&self, props: Props<PipsPagerProps>) -> Template {
        let go = {
            let props = props.clone();
            move |to: usize| props.bind().set(to.min(props.pages().saturating_sub(1)))
        };
        let pip_refs: Rc<std::cell::RefCell<Vec<ElementRef>>> = Rc::default();
        let pip_of = move |i: usize| {
            let mut all = pip_refs.borrow_mut();
            while all.len() <= i {
                all.push(ElementRef::default());
            }
            all[i].clone()
        };
        let keys = {
            let (props, go, pip_of) = (props.clone(), go.clone(), pip_of.clone());
            move |event: &Event| {
                let now = props.bind().get();
                match &*event.key.key {
                    "ArrowRight" | "ArrowDown" => go(now + 1),
                    "ArrowLeft" | "ArrowUp" => go(now.saturating_sub(1)),
                    "Home" => go(0),
                    "End" => go(usize::MAX),
                    _ => return,
                }
                event.prevent_default();
                earkeep_framework::reactive::flush();
                pip_of(props.bind().get()).focus();
            }
        };
        let shown = {
            let props = props.clone();
            move || {
                let first = first_shown(props.bind().get(), props.pages(), props.visible());
                (first..(first + props.visible()).min(props.pages())).collect::<Vec<_>>()
            }
        };
        let pip = {
            let (props, go, pip_of) = (props.clone(), go.clone(), pip_of.clone());
            move |i: usize| {
                let is_on = {
                    let props = props.clone();
                    move || props.bind().get() == i
                };
                let (checked, sized, tab, style) = (is_on.clone(), is_on.clone(), is_on, props.clone());
                let go = go.clone();
                template! {
                    <button
                        ref={pip_of(i)} label={format!("Page {}", i + 1)} checked={checked()} focusable={tab()}
                        style={if style.vertical() { PIP_V } else { PIP }} on:click={|_| go(i)}
                    >
                        <box style={[SMALL_DOT, if sized() { BIG_DOT } else { Style::NONE }]} />
                    </button>
                }
            }
        };
        let step = {
            let (props, go) = (props.clone(), go.clone());
            move |by: isize, name: &'static str, path: &'static str, vertical_path: &'static str| {
                let (props, go, shown, end) = (props.clone(), go.clone(), props.clone(), props.clone());
                template! {
                    {shown.buttons().then(|| {
                        let (props, go, end) = (props.clone(), go.clone(), end.clone());
                        template! {
                            <button
                                label={name} focusable={false} style={STEP}
                                disabled={if by < 0 { end.bind().get() == 0 } else { end.bind().get() + 1 >= end.pages() }}
                                on:click={|_| go(props.bind().get().saturating_add_signed(by))}
                            >
                                <icon path={if props.vertical() { vertical_path } else { path }} style={STEP_ICON} />
                            </button>
                        }
                    })}
                }
            }
        };
        template! {
            <box
                role="group" label={props.label()} on:keydown={|e| keys(e)}
                style={[PIPS, if props.vertical() { UPRIGHT } else { Style::NONE }, props.style()]}
            >
                {step.clone()(-1, "Previous page", "M15 6l-7 6 7 6z", "M6 15l6-7 6 7z")}
                {repeat(shown(), |i| *i, pip.clone())}
                {step.clone()(1, "Next page", "M9 6l7 6-7 6z", "M6 9l6 7 6-7z")}
            </box>
        }
    }
}
const PIPS: Style = css! { display: flex; align-items: center; align-self: flex-start; };
const UPRIGHT: Style = css! { flex-direction: column; };
/// PipsPager_themeresources: dots of 4 and 6, on buttons that are easier to hit than WinUI's 12.
const PIP: Style = css! {
    width: 16px; height: 24px; border-radius: $radius; cursor: default;
    &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -3px; }
};
const PIP_V: Style = css! {
    width: 24px; height: 16px; border-radius: $radius; cursor: default;
    &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -3px; }
};
const SMALL_DOT: Style = css! { width: 4px; height: 4px; border-radius: 2px; background: $strong-edge;
transition: width 167ms cubic-bezier(0, 0, 0, 1), height 167ms cubic-bezier(0, 0, 0, 1), border-radius 167ms cubic-bezier(0, 0, 0, 1); };
const BIG_DOT: Style = css! { width: 6px; height: 6px; border-radius: 3px; };
const STEP: Style = css! {
    width: 24px; height: 24px; border-radius: $radius; cursor: default;
    &:hover { background: $subtle-hover; } &:disabled { opacity: 0.3; }
};
const STEP_ICON: Style = css! { width: 8px; height: 8px; color: $text-2; };

#[derive(Props)]
pub struct TeachingTipProps {
    pub title: Str,
    pub open: Value<bool>,
    #[prop(default = "".into())]
    pub text: Str,
    #[prop(default)]
    pub icon: Option<Picture>,
    /// A button under the text.
    #[prop(default = "".into())]
    pub action: Str,
    #[prop(default)]
    pub on_action: Callback,
    /// What the tip points at.
    #[prop(default)]
    pub children: Children,
}

/// The bubble of a TeachingTip.
#[derive(Default)]
pub(crate) struct TipBubble;

#[view]
impl View for TipBubble {
    type Props = PopoverProps;
    fn render(&self, props: Props<PopoverProps>) -> Template {
        earkeep_framework_kit::sheet::popover(props, &crate::looks::TEACHING_TIP)
    }
}

/// TeachingTip: a flyout with a tail, a title and a text, that teaches about what it points at.
#[derive(Default)]
pub struct TeachingTip;

#[view]
impl View for TeachingTip {
    type Props = TeachingTipProps;
    fn render(&self, props: Props<TeachingTipProps>) -> Template {
        let content = {
            let props = props.clone();
            move || {
                let props = props.clone();
                Children::new(move || tip_content(&props))
            }
        };
        let trigger = {
            let props = props.clone();
            move || {
                let props = props.clone();
                Children::new(move || props.children().into_template())
            }
        };
        template! {
            <TipBubble label={props.title()} open={props.open()} trigger={trigger()} children={content()} />
        }
    }
}

fn tip_content(props: &Props<TeachingTipProps>) -> Template {
    let props = props.clone();
    template! {
        <box style={TIP}>
            {props.icon().map(|icon| template! { <icon src={icon.clone()} style={TIP_ICON} /> })}
            <box style={TIP_TEXTS}>
                <text role="heading" style={TIP_TITLE}>{props.title()}</text>
                {(!props.text().is_empty()).then(|| template! { <text style={TIP_BODY}>{props.text()}</text> })}
                {(!props.action().is_empty()).then(|| template! {
                    <box style={TIP_ACTIONS}>
                        <button style={STANDARD} on:click={|_| {
                            props.open().set(false);
                            props.on_action().call(());
                        }}>{props.action()}</button>
                    </box>
                })}
            </box>
            <button label="Close" style={TIP_CLOSE} on:click={|_| props.open().set(false)}>
                <icon path="M6 6l12 12M18 6L6 18" stroke={1.6} style={CLOSE_ICON} />
            </button>
        </box>
    }
}
const TIP: Style = css! { display: flex; align-items: flex-start; gap: 12px; };
const TIP_ICON: Style = css! { width: 20px; height: 20px; flex-shrink: 0; color: $accent; };
const TIP_TEXTS: Style = css! { display: flex; flex-direction: column; flex: 1; min-width: 0; };
const TIP_TITLE: Style = css! { font-family: $sans; font-size: $text-size; font-weight: 600; color: $ink; };
const TIP_BODY: Style = css! { font-family: $sans; font-size: $text-size; color: $ink; };
const TIP_ACTIONS: Style = css! { display: flex; margin-top: 12px; };
const TIP_CLOSE: Style = css! {
    width: 32px; height: 32px; margin: -6px -6px 0 0; flex-shrink: 0; border-radius: $radius; cursor: default;
    &:hover { background: $subtle-hover; }
    &:focus-visible { outline: 2px solid $focus-outer; outline-offset: -2px; }
};
const CLOSE_ICON: Style = css! { width: 14px; height: 14px; color: $ink; };

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials_are_of_the_first_and_last_word() {
        assert_eq!(initials("Ada Mary Lovelace"), "AL");
        assert_eq!(initials("cher"), "C");
        assert_eq!(initials(""), "");
    }

    #[test]
    fn the_dots_follow_the_page() {
        assert_eq!(first_shown(0, 10, 5), 0);
        assert_eq!(first_shown(5, 10, 5), 3);
        assert_eq!(first_shown(9, 10, 5), 5);
        assert_eq!(first_shown(1, 3, 5), 0);
    }
}
