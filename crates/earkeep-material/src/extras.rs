use earkeep_framework::{prelude::*, style::Str};

use crate::theme::token;

#[derive(Props)]
pub struct FabProps {
    pub icon: Picture,
    /// Shown when `extended`, and told otherwise.
    pub label: Str,
    #[prop(default)]
    pub extended: bool,
    #[prop(default)]
    pub on_click: Callback,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// A floating action button: the main thing to do on a screen.
#[derive(Default)]
pub struct Fab;

#[component]
impl View for Fab {
    type Props = FabProps;
    fn render(&self, props: Props<FabProps>) -> Template {
        view! {
            <button
                label={props.label()} style={[FAB, if props.extended() { FAB_WIDE } else { Style::NONE }, props.style()]}
                on:click={|_| props.on_click().call(())}
            >
                <icon src={props.icon()} style={FAB_ICON} />
                {props.extended().then(|| view! { <text style={FAB_TEXT}>{props.label()}</text> })}
            </button>
        }
    }
}
const FAB: Style = css! {
    flex-shrink: 0; width: 56px; height: 56px; gap: 12px; border-radius: $radius-fab; background: $primary-container;
    box-shadow: 0 3px 8px $shadow-strong; transition: box-shadow 120ms ease; &:hover { box-shadow: 0 5px 12px $shadow-strong; }
};
const FAB_WIDE: Style = css! { width: auto; padding: 0 20px 0 16px; };
const FAB_ICON: Style = css! { width: 24px; height: 24px; color: $on-primary-container; };
const FAB_TEXT: Style = css! {
    font-family: $sans; font-size: $text-size; font-weight: 500; color: $on-primary-container; white-space: nowrap;
};

#[derive(Props)]
pub struct ChipProps {
    pub label: Str,
    pub bind: Value<bool>,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// A filter that is on or off.
#[derive(Default)]
pub struct Chip;

#[component]
impl View for Chip {
    type Props = ChipProps;
    fn render(&self, props: Props<ChipProps>) -> Template {
        view! {
            <button
                role="checkbox" label={props.label()} checked={props.bind().get()} disabled={props.disabled()}
                style={[CHIP, if props.bind().get() { CHIP_ON } else { Style::NONE }, props.style()]}
                on:click={|_| props.bind().update(|on| *on = !*on)}
            >
                {props.bind().get().then(|| view! { <icon path="M5 12.5l4.5 4.5L19 7.5" stroke={2.5} style={CHIP_ICON} /> })}
                <text style={[CHIP_TEXT, if props.bind().get() { CHIP_TEXT_ON } else { Style::NONE }]}>{props.label()}</text>
            </button>
        }
    }
}
const CHIP: Style = css! {
    flex-shrink: 0; height: 32px; gap: 8px; padding: 0 16px; border: 1px solid $outline; border-radius: $radius;
    &:hover { background: $state-hover; } &:disabled { opacity: 0.38; }
};
const CHIP_ON: Style = css! {
    padding: 0 16px 0 8px; border-color: transparent; background: $secondary-container; &:hover { background: $secondary-container-hover; }
};
const CHIP_ICON: Style = css! { width: 18px; height: 18px; color: $on-secondary-container; };
const CHIP_TEXT: Style =
    css! { font-family: $sans; font-size: $text-size; font-weight: 500; color: $text-2; white-space: nowrap; };
const CHIP_TEXT_ON: Style = css! { color: $on-secondary-container; };
