use earkeep_framework::prelude::*;
use earkeep_framework_material::*;

use super::{COLUMN, ROW, TOP};
use crate::{
    icons,
    page::{Framed, framed, small},
};
use earkeep_framework_material::token;

const CARD: Style = css! { width: 180px; };
const TALL: Style = css! { display: flex; justify-content: flex-end; height: 240px; };

fn card(title: &'static str) -> Template {
    template! {
        <text style={typography::TITLE_MEDIUM}>{title}</text>
        <text style={typography::BODY_MEDIUM}>"Meeting notes"</text>
    }
}
fn answers() -> Template {
    template! {
        <Button kind={Kind::Plain}>"Cancel"</Button>
        <Button kind={Kind::Plain}>"Discard"</Button>
    }
}
fn photos() -> Vec<(String, Style)> {
    vec![
        ("Harbour".to_owned(), css! { background: $primary-container; }),
        ("Forest".to_owned(), css! { background: $tertiary-container; }),
        ("Hills".to_owned(), css! { background: $secondary-container; }),
        ("Lake".to_owned(), css! { background: $surface-highest; }),
    ]
}

stories! {
    title: "Material/Containment",
    rows: {
        "Cards": [cards],
        "Lists": [lists],
        "Dialogs": [dialog, full_screen_dialog],
        "Sheets": [bottom_sheet, bottom_sheet_half, side_sheet, side_sheet_standard],
        "Carousel": [carousel, carousel_hero, carousel_uncontained, carousel_full_screen],
        "Divider": [dividers],
    }
}

#[story]
fn cards() -> Story<Framed> {
    framed(
        || {
            template! {
                <box style={TOP}>
                    <Card style={CARD}>{card("Outlined")}</Card>
                    <FilledCard style={CARD}>{card("Filled")}</FilledCard>
                    <ElevatedCard style={CARD}>{card("Elevated")}</ElevatedCard>
                </box>
            }
        },
        180.0,
    )
}

#[story]
fn lists() -> Story<Framed> {
    small(
        || {
            template! {
                <Rows label="Settings">
                    <Row title="Wi-Fi" detail="Home" icon={icons::sliders()} on_click={Callback::new(|()| {})} />
                    <Row title="Sync"><Switch label="Sync" bind={Value::new(true)} /></Row>
                    <Row title="Version" detail="1.0" />
                </Rows>
            }
        },
        240.0,
    )
}

#[story]
fn dialog() -> Story<Framed> {
    small(
        || {
            template! {
                <Dialog title="Discard the draft?" open={Value::new(true)} actions={Children::new(answers)}>
                    <text>"What you wrote will be lost."</text>
                </Dialog>
            }
        },
        320.0,
    )
}

#[story]
fn bottom_sheet() -> Story<Framed> {
    small(
        || template! { <BottomSheet title="Share" open={Value::new(true)}><text>"Who to share with"</text></BottomSheet> },
        360.0,
    )
}

#[story]
fn side_sheet() -> Story<Framed> {
    small(
        || template! { <SideSheet title="Details" open={Value::new(true)}><text>"Made on Friday"</text></SideSheet> },
        360.0,
    )
}

#[story]
fn side_sheet_standard() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={TALL}>
                    <SideSheet title="Details" open={Value::new(true)} standard><text>"Made on Friday"</text></SideSheet>
                </box>
            }
        },
        280.0,
    )
}

#[story]
fn carousel() -> Story<Framed> {
    framed(|| template! { <Carousel label="Photos" items={photos()} /> }, 260.0)
}

#[story]
fn carousel_hero() -> Story<Framed> {
    framed(|| template! { <Carousel label="Photos" items={photos()} layout={CarouselLayout::Hero} /> }, 260.0)
}

#[story]
fn carousel_uncontained() -> Story<Framed> {
    framed(|| template! { <Carousel label="Photos" items={photos()} layout={CarouselLayout::Uncontained} /> }, 260.0)
}

#[story]
fn carousel_full_screen() -> Story<Framed> {
    small(|| template! { <Carousel label="Photos" items={photos()} layout={CarouselLayout::FullScreen} /> }, 440.0)
}

#[story]
fn full_screen_dialog() -> Story<Framed> {
    small(
        || {
            template! {
                <FullScreenDialog title="New event" action="Save" open={Value::new(true)}>
                    <OutlinedTextField label="Event name" bind={Value::new(String::new())} />
                    <OutlinedTextField label="Place" bind={Value::new("Office".to_owned())} />
                </FullScreenDialog>
            }
        },
        420.0,
    )
}

#[story]
fn bottom_sheet_half() -> Story<Framed> {
    small(
        || template! { <BottomSheet title="Share" half open={Value::new(true)}><text>"Who to share with"</text></BottomSheet> },
        360.0,
    )
}

#[story]
fn dividers() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={COLUMN}>
                    <text>"Above"</text>
                    <Divider />
                    <text>"Between"</text>
                    <Divider inset />
                    <box style={ROW}><text>"Left"</text><Divider vertical /><text>"Right"</text></box>
                </box>
            }
        },
        180.0,
    )
}
