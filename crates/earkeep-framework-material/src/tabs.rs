//! Tabs, with an indicator that slides to the chosen one.

use std::{cell::RefCell, rc::Rc};

use earkeep_framework::{prelude::*, reactive};
use earkeep_framework_kit::ChoiceProps;

use crate::{buttons::when, macros::component, ripple::Ripple, theme::token};

/// Cuts off what hangs below the row.
const FRAME: Style = css! {
    display: flex; flex-direction: column; flex-shrink: 0; min-width: 0; overflow: hidden;
    border-bottom: 1px solid $outline-variant;
};
const GROUP: Style = css! { display: flex; position: relative; flex-shrink: 0; min-width: 0; };
/// The scrollbar is in the padding, which the frame cuts off: it would lie over the indicator.
const SCROLLS: Style = css! { overflow-x: auto; padding-bottom: 16px; margin-bottom: -16px; };
const RAISED: Style = css! { bottom: 16px; };
const TAB: Style = css! {
    display: flex; position: relative; overflow: hidden; flex: 1; align-items: center; justify-content: center;
    min-height: 48px; padding: 0 16px; &:hover { background: $state-hover; }
    &:focus-visible { outline: 3px solid $secondary; outline-offset: -3px; } &:disabled { opacity: 0.38; }
};
const OWN_WIDTH: Style = css! { flex: none; min-width: 90px; };
const TALL: Style = css! { min-height: 64px; };
const STACKED: Style =
    css! { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 2px; };
const BESIDE: Style = css! { display: flex; align-items: center; justify-content: center; gap: 8px; };
const ICON: Style = css! { width: 24px; height: 24px; flex-shrink: 0; color: $text-2; };
const TEXT: Style = css! {
    font-family: $sans; font-size: $text-size; line-height: 20px; font-weight: 500; letter-spacing: 0.1px;
    color: $text-2; white-space: nowrap;
};
const PRIMARY: Style = css! { color: $primary; };
const INK: Style = css! { color: $ink; };
/// As wide as the label of a primary tab, and as the whole of a secondary one.
const MARK: Style = css! {
    position: absolute; left: 0; bottom: 0; background: $primary; pointer-events: none;
    transition: transform 350ms cubic-bezier(0.42, 1.67, 0.21, 0.9);
};
const SHORT: Style = css! { height: 3px; border-top-left-radius: 3px; border-top-right-radius: 3px; };
const THIN: Style = css! { height: 2px; };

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

/// What is known about the tabs once they are laid out.
#[derive(Clone)]
struct Laid {
    tabs: Refs,
    insides: Refs,
    /// Counts layouts, so that the indicator is placed again.
    times: Value<usize>,
    measured: Value<bool>,
}

impl Laid {
    fn again(&self) {
        self.times.update(|n| *n += 1);
        self.measured.set(true);
    }
    /// Under tab `i`, from the start of the row.
    fn mark(&self, i: usize, secondary: bool) -> Style {
        let _ = self.times.get();
        let under = if secondary { &self.tabs } else { &self.insides };
        let (Some(first), Some(at)) = (self.tabs.get(0).bounds(), under.get(i).bounds()) else {
            return css! { width: 0px; };
        };
        let (x, width) = (at.x - first.x, at.w.max(24.0));
        css! { width: {width}px; transform: translate({x}px, 0px); }
    }
}

