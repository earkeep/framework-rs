//! The main places of an app, as the navigation rail, the bar and the drawer show them, and badges
//! on what they are about.

use std::{cell::RefCell, rc::Rc};

use earkeep_framework::{prelude::*, reactive, scene::Point};
use earkeep_framework_kit::{NavigationProps, Place};

use crate::{macros::component, ripple::Ripple, theme::token};

const RAIL: Style = css! {
    display: flex; flex-direction: column; flex-shrink: 0; align-items: center; gap: 4px; width: 96px; padding: 44px 0 20px 0;
    background: $surface;
};
const BAR: Style =
    css! { display: flex; flex-shrink: 0; align-items: center; height: 64px; background: $surface-container; };
const LIST: Style =
    css! { display: flex; flex-direction: column; flex-shrink: 0; padding: 12px; background: $surface-low; };

const FOCUS: Style = css! { display: flex; align-items: center; justify-content: center; &:focus-visible { outline: 3px solid $secondary; outline-offset: -3px; } };
const RAIL_ITEM: Style = css! { flex-direction: column; flex-shrink: 0; gap: 4px; width: 80px; min-height: 64px; border-radius: $radius-medium; };
const BAR_ITEM: Style =
    css! { flex: 1; flex-direction: column; gap: 4px; height: 64px; border-radius: $radius-medium; };
/// Across the bar, the icon and the label side by side in one indicator.
const WIDE_ITEM: Style = css! { flex: 1; height: 64px; border-radius: $radius-medium; };
const LIST_ITEM: Style = css! {
    position: relative; overflow: hidden; flex-shrink: 0; justify-content: flex-start; gap: 12px; height: 56px;
    padding: 0 24px 0 16px; border-radius: 28px; &:hover { background: $state-hover; }
};
const LIST_ON: Style = css! { background: $secondary-container; &:hover { background: $secondary-container-hover; } };

const PILL: Style = css! {
    display: flex; align-items: center; justify-content: center; position: relative; width: 56px; height: 32px;
};
const WIDE_PILL: Style = css! { width: auto; height: 40px; gap: 4px; padding: 0 16px; };
/// The indicator grows from the middle when its place is chosen.
const BEHIND: Style = css! {
    position: absolute; left: 0; top: 0; width: 100%; height: 100%; overflow: hidden; border-radius: 20px;
    transition: background 150ms ease; &:hover { background: $state-hover; }
};
const BEHIND_ON: Style = css! { background: $secondary-container; &:hover { background: $secondary-container-hover; } };

const ICON: Style = css! { position: relative; width: 24px; height: 24px; flex-shrink: 0; color: $text-2; };
const ICON_ON: Style = css! { color: $on-secondary-container; };
const LABEL: Style = css! { position: relative; font-family: $sans; font-size: $text-small; line-height: 16px; font-weight: 500; letter-spacing: 0.5px; color: $text-2; white-space: nowrap; };
const LABEL_ON: Style = css! { color: $secondary; font-weight: 700; };
const WIDE_LABEL_ON: Style = css! { color: $on-secondary-container; };
const LIST_LABEL: Style = css! { font-family: $sans; font-size: $text-size; font-weight: 500; letter-spacing: 0.1px; color: $text-2; white-space: nowrap; };
const LIST_LABEL_ON: Style = css! { color: $on-secondary-container; font-weight: 700; };
const AT_END: Style = css! { margin-left: auto; };

const BADGE: Style = css! {
    position: absolute; display: flex; align-items: center; justify-content: center; top: -2px; left: 32px;
    min-width: 16px; height: 16px; padding: 0 4px; border-radius: 8px; background: $danger;
};
const BADGE_TEXT: Style = css! { font-family: $sans; font-size: 11px; line-height: 16px; font-weight: 500; color: $on-danger; white-space: nowrap; };
const DOT: Style = css! { position: absolute; top: 4px; left: 36px; width: 6px; height: 6px; border-radius: 3px; background: $danger; };

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Rail,
    Bar,
    Wide,
    List,
}

