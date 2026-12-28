use earkeep_framework::{prelude::*, style::Str};

use crate::theme::token;

#[derive(Props)]
pub struct ExpanderProps {
    pub title: Str,
    #[prop(default = "".into())]
    pub detail: Str,
    #[prop(default)]
    pub icon: Option<Picture>,
    pub open: Value<bool>,
    #[prop(default = Style::NONE)]
    pub style: Style,
    #[prop(default)]
    pub children: Children,
}

/// A row that opens to show more below it.
#[derive(Default)]
pub struct Expander;

#[view]
impl View for Expander {
    type Props = ExpanderProps;
    fn render(&self, props: Props<ExpanderProps>) -> Template {
        template! {
            <box style={[EXPANDER, props.style()]}>
                <button
                    label={format!("{}, {}", props.title(), if props.open().get() { "expanded" } else { "collapsed" })}
                    style={HEAD} on:click={|_| props.open().update(|on| *on = !*on)}
                >
                    {props.icon().map(|icon| template! { <icon src={icon.clone()} style={ICON} /> })}
                    <box style={TEXTS}>
                        <text style={TITLE}>{props.title()}</text>
                        {(!props.detail().is_empty()).then(|| template! { <text style={DETAIL}>{props.detail()}</text> })}
                    </box>
                    <icon
                        path="M6 9l6 6 6-6" stroke={2.0}
                        style={[CHEVRON, if props.open().get() { TURNED } else { Style::NONE }]}
                    />
                </button>
                {props.open().get().then(|| template! { <box style={BODY}>{props.children()}</box> })}
            </box>
        }
    }
}
const EXPANDER: Style =
    css! { border: 1px solid $card-edge; border-radius: $radius; background: $card; overflow: hidden; };
const HEAD: Style = css! {
    justify-content: flex-start; gap: 16px; width: 100%; min-height: 60px; padding: 10px 16px; cursor: default;
    &:hover { background: $control-hover; } &:active { background: $control-press; }
    &:focus-visible { outline: 2px solid $ink; outline-offset: -2px; }
};
const ICON: Style = css! { width: 20px; height: 20px; color: $ink; };
const TEXTS: Style = css! { display: flex; flex-direction: column; align-items: flex-start; flex: 1; min-width: 0; };
const TITLE: Style = css! { font-family: $sans; font-size: $text-size; font-weight: 400; color: $ink; };
const DETAIL: Style = css! { font-family: $sans; font-size: $text-small; font-weight: 400; color: $text-2; };
const CHEVRON: Style =
    css! { width: 14px; height: 14px; color: $text-2; transition: transform 167ms cubic-bezier(0, 0, 0, 1); };
const TURNED: Style = css! { transform: rotate(180deg); };
const BODY: Style = css! {
    display: flex; flex-direction: column; gap: 12px; padding: 16px 16px 16px 52px; border-top: 1px solid $card-edge;
    flex-shrink: 0; overflow: hidden; transition: height 167ms cubic-bezier(0, 0, 0, 1), padding 167ms cubic-bezier(0, 0, 0, 1), margin 167ms cubic-bezier(0, 0, 0, 1), opacity 167ms cubic-bezier(0, 0, 0, 1); @starting { height: 0; padding-top: 0; padding-bottom: 0; opacity: 0; } @leaving { height: 0; padding-top: 0; padding-bottom: 0; opacity: 0; }
};
