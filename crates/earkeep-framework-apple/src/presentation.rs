//! Alerts, action sheets, activity views and panels.

use std::cell::Cell;

use earkeep_framework::{prelude::*, scene::Point, style::Str};
use earkeep_framework_kit::{Kind, MenuItem};

use crate::theme::token;

use crate::size;

#[derive(Props)]
pub struct AlertProps {
    pub title: Str,
    /// Below the title, only if it adds something.
    #[prop(default = "".into())]
    pub message: Str,
    pub open: Value<bool>,
    /// The icon of the app, or another symbol.
    #[prop(default)]
    pub icon: Option<Picture>,
    /// Shows "Do not ask again", and keeps the answer here.
    #[prop(default)]
    pub suppression: Option<Value<bool>>,
    /// Buttons: the default one last, at most three.
    #[prop(default)]
    pub actions: Children,
    /// An accessory view.
    #[prop(default)]
    pub children: Children,
}

/// A modal message that needs an answer. Escape closes it, as does a click beside it.
#[derive(Default)]
pub struct Alert;

fn alert(props: Props<AlertProps>) -> Template {
    template! {
        <layer modal label={props.title()} style={BACKDROP} on:dismiss={|_| props.open().set(false)}>
            <box style={ALERT}>
                {props.icon().map(|icon| template! { <icon src={icon.clone()} style={ICON} /> })}
                <text role="heading" style={TITLE}>{props.title()}</text>
                {(!props.message().is_empty()).then(|| template! { <text style={MESSAGE}>{props.message()}</text> })}
                {props.children()}
                {props.suppression().map(suppression)}
                <box style={ACTIONS}>{props.actions()}</box>
            </box>
        </layer>
    }
}

fn suppression(off: Value<bool>) -> Template {
    template! { <box style={ASK}><crate::Checkbox label="Do not ask again" bind={off.clone()} /></box> }
}

#[view]
impl View for Alert {
    type Props = AlertProps;
    fn render(&self, props: Props<AlertProps>) -> Template {
        template! { {props.open().get().then(|| alert(props.clone()))} }
    }
}
const BACKDROP: Style = css! {
    display: flex; align-items: center; justify-content: center; padding: 20px; background: $scrim; padding-top: max(20px, env(safe-area-inset-top)); padding-bottom: max(20px, env(keyboard-inset-height));
    transition: opacity 140ms ease-out; @starting { opacity: 0; } @leaving { opacity: 0; }
};
const ALERT: Style = css! {
    display: flex; flex-direction: column; width: 260px; max-width: 100%; max-height: 100%; padding: 20px 16px 16px; gap: 10px;
    border-radius: $radius-panel; background: $glass-thick; backdrop-filter: blur($glass-blur) saturate(180%); glass: refraction(14px) rim(0.6); overflow-y: auto;
    box-shadow: 0 0 0 0.5px $glass-rim, 0 0 0 1px $glass-edge, 0 20px 60px $shadow-strong;
    transition: transform 180ms ease-out; @starting { transform: scale(1.06); } @leaving { transform: scale(1.06); }
};
const ICON: Style = css! { align-self: flex-start; width: 56px; height: 56px; margin: 0 4px 4px; color: $accent; };
const TITLE: Style = css! { padding: 0 4px; font-family: $sans; font-size: $text-size; font-weight: 700; color: $ink; };
const MESSAGE: Style = css! { padding: 0 4px; font-family: $sans; font-size: $text-size; color: $ink; };
const ASK: Style = css! { display: flex; margin-top: 4px; };
const ACTIONS: Style =
    css! { display: grid; grid-auto-flow: column; grid-auto-columns: 1fr; gap: 8px; margin-top: 10px; };

#[derive(Props)]
pub struct ActionSheetProps {
    /// What the choice is about.
    pub title: Str,
    #[prop(default = "".into())]
    pub message: Str,
    pub open: Value<bool>,
    /// The choices; a destructive one with [`MenuItem::danger`]. Cancel is added.
    pub actions: Vec<MenuItem>,
    /// What started the action. The sheet comes out of it.
    #[prop(default)]
    pub trigger: Children,
    #[prop(default = "Cancel".into())]
    pub cancel: Str,
}

/// The choices that belong to an action just started, next to what started it, as
/// `confirmationDialog` in macOS 26.
#[derive(Default)]
pub struct ActionSheet;

