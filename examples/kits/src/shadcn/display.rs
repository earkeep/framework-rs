use earkeep_framework::prelude::*;
use earkeep_framework_shadcn::*;

use super::{ROW, TOP, texts};
use crate::{
    icons,
    page::{BODY, Framed, small},
};

stories! {
    title: "shadcn/Display",
    rows: {
        "Accordion": [accordion, accordion_multiple],
        "Avatar": [avatars, avatar_group],
        "Badge": [badge_outline],
        "Card": [card_with_header],
        "Empty": [empty],
        "Kbd": [kbd],
        "Separator": [separators],
        "Skeleton": [skeleton],
        "Spinner": [spinner_in_a_button],
        "Table": [table, table_sorted_and_selected],
    }
}

fn questions() -> Vec<(String, Children)> {
    [
        ("Is it accessible?", "Yes. Each heading is a button that says whether it is open."),
        ("Is it styled?", "Yes, by tokens alone."),
        ("Is it animated?", "The chevron turns. What opens is there at once."),
    ]
    .map(|(title, text)| (title.to_owned(), Children::new(move || template! { <text style={BODY}>{text}</text> })))
    .to_vec()
}
/// Opening one closes the other.
#[story]
fn accordion() -> Story<Framed> {
    small(|| template! { <Accordion items={questions()} open={Value::new(vec![0])} /> }, 230.0)
}
#[story]
fn accordion_multiple() -> Story<Framed> {
    small(|| template! { <Accordion items={questions()} multiple open={Value::new(vec![0, 1])} /> }, 270.0)
}
#[story]
fn avatars() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Avatar name="Ada Lovelace" size={ControlSize::Small} />
                    <Avatar name="Grace Hopper" />
                    <Avatar name="Alan Turing" size={ControlSize::Large} badge="Online" />
                    <Avatar name="A star" picture={Some(icons::star().into())} />
                </box>
            }
        },
        90.0,
    )
}
#[story]
fn avatar_group() -> Story<Framed> {
    small(
        || template! { <AvatarGroup label="Members" names={texts(["Ada Lovelace", "Grace Hopper", "Alan Turing", "Edsger Dijkstra", "Barbara Liskov"])} /> },
        80.0,
    )
}
#[story]
fn badge_outline() -> Story<Framed> {
    small(|| template! { <box style={ROW}><OutlineBadge text="Draft" /><OutlineBadge text="v0.1.0" /></box> }, 70.0)
}
#[story]
fn card_with_header() -> Story<Framed> {
    small(
        || {
            template! {
                <Card>
                    <CardHeader title="Log in" detail="With the address you signed up with."><LinkButton>"Sign up"</LinkButton></CardHeader>
                    <TextField label="Email" placeholder="ada@example.com" bind={Value::default()} />
                    <Button kind={Kind::Primary}>"Log in"</Button>
                </Card>
            }
        },
        280.0,
    )
}
#[story]
fn empty() -> Story<Framed> {
    small(
        || {
            template! {
                <Empty icon={Some(icons::rows().into())} title="No projects yet" detail="Create one, or bring one that you have.">
                    <Button kind={Kind::Primary}>"Create a project"</Button>
                    <Button>"Import"</Button>
                </Empty>
            }
        },
        260.0,
    )
}
#[story]
fn kbd() -> Story<Framed> {
    small(
        || template! { <box style={ROW}><Kbd keys={texts(["⌘", "K"])} /><Kbd keys={texts(["Ctrl", "Shift", "P"])} /><Kbd keys={texts(["Esc"])} /></box> },
        70.0,
    )
}
#[story]
fn separators() -> Story<Framed> {
    small(
        || {
            template! {
                <Separator />
                <Separator text="or continue with" />
                <box style={TOP}>
                    <text style={BODY}>"Blog"</text><Separator vertical /><text style={BODY}>"Docs"</text><Separator vertical /><text style={BODY}>"Source"</text>
                </box>
            }
        },
        120.0,
    )
}
#[story]
fn skeleton() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Skeleton style={css! { width: 48px; height: 48px; border-radius: 24px; }} />
                    <box style={css! { display: flex; flex-direction: column; gap: 8px; }}>
                        <Skeleton style={css! { width: 250px; height: 16px; }} />
                        <Skeleton style={css! { width: 200px; height: 16px; }} />
                    </box>
                </box>
            }
        },
        100.0,
    )
}
#[story]
fn spinner_in_a_button() -> Story<Framed> {
    small(|| template! { <box style={ROW}><Button disabled><Spinner />"Saving"</Button></box> }, 80.0)
}

fn columns() -> Vec<Column> {
    vec![Column::new("Invoice").width(120.0), Column::new("Method"), Column::new("Amount").width(110.0).end()]
}
fn invoices() -> Vec<OutlineRow> {
    [("INV001", "Card", 250.0), ("INV002", "Transfer", 150.0), ("INV003", "Card", 350.0)]
        .map(|(key, method, amount)| {
            OutlineRow::new(key, [key.to_owned(), method.to_owned(), format!("{amount:.2}")]).order([
                f64::NAN,
                f64::NAN,
                amount,
            ])
        })
        .to_vec()
}
/// Press a heading to sort, and pull the edge of a column to change its width.
#[story]
fn table() -> Story<Framed> {
    small(|| template! { <Table label="Invoices" columns={columns()} rows={invoices()} /> }, 200.0)
}
#[story]
fn table_sorted_and_selected() -> Story<Framed> {
    small(
        || {
            template! {
                <Table
                    label="Invoices" columns={columns()} rows={invoices()} multiple selected={Value::new(texts(["INV001", "INV003"]))}
                    sort={Value::new(Some(Sort { column: 2, descending: true }))}
                />
            }
        },
        200.0,
    )
}
