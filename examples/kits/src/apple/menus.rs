use earkeep_framework::prelude::*;
use earkeep_framework_apple::{token, *};

use super::{ROW, TOP, texts};
use crate::{
    icons,
    page::{Framed, framed, small},
};

stories! {
    title: "Apple/Menus and actions",
    rows: {
        "Buttons": [buttons, buttons_disabled, control_sizes, glass_buttons, help_and_square_buttons],
        "Toggle and control groups": [toggle_button, control_group],
        "Context menus": [context_menu, context_menu_open],
        "Pop-up buttons": [pop_up_button, pop_up_button_open],
        "Pull-down buttons": [pull_down_button, pull_down_button_open],
        "Menu bar": [menu_bar, menu_bar_open],
        "Toolbars": [toolbar],
        "Activity views": [activity_view],
    }
}

#[story]
fn buttons() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Button kind={Kind::Primary}>"Primary"</Button>
                    <Button>"Normal"</Button>
                    <Button kind={Kind::Plain}>"Plain"</Button>
                    <Button kind={Kind::Danger}>"Delete"</Button>
                    <Button icon={icons::plus()}>"New"</Button>
                    <IconButton icon={icons::bell()} label="Notifications" />
                </box>
            }
        },
        120.0,
    )
}
#[story]
fn buttons_disabled() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Button kind={Kind::Primary} disabled>"Primary"</Button>
                    <Button disabled>"Normal"</Button>
                    <Button kind={Kind::Plain} disabled>"Plain"</Button>
                    <Button kind={Kind::Danger} disabled>"Delete"</Button>
                    <IconButton icon={icons::bell()} label="Notifications" disabled />
                </box>
            }
        },
        120.0,
    )
}
#[story]
fn control_sizes() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Button size={ControlSize::ExtraSmall}>"Mini"</Button>
                    <Button size={ControlSize::Small}>"Small"</Button>
                    <Button>"Regular"</Button>
                    <Button size={ControlSize::Large}>"Large"</Button>
                    <Button kind={Kind::Primary} size={ControlSize::ExtraLarge}>"Extra large"</Button>
                </box>
            }
        },
        100.0,
    )
}
/// Over content, where glass belongs.
#[story]
fn glass_buttons() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={COLOURS}>
                    <Button style={glass::BUTTON}>"Glass"</Button>
                    <Button style={glass::PROMINENT}>"Prominent"</Button>
                    <box style={glass::CONTAINER}>
                        <ToolbarButton icon={icons::star()} label="Favourite" />
                        <ToolbarButton icon={icons::trash()} label="Delete" />
                    </box>
                </box>
            }
        },
        110.0,
    )
}
const COLOURS: Style = css! {
    display: flex; flex-wrap: wrap; align-items: center; gap: 12px; padding: 16px; border-radius: 12px;
    background: linear-gradient(to right, $accent-soft, $success-soft);
};
#[story]
fn help_and_square_buttons() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <HelpButton />
                    <box style={ROW}>
                        <SquareButton icon={icons::plus()} label="Add" />
                        <SquareButton icon={icons::trash()} label="Remove" disabled />
                    </box>
                </box>
            }
        },
        70.0,
    )
}

#[story]
fn toggle_button() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <ToggleButton label="Unread" bind={Value::new(true)} />
                    <ToggleButton label="Flagged" bind={Value::new(false)} />
                    <ToggleButton label="Archived" bind={Value::new(false)} disabled />
                </box>
            }
        },
        70.0,
    )
}
#[story]
fn control_group() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <ControlGroup label="Answer" items={vec![
                        MenuItem::new("Reply", || {}), MenuItem::new("Reply all", || {}),
                        MenuItem::new("Forward", || {}).disabled(true),
                    ]} />
                </box>
            }
        },
        70.0,
    )
}