#[derive(Clone, Default)]
struct Refs(Rc<RefCell<Vec<ElementRef>>>);
impl Refs {
    fn get(&self, i: usize) -> ElementRef {
        let mut all = self.0.borrow_mut();
        if all.len() <= i {
            all.resize_with(i + 1, ElementRef::default);
        }
        all[i].clone()
    }
}

/// Over 999 it says `999+`.
fn counted(n: usize) -> String {
    if n > 999 { "999+".to_owned() } else { n.to_string() }
}

/// The badge at the end of the top of an icon: a number, or a dot for none.
fn badge(count: Option<usize>, at: Style) -> Template {
    match count {
        Some(0) => template! { <box style={[DOT, at.clone()]} /> },
        Some(n) => template! { <box style={[BADGE, at.clone()]}><text style={BADGE_TEXT}>{counted(n)}</text></box> },
        None => template! {},
    }
}

fn places(props: Props<NavigationProps>, shape: Shape) -> Template {
    let refs = Refs::default();
    let choose = {
        let props = props.clone();
        move |i: usize| {
            props.bind().set(i);
            props.on_change().call(i);
        }
    };
    let keys = {
        let (props, refs, choose) = (props.clone(), refs.clone(), choose.clone());
        move |event: &Event| {
            let (now, count) = (props.bind().get(), props.places().len());
            let to = match &*event.key.key {
                "ArrowDown" | "ArrowRight" => (now + 1) % count,
                "ArrowUp" | "ArrowLeft" => (now + count - 1) % count,
                "Home" => 0,
                "End" => count - 1,
                _ => return,
            };
            event.prevent_default();
            choose(to);
            // Only the chosen one takes the focus, and it has to know that it is.
            reactive::flush();
            refs.get(to).focus();
        }
    };
    let all = {
        let props = props.clone();
        move || props.places().into_iter().enumerate().collect::<Vec<_>>()
    };
    let line = {
        let (props, refs) = (props.clone(), refs.clone());
        move |(i, to): (usize, Place)| place(&props, refs.get(i), i, to, shape, Rc::new(choose.clone()))
    };
    let group = match shape {
        Shape::Rail => RAIL,
        Shape::Bar | Shape::Wide => BAR,
        Shape::List => LIST,
    };
    template! {
        <box role="navigation" label={props.label()} style={[group.clone(), props.style()]} on:keydown={|e| keys(e)}>
            {repeat(all(), |p| (p.0, p.1.label.clone(), p.1.count), line.clone())}
        </box>
    }
}

fn place(
    props: &Props<NavigationProps>,
    at: ElementRef,
    i: usize,
    to: Place,
    shape: Shape,
    choose: Rc<dyn Fn(usize)>,
) -> Template {
    let ripple = Ripple::new();
    let (down, up, leave) = (ripple.clone(), ripple.clone(), ripple.clone());
    let is_on = {
        let props = props.clone();
        move || props.bind().get() == i
    };
    let (checked, focusable, chosen) = (is_on.clone(), is_on.clone(), is_on);
    let name = match to.count {
        Some(n) => format!("{}, {n}", to.label),
        None => to.label.clone(),
    };
    let item = match shape {
        Shape::Rail => RAIL_ITEM,
        Shape::Bar => BAR_ITEM,
        Shape::Wide => WIDE_ITEM,
        Shape::List => LIST_ITEM,
    };
    let filled = move || (shape == Shape::List && chosen()).then_some(LIST_ON);
    let inner = props.clone();
    template! {
        <button
            ref={at.clone()} checked={checked()} focusable={focusable()} label={name.clone()}
            style={[Some(FOCUS), Some(item.clone()), filled()]} on:click={|_| choose(i)}
            on:pointerdown={|e| match shape {
                Shape::List => down.press(e),
                // In the middle of the indicator, wherever on the item the pointer is.
                _ => down.press_at(Point::new(28.0, 16.0)),
            }}
            on:pointerup={|_| up.release()} on:pointerleave={|_| leave.release()}
        >
            {content(&inner, i, &to, shape, &ripple)}
        </button>
    }
}

