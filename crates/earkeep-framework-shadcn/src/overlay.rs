//! What comes over the page.

use earkeep_framework::{prelude::*, style::Str};
use earkeep_framework_kit::{
    drawer::{DrawerProps, Side, drawer},
    toast::{ToasterProps, toaster},
};

use crate::{
    Button, Dialog, Kind,
    looks::{DRAWER, MUTED_TEXT, TOAST},
    macros::component,
    theme::token,
};

component! {
    /// Sonner: short messages in the corner. An app keeps one [`Toasts`](crate::Toasts) and puts one of these on its page.
    Toaster(ToasterProps) => |props| toaster(props, &TOAST);
    /// The sheet without its title, for what brings its own.
    Panel(DrawerProps) => |props| drawer(props, &DRAWER);
}

#[derive(Props)]
pub struct AlertDialogProps {
    pub title: Str,
    pub text: Str,
    pub open: Value<bool>,
    /// The name of the button that does it.
    pub action: Str,
    #[prop(default = "Cancel".into())]
    pub cancel: Str,
    /// It destroys something: the button is red.
    #[prop(default)]
    pub danger: bool,
    /// The answer was yes. Escape and a click beside it are a no.
    #[prop(default)]
    pub on_confirm: Callback,
}

/// AlertDialog: asks before something that cannot be taken back.
#[derive(Default)]
pub struct AlertDialog;
#[view]
impl View for AlertDialog {
    type Props = AlertDialogProps;
    fn render(&self, props: Props<AlertDialogProps>) -> Template {
        let actions = Children::new({
            let props = props.clone();
            move || {
                template! {
                    <Button on:click={|_| props.open().set(false)}>{props.cancel()}</Button>
                    <Button
                        kind={if props.danger() { Kind::Danger } else { Kind::Primary }}
                        on:click={|_| { props.open().set(false); props.on_confirm().call(()) }}
                    >{props.action()}</Button>
                }
            }
        });
        template! {
            <Dialog title={props.title()} open={props.open()} actions={actions.clone()}>
                <text style={MUTED_TEXT}>{props.text()}</text>
            </Dialog>
        }
    }
}

#[derive(Props)]
pub struct SheetProps {
    pub title: Str,
    #[prop(default = "".into())]
    pub detail: Str,
    pub open: Value<bool>,
    /// A `Sheet` comes from the end unless told otherwise. A `Drawer` always comes from below.
    #[prop(default = Side::End)]
    pub side: Side,
    /// SheetFooter: at the bottom, one under the other.
    #[prop(default)]
    pub actions: Children,
    #[prop(default = Style::NONE)]
    pub style: Style,
    #[prop(default)]
    pub children: Children,
}

fn sheet(props: Props<SheetProps>, side: Side, has_handle: bool) -> Template {
    template! {
        <Panel label={props.title()} open={props.open()} side={side} style={props.style()}>
            {has_handle.then(|| template! { <box style={HANDLE} /> })}
            <box style={HEAD}>
                <box style={TEXTS}>
                    <text role="heading" style={TITLE}>{props.title()}</text>
                    {(!props.detail().is_empty()).then(|| template! { <text style={MUTED_TEXT}>{props.detail()}</text> })}
                </box>
                {(!has_handle).then(|| template! {
                    <button label="Close" style={CLOSE} on:click={|_| props.open().set(false)}>
                        <icon path="M6 6l12 12M18 6L6 18" stroke={2.0} style={CROSS} />
                    </button>
                })}
            </box>
            {props.children()}
            <box style={FOOT}>{props.actions()}</box>
        </Panel>
    }
}
const HANDLE: Style =
    css! { flex-shrink: 0; align-self: center; width: 100px; height: 8px; border-radius: 4px; background: $muted; };
const HEAD: Style = css! { display: flex; align-items: flex-start; gap: 16px; };
const TEXTS: Style = css! { display: flex; flex-direction: column; flex: 1; gap: 6px; min-width: 0; };
const TITLE: Style = css! { font-family: $sans; font-size: 16px; line-height: 24px; font-weight: 600; color: $ink; };
const CLOSE: Style = css! {
    width: 24px; height: 24px; flex-shrink: 0; border-radius: 4px; cursor: default; &:hover { background: $ghost-hover; }
    &:focus-visible { outline: 3px solid $focus-ring; outline-offset: 0px; }
};
const CROSS: Style = css! { width: 16px; height: 16px; color: $text-2; };
const FOOT: Style = css! { display: flex; flex-direction: column; gap: 8px; margin-top: auto; };

component! {
    /// Sheet: a panel from an edge of the window, for a task beside the page.
    Sheet(SheetProps) => |props| { let side = props.side(); sheet(props, side, false) };
    /// Drawer: the same from below, with a handle. It cannot be dragged.
    Drawer(SheetProps) => |props| sheet(props, Side::Bottom, true);
}

#[derive(Props)]
pub struct HoverCardProps {
    /// What the card is about, for screen readers.
    pub label: Str,
    pub card: Children,
    /// Shown from the start, as for a picture of it.
    #[prop(default)]
    pub open: bool,
    #[prop(default)]
    pub children: Children,
}

/// Below what it is about, or above it where there is more room.
fn near(anchor: &ElementRef) -> Style {
    let (at, window) = (anchor.bounds().unwrap_or_default(), anchor.window().unwrap_or_default());
    let left = (at.center().x - WIDTH / 2.0).min(window.0 - WIDTH - 8.0).max(8.0);
    if window.1 - at.bottom() >= at.y {
        css! { left: {left}px; top: {at.bottom() + 4.0}px; }
    } else {
        css! { left: {left}px; bottom: {window.1 - at.y + 4.0}px; }
    }
}

/// HoverCard: a preview of what is behind a link, while the pointer rests on it. The pointer cannot go
/// into it, so it is not the only place for anything one has to press.
#[derive(Default)]
pub struct HoverCard;
#[view]
impl View for HoverCard {
    type Props = HoverCardProps;
    fn render(&self, props: Props<HoverCardProps>) -> Template {
        let open = Value::new(earkeep_framework::reactive::untracked(|| props.open()));
        let (anchor, measured) = (ElementRef::default(), Value::new(0u32));
        template! {
            <box
                ref={anchor} style={HUG} on:pointerenter={|_| open.set(true)} on:pointerleave={|_| open.set(false)}
                on:resize={|_| measured.update(|n| *n += 1)}
            >
                {props.children()}
                {{
                    measured.get();
                    open.get().then(|| template! {
                        <layer style={css! { pointer-events: none; }}>
                            <box role="group" label={props.label()} style={[CARD, near(&anchor)]}>{props.card()}</box>
                        </layer>
                    })
                }}
            </box>
        }
    }
}
const WIDTH: f32 = 256.0;
const HUG: Style = css! { align-self: flex-start; };
const CARD: Style = css! {
    display: flex; flex-direction: column; gap: 8px; position: absolute; width: 256px; padding: 16px; border: 1px solid $border;
    border-radius: $radius; background: $popover; box-shadow: 0 4px 6px $shadow, 0 2px 4px $shadow; transition: opacity 100ms ease 500ms;
    @starting { opacity: 0; } @leaving { opacity: 0; transition-delay: 0ms; }
};
