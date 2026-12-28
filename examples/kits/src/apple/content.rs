use earkeep_framework::prelude::*;
use earkeep_framework_apple::*;

use super::{ROW, TOP, WIDE};
use crate::{
    icons,
    page::{Framed, small},
};

stories! {
    title: "Apple/Content",
    rows: {
        "Charts": [bar_chart, line_chart, area_chart, point_chart],
        "Image views": [image_view],
        "Text views": [text_view, text_view_read_only],
    }
}

fn chart(mark: Mark) -> Story<Framed> {
    small(
        move || {
            let data = [("Mon", 12.0), ("Tue", 19.0), ("Wed", 7.0), ("Thu", 22.0), ("Fri", 16.0)];
            let data: Vec<(String, f64)> = data.map(|(d, v)| (d.to_owned(), v)).to_vec();
            template! { <Chart label="Meetings per day" data={data.clone()} mark={mark} /> }
        },
        180.0,
    )
}
#[story]
fn bar_chart() -> Story<Framed> {
    chart(Mark::Bar)
}
#[story]
fn line_chart() -> Story<Framed> {
    chart(Mark::Line)
}
#[story]
fn area_chart() -> Story<Framed> {
    chart(Mark::Area)
}
#[story]
fn point_chart() -> Story<Framed> {
    chart(Mark::Point)
}

#[story]
fn image_view() -> Story<Framed> {
    small(
        || template! { <box style={TOP}><ImageView label="A star" src={Picture::from(icons::star())} /></box> },
        130.0,
    )
}

#[story]
fn text_view() -> Story<Framed> {
    small(
        || {
            template! {
                <TextView label="Notes" bind={Value::new("Agreed to ship on Friday.\nSam writes the summary.".to_owned())} />
            }
        },
        160.0,
    )
}
#[story]
fn text_view_read_only() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <TextView label="Licence" readonly style={WIDE} bind={Value::new("Read and copy, but not change.".to_owned())} />
                </box>
            }
        },
        160.0,
    )
}
