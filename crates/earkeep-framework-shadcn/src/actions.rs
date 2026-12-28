//! Buttons, and what stays pressed.

use std::cell::RefCell;

use earkeep_framework::{prelude::*, style::Str};
use earkeep_framework_kit::{ButtonProps, ControlSize, Corners, IconButtonProps, Kind, MenuItem, looks::Surface};

use crate::{
    looks::{BUTTON, ICON_BUTTON, LINK, SECONDARY},
    macros::component,
    theme::token,
};

/// `size="xs"`, `sm`, the default and `lg`.
fn size(size: Option<ControlSize>) -> Style {
    match size {
        Some(ControlSize::ExtraSmall) => {
            css! { height: 24px; padding: 0 8px; gap: 4px; font-size: $text-small; }
        }
        Some(ControlSize::Small) => css! { height: 32px; padding: 0 12px; gap: 6px; },
        None | Some(ControlSize::Medium) => Style::NONE,
        Some(ControlSize::Large | ControlSize::ExtraLarge) => css! { height: 40px; padding: 0 24px; },
    }
}
fn square(size: Option<ControlSize>) -> Style {
    match size {
        Some(ControlSize::ExtraSmall) => css! { width: 24px; height: 24px; },
        Some(ControlSize::Small) => css! { width: 32px; height: 32px; },
        None | Some(ControlSize::Medium) => Style::NONE,
        Some(ControlSize::Large | ControlSize::ExtraLarge) => css! { width: 40px; height: 40px; },
    }
}
/// `rounded-full`
fn corners(corners: Option<Corners>) -> Style {
    match corners {
        Some(Corners::Round) => css! { border-radius: 20px; },
        Some(Corners::Square) => css! { border-radius: 0px; },
        None => Style::NONE,
    }
}

fn button(props: Props<ButtonProps>, look: fn(Kind) -> &'static Surface) -> Template {
    template! {
        <button
            style={[BUTTON.base.clone(), look(props.kind()).base.clone(), size(props.size()), corners(props.corners()), props.style()]}
            label={props.label()} disabled={props.disabled()} shortcut={props.shortcut()} on:click={|_| props.on_click().call(())}
        >
            {props.icon().map(|icon| template! { <icon src={icon.clone()} style={look(props.kind()).icon.clone()} /> })}
            {props.children()}
        </button>
    }
}

component! {
    /// A button: `<Button kind={Kind::Primary} on:click={vm.save}>"Save"</Button>`.
    Button(ButtonProps) => |props| button(props, |kind| &BUTTON.kinds[Kind::ALL.iter().position(|k| *k == kind).unwrap_or(1)]);
    /// `variant="secondary"`: a grey one, for what is beside the main thing. It ignores `kind`.
    SecondaryButton(ButtonProps) => |props| button(props, |_| &SECONDARY);
    /// `variant="link"`: text that is underlined under the pointer. It ignores `kind`.
    LinkButton(ButtonProps) => |props| button(props, |_| &LINK);
    /// `size="icon"`: a button with only an icon.
    IconButton(IconButtonProps) => |props| template! {
        <button
            style={[
                ICON_BUTTON.base.clone(), if props.chosen() { ICON_BUTTON.on.clone() } else { Style::NONE },
                square(props.size()), corners(props.corners()), props.style(),
            ]}
            label={props.label()} disabled={props.disabled()} shortcut={props.shortcut()} on:click={|_| props.on_click().call(())}
        >
            <icon src={props.icon()} style={ICON_BUTTON.icon.clone()} />
        </button>
    };
}