fn choice(open: Value<bool>, item: MenuItem) -> Template {
    let (action, label) = (item.action.clone(), item.label.clone());
    let kind = if item.is_danger { Kind::Danger } else { Kind::Normal };
    let choose = move || {
        open.set(false);
        action.call(());
    };
    template! {
        <crate::Button kind={kind} style={size::LARGE} disabled={item.is_disabled} on:click={Callback::new({
            let choose = choose.clone();
            move |_| choose()
        })}>{label.clone()}</crate::Button>
    }
}

fn choices(props: Props<ActionSheetProps>) -> Template {
    let all = {
        let props = props.clone();
        move || props.actions().into_iter().enumerate().collect::<Vec<_>>()
    };
    let (one, cancel) = (props.clone(), props.clone());
    template! {
        <text role="heading" style={TITLE}>{props.title()}</text>
        {(!props.message().is_empty()).then(|| template! { <text style={MESSAGE}>{props.message()}</text> })}
        <box style={CHOICES}>
            {repeat(all(), |a| (a.0, a.1.label.clone()), move |(_, item)| choice(one.open(), item))}
            <crate::Button kind={Kind::Plain} style={size::LARGE} on:click={|_| cancel.open().set(false)}>{props.cancel()}</crate::Button>
        </box>
    }
}
const CHOICES: Style = css! { display: flex; flex-direction: column; gap: 6px; };

#[view]
impl View for ActionSheet {
    type Props = ActionSheetProps;
    fn render(&self, props: Props<ActionSheetProps>) -> Template {
        let inside = {
            let props = props.clone();
            Children::new(move || choices(props.clone()))
        };
        template! {
            <crate::Popover label={props.title()} open={props.open()} trigger={props.trigger()}>
                {inside.clone()}
            </crate::Popover>
        }
    }
}

#[derive(Props)]
pub struct ActivityViewProps {
    pub label: Str,
    pub open: Value<bool>,
    /// What is shared, as its title.
    #[prop(default = "".into())]
    pub subject: Str,
    /// Where it can go, each with a symbol.
    pub activities: Vec<MenuItem>,
    /// The Share button.
    #[prop(default)]
    pub trigger: Children,
}

/// A share sheet: what can be done with the current thing. The system's sharing services the
/// framework cannot list, so the app names its own.
#[derive(Default)]
pub struct ActivityView;

fn activity(open: Value<bool>, item: MenuItem) -> Template {
    let (action, label, icon) = (item.action.clone(), item.label.clone(), item.icon.clone());
    let choose = move || {
        open.set(false);
        action.call(());
    };
    template! {
        <button label={label.clone()} disabled={item.is_disabled} style={ACTIVITY} on:click={|_| choose()}>
            <box style={ACTIVITY_DISC}>
                {icon.clone().map(|icon| template! { <icon src={icon.clone()} style={ACTIVITY_ICON} /> })}
            </box>
            <text style={ACTIVITY_TEXT}>{label.clone()}</text>
        </button>
    }
}
const ACTIVITY: Style = css! {
    display: flex; flex-direction: column; align-items: center; gap: 4px; padding: 6px 2px; border-radius: 10px; cursor: default;
    &:hover { background: $soft; } &:disabled { opacity: 0.4; }
};
const ACTIVITY_DISC: Style = css! {
    display: flex; align-items: center; justify-content: center; width: 40px; height: 40px; border-radius: 20px; background: $well;
};
const ACTIVITY_ICON: Style = css! { width: 18px; height: 18px; color: $ink; };
const ACTIVITY_TEXT: Style = css! { font-family: $sans; font-size: 10px; color: $ink; text-align: center; };

fn activities(props: Props<ActivityViewProps>) -> Template {
    let all = {
        let props = props.clone();
        move || props.activities().into_iter().enumerate().collect::<Vec<_>>()
    };
    let one = props.clone();
    template! {
        {(!props.subject().is_empty()).then(|| template! { <text style={TITLE}>{props.subject()}</text> })}
        <box style={ACTIVITIES}>
            {repeat(all(), |a| (a.0, a.1.label.clone()), move |(_, item)| activity(one.open(), item))}
        </box>
    }
}
const ACTIVITIES: Style = css! { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 4px; };

#[view]
impl View for ActivityView {
    type Props = ActivityViewProps;
    fn render(&self, props: Props<ActivityViewProps>) -> Template {
        let inside = {
            let props = props.clone();
            Children::new(move || activities(props.clone()))
        };
        template! {
            <crate::Popover label={props.label()} open={props.open()} trigger={props.trigger()}>
                {inside.clone()}
            </crate::Popover>
        }
    }
}

#[derive(Props)]
pub struct PanelProps {
    pub title: Str,
    pub open: Value<bool>,
    /// The dark, translucent style, for over pictures and videos.
    #[prop(default)]
    pub hud: bool,
    /// Where its top left corner is in the window.
    #[prop(default = Value::new((40.0, 60.0)))]
    pub at: Value<(f32, f32)>,
    #[prop(default)]
    pub children: Children,
}

