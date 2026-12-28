//! What shows things: people, lines, keys, placeholders and what opens in place.

use earkeep_framework::{
    prelude::*,
    scene::Rect,
    style::{Color, Str},
    tree::Draw,
};
use earkeep_framework_kit::{BadgeProps, ControlSize};

use crate::{
    looks::{LABEL, MUTED_TEXT, TEXT},
    macros::component,
    theme::token,
};

#[derive(Props)]
pub struct AvatarProps {
    /// Whose it is. The initials stand in for a picture.
    pub name: Str,
    #[prop(default)]
    pub picture: Option<Picture>,
    /// 24, 32 or 40.
    #[prop(default)]
    pub size: Option<ControlSize>,
    /// AvatarBadge: a dot at the corner, and what it means, such as "Online".
    #[prop(default = "".into())]
    pub badge: Str,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// The first letters of the first and the last word.
fn initials(name: &str) -> String {
    let mut words = name.split_whitespace();
    let first = words.next().and_then(|w| w.chars().next());
    let last = words.next_back().and_then(|w| w.chars().next());
    first.into_iter().chain(last).flat_map(char::to_uppercase).collect()
}

/// Avatar: a round picture of a person, or their initials.
#[derive(Default)]
pub struct Avatar;
#[view]
impl View for Avatar {
    type Props = AvatarProps;
    fn render(&self, props: Props<AvatarProps>) -> Template {
        let sized = |size: Option<ControlSize>| match size {
            Some(ControlSize::ExtraSmall | ControlSize::Small) => {
                css! { width: 24px; height: 24px; border-radius: 12px; }
            }
            None | Some(ControlSize::Medium) => css! { width: 32px; height: 32px; border-radius: 16px; },
            Some(_) => css! { width: 40px; height: 40px; border-radius: 20px; },
        };
        let small = |size: Option<ControlSize>| match size {
            Some(ControlSize::ExtraSmall | ControlSize::Small) => css! { font-size: 10px; },
            _ => Style::NONE,
        };
        template! {
            <box style={[PERSON, props.style()]}>
                <box role="img" label={props.name()} style={[FACE, sized(props.size())]}>
                    {match props.picture() {
                        Some(picture) => template! { <icon src={picture.clone()} style={sized(props.size())} /> },
                        None => template! { <text decorative style={[MUTED_TEXT, small(props.size())]}>{initials(&props.name())}</text> },
                    }}
                </box>
                {(!props.badge().is_empty()).then(|| template! { <box role="status" label={props.badge()} style={DOT} /> })}
            </box>
        }
    }
}
const PERSON: Style = css! { display: flex; position: relative; align-self: center; flex-shrink: 0; };
const FACE: Style =
    css! { display: flex; align-items: center; justify-content: center; overflow: hidden; background: $muted; };
const DOT: Style = css! {
    position: absolute; right: 0; bottom: 0; width: 10px; height: 10px; border-radius: 5px; background: $accent; box-shadow: 0 0 0 2px $paper;
};

#[derive(Props)]
pub struct AvatarGroupProps {
    pub label: Str,
    pub names: Vec<String>,
    /// How many are shown before the rest is a number.
    #[prop(default = 3)]
    pub max: usize,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// AvatarGroup: several people, one over the other, and how many more there are.
#[derive(Default)]
pub struct AvatarGroup;
#[view]
impl View for AvatarGroup {
    type Props = AvatarGroupProps;
    fn render(&self, props: Props<AvatarGroupProps>) -> Template {
        let shown = {
            let props = props.clone();
            move || props.names().into_iter().take(props.max()).enumerate().collect::<Vec<_>>()
        };
        template! {
            <box role="group" label={props.label()} style={[GROUP, props.style()]}>
                {repeat(shown(), |n| n.clone(), |(i, name)| template! {
                    <Avatar name={name.clone()} style={if i > 0 { OVER } else { RINGED }} />
                })}
                {props.names().len().checked_sub(props.max()).filter(|more| *more > 0).map(|more| template! {
                    <box style={[FACE, MORE, OVER]}><text style={MUTED_TEXT}>{format!("+{more}")}</text></box>
                })}
            </box>
        }
    }
}
const GROUP: Style = css! { display: flex; align-self: flex-start; };
const RINGED: Style = css! { border-radius: 16px; box-shadow: 0 0 0 2px $paper; };
const OVER: Style = css! { margin-left: -8px; border-radius: 16px; box-shadow: 0 0 0 2px $paper; };
const MORE: Style = css! { width: 32px; height: 32px; };

component! {
    /// Badge with `variant="outline"`. It ignores `tone`.
    OutlineBadge(BadgeProps) => |props| template! { <text style={[OUTLINE, props.style()]}>{props.text()}</text> };
}
const OUTLINE: Style = css! {
    display: block; align-self: center; padding: 2px 8px; border: 1px solid $border; border-radius: 11px; font-family: $sans;
    font-size: $text-small; line-height: 16px; font-weight: 500; color: $ink; white-space: nowrap;
};

#[derive(Props)]
pub struct CardHeaderProps {
    pub title: Str,
    #[prop(default = "".into())]
    pub detail: Str,
    #[prop(default = Style::NONE)]
    pub style: Style,
    /// CardAction: at the end, such as a button.
    #[prop(default)]
    pub children: Children,
}

/// CardHeader, with CardTitle, CardDescription and CardAction.
#[derive(Default)]
pub struct CardHeader;
#[view]
impl View for CardHeader {
    type Props = CardHeaderProps;
    fn render(&self, props: Props<CardHeaderProps>) -> Template {
        template! {
            <box style={[HEADER, props.style()]}>
                <box style={HEADER_TEXTS}>
                    <text role="heading" style={CARD_TITLE}>{props.title()}</text>
                    {(!props.detail().is_empty()).then(|| template! { <text style={MUTED_TEXT}>{props.detail()}</text> })}
                </box>
                {props.children()}
            </box>
        }
    }
}
const HEADER: Style = css! { display: flex; align-items: flex-start; gap: 8px; };
const HEADER_TEXTS: Style = css! { display: flex; flex-direction: column; flex: 1; gap: 8px; min-width: 0; };
const CARD_TITLE: Style =
    css! { font-family: $sans; font-size: 16px; line-height: 16px; font-weight: 600; color: $ink; };

#[derive(Props)]
pub struct SeparatorProps {
    /// Upright, between things in a row.
    #[prop(default)]
    pub vertical: bool,
    /// FieldSeparator: a word in the middle of the line.
    #[prop(default = "".into())]
    pub text: Str,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// Separator: a line between things.
#[derive(Default)]
pub struct Separator;
#[view]
impl View for Separator {
    type Props = SeparatorProps;
    fn render(&self, props: Props<SeparatorProps>) -> Template {
        template! {
            {if props.text().is_empty() {
                template! { <box style={[if props.vertical() { UPRIGHT } else { ACROSS }, props.style()]} /> }
            } else {
                template! {
                    <box style={[WITH_TEXT, props.style()]}>
                        <box style={HALF} /><text style={MUTED_TEXT}>{props.text()}</text><box style={HALF} />
                    </box>
                }
            }}
        }
    }
}
const ACROSS: Style = css! { flex-shrink: 0; height: 1px; background: $border; };
const UPRIGHT: Style = css! { flex-shrink: 0; width: 1px; align-self: stretch; background: $border; };
const WITH_TEXT: Style = css! { display: flex; align-items: center; gap: 8px; };
const HALF: Style = css! { flex: 1; height: 1px; background: $border; };

#[derive(Props)]
pub struct SkeletonProps {
    /// Its size and its corners.
    pub style: Style,
}

/// Skeleton: the place of something that is still loading. It fades in and out every two seconds.
#[derive(Default)]
pub struct Skeleton;
#[view]
impl View for Skeleton {
    type Props = SkeletonProps;
    fn render(&self, props: Props<SkeletonProps>) -> Template {
        template! {
            <box style={[SKELETON, props.style()]}>
                <canvas style={PULSE} draw={Draw::new(|p| {
                    let part = (p.animate() / 2.0).fract() as f32;
                    // From all of it to half and back.
                    let seen = 0.75 + 0.25 * (part * std::f32::consts::TAU).cos();
                    let ((w, h), color) = (p.size(), p.foreground());
                    p.rect(Rect::new(0.0, 0.0, w, h), Color { a: (f32::from(color.a) * seen) as u8, ..color }, 0.0);
                })} />
            </box>
        }
    }
}
const SKELETON: Style = css! { flex-shrink: 0; border-radius: $radius; overflow: hidden; };
const PULSE: Style = css! { width: 100%; height: 100%; color: $hover; };

#[derive(Props)]
pub struct KbdProps {
    /// KbdGroup: each key by itself, such as `["Ctrl", "K"]`.
    pub keys: Vec<String>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// Kbd: keys to press.
#[derive(Default)]
pub struct Kbd;
#[view]
impl View for Kbd {
    type Props = KbdProps;
    fn render(&self, props: Props<KbdProps>) -> Template {
        template! {
            <box style={[KEYS, props.style()]}>
                {repeat(props.keys().into_iter().enumerate().collect::<Vec<_>>(), |k| k.clone(), |(_, key)| template! {
                    <box style={KEY}><text style={KEY_TEXT}>{key.clone()}</text></box>
                })}
            </box>
        }
    }
}
const KEYS: Style = css! { display: flex; align-self: center; gap: 4px; };
const KEY: Style = css! {
    display: flex; align-items: center; justify-content: center; min-width: 20px; height: 20px; padding: 0 4px; border-radius: $radius-small;
    background: $muted;
};
const KEY_TEXT: Style = css! { font-family: $sans; font-size: $text-small; font-weight: 500; color: $text-2; };

#[derive(Props)]
pub struct EmptyProps {
    #[prop(default)]
    pub icon: Option<Picture>,
    pub title: Str,
    #[prop(default = "".into())]
    pub detail: Str,
    #[prop(default = Style::NONE)]
    pub style: Style,
    /// EmptyContent: what one can do about it.
    #[prop(default)]
    pub children: Children,
}

/// Empty: says that there is nothing here yet, and what to do.
#[derive(Default)]
pub struct Empty;
#[view]
impl View for Empty {
    type Props = EmptyProps;
    fn render(&self, props: Props<EmptyProps>) -> Template {
        template! {
            <box style={[EMPTY, props.style()]}>
                {props.icon().map(|icon| template! { <box style={MEDIA}><icon src={icon.clone()} style={MEDIA_ICON} /></box> })}
                <text role="heading" style={EMPTY_TITLE}>{props.title()}</text>
                {(!props.detail().is_empty()).then(|| template! { <text style={[MUTED_TEXT, CENTERED]}>{props.detail()}</text> })}
                <box style={EMPTY_ACTIONS}>{props.children()}</box>
            </box>
        }
    }
}
const EMPTY: Style = css! {
    display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 8px; padding: 24px; border-radius: $radius-panel;
};
const MEDIA: Style = css! {
    display: flex; align-items: center; justify-content: center; width: 40px; height: 40px; margin-bottom: 8px; border-radius: $radius-panel;
    background: $muted;
};
const MEDIA_ICON: Style = css! { width: 24px; height: 24px; color: $ink; };
const EMPTY_TITLE: Style =
    css! { font-family: $sans; font-size: $text-large; line-height: 28px; font-weight: 500; color: $ink; };
const CENTERED: Style = css! { max-width: 384px; text-align: center; };
const EMPTY_ACTIONS: Style = css! { display: flex; gap: 8px; margin-top: 16px; };

#[derive(Props)]
pub struct AccordionProps {
    /// A heading for each, and what it opens.
    pub items: Vec<(String, Children)>,
    /// Those that are open.
    #[prop(default)]
    pub open: Value<Vec<usize>>,
    /// `type="multiple"`: opening one leaves the others open.
    #[prop(default)]
    pub multiple: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// Accordion: headings that open to show what is under them. With one item it is a Collapsible.
#[derive(Default)]
pub struct Accordion;
#[view]
impl View for Accordion {
    type Props = AccordionProps;
    fn render(&self, props: Props<AccordionProps>) -> Template {
        let flip = {
            let props = props.clone();
            move |i: usize| {
                props.open().update(|open| match open.iter().position(|o| *o == i) {
                    Some(at) => {
                        open.remove(at);
                    }
                    None => {
                        if !props.multiple() {
                            open.clear();
                        }
                        open.push(i);
                    }
                });
            }
        };
        let count = props.items().len();
        template! {
            <box style={[ACCORDION, props.style()]}>
                {repeat(0..count, |i| *i, |i| {
                    let flip = flip.clone();
                    let title = {
                        let props = props.clone();
                        move || props.items().get(i).map(|item| item.0.clone()).unwrap_or_default()
                    };
                    let shown = title.clone();
                    template! {
                        <box style={[ITEM, if i + 1 < count { RULED } else { Style::NONE }]}>
                            <button
                                label={title()} expanded={props.open().with(|open| open.contains(&i))} style={HEAD}
                                on:click={|_| flip(i)}
                            >
                                <text style={[LABEL, HEAD_TEXT]}>{shown()}</text>
                                <icon
                                    path="M6 9l6 6 6-6" stroke={2.0}
                                    style={[CHEVRON, if props.open().with(|open| open.contains(&i)) { TURNED } else { Style::NONE }]}
                                />
                            </button>
                            {props.open().with(|open| open.contains(&i)).then(|| template! {
                                <box style={[TEXT, BODY]}>{props.items().get(i).map(|item| item.1.clone())}</box>
                            })}
                        </box>
                    }
                })}
            </box>
        }
    }
}
const ACCORDION: Style = css! { display: flex; flex-direction: column; };
const ITEM: Style = css! { display: flex; flex-direction: column; };
const RULED: Style = css! { border-bottom: 1px solid $border; };
const HEAD: Style = css! {
    justify-content: space-between; gap: 16px; padding: 16px 0; border-radius: $radius; cursor: default;
    &:focus-visible { outline: 3px solid $focus-ring; outline-offset: -2px; }
};
const HEAD_TEXT: Style = css! { flex: 1; text-align: left; };
const CHEVRON: Style =
    css! { width: 16px; height: 16px; flex-shrink: 0; color: $text-2; transition: transform 200ms ease; };
const TURNED: Style = css! { transform: rotate(180deg); };
// Wider than the heading by what a focus ring takes, which would be cut off.
const BODY: Style = css! { display: flex; flex-direction: column; gap: 8px; margin: 0 -4px; padding: 0 4px 16px; flex-shrink: 0; overflow: hidden; transition: height 200ms ease-out, padding 200ms ease-out, margin 200ms ease-out, opacity 200ms ease-out; @starting { height: 0; padding-top: 0; padding-bottom: 0; opacity: 0; } @leaving { height: 0; padding-top: 0; padding-bottom: 0; opacity: 0; } };