fn tabs(props: Props<ChoiceProps>, secondary: bool) -> Template {
    let laid =
        Laid { tabs: Refs::default(), insides: Refs::default(), times: Value::new(0), measured: Value::new(false) };
    let choose = {
        let (props, laid) = (props.clone(), laid.clone());
        move |i: usize| {
            props.bind().set(i);
            reactive::flush();
            laid.tabs.get(i).scroll_into_view();
            props.on_change().call(i);
        }
    };
    let keys = {
        let (props, laid, choose) = (props.clone(), laid.clone(), choose.clone());
        move |event: &Event| {
            let (now, count) = (props.bind().get(), props.options().len());
            let to = match &*event.key.key {
                "ArrowRight" | "ArrowDown" => (now + 1) % count,
                "ArrowLeft" | "ArrowUp" => (now + count - 1) % count,
                "Home" => 0,
                "End" => count - 1,
                _ => return,
            };
            event.prevent_default();
            choose(to);
            laid.tabs.get(to).focus();
        }
    };
    let options = {
        let props = props.clone();
        move || props.options().into_iter().enumerate().collect::<Vec<_>>()
    };
    let line = {
        let (props, laid) = (props.clone(), laid.clone());
        move |(i, text): (usize, String)| tab(&props, &laid, i, text, secondary, Rc::new(choose.clone()))
    };
    let mark = {
        let (props, laid) = (props.clone(), laid.clone());
        move || {
            let shape = if secondary { THIN } else { SHORT };
            laid.measured.get().then(|| indicator(props.clone(), laid.clone(), shape, secondary))
        }
    };
    template! {
        <box style={[FRAME, props.style()]}>
            <box role="tablist" label={props.label()} style={[GROUP, when(props.scrollable(), &SCROLLS)]} on:keydown={|e| keys(e)}>
                {repeat(options(), |o| o.clone(), line.clone())}
                {mark()}
            </box>
        </box>
    }
}

fn indicator(props: Props<ChoiceProps>, laid: Laid, shape: Style, secondary: bool) -> Template {
    let raised = when(props.scrollable(), &RAISED);
    let place = move || laid.mark(props.bind().get(), secondary);
    template! { <box style={[MARK, shape.clone(), raised.clone(), place()]} /> }
}

fn tab(
    props: &Props<ChoiceProps>,
    laid: &Laid,
    i: usize,
    text: String,
    secondary: bool,
    choose: Rc<dyn Fn(usize)>,
) -> Template {
    let ripple = Ripple::new();
    let (down, up, leave, layer) = (ripple.clone(), ripple.clone(), ripple.clone(), ripple);
    let is_on = {
        let props = props.clone();
        move || props.bind().get() == i
    };
    let color = {
        let is_on = is_on.clone();
        move || match (is_on(), secondary) {
            (true, false) => PRIMARY,
            _ => INK,
        }
    };
    let (checked, focusable) = (is_on.clone(), is_on);
    let (inner, props, times, resized) = (props.clone(), props.clone(), laid.clone(), laid.clone());
    let tall = {
        let props = props.clone();
        move || !secondary && !props.icons().is_empty()
    };
    template! {
        <button
            ref={laid.tabs.get(i)} role="tab" checked={checked()} disabled={props.disabled()} focusable={focusable()}
            label={text.clone()} style={[TAB, when(props.scrollable(), &OWN_WIDTH), when(tall(), &TALL)]}
            on:click={|_| choose(i)} on:resize={|_| resized.again()}
            on:pointerdown={|e| down.press(e)} on:pointerup={|_| up.release()} on:pointerleave={|_| leave.release()}
        >
            <box ref={laid.insides.get(i)} style={if secondary { BESIDE } else { STACKED }} on:resize={|_| times.again()}>
                {tab_icon(&inner, i, secondary)}
                {tab_label(&inner, i, text.clone(), secondary)}
            </box>
            {layer.layer(color())}
        </button>
    }
}

/// The colour of what is in the chosen tab.
fn ink(props: &Props<ChoiceProps>, i: usize, secondary: bool) -> Option<Style> {
    (props.bind().get() == i).then_some(if secondary { INK } else { PRIMARY })
}

fn tab_icon(props: &Props<ChoiceProps>, i: usize, secondary: bool) -> Template {
    let chosen = props.clone();
    let style = move || ink(&chosen, i, secondary);
    match props.icons().get(i).cloned() {
        Some(picture) => template! { <icon src={picture.clone()} style={[Some(ICON), style()]} /> },
        None => template! {},
    }
}

fn tab_label(props: &Props<ChoiceProps>, i: usize, text: String, secondary: bool) -> Template {
    let chosen = props.clone();
    let style = move || ink(&chosen, i, secondary);
    template! { <text style={[Some(TEXT), style()]}>{text.clone()}</text> }
}

component! {
    /// Primary tabs: which part of a page to show.
    Tabs(ChoiceProps) => |props| tabs(props, false);
    /// Secondary tabs, for parts within a part.
    SecondaryTabs(ChoiceProps) => |props| tabs(props, true);
}
