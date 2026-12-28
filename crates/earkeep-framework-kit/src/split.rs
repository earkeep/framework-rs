//! Two panes with a divider that can be dragged, and moved with the arrow keys.
//!
//! Nest one in another for three panes. A kit makes the component with
//! `component! { SplitView(SplitProps) => split(SPLIT); }`.

use std::cell::Cell;

use earkeep_framework::{prelude::*, style::Str, tree::Range};

#[derive(Props)]
pub struct SplitProps {
    /// What the divider is called.
    pub label: Str,
    /// The width of the first pane, or its height when `stacked`.
    pub bind: Value<f32>,
    #[prop(default = 160.0)]
    pub min: f32,
    #[prop(default = 480.0)]
    pub max: f32,
    /// The panes are above each other, not side by side.
    #[prop(default)]
    pub stacked: bool,
    /// Dragging far past `min`, a double click or Enter hides the first pane.
    #[prop(default)]
    pub collapsible: bool,
    #[prop(default)]
    pub collapsed: Value<bool>,
    #[prop(default)]
    pub first: Children,
    #[prop(default)]
    pub second: Children,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

pub struct SplitLook {
    pub frame: Style,
    pub first: Style,
    pub second: Style,
    /// What the pointer can grab: at least 16 wide (or high), and as little in the way as
    /// negative margins make it.
    pub divider: Style,
    /// The same when the panes are stacked.
    pub divider_stacked: Style,
    pub line: Style,
    pub line_stacked: Style,
    pub line_held: Style,
}

/// What an arrow key moves by, and with shift.
const STEP: f32 = 10.0;
const LEAP: f32 = 50.0;

pub fn split(props: Props<SplitProps>, look: &'static SplitLook) -> Template {
    let frame = ElementRef::default();
    let held = Value::new(false);
    let holding = Rc::new(Cell::new(false));
    let size = {
        let props = props.clone();
        move || props.bind().get().clamp(props.min(), props.max().max(props.min()))
    };
    let put = {
        let props = props.clone();
        move |to: f32| {
            props.collapsed().set(false);
            props.bind().set(to.clamp(props.min(), props.max().max(props.min())));
        }
    };
    let fold = {
        let props = props.clone();
        move || {
            if props.collapsible() {
                props.collapsed().update(|on| *on = !*on);
            }
        }
    };
    let drag = {
        let (props, put, frame, holding) = (props.clone(), put.clone(), frame.clone(), holding.clone());
        move |event: &Event| {
            let Some(room) = frame.bounds().filter(|_| holding.get()) else { return };
            let to = if props.stacked() { event.position.y - room.y } else { event.position.x - room.x };
            if props.collapsible() && to < props.min() / 2.0 {
                props.collapsed().set(true);
            } else {
                put(to);
            }
        }
    };
    let divider = ElementRef::default();
    let press = {
        let (holding, held, divider) = (holding.clone(), held.clone(), divider.clone());
        move |event: &Event| {
            event.capture_pointer();
            event.prevent_default();
            divider.focus();
            holding.set(true);
            held.set(true);
        }
    };
    let keys = {
        let (props, put, size, fold) = (props.clone(), put.clone(), size.clone(), fold.clone());
        move |event: &Event| {
            let by = if event.modifiers.shift { LEAP } else { STEP };
            let (less, more) = if props.stacked() { ("ArrowUp", "ArrowDown") } else { ("ArrowLeft", "ArrowRight") };
            let now = if props.collapsed().get() { 0.0 } else { size() };
            match &*event.key.key {
                key if key == less => put(now - by),
                key if key == more => put(now + by),
                "Home" => put(props.min()),
                "End" => put(props.max()),
                "Enter" if props.collapsible() => fold(),
                _ => return,
            }
            event.prevent_default();
        }
    };
    let pane = {
        let (props, size) = (props.clone(), size.clone());
        move || {
            if props.stacked() {
                css! { height: {size()}px; flex-shrink: 0; }
            } else {
                css! { width: {size()}px; flex-shrink: 0; }
            }
        }
    };
    let direction = {
        let props = props.clone();
        move || {
            if props.stacked() {
                css! { display: flex; flex-direction: column; min-width: 0; min-height: 0; }
            } else {
                css! { display: flex; flex-direction: row; min-width: 0; min-height: 0; }
            }
        }
    };
    let choose = |stacked: bool, side: &Style, above: &Style| if stacked { above.clone() } else { side.clone() };
    let first = {
        let (props, pane) = (props.clone(), pane.clone());
        move || {
            let (props, pane) = (props.clone(), pane.clone());
            template! { <box style={[look.first.clone(), pane()]}>{props.first()}</box> }
        }
    };
    template! {
        <box ref={frame} style={[direction(), look.frame.clone(), props.style()]}>
            {(!props.collapsed().get()).then(&first)}
            <box
                ref={divider.clone()} role="separator" label={props.label()} focusable
                range={Some(Range { now: size(), min: props.min(), max: props.max() })}
                style={choose(props.stacked(), &look.divider, &look.divider_stacked)}
                on:pointerdown={|e| press(e)} on:pointermove={|e| drag(e)}
                on:pointerup={|_| { holding.set(false); held.set(false); }}
                on:dblclick={|_| fold()} on:keydown={|e| keys(e)}
            >
                <box style={[
                    choose(props.stacked(), &look.line, &look.line_stacked),
                    if held.get() { look.line_held.clone() } else { Style::NONE },
                ]} />
            </box>
            <box style={look.second.clone()}>{props.second()}</box>
        </box>
    }
}