#[derive(Props)]
pub struct ButtonGroupProps {
    /// What the buttons have in common, for screen readers.
    pub label: Str,
    pub actions: Vec<MenuItem>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// ButtonGroup: outlined buttons that share their edges.
#[derive(Default)]
pub struct ButtonGroup;
#[view]
impl View for ButtonGroup {
    type Props = ButtonGroupProps;
    fn render(&self, props: Props<ButtonGroupProps>) -> Template {
        let actions = {
            let props = props.clone();
            move || props.actions().into_iter().enumerate().collect::<Vec<_>>()
        };
        template! {
            <box role="group" label={props.label()} style={[JOINED, props.style()]}>
                {repeat(actions(), |a| (a.0, a.1.label.clone(), a.1.is_disabled), |(i, item)| {
                    let action = item.action.clone();
                    template! {
                        <button
                            style={[PART, if i > 0 { NEXT } else { Style::NONE }]} label={item.label.clone()} disabled={item.is_disabled}
                            on:click={|_| action.call(())}
                        >
                            {item.icon.clone().map(|icon| template! { <icon src={icon.clone()} style={ICON} /> })}
                            <text style={PART_TEXT}>{item.label.clone()}</text>
                        </button>
                    }
                })}
            </box>
        }
    }
}
const JOINED: Style = css! {
    display: flex; align-self: flex-start; height: $control-height; border: 1px solid $input; border-radius: $radius; background: $field;
    box-shadow: 0 1px 2px $shadow-low; overflow: hidden;
};
const PART: Style = css! {
    gap: 8px; padding: 0 16px; cursor: default; transition: background 150ms ease; &:hover { background: $field-hover; }
    &:disabled { opacity: 0.5; } &:focus-visible { outline: 3px solid $focus-ring; outline-offset: -3px; }
};
const NEXT: Style = css! { border-left: 1px solid $input; };
const PART_TEXT: Style =
    css! { font-family: $sans; font-size: $text-size; font-weight: 500; color: $ink; white-space: nowrap; };
const ICON: Style = css! { width: 16px; height: 16px; flex-shrink: 0; color: $ink; };

#[derive(Props)]
pub struct ToggleProps {
    /// It is shown, unless there is an icon.
    pub label: Str,
    pub bind: Value<bool>,
    #[prop(default)]
    pub icon: Option<Picture>,
    /// `variant="outline"`
    #[prop(default)]
    pub outlined: bool,
    #[prop(default)]
    pub size: Option<ControlSize>,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// Toggle: a button that stays pressed.
#[derive(Default)]
pub struct Toggle;
#[view]
impl View for Toggle {
    type Props = ToggleProps;
    fn render(&self, props: Props<ToggleProps>) -> Template {
        template! {
            <button
                role="switch" checked={props.bind().get()} label={props.label()} disabled={props.disabled()}
                style={[
                    TOGGLE, if props.outlined() { OUTLINED } else { Style::NONE }, if props.bind().get() { ON } else { Style::NONE },
                    size(props.size()), props.style(),
                ]}
                on:click={|_| props.bind().update(|on| *on = !*on)}
            >
                {match props.icon() {
                    Some(icon) => template! { <icon src={icon.clone()} style={ICON} /> },
                    None => template! { <text style={PART_TEXT}>{props.label()}</text> },
                }}
            </button>
        }
    }
}
const TOGGLE: Style = css! {
    gap: 8px; min-width: 36px; height: $control-height; padding: 0 9px; border: 1px solid transparent; border-radius: $radius; cursor: default;
    transition: background 150ms ease; &:hover { background: $muted; } &:disabled { opacity: 0.5; }
    &:focus-visible { border-color: $ring; outline: 3px solid $focus-ring; outline-offset: 0px; }
};
const OUTLINED: Style = css! { border-color: $input; background: $field; box-shadow: 0 1px 2px $shadow-low; };
const ON: Style = css! { background: $hover; };

#[derive(Props)]
pub struct ToggleGroupProps {
    pub label: Str,
    pub options: Vec<String>,
    /// One for each option, shown in its place.
    #[prop(default)]
    pub icons: Vec<Picture>,
    /// Those that are on, in order.
    pub bind: Value<Vec<usize>>,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// ToggleGroup with `type="multiple"`: any number of them can be on. For one of several, use
/// [`Segmented`](crate::Segmented).
#[derive(Default)]
pub struct ToggleGroup;
#[view]
impl View for ToggleGroup {
    type Props = ToggleGroupProps;
    fn render(&self, props: Props<ToggleGroupProps>) -> Template {
        let refs: Rc<RefCell<Vec<ElementRef>>> = Rc::default();
        let part = move |i: usize| {
            let mut all = refs.borrow_mut();
            while all.len() <= i {
                all.push(ElementRef::default());
            }
            all[i].clone()
        };
        let options = {
            let props = props.clone();
            move || props.options().into_iter().enumerate().collect::<Vec<_>>()
        };
        template! {
            <box role="group" label={props.label()} style={[JOINED, props.style()]}>
                {repeat(options(), |o| o.clone(), |(i, option)| {
                    let (keys, part) = (props.clone(), part.clone());
                    let own = part(i);
                    template! {
                        <button
                            ref={own} role="switch" checked={props.bind().with(|on| on.contains(&i))} label={option.clone()}
                            disabled={props.disabled()}
                            style={[
                                PART, if i > 0 { NEXT } else { Style::NONE },
                                if props.bind().with(|on| on.contains(&i)) { ON } else { Style::NONE },
                            ]}
                            on:click={|_| props.bind().update(|on| match on.iter().position(|o| *o == i) {
                                Some(at) => { on.remove(at); }
                                None => { on.push(i); on.sort_unstable(); }
                            })}
                            on:keydown={|e| {
                                let count = keys.options().len();
                                let to = match &*e.key.key {
                                    "ArrowRight" => (i + 1) % count,
                                    "ArrowLeft" => (i + count - 1) % count,
                                    _ => return,
                                };
                                e.prevent_default();
                                part(to).focus();
                            }}
                        >
                            {match props.icons().get(i).cloned() {
                                Some(icon) => template! { <icon src={icon.clone()} style={ICON} /> },
                                None => template! { <text style={PART_TEXT}>{option.clone()}</text> },
                            }}
                        </button>
                    }
                })}
            </box>
        }
    }
}
