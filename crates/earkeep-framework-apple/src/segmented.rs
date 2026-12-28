//! Segmented controls: one of several with glass while held, several of several, and buttons
//! that belong together.

use std::cell::RefCell;

use earkeep_framework::{prelude::*, reactive, style::Str};
use earkeep_framework_kit::{ChoiceProps, MenuItem};

use crate::theme::token;

use crate::looks;

pub struct SegmentedLook {
    pub group: Style,
    /// Added to the group of large ones.
    pub large: Style,
    pub item: Style,
    /// Of one that is on where there is no pill: several can be.
    pub item_on: Style,
    /// What slides to the chosen one.
    pub pill: Style,
    /// Added to the pill while the pointer holds the chosen one.
    pub item_held: Style,
    pub text: Style,
    pub text_on: Style,
    pub icon: Style,
    pub icon_on: Style,
}

fn when(on: bool, style: &Style) -> Style {
    if on { style.clone() } else { Style::NONE }
}

fn refs_at(refs: &Rc<RefCell<Vec<ElementRef>>>, i: usize) -> ElementRef {
    let mut all = refs.borrow_mut();
    while all.len() <= i {
        all.push(ElementRef::default());
    }
    all[i].clone()
}

/// One of a few, side by side. Tab goes to the chosen one, the arrow keys choose another.
#[derive(Default)]
pub struct Segmented;

#[view]
impl View for Segmented {
    type Props = ChoiceProps;
    fn render(&self, props: Props<ChoiceProps>) -> Template {
        let look = &looks::SEGMENTED;
        let refs: Rc<RefCell<Vec<ElementRef>>> = Rc::default();
        let is_held = Value::new(false);
        let choose = {
            let (props, refs) = (props.clone(), refs.clone());
            move |i: usize| {
                props.bind().set(i);
                props.on_change().call(i);
                // Only the chosen one takes the focus, and it has to know that it is.
                reactive::flush();
                refs_at(&refs, i).focus();
            }
        };
        let keys = {
            let (props, choose) = (props.clone(), choose.clone());
            move |event: &Event| {
                let count = props.options().len();
                if count == 0 || props.disabled() {
                    return;
                }
                let now = props.bind().get();
                let to = match &*event.key.key {
                    "ArrowRight" | "ArrowDown" => (now + 1) % count,
                    "ArrowLeft" | "ArrowUp" => (now + count - 1) % count,
                    "Home" => 0,
                    "End" => count - 1,
                    _ => return,
                };
                event.prevent_default();
                choose(to);
            }
        };
        let options = {
            let props = props.clone();
            move || props.options().into_iter().enumerate().collect::<Vec<_>>()
        };
        let segment = {
            let (props, refs, is_held, choose) = (props.clone(), refs.clone(), is_held.clone(), choose.clone());
            move |(i, text): (usize, String)| {
                let is_on = {
                    let props = props.clone();
                    move || props.bind().get() == i
                };
                let on_label = is_on.clone();
                let tone = {
                    let (is_on, is_held) = (is_on.clone(), is_held.clone());
                    move || when(is_on() && !is_held.get(), &look.text_on)
                };
                let rest = {
                    let (is_on, is_held) = (is_on.clone(), is_held.clone());
                    move || when(is_on() && !is_held.get(), &look.item_on)
                };
                let (down, up, out) = (is_held.clone(), is_held.clone(), is_held.clone());
                let (choose, label) = (choose.clone(), text.clone());
                let glyph = props.icons().get(i).cloned().map(|icon| {
                    let is_on = is_on.clone();
                    let held = is_held.clone();
                    move || {
                        let on = when(is_on() && !held.get(), &look.icon_on);
                        template! { <icon src={icon.clone()} style={[look.icon.clone(), on.clone()]} /> }
                    }
                });
                template! {
                    <button
                        ref={refs_at(&refs, i)} role="radio" checked={is_on()} focusable={on_label()}
                        disabled={props.disabled()} label={label.clone()}
                        style={[look.item.clone(), rest()]}
                        on:click={|_| choose(i)} on:pointerdown={|_| down.set(true)} on:pointerup={|_| up.set(false)}
                        on:pointerleave={|_| out.set(false)}
                    >
                        {glyph.clone().map(|glyph| glyph())}
                        <text style={[look.text.clone(), tone()]}>{text.clone()}</text>
                    </button>
                }
            }
        };
        let pill = {
            let (props, is_held) = (props.clone(), is_held.clone());
            move || {
                let count = props.options().len().max(1) as f32;
                // Its own width for each place it moves over. While held it grows.
                let across = props.bind().get() as f32 * 100.0;
                let (held, grown) = if is_held.get() { (look.item_held.clone(), 1.12) } else { (Style::NONE, 1.0) };
                css! { width: {100.0 / count}%; transform: translate({across}%, 0px) scale({grown}); }.then(&held)
            }
        };
        template! {
            <box role="radiogroup" label={props.label()} style={[look.group.clone(), props.style()]} on:keydown={|e| keys(e)}>
                <box style={[look.pill.clone(), pill()]} />
                {repeat(options(), |o| o.clone(), segment.clone())}
            </box>
        }
    }
}

