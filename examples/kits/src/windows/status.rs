use earkeep_framework::prelude::*;
use earkeep_framework_fluent::{token, *};

use crate::{
    icons,
    page::{BODY, Framed, LINE, small},
};

stories! {
    title: "Windows/Status, people and flyouts",
    rows: {
        "InfoBadge": [info_badge], "ProgressRing": [progress_ring], "PersonPicture": [person_picture],
        "PipsPager": [pips_pager], "Acrylic": [acrylic], "Flyout": [flyout], "TeachingTip": [teaching_tip, teaching_tip_open], "ToolTip": [tooltip_open]
    }
}

#[story]
fn info_badge() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={LINE}>
                    <InfoBadge label="Something new" />
                    <InfoBadge label="3 new" value={Some(3)} />
                    <InfoBadge label="Over 99 new" value={Some(250)} tone={Tone::Accent} />
                    <InfoBadge label="Alert" icon={icons::bell()} tone={Tone::Warning} />
                    <InfoBadge label="Error" value={Some(1)} tone={Tone::Danger} />
                    <InfoBadge label="Done" tone={Tone::Success} />
                </box>
            }
        },
        90.0,
    )
}
#[story]
fn progress_ring() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={LINE}>
                    <ProgressRing label="Loading" />
                    <ProgressRing label="Quarter" value={Some(0.25)} />
                    <ProgressRing label="Most" value={Some(0.75)} />
                    <ProgressRing label="Large" size={60.0} value={Some(0.5)} />
                </box>
            }
        },
        110.0,
    )
}
#[story]
fn person_picture() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={LINE}>
                    <PersonPicture name="Ada Lovelace" />
                    <PersonPicture name="Grace Hopper" size={48.0} badge={Some(3)} />
                    <PersonPicture name="Linus" size={32.0} />
                </box>
            }
        },
        140.0,
    )
}
#[story]
fn pips_pager() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={LINE}>
                    <PipsPager label="Photos" pages={10usize} bind={Value::new(3)} />
                    <PipsPager label="Slides" pages={4usize} bind={Value::new(0)} buttons={false} />
                    <PipsPager label="Upright" pages={4usize} bind={Value::new(1)} vertical />
                </box>
            }
        },
        180.0,
    )
}
#[story]
fn flyout() -> Story<Framed> {
    small(
        || {
            let open = Value::new(true);
            let toggle = open.clone();
            template! {
                <Flyout label="Empty the bin" open={open.clone()} trigger={Children::new({
                    let toggle = toggle.clone();
                    move || {
                        let toggle = toggle.clone();
                        template! { <Button on:click={|_| toggle.set(true)}>"Empty the bin"</Button> }
                    }
                })}>
                    <text style={BODY}>"All items will be removed. Do you want to continue?"</text>
                    <Button>"Yes, empty it"</Button>
                </Flyout>
            }
        },
        260.0,
    )
}
#[story]
fn teaching_tip() -> Story<Framed> {
    small(
        || {
            template! {
                <TeachingTip
                    title="Save automatically" text="We save your changes as you go, so you never have to." open={Value::new(true)}
                    icon={icons::star()} action="Got it"
                >
                    <Button>"Save"</Button>
                </TeachingTip>
            }
        },
        260.0,
    )
}

/// Acrylic is only seen over something: it blurs what is behind it.
#[story]
fn acrylic() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={STAGE}>
                    <box style={ORANGE} />
                    <box style={BLUE} />
                    <box style={GREEN} />
                    <text style={LARGE}>"Behind the glass"</text>
                    <box style={[ON_TOP, style::ACRYLIC]}>
                        <text style={BODY}>"Acrylic: blur and saturation over what is behind."</text>
                        <Button>"A button on it"</Button>
                    </box>
                </box>
            }
        },
        260.0,
    )
}
const STAGE: Style = css! { display: flex; position: relative; height: 200px; overflow: hidden; };
const ORANGE: Style = css! { position: absolute; left: 20px; top: 10px; width: 180px; height: 180px; border-radius: 90px; background: #ff7a00; };
const BLUE: Style =
    css! { position: absolute; left: 170px; top: 40px; width: 160px; height: 150px; background: #0066ff; };
const GREEN: Style = css! { position: absolute; left: 310px; top: 0; width: 120px; height: 120px; border-radius: 60px; background: #00b050; };
const LARGE: Style = css! { position: absolute; left: 40px; top: 90px; font-family: $sans; font-size: 28px; font-weight: 700; color: #000000; };
const ON_TOP: Style = css! {
    display: flex; flex-direction: column; gap: 12px; position: absolute; left: 110px; top: 30px; width: 260px; padding: 16px;
    border: 1px solid $flyout-edge; border-radius: $radius-panel; box-shadow: 0 8px 16px $shadow;
};
#[story]
fn teaching_tip_open() -> Story<Framed> {
    small(
        || {
            super::stage(270.0, || {
                template! { <box style={super::PANEL}><TeachingTip
                    title="Save from here" text="Your work is kept as you type." open={Value::new(true)}
                >
                    <Button>"Save"</Button>
                </TeachingTip></box> }
            })
        },
        270.0,
    )
}
#[story]
fn tooltip_open() -> Story<Framed> {
    small(
        || {
            super::stage(
                130.0,
                || template! { <box style={super::PANEL}><Tooltip text="Only the important ones" open><Button>"Rest here"</Button></Tooltip></box> },
            )
        },
        130.0,
    )
}
