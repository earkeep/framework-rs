use earkeep_framework::{prelude::*, style::Str, tree::Range};

use crate::theme::token;

#[derive(Props)]
pub struct StepperProps {
    pub label: Str,
    pub bind: Value<i32>,
    #[prop(default = 0)]
    pub min: i32,
    #[prop(default = i32::MAX)]
    pub max: i32,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// A small number with two arrows, one above the other, for one more and one less. It is one control:
/// Tab reaches it, and the arrow keys step it, by ten with Shift.
#[derive(Default)]
pub struct Stepper;

#[view]
impl View for Stepper {
    type Props = StepperProps;
    fn render(&self, props: Props<StepperProps>) -> Template {
        // With Shift held it steps by ten.
        let step = {
            let props = props.clone();
            move |event: &Event, way: i32| {
                let by = if event.modifiers.shift { way * 10 } else { way };
                let (min, max) = (props.min(), props.max());
                props.bind().update(|n| *n = n.saturating_add(by).clamp(min, max));
            }
        };
        let less = step.clone();
        let keys = {
            let step = step.clone();
            move |event: &Event| {
                let way = match &*event.key.key {
                    "ArrowUp" => 1,
                    "ArrowDown" => -1,
                    _ => return,
                };
                event.prevent_default();
                step(event, way);
            }
        };
        let range = {
            let props = props.clone();
            move || {
                (props.max() < i32::MAX).then(|| Range {
                    now: props.bind().get() as f32,
                    min: props.min() as f32,
                    max: props.max() as f32,
                })
            }
        };
        template! {
            <box role="group" label={format!("{}, {}", props.label(), props.bind().get())} style={[STEPPER, props.style()]}>
                <text style={NUMBER}>{props.bind().get()}</text>
                <box role="spinbutton" label={props.label()} range={range()} focusable style={PAIR} on:keydown={|e| keys(e)}>
                    <button
                        focusable={false} label={format!("More: {}", props.label())} style={HALF} disabled={props.bind().get() >= props.max()}
                        on:click={|e| step(e, 1)}
                    ><icon path={UP} stroke={2.5} style={SIGN} /></button>
                    <box style={LINE} />
                    <button
                        focusable={false} label={format!("Less: {}", props.label())} style={HALF} disabled={props.bind().get() <= props.min()}
                        on:click={|e| less(e, -1)}
                    ><icon path={DOWN} stroke={2.5} style={SIGN} /></button>
                </box>
            </box>
        }
    }
}
const STEPPER: Style = css! { display: flex; align-items: center; gap: 8px; };
const NUMBER: Style =
    css! { min-width: 20px; font-family: $sans; font-size: $text-size; color: $ink; text-align: right; };
const PAIR: Style = css! {
    display: flex; flex-direction: column; align-items: center; width: 20px; height: 26px; border-radius: $radius;
    background: $control; overflow: hidden; &:focus-visible { outline: 3px solid $accent-soft; }
};
const HALF: Style = css! {
    width: 100%; height: 12.5px; flex-shrink: 0; cursor: default; &:active { background: $control-press; }
    &:disabled { opacity: 0.35; }
};
const LINE: Style = css! { width: 12px; height: 1px; flex-shrink: 0; background: $border; };
const SIGN: Style = css! { width: 12px; height: 12px; color: $ink; };
/// The arrows of `NSStepper`, one above the other. The number field uses the same.
pub(crate) const UP: &str = "M7 15l5-5 5 5";
pub(crate) const DOWN: &str = "M7 9l5 5 5-5";

#[derive(Props)]
pub struct SearchFieldProps {
    pub bind: Value<String>,
    #[prop(default = "Search".into())]
    pub label: Str,
    /// What to search in, shown below as a scope bar.
    #[prop(default)]
    pub scopes: Vec<String>,
    /// Which of the `scopes`.
    #[prop(default = Value::new(0))]
    pub scope: Value<usize>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// A field to search with. Its cross, and Escape, empty it.
#[derive(Default)]
pub struct SearchField;

#[view]
impl View for SearchField {
    type Props = SearchFieldProps;
    fn render(&self, props: Props<SearchFieldProps>) -> Template {
        let field = {
            let props = props.clone();
            move || field(props.clone())
        };
        template! {
            <box style={[SCOPED, props.style()]}>
                {field()}
                {(!props.scopes().is_empty()).then(|| scope_bar(props.clone()))}
            </box>
        }
    }
}

fn scope_bar(props: Props<SearchFieldProps>) -> Template {
    template! { <crate::Segmented label="Search in" options={props.scopes()} bind={props.scope()} /> }
}

fn field(props: Props<SearchFieldProps>) -> Template {
    template! {
        <box
            style={SEARCH}
            on:keydown={|e| if &*e.key.key == "Escape" && props.bind().with(|t| !t.is_empty()) {
                e.prevent_default();
                props.bind().set(String::new());
            }}
        >
            <icon path="M11 4a7 7 0 1 0 0 14a7 7 0 1 0 0-14M16.2 16.2L20.5 20.5" stroke={2.0} style={GLASS} />
            <input label={props.label()} placeholder={props.label()} bind={props.bind()} inputmode={InputMode::Search} style={SEARCH_INPUT} />
            {props.bind().with(|t| !t.is_empty()).then(|| template! {
                <button label="Clear" style={CLEAR} on:click={|_| props.bind().set(String::new())}>
                    <icon path="M7 7l10 10M17 7L7 17" stroke={3.0} style={CLEAR_ICON} />
                </button>
            })}
        </box>
    }
}
const SCOPED: Style = css! { display: flex; flex-direction: column; gap: 6px; min-width: 0; };
const SEARCH: Style = css! { display: flex; position: relative; align-items: center; min-width: 0; };
const GLASS: Style =
    css! { position: absolute; left: 8px; width: 14px; height: 14px; color: $text-2; pointer-events: none; };
const SEARCH_INPUT: Style = css! {
    flex: 1; min-width: 0; height: $control-large; padding: 0 26px 0 28px; border: 0px solid transparent; border-radius: 999px;
    background: $glass-field; backdrop-filter: blur($glass-blur) saturate(180%); glass: refraction(14px) rim(0.6); font-family: $sans; font-size: $text-size; color: $ink;
    box-shadow: 0 0 0 0.5px $glass-rim, 0 0 0 1px $glass-edge, 0 2px 8px $shadow;
    &:focus { outline: 3px solid $accent-soft; }
};
const CLEAR: Style = css! {
    position: absolute; right: 5px; width: 16px; height: 16px; border-radius: 8px; background: $text-3; cursor: default;
};
const CLEAR_ICON: Style = css! { width: 10px; height: 10px; color: $card; };
