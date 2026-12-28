use earkeep_framework::prelude::*;
use earkeep_framework_material::*;

use super::{COLUMN, ROW};
use crate::{
    icons,
    page::{Framed, framed, small},
};

fn snacks(toast: Toast) -> Toasts {
    let toasts = Toasts::new(1);
    toasts.show(toast.stays());
    toasts
}

stories! {
    title: "Material/Communication",
    rows: {
        "Progress indicators": [progress, progress_unknown, circular_progress],
        "Loading indicator": [loading_indicator],
        "Badges": [badges],
        "Snackbar": [snackbar, snackbar_action],
        "Tooltips": [tooltip, tooltip_open, rich_tooltip, rich_tooltip_open],
        "Banners": [banners],
    }
}

#[story]
fn progress() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={COLUMN}>
                    <Progress label="Upload" value={Some(0.4)} />
                    <Progress label="Done" value={Some(1.0)} />
                    <WavyProgress label="Sync" value={Some(0.6)} />
                </box>
            }
        },
        140.0,
    )
}

#[story]
fn progress_unknown() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={COLUMN}>
                    <Progress label="Upload" />
                    <WavyProgress label="Sync" />
                </box>
            }
        },
        130.0,
    )
}

#[story]
fn circular_progress() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <CircularProgress label="Upload" value={Some(0.3)} />
                    <CircularProgress label="Sync" />
                    <CircularWavyProgress label="Export" value={Some(0.7)} />
                    <CircularWavyProgress label="Import" />
                </box>
            }
        },
        130.0,
    )
}

#[story]
fn loading_indicator() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Spinner label="Loading" />
                    <ContainedSpinner label="Refreshing" />
                </box>
            }
        },
        130.0,
    )
}

#[story]
fn badges() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Badge text="3" tone={Tone::Danger} />
                    <Badge text="999+" tone={Tone::Danger} />
                    <Badge text="New" tone={Tone::Accent} />
                    <Badge text="Draft" />
                    <Badge text="Done" tone={Tone::Success} />
                    <Badge text="Late" tone={Tone::Warning} />
                    <Dot label="New messages" />
                </box>
            }
        },
        130.0,
    )
}

#[story]
fn snackbar() -> Story<Framed> {
    small(|| template! { <Toaster toasts={snacks(Toast::new("Message sent"))} inline /> }, 110.0)
}

#[story]
fn snackbar_action() -> Story<Framed> {
    small(
        || template! { <Toaster toasts={snacks(Toast::new("Message archived").action("Undo", || {}).closable())} inline /> },
        110.0,
    )
}

#[story]
fn tooltip() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Tooltip text="Save the draft"><IconButton label="Save" icon={icons::form()} /></Tooltip>
                </box>
            }
        },
        130.0,
    )
}

#[story]
fn tooltip_open() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={[ROW, css! { padding-top: 48px; padding-left: 48px; }]}>
                    <Tooltip text="Save the draft" open><IconButton label="Save" icon={icons::form()} /></Tooltip>
                </box>
            }
        },
        140.0,
    )
}

#[story]
fn rich_tooltip_open() -> Story<Framed> {
    small(
        || {
            template! { <box><RichTooltip label="About sync" title="Sync" text="Your files are copied to every device." action="Learn more" open /></box> }
        },
        240.0,
    )
}

#[story]
fn rich_tooltip() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <RichTooltip label="About sync" title="Sync" text="Your files are copied to every device." action="Learn more" />
                </box>
            }
        },
        200.0,
    )
}

#[story]
fn banners() -> Story<Framed> {
    framed(
        || {
            template! {
                <box style={COLUMN}>
                    <Banner title="Offline" text="Changes are kept until you are back." />
                    <Banner title="Full" text="There is no room left." tone={Tone::Danger} on_close={Callback::new(|()| {})} />
                </box>
            }
        },
        200.0,
    )
}
