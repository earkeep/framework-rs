//! Sheets and popovers: what comes over a window without being a question.
//!
//! A sheet is a modal card for one task. A popover is a bubble next to what opened it, which
//! goes away when something else is clicked. A kit writes the looks and makes the components:
//!
//! ```ignore
//! earkeep_framework_kit::component! {
//!     Sheet(SheetProps) => sheet(SHEET);
//!     Popover(PopoverProps) => popover(POPOVER);
//! }
//! ```

use earkeep_framework::{prelude::*, style::Str};

#[derive(Props)]
pub struct SheetProps {
    pub title: Str,
    pub open: Value<bool>,
    /// Buttons at the bottom.
    #[prop(default)]
    pub actions: Children,
    #[prop(default = Style::NONE)]
    pub style: Style,
    #[prop(default)]
    pub children: Children,
}

#[derive(Props)]
pub struct PopoverProps {
    /// The name of the bubble for screen readers.
    pub label: Str,
    pub open: Value<bool>,
    /// What the popover points at, usually the button that opens it.
    #[prop(default)]
    pub trigger: Children,
    #[prop(default = Style::NONE)]
    pub style: Style,
    /// What is in the bubble.
    #[prop(default)]
    pub children: Children,
}

pub struct SheetLook {
    pub backdrop: Style,
    pub panel: Style,
    pub title: Style,
    pub body: Style,
    pub actions: Style,
}

pub struct PopoverLook {
    pub bubble: Style,
    /// A square turned by 45 degrees, half of which looks out of the bubble.
    pub arrow: Option<Style>,
    /// As wide as `bubble` makes itself, to keep it inside the window.
    pub width: f32,
    /// What it is assumed to need: with less room below, it goes above.
    pub room: f32,
    /// Between the trigger and the bubble.
    pub apart: f32,
}

/// Escape and a click beside it close it. The focus comes back to where it was.
pub fn sheet(props: Props<SheetProps>, look: &'static SheetLook) -> Template {
    template! {
        {props.open().get().then(|| template! {
            <layer modal label={props.title()} style={look.backdrop.clone()} on:dismiss={|_| props.open().set(false)}>
                <box style={[look.panel.clone(), props.style()]}>
                    <text role="heading" style={look.title.clone()}>{props.title()}</text>
                    <box style={look.body.clone()}>{props.children()}</box>
                    <box style={look.actions.clone()}>{props.actions()}</box>
                </box>
            </layer>
        })}
    }
}

const EDGE: f32 = 8.0;
/// Of the turned square.
const ARROW: f32 = 12.0;

/// Where the bubble and its arrow go: below the anchor, or above when there is more room there.
fn place(at: earkeep_framework::scene::Rect, window: (f32, f32), look: &PopoverLook) -> (Style, Style) {
    let apart = look.apart;
    let below = window.1 - at.bottom() - apart - EDGE;
    let above = at.y - apart - EDGE;
    let centre = at.x + at.w / 2.0;
    let left = (centre - look.width / 2.0).min(window.0 - look.width - EDGE).max(EDGE);
    // Not into the rounded corners of the bubble.
    let tip = (centre - ARROW / 2.0).clamp(left + 14.0, (left + look.width - ARROW - 14.0).max(left + 14.0));
    if look.room > below && above > below {
        let bottom = window.1 - at.y + apart;
        (
            css! { position: absolute; left: {left}px; bottom: {bottom}px; max-height: {above.max(0.0)}px; },
            css! { position: absolute; left: {tip}px; bottom: {bottom - ARROW / 2.0}px; },
        )
    } else {
        let top = at.bottom() + apart;
        (
            css! { position: absolute; left: {left}px; top: {top}px; max-height: {below.max(0.0)}px; },
            css! { position: absolute; left: {tip}px; top: {top - ARROW / 2.0}px; },
        )
    }
}

/// As large as the trigger, so that the bubble points at it.
const HUG: Style = css! { align-self: flex-start; };

pub fn popover(props: Props<PopoverProps>, look: &'static PopoverLook) -> Template {
    let anchor = ElementRef::default();
    // One that is open from the start learns where its trigger is only after it was laid out.
    let measured = Value::new(0u32);
    let bubble = {
        let (props, anchor, measured) = (props.clone(), anchor.clone(), measured.clone());
        move || {
            measured.get();
            let (at, arrow) = place(anchor.bounds().unwrap_or_default(), anchor.window().unwrap_or_default(), look);
            template! {
                <layer modal label={props.label()} on:dismiss={|_| props.open().set(false)}>
                    <box role="group" label={props.label()} style={[look.bubble.clone(), at.clone(), props.style()]}>
                        {props.children()}
                    </box>
                    {look.arrow.as_ref().map(|style| template! { <box style={[style.clone(), arrow.clone()]} /> })}
                </layer>
            }
        }
    };
    template! {
        <box ref={anchor} style={HUG} on:resize={|_| measured.update(|n| *n += 1)}>
            {props.trigger()}
            {props.open().get().then(&bubble)}
        </box>
    }
}
