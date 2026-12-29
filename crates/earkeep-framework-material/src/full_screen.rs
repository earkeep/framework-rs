//! The full-screen dialog and the full-screen search view, for small windows.

use earkeep_framework::{prelude::*, style::Str};
use earkeep_framework_kit::Kind;

use crate::{Button, IconButton, macros::component, theme::token};

const WINDOW: Style = css! { display: flex; flex-direction: column; width: 100%; height: 100%; background: $surface;
    padding-top: env(safe-area-inset-top); padding-bottom: env(keyboard-inset-height);
    transition: transform 500ms cubic-bezier(0.38, 1.21, 0.22, 1.0), opacity 150ms ease; @starting { opacity: 0; transform: translate(0px, 56px); }
    @leaving { opacity: 0; transform: translate(0px, 56px); transition: opacity 150ms ease, transform 200ms cubic-bezier(0.3, 0, 0.8, 0.15); }
};
const HEADER: Style =
    css! { display: flex; flex-shrink: 0; align-items: center; gap: 4px; height: 56px; padding: 0 12px 0 4px; };
const TITLE: Style = css! {
    flex: 1; min-width: 0; padding: 0 12px; font-family: $brand; font-size: $title-size; line-height: 28px; color: $ink;
    white-space: nowrap;
};
const BODY: Style = css! { display: flex; flex-direction: column; flex: 1; min-height: 0; overflow-y: auto; gap: 16px; padding: 24px; padding-bottom: max(24px, env(safe-area-inset-bottom)); };
const SEARCH_HEADER: Style = css! {
    display: flex; flex-shrink: 0; align-items: center; gap: 4px; height: 72px; padding: 0 4px; border-bottom: 1px solid $outline;
};
const INPUT: Style = css! {
    flex: 1; min-width: 0; height: 56px; padding: 0 12px; border: 0px solid transparent; background: transparent;
    font-family: $sans; font-size: $text-large; color: $ink; &:focus { outline: 0px solid $primary; }
};
const RESULT: Style = css! {
    justify-content: flex-start; flex-shrink: 0; height: 56px; padding: 0 16px; &:hover { background: $state-hover; }
    &:focus-visible { outline: 3px solid $secondary; outline-offset: -3px; }
};
const RESULT_TEXT: Style = css! { font-family: $sans; font-size: $text-large; color: $ink; white-space: nowrap; };

fn cross() -> Svg {
    svg!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2'><path d='M18 6 6 18M6 6l12 12'/></svg>"
    )
}
fn arrow_back() -> Svg {
    svg!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2'><path d='M19 12H5M12 19l-7-7 7-7'/></svg>"
    )
}

#[derive(Props)]
pub struct FullScreenDialogProps {
    pub title: Str,
    pub open: Value<bool>,
    /// What the button at the end says, such as `Save`.
    pub action: Str,
    /// A press on it. The dialog then closes.
    #[prop(default)]
    pub on_action: Callback,
    #[prop(default = Style::NONE)]
    pub style: Style,
    #[prop(default)]
    pub children: Children,
}

fn full_screen_dialog(props: Props<FullScreenDialogProps>) -> Template {
    let shown = {
        let props = props.clone();
        move || props.open().get().then(|| dialog_window(&props))
    };
    template! { {shown()} }
}

fn dialog_window(props: &Props<FullScreenDialogProps>) -> Template {
    let props = props.clone();
    let done = {
        let props = props.clone();
        Callback::new(move |()| {
            props.on_action().call(());
            props.open().set(false);
        })
    };
    template! {
        <layer modal label={props.title()} on:dismiss={|_| props.open().set(false)}>
            <box style={[WINDOW, props.style()]}>
                <box style={HEADER}>
                    <IconButton label="Close" icon={cross()} on:click={|_| props.open().set(false)} />
                    <text role="heading" style={TITLE}>{props.title()}</text>
                    <Button kind={Kind::Plain} on_click={done.clone()}>{props.action()}</Button>
                </box>
                <box style={BODY}>{props.children()}</box>
            </box>
        </layer>
    }
}

#[derive(Props)]
pub struct SearchViewProps {
    pub label: Str,
    pub open: Value<bool>,
    pub bind: Value<String>,
    /// What to offer. Those that have what was typed in them are shown.
    #[prop(default)]
    pub options: Vec<String>,
    #[prop(default = "Search".into())]
    pub placeholder: Str,
    /// Enter, or one of the offered ones. The view then closes.
    #[prop(default)]
    pub on_search: Callback<String>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

fn choose(props: &Props<SearchViewProps>, value: String) {
    props.bind().set(value.clone());
    props.open().set(false);
    props.on_search().call(value);
}

fn search_view(props: Props<SearchViewProps>) -> Template {
    let shown = {
        let props = props.clone();
        move || props.open().get().then(|| search_window(&props))
    };
    template! { {shown()} }
}

fn search_window(props: &Props<SearchViewProps>) -> Template {
    let props = props.clone();
    let enter = {
        let props = props.clone();
        move |event: &Event| {
            if &*event.key.key == "Enter" {
                event.prevent_default();
                choose(&props, props.bind().get());
            }
        }
    };
    let offered = {
        let props = props.clone();
        move || {
            let text = props.bind().get().to_lowercase();
            props.options().into_iter().filter(|o| o.to_lowercase().contains(&text)).collect::<Vec<_>>()
        }
    };
    let line = {
        let props = props.clone();
        move |text: String| found(&props, text)
    };
    template! {
        <layer modal label={props.label()} on:dismiss={|_| props.open().set(false)}>
            <box style={[WINDOW, props.style()]}>
                <box style={SEARCH_HEADER}>
                    <IconButton label="Back" icon={arrow_back()} on:click={|_| props.open().set(false)} />
                    <input label={props.label()} placeholder={props.placeholder()} bind={props.bind()} inputmode={InputMode::Search} autofocus style={INPUT}
                        on:keydown={|e| enter(e)} />
                    <IconButton label="Clear" icon={cross()} on:click={|_| props.bind().set(String::new())} />
                </box>
                <box role="list" label="Suggestions" style={BODY}>{repeat(offered(), |o| o.clone(), line.clone())}</box>
            </box>
        </layer>
    }
}

fn found(props: &Props<SearchViewProps>, text: String) -> Template {
    let props = props.clone();
    let value = text.clone();
    template! {
        <button label={text.clone()} style={RESULT} on:click={|_| choose(&props, value.clone())}>
            <text style={RESULT_TEXT}>{text.clone()}</text>
        </button>
    }
}

component! {
    /// A dialog over the whole window, with a cross, a title and one action.
    FullScreenDialog(FullScreenDialogProps) => full_screen_dialog;
    /// The search view over the whole window: the field on top, what it offers under it.
    SearchView(SearchViewProps) => search_view;
}