fn entries() -> Vec<Entry> {
    vec![
        Entry::item("Open", || {}),
        Entry::Item(MenuItem::new("Copy", || {}).keys("⌘C")),
        Entry::sub("Share", vec![Entry::item("Mail", || {}), Entry::item("Messages", || {})]),
        Entry::Separator,
        Entry::check("Show hidden files", Value::new(true)),
        Entry::Item(MenuItem::new("Move to Trash", || {}).icon(icons::trash()).danger()),
    ]
}
/// Right click it, or press Shift and F10 on it. The edit menu of macOS is this too.
#[story]
fn context_menu() -> Story<Framed> {
    small(
        || {
            template! {
                <ContextMenu label="File" entries={entries()}>
                    <box style={TARGET}><Button>"Right click me"</Button></box>
                </ContextMenu>
            }
        },
        260.0,
    )
}
const TARGET: Style =
    css! { display: flex; justify-content: center; padding: 20px; border-radius: 12px; background: $soft; };

#[story]
fn pop_up_button() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={TOP}>
                    <Select label="Sort by" options={texts(["Name", "Date", "Size"])} bind={Value::new(1)} />
                </box>
            }
        },
        180.0,
    )
}
#[story]
fn pull_down_button() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={TOP}>
                    <MenuButton text="More" items={vec![
                        MenuItem::new("Rename", || {}).keys("⌘R"), MenuItem::new("Share", || {}).disabled(true),
                        MenuItem::new("Delete", || {}).icon(icons::trash()).danger(),
                    ]} />
                </box>
            }
        },
        200.0,
    )
}

/// The system's own menu bar is the app's `menu`. This one is for a window without it.
#[story]
fn menu_bar() -> Story<Framed> {
    framed(
        || {
            template! {
                <MenuBar label="Main menu" menus={vec![
                    ("File".to_owned(), entries()), ("Edit".to_owned(), entries()), ("View".to_owned(), entries()),
                ]} />
            }
        },
        260.0,
    )
}

#[story]
fn toolbar() -> Story<Framed> {
    framed(
        || {
            template! {
                <Toolbar label="Document" title="Meetings" subtitle="42 items">
                    <ToolbarGroup label="History">
                        <ToolbarButton icon={icons::star()} label="Favourite" />
                        <ToolbarButton icon={icons::bell()} label="Notify" />
                    </ToolbarGroup>
                    <ToolbarSpacer />
                    <Button style={glass::PROMINENT}>"New"</Button>
                </Toolbar>
            }
        },
        110.0,
    )
}

#[story]
fn activity_view() -> Story<Framed> {
    small(
        || {
            let activities = vec![
                MenuItem::new("Mail", || {}).icon(icons::form()),
                MenuItem::new("Messages", || {}).icon(icons::message()),
                MenuItem::new("Favourite", || {}).icon(icons::star()),
                MenuItem::new("Copy link", || {}).icon(icons::rows()),
            ];
            let trigger = Children::new(|| template! { <Button>"Share"</Button> });
            template! {
                <box style={TOP}>
                    <ActivityView label="Share" subject="Minutes.md" activities={activities.clone()} open={Value::new(true)} trigger={trigger.clone()} />
                </box>
            }
        },
        220.0,
    )
}

#[story]
fn context_menu_open() -> Story<Framed> {
    small(
        || {
            template! {
                <ContextMenu label="File" open entries={entries()}>
                    <box style={TARGET}><Button>"Right click me"</Button></box>
                </ContextMenu>
            }
        },
        260.0,
    )
}

/// The chosen item lies over the button.
#[story]
fn pop_up_button_open() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={DOWN}>
                    <Select label="Sort by" options={texts(["Name", "Date", "Size"])} bind={Value::new(1)} open />
                </box>
            }
        },
        180.0,
    )
}
const DOWN: Style = css! { display: flex; align-items: flex-start; padding: 24px; };

#[story]
fn pull_down_button_open() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={TOP}>
                    <MenuButton text="More" open={Some(Value::new(true))} items={vec![
                        MenuItem::new("Rename", || {}).keys("⌘R"), MenuItem::new("Share", || {}).disabled(true),
                        MenuItem::new("Delete", || {}).icon(icons::trash()).danger(),
                    ]} />
                </box>
            }
        },
        200.0,
    )
}

#[story]
fn menu_bar_open() -> Story<Framed> {
    framed(
        || template! { <MenuBar label="Main menu" open={Some(0)} menus={vec![("File".to_owned(), entries()), ("Edit".to_owned(), entries())]} /> },
        260.0,
    )
}