fn icon(props: &Props<NavigationProps>, i: usize, picture: Picture) -> Template {
    let chosen = props.clone();
    let style = move || (chosen.bind().get() == i).then_some(ICON_ON);
    template! { <icon src={picture.clone()} style={[Some(ICON), style()]} /> }
}

fn label(props: &Props<NavigationProps>, i: usize, text: String, base: Style, on: Style) -> Template {
    let chosen = props.clone();
    let style = move || (chosen.bind().get() == i).then(|| on.clone());
    template! { <text style={[Some(base.clone()), style()]}>{text.clone()}</text> }
}

fn behind(props: &Props<NavigationProps>, i: usize, ripple: &Ripple) -> Template {
    let chosen = props.clone();
    let style = move || (chosen.bind().get() == i).then_some(BEHIND_ON);
    let layer = ripple.clone();
    template! { <box style={[Some(BEHIND), style()]}>{layer.layer(INK)}</box> }
}

const INK: Style = css! { color: $ink; };

fn content(props: &Props<NavigationProps>, i: usize, to: &Place, shape: Shape, ripple: &Ripple) -> Template {
    let (props, ripple) = (props.clone(), ripple.clone());
    let (text, count, picture) = (to.label.clone(), to.count, to.icon.clone());
    match shape {
        Shape::Rail | Shape::Bar => template! {
            <box style={PILL}>
                {behind(&props, i, &ripple)}
                {icon(&props, i, picture.clone())}
                {badge(count, Style::NONE)}
            </box>
            {label(&props, i, text.clone(), LABEL, LABEL_ON)}
        },
        Shape::Wide => template! {
            <box style={[PILL, WIDE_PILL]}>
                {behind(&props, i, &ripple)}
                {icon(&props, i, picture.clone())}
                {label(&props, i, text.clone(), LABEL, WIDE_LABEL_ON)}
                {badge(count, css! { left: 30px; top: 2px; })}
            </box>
        },
        Shape::List => {
            let layer = ripple.clone();
            template! {
                {icon(&props, i, picture.clone())}
                {label(&props, i, text.clone(), LIST_LABEL, LIST_LABEL_ON)}
                {count.map(|n| template! { <text style={[LIST_LABEL, AT_END]}>{counted(n)}</text> })}
                {layer.layer(INK)}
            }
        }
    }
}

#[derive(Props)]
pub struct BadgedProps {
    /// `0` for a dot, `None` for nothing.
    #[prop(default)]
    pub count: Option<usize>,
    #[prop(default = Style::NONE)]
    pub style: Style,
    /// What the badge is on, such as an icon button.
    #[prop(default)]
    pub children: Children,
}

const BADGED: Style = css! { display: flex; position: relative; flex-shrink: 0; };

fn badged(props: Props<BadgedProps>) -> Template {
    let count = {
        let props = props.clone();
        move || badge(props.count(), css! { left: 22px; top: 4px; pointer-events: none; })
    };
    template! { <box style={[BADGED, props.style()]}>{props.children()}{count()}</box> }
}

component! {
    /// The collapsed navigation rail: the main places of the app, down the side.
    Navigation(NavigationProps) => |props| places(props, Shape::Rail);
    /// The navigation bar, at the bottom of a small window.
    NavigationBar(NavigationProps) => |props| places(props, Shape::Bar);
    /// The navigation bar of a middling window, with the labels beside the icons.
    HorizontalNavigationBar(NavigationProps) => |props| places(props, Shape::Wide);
    /// The places as they stand in a drawer or in an expanded rail.
    NavigationList(NavigationProps) => |props| places(props, Shape::List);
    /// A badge at the top of what is inside, such as of an icon button.
    Badged(BadgedProps) => badged;
}
