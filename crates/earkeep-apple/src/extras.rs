use earkeep_framework::{prelude::*, style::Str};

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

/// A small number with buttons for one less and one more.
#[derive(Default)]
pub struct Stepper;

#[component]
impl View for Stepper {
    type Props = StepperProps;
    fn render(&self, props: Props<StepperProps>) -> Template {
        view! {
            <box role="group" label={format!("{}, {}", props.label(), props.bind().get())} style={[STEPPER, props.style()]}>
                <text style={NUMBER}>{props.bind().get()}</text>
                <box style={PAIR}>
                    <button
                        label={format!("Less: {}", props.label())} style={HALF} disabled={props.bind().get() <= props.min()}
                        on:click={|_| props.bind().update(|n| *n -= 1)}
                    ><icon path="M5 12h14" stroke={2.5} style={SIGN} /></button>
                    <box style={LINE} />
                    <button
                        label={format!("More: {}", props.label())} style={HALF} disabled={props.bind().get() >= props.max()}
                        on:click={|_| props.bind().update(|n| *n += 1)}
                    ><icon path="M5 12h14M12 5v14" stroke={2.5} style={SIGN} /></button>
                </box>
            </box>
        }
    }
}
const STEPPER: Style = css! { display: flex; align-items: center; gap: 8px; };
const NUMBER: Style =
    css! { min-width: 20px; font-family: $sans; font-size: $text-size; color: $ink; text-align: right; };
const PAIR: Style = css! {
    display: flex; align-items: center; height: $control-height; border-radius: $radius; background: $control; overflow: hidden;
    box-shadow: 0 0 0 0.5px $border, 0 1px 2px $shadow;
};
const HALF: Style = css! {
    width: 28px; height: 100%; cursor: default; &:active { background: $control-press; } &:disabled { opacity: 0.35; }
};
const LINE: Style = css! { width: 1px; height: 14px; background: $border; };
const SIGN: Style = css! { width: 12px; height: 12px; color: $ink; };

#[derive(Props)]
pub struct SearchFieldProps {
    pub bind: Value<String>,
    #[prop(default = "Search".into())]
    pub label: Str,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// A field to search with. Its cross, and Escape, empty it.
#[derive(Default)]
pub struct SearchField;

#[component]
impl View for SearchField {
    type Props = SearchFieldProps;
    fn render(&self, props: Props<SearchFieldProps>) -> Template {
        view! {
            <box
                style={[SEARCH, props.style()]}
                on:keydown={|e| if &*e.key.key == "Escape" && props.bind().with(|t| !t.is_empty()) {
                    e.prevent_default();
                    props.bind().set(String::new());
                }}
            >
                <icon path="M11 4a7 7 0 1 0 0 14a7 7 0 1 0 0-14M16.2 16.2L20.5 20.5" stroke={2.0} style={GLASS} />
                <input label={props.label()} placeholder={props.label()} bind={props.bind()} style={SEARCH_INPUT} />
                {props.bind().with(|t| !t.is_empty()).then(|| view! {
                    <button label="Clear" style={CLEAR} on:click={|_| props.bind().set(String::new())}>
                        <icon path="M7 7l10 10M17 7L7 17" stroke={3.0} style={CLEAR_ICON} />
                    </button>
                })}
            </box>
        }
    }
}
const SEARCH: Style = css! { display: flex; position: relative; align-items: center; min-width: 0; };
const GLASS: Style =
    css! { position: absolute; left: 8px; width: 14px; height: 14px; color: $text-2; pointer-events: none; };
const SEARCH_INPUT: Style = css! {
    flex: 1; min-width: 0; height: $control-height; padding: 0 26px 0 27px; border: 0px solid transparent; border-radius: 13px; background: $well;
    font-family: $sans; font-size: $text-size; color: $ink; &:focus { outline: 3px solid $accent-soft; }
};
const CLEAR: Style = css! {
    position: absolute; right: 5px; width: 16px; height: 16px; border-radius: 8px; background: $text-3; cursor: default;
};
const CLEAR_ICON: Style = css! { width: 10px; height: 10px; color: $card; };
