use earkeep_framework::prelude::*;
use earkeep_framework_shadcn::*;

use super::ROW;
use crate::{
    icons,
    page::{BODY, Framed, small},
};

stories! {
    title: "shadcn/Overlays",
    rows: {
        "Alert dialog": [alert_dialog, alert_dialog_danger],
        "Drawer": [drawer],
        "Hover card": [hover_card, hover_card_open],
        "Popover": [popover, popover_open],
        "Sheet": [sheet, sheet_start],
        "Sonner": [toasts, toast_on_a_press],
        "Tooltip": [tooltip_open],
    }
}

#[story]
fn alert_dialog() -> Story<Framed> {
    small(
        || template! { <AlertDialog title="Leave without saving?" text="What you have typed is lost." action="Leave" open={Value::new(true)} /> },
        260.0,
    )
}
#[story]
fn alert_dialog_danger() -> Story<Framed> {
    small(
        || {
            template! {
                <AlertDialog
                    title="Are you absolutely sure?" text="This deletes your account and everything in it. It cannot be undone."
                    action="Delete" danger open={Value::new(true)}
                />
            }
        },
        260.0,
    )
}

fn goal() -> Children {
    Children::new(|| template! { <Button kind={Kind::Primary}>"Save"</Button><Button>"Cancel"</Button> })
}
#[story]
fn sheet() -> Story<Framed> {
    small(
        || {
            template! {
                <Sheet title="Edit profile" detail="Save when you are done." open={Value::new(true)} actions={goal()}>
                    <TextField label="Name" bind={Value::new("Ada Lovelace".to_owned())} />
                </Sheet>
            }
        },
        380.0,
    )
}
#[story]
fn sheet_start() -> Story<Framed> {
    small(
        || template! { <Sheet title="Menu" side={Side::Start} open={Value::new(true)}><text style={BODY}>"The places of the app."</text></Sheet> },
        260.0,
    )
}
#[story]
fn drawer() -> Story<Framed> {
    small(
        || {
            template! {
                <Drawer title="Move goal" detail="Set how much you move in a day." open={Value::new(true)} actions={goal()}>
                    <Slider label="Minutes" max={60.0} bind={Value::new(35.0)} />
                </Drawer>
            }
        },
        360.0,
    )
}

fn who() -> Children {
    Children::new(|| {
        template! {
            <box style={ROW}><Avatar name="Ada Lovelace" /><text style={BODY}>"Ada Lovelace"</text></box>
            <text style={BODY}>"Joined in December 1843."</text>
        }
    })
}
/// Rest the pointer on it.
#[story]
fn hover_card() -> Story<Framed> {
    small(
        || template! { <HoverCard label="Ada Lovelace" card={who()}><LinkButton>"@ada"</LinkButton></HoverCard> },
        200.0,
    )
}
#[story]
fn hover_card_open() -> Story<Framed> {
    small(
        || template! { <HoverCard label="Ada Lovelace" card={who()} open><LinkButton>"@ada"</LinkButton></HoverCard> },
        200.0,
    )
}

/// Press the button for it.
#[story]
fn popover() -> Story<Framed> {
    small(
        || {
            let open = Value::new(false);
            let show = open.clone();
            let trigger = Children::new(move || {
                let show = show.clone();
                template! { <Button on:click={|_| show.set(true)}>"Dimensions"</Button> }
            });
            template! {
                <Popover label="Dimensions" open={open.clone()} trigger={trigger.clone()}>
                    <TextField label="Width" bind={Value::new("100%".to_owned())} />
                </Popover>
            }
        },
        220.0,
    )
}
#[story]
fn popover_open() -> Story<Framed> {
    small(
        || {
            template! {
                <Popover label="Dimensions" open={Value::new(true)} trigger={Children::new(|| template! { <Button>"Dimensions"</Button> })}>
                    <TextField label="Width" bind={Value::new("100%".to_owned())} />
                    <TextField label="Height" bind={Value::new("25px".to_owned())} />
                </Popover>
            }
        },
        260.0,
    )
}

#[story]
fn toasts() -> Story<Framed> {
    small(
        || {
            let toasts = Toasts::new(3);
            toasts.show(Toast::new("Event has been created").detail("Sunday at 9:00").action("Undo", || {}));
            toasts.show(Toast::new("Profile saved").icon(icons::star()).closable().stays());
            toasts.show(Toast::new("Could not send").tone(Tone::Danger).stays());
            template! { <Toaster toasts={toasts.clone()} /> }
        },
        280.0,
    )
}
/// Press it for one that goes by itself. Its time stands still under the pointer.
#[story]
fn toast_on_a_press() -> Story<Framed> {
    small(
        || {
            let toasts = Toasts::new(3);
            let more = toasts.clone();
            template! {
                <box style={ROW}><Button on:click={|_| { more.show(Toast::new("Event has been created")); }}>"Show a toast"</Button></box>
                <Toaster toasts={toasts.clone()} />
            }
        },
        260.0,
    )
}
#[story]
fn tooltip_open() -> Story<Framed> {
    small(
        || template! { <box style={ROW}><Tooltip text="Add to library" open><Button>"Rest here"</Button></Tooltip></box> },
        120.0,
    )
}
