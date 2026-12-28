use earkeep_framework::prelude::*;
use earkeep_framework_apple::*;

use super::{ROW, TOP};
use crate::{
    icons,
    page::{Framed, small},
};

stories! {
    title: "Apple/Status",
    rows: {
        "Gauges": [gauge],
        "Level indicators": [capacity, capacity_discrete, relevance],
        "Progress indicators": [progress, progress_unknown, circular_progress, spinner],
        "Rating indicators": [rating, rating_read_only],
        "Badges and banners": [badge, banner, tooltip, tooltip_open],
        "Cards": [card],
    }
}

#[story]
fn gauge() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Gauge label="Battery" value={0.72} />
                    <Gauge label="Temperature" value={21.0} min={0.0} max={40.0} text="21°" low="0" high="40" />
                </box>
            }
        },
        110.0,
    )
}
#[story]
fn capacity() -> Story<Framed> {
    small(
        || {
            template! {
                <LevelIndicator label="Disk, fine" value={4.0} />
                <LevelIndicator label="Disk, filling up" value={8.0} warning={7.0} critical={9.0} />
                <LevelIndicator label="Disk, full" value={10.0} warning={7.0} critical={9.0} />
            }
        },
        110.0,
    )
}
#[story]
fn capacity_discrete() -> Story<Framed> {
    small(|| template! { <LevelIndicator label="Signal" level={Level::Discrete} value={6.0} /> }, 60.0)
}
#[story]
fn relevance() -> Story<Framed> {
    small(
        || template! { <box style={ROW}><LevelIndicator label="Relevance" level={Level::Relevance} value={7.0} /></box> },
        60.0,
    )
}
#[story]
fn progress() -> Story<Framed> {
    small(|| template! { <Progress label="Copying" value={Some(0.4)} /> }, 60.0)
}
#[story]
fn progress_unknown() -> Story<Framed> {
    small(|| template! { <Progress label="Looking for devices" /> }, 60.0)
}
#[story]
fn circular_progress() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <CircularProgress label="Downloading" value={Some(0.65)} />
                    <CircularProgress label="Waiting" />
                </box>
            }
        },
        60.0,
    )
}
#[story]
fn spinner() -> Story<Framed> {
    small(|| template! { <box style={ROW}><Spinner /></box> }, 60.0)
}
#[story]
fn rating() -> Story<Framed> {
    small(|| template! { <box style={ROW}><RatingIndicator label="Rating" bind={Value::new(3)} /></box> }, 60.0)
}
#[story]
fn rating_read_only() -> Story<Framed> {
    small(
        || template! { <box style={ROW}><RatingIndicator label="Average rating" readonly bind={Value::new(4)} /></box> },
        60.0,
    )
}
#[story]
fn badge() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    {Tone::ALL.map(|tone| template! { <Badge tone={tone} text={format!("{tone:?}")} /> }).into_iter().collect::<Vec<_>>()}
                </box>
            }
        },
        60.0,
    )
}
#[story]
fn banner() -> Story<Framed> {
    small(
        || {
            template! {
                <Banner tone={Tone::Warning} title="The disk is almost full" text="Free some space." on_close={Callback::new(|_| ())} />
            }
        },
        110.0,
    )
}
#[story]
fn tooltip() -> Story<Framed> {
    small(
        || template! { <box style={TOP}><Tooltip text="Moves it to the Trash"><IconButton icon={icons::trash()} label="Delete" /></Tooltip></box> },
        110.0,
    )
}
#[story]
fn tooltip_open() -> Story<Framed> {
    small(
        || template! { <box style={MIDDLE}><Tooltip text="Moves it to the Trash" open><IconButton icon={icons::trash()} label="Delete" /></Tooltip></box> },
        110.0,
    )
}
const MIDDLE: Style = css! { display: flex; justify-content: center; padding: 16px; };

#[story]
fn card() -> Story<Framed> {
    small(|| template! { <Card><Label text="A surface for things that belong together." /></Card> }, 90.0)
}