#[derive(Props)]
pub struct SegmentedManyProps {
    pub label: Str,
    pub options: Vec<String>,
    /// Which of the options are on.
    pub bind: Value<Vec<usize>>,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// A segmented control where several can be on, as for bold, italic and underline.
#[derive(Default)]
pub struct SegmentedMany;

fn many_segment(props: Props<SegmentedManyProps>, i: usize, text: String) -> Template {
    let look = &looks::SEGMENTED;
    let is_on = {
        let props = props.clone();
        move || props.bind().with(|all| all.contains(&i))
    };
    let (style_on, text_on) = (is_on.clone(), is_on.clone());
    let toggle = {
        let props = props.clone();
        move || {
            props.bind().update(|all| match all.iter().position(|n| *n == i) {
                Some(at) => drop(all.remove(at)),
                None => all.push(i),
            })
        }
    };
    let label = text.clone();
    template! {
        <button
            role="checkbox" checked={is_on()} disabled={props.disabled()} label={label.clone()}
            style={[look.item.clone(), when(style_on(), &look.item_on)]} on:click={|_| toggle()}
        >
            <text style={[look.text.clone(), when(text_on(), &look.text_on)]}>{text.clone()}</text>
        </button>
    }
}

#[view]
impl View for SegmentedMany {
    type Props = SegmentedManyProps;
    fn render(&self, props: Props<SegmentedManyProps>) -> Template {
        let options = {
            let props = props.clone();
            move || props.options().into_iter().enumerate().collect::<Vec<_>>()
        };
        let segment = {
            let props = props.clone();
            move |(i, text): (usize, String)| many_segment(props.clone(), i, text)
        };
        template! {
            <box role="group" label={props.label()} style={[looks::SEGMENTED.group.clone(), props.style()]}>
                {repeat(options(), |o| o.clone(), segment.clone())}
            </box>
        }
    }
}

#[derive(Props)]
pub struct ControlGroupProps {
    pub label: Str,
    /// Each with its action; an icon takes the place of the text.
    pub items: Vec<MenuItem>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// Buttons that belong together and keep no state, such as reply, reply all and forward.
#[derive(Default)]
pub struct ControlGroup;

fn momentary(item: MenuItem) -> Template {
    let look = &looks::SEGMENTED;
    let (action, icon, text) = (item.action.clone(), item.icon.clone(), item.label.clone());
    let label = item.label.clone();
    template! {
        <button
            label={label.clone()} disabled={item.is_disabled} style={[look.item.clone(), MOMENTARY]}
            on:click={|_| action.call(())}
        >
            {match icon.clone() {
                Some(icon) => template! { <icon src={icon.clone()} style={looks::SEGMENTED.icon.clone()} /> },
                None => template! { <text style={looks::SEGMENTED.text.clone()}>{text.clone()}</text> },
            }}
        </button>
    }
}
const MOMENTARY: Style = css! { &:active { background: $control-press; transform: scale(1.06); } };

#[view]
impl View for ControlGroup {
    type Props = ControlGroupProps;
    fn render(&self, props: Props<ControlGroupProps>) -> Template {
        let items = {
            let props = props.clone();
            move || props.items().into_iter().enumerate().collect::<Vec<_>>()
        };
        template! {
            <box role="group" label={props.label()} style={[looks::SEGMENTED.group.clone(), props.style()]}>
                {repeat(items(), |i| (i.0, i.1.label.clone()), |(_, item)| momentary(item))}
            </box>
        }
    }
}
