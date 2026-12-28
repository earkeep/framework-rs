use earkeep_framework::prelude::*;
use earkeep_framework_shadcn::*;

use super::{ROW, texts};
use crate::{
    icons,
    page::{Framed, small},
};

stories! {
    title: "shadcn/Actions",
    rows: {
        "Button": [button_variants, button_sizes, button_round],
        "Icon button": [icon_button_sizes],
        "Button group": [button_group],
        "Toggle": [toggle, toggle_outlined],
        "Toggle group": [toggle_group],
        "Context menu": [context_menu, context_menu_open],
        "Menubar": [menubar, menubar_open],
        "Command": [command, command_nothing_found, command_dialog],
    }
}

/// The two that no other kit has.
#[story]
fn button_variants() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <SecondaryButton>"Secondary"</SecondaryButton>
                    <SecondaryButton icon={icons::star()}>"Star"</SecondaryButton>
                    <LinkButton>"Link"</LinkButton>
                    <SecondaryButton disabled>"Off"</SecondaryButton>
                </box>
            }
        },
        80.0,
    )
}
#[story]
fn button_sizes() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Button size={ControlSize::ExtraSmall}>"Extra small"</Button>
                    <Button size={ControlSize::Small}>"Small"</Button>
                    <Button>"Default"</Button>
                    <Button size={ControlSize::Large}>"Large"</Button>
                </box>
            }
        },
        90.0,
    )
}
#[story]
fn button_round() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Button kind={Kind::Primary} corners={Corners::Round}>"Get started"</Button>
                    <IconButton label="Add" icon={icons::plus()} corners={Corners::Round} />
                </box>
            }
        },
        80.0,
    )
}
#[story]
fn icon_button_sizes() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <IconButton label="Add, extra small" icon={icons::plus()} size={ControlSize::ExtraSmall} />
                    <IconButton label="Add, small" icon={icons::plus()} size={ControlSize::Small} />
                    <IconButton label="Add" icon={icons::plus()} />
                    <IconButton label="Add, large" icon={icons::plus()} size={ControlSize::Large} />
                </box>
            }
        },
        80.0,
    )
}
#[story]
fn button_group() -> Story<Framed> {
    small(
        || {
            template! {
                <ButtonGroup label="Message" actions={vec![
                    MenuItem::new("Archive", || {}), MenuItem::new("Report", || {}),
                    MenuItem::new("Snooze", || {}).icon(icons::bell()).disabled(true),
                ]} />
            }
        },
        80.0,
    )
}
#[story]
fn toggle() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Toggle label="Bold" bind={Value::new(false)} />
                    <Toggle label="Italic" bind={Value::new(true)} />
                    <Toggle label="Starred" icon={icons::star()} bind={Value::new(true)} />
                    <Toggle label="Locked" bind={Value::new(false)} disabled />
                </box>
            }
        },
        80.0,
    )
}
#[story]
fn toggle_outlined() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Toggle label="Small" outlined size={ControlSize::Small} bind={Value::new(false)} />
                    <Toggle label="Default" outlined bind={Value::new(true)} />
                    <Toggle label="Large" outlined size={ControlSize::Large} bind={Value::new(false)} />
                </box>
            }
        },
        80.0,
    )
}
/// Any number of them can be on. The arrow keys go between them.
#[story]
fn toggle_group() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <ToggleGroup label="Text style" options={texts(["Bold", "Italic", "Underline"])} bind={Value::new(vec![0, 2])} />
                    <ToggleGroup
                        label="Show" options={texts(["Starred", "Notified"])} icons={vec![icons::star().into(), icons::bell().into()]}
                        bind={Value::new(vec![1])}
                    />
                </box>
            }
        },
        80.0,
    )
}

fn edit() -> Vec<Entry> {
    vec![
        Entry::Item(MenuItem::new("Back", || {}).keys("⌘[")),
        Entry::Item(MenuItem::new("Forward", || {}).keys("⌘]").disabled(true)),
        Entry::sub("More tools", vec![Entry::item("Save page", || {}), Entry::item("Name window", || {})]),
        Entry::Separator,
        Entry::check("Show bookmarks", Value::new(true)),
        Entry::Separator,
        Entry::Item(MenuItem::new("Delete", || {}).danger()),
    ]
}
/// Press it with the other button of the mouse, or Shift+F10.
#[story]
fn context_menu() -> Story<Framed> {
    small(
        || template! { <box style={ROW}><ContextMenu label="Page" entries={edit()}><Button>"Right click here"</Button></ContextMenu></box> },
        300.0,
    )
}
#[story]
fn context_menu_open() -> Story<Framed> {
    small(
        || template! { <box style={ROW}><ContextMenu label="Page" entries={edit()} open><Button>"Right click here"</Button></ContextMenu></box> },
        300.0,
    )
}

fn menus() -> Vec<(String, Vec<Entry>)> {
    let profiles = Value::new(1);
    vec![
        ("File".to_owned(), edit()),
        (
            "Profiles".to_owned(),
            vec![
                Entry::Header("People".to_owned()),
                Entry::radio("Ada", profiles.clone(), 0),
                Entry::radio("Grace", profiles, 1),
            ],
        ),
    ]
}
#[story]
fn menubar() -> Story<Framed> {
    small(|| template! { <MenuBar label="Menu" menus={menus()} /> }, 300.0)
}
#[story]
fn menubar_open() -> Story<Framed> {
    small(|| template! { <MenuBar label="Menu" menus={menus()} open={Some(1)} /> }, 220.0)
}

fn commands() -> Vec<CommandGroup> {
    vec![
        CommandGroup::new(
            "Suggestions",
            vec![
                MenuItem::new("Write a message", || {}).icon(icons::form()),
                MenuItem::new("Search starred", || {}).icon(icons::star()),
                MenuItem::new("Calculator", || {}).icon(icons::rows()).disabled(true),
            ],
        ),
        CommandGroup::new(
            "Settings",
            vec![
                MenuItem::new("Notifications", || {}).icon(icons::bell()).keys("⌘N"),
                MenuItem::new("Preferences", || {}).icon(icons::sliders()).keys("⌘,"),
            ],
        ),
    ]
}
/// Type to find, the arrow keys to choose, Enter to run.
#[story]
fn command() -> Story<Framed> {
    small(|| template! { <Command label="Commands" groups={commands()} /> }, 320.0)
}
#[story]
fn command_nothing_found() -> Story<Framed> {
    small(
        || template! { <Command label="Commands" groups={commands()} query={Value::new("print".to_owned())} /> },
        160.0,
    )
}
#[story]
fn command_dialog() -> Story<Framed> {
    small(|| template! { <CommandDialog label="Commands" groups={commands()} open={Value::new(true)} /> }, 400.0)
}