/// A small window that floats over the content, such as an inspector. It does not take the window
/// from the rest. Drag it by its title bar, or move it with the arrow keys there.
#[derive(Default)]
pub struct Panel;

fn panel(props: Props<PanelProps>) -> Template {
    let grip: Rc<Cell<Option<Point>>> = Rc::default();
    let bar = ElementRef::default();
    let press = {
        let (props, grip, bar) = (props.clone(), grip.clone(), bar.clone());
        move |event: &Event| {
            let (x, y) = props.at().get();
            event.capture_pointer();
            event.prevent_default();
            bar.focus();
            grip.set(Some(Point::new(event.position.x - x, event.position.y - y)));
        }
    };
    let drag = {
        let (props, grip) = (props.clone(), grip.clone());
        move |event: &Event| {
            if let Some(from) = grip.get() {
                props.at().set(((event.position.x - from.x).max(0.0), (event.position.y - from.y).max(0.0)));
            }
        }
    };
    let keys = {
        let props = props.clone();
        move |event: &Event| {
            let (x, y) = props.at().get();
            let to = match &*event.key.key {
                "ArrowLeft" => (x - 10.0, y),
                "ArrowRight" => (x + 10.0, y),
                "ArrowUp" => (x, y - 10.0),
                "ArrowDown" => (x, y + 10.0),
                "Escape" => {
                    event.prevent_default();
                    return props.open().set(false);
                }
                _ => return,
            };
            event.prevent_default();
            props.at().set((to.0.max(0.0), to.1.max(0.0)));
        }
    };
    let place = {
        let props = props.clone();
        move || {
            let (x, y) = props.at().get();
            css! { left: {x}px; top: {y}px; }
        }
    };
    let (surface, title_ink) = (props.clone(), props.clone());
    template! {
        <layer style={PANEL_LAYER}>
            <box
                role="dialog" label={props.title()} on:keydown={|e| keys(e)}
                style={[PANEL, place(), if surface.hud() { HUD } else { Style::NONE }]}
            >
                <box style={PANEL_BAR}>
                    <button label="Close" style={CLOSE} on:click={|_| props.open().set(false)}>
                        <box style={CLOSE_DOT} />
                    </button>
                    <box
                        ref={bar.clone()} role="group" label="Title bar, move with the arrow keys" focusable style={PANEL_TITLE}
                        on:pointerdown={|e| press(e)} on:pointermove={|e| drag(e)} on:pointerup={|_| grip.set(None)}
                    >
                        <text style={[PANEL_TITLE_TEXT, if title_ink.hud() { HUD_INK } else { Style::NONE }]}>{props.title()}</text>
                    </box>
                </box>
                <box style={PANEL_BODY}>{props.children()}</box>
            </box>
        </layer>
    }
}

#[view]
impl View for Panel {
    type Props = PanelProps;
    fn render(&self, props: Props<PanelProps>) -> Template {
        template! { {props.open().get().then(|| panel(props.clone()))} }
    }
}
const PANEL_LAYER: Style = css! { pointer-events: none; };
const PANEL: Style = css! {
    display: flex; flex-direction: column; position: absolute; width: 220px; border-radius: 16px; background: $glass-thick; backdrop-filter: blur($glass-blur) saturate(180%); glass: refraction(14px) rim(0.6);
    pointer-events: auto; box-shadow: 0 0 0 0.5px $glass-rim, 0 0 0 1px $glass-edge, 0 12px 36px $shadow-strong;
    transition: opacity 140ms ease-out; @starting { opacity: 0; } @leaving { opacity: 0; }
};
const HUD: Style = css! { background: $hud; };
const HUD_INK: Style = css! { color: $on-hud; };
const PANEL_BAR: Style = css! { display: flex; align-items: center; gap: 4px; height: 28px; padding: 0 8px; };
const CLOSE: Style = css! { width: 16px; height: 16px; border-radius: 8px; cursor: default; };
const CLOSE_DOT: Style = css! { width: 10px; height: 10px; border-radius: 5px; background: $danger; };
const PANEL_TITLE: Style =
    css! { display: flex; flex: 1; justify-content: center; align-items: center; height: 24px; padding-right: 20px; };
const PANEL_TITLE_TEXT: Style = css! { font-family: $sans; font-size: 12px; font-weight: 700; color: $ink; };
const PANEL_BODY: Style = css! { display: flex; flex-direction: column; gap: 8px; padding: 4px 12px 12px; };
