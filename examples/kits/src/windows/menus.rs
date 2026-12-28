use earkeep_framework::prelude::*;
use earkeep_framework_fluent::*;

use crate::{
    icons,
    page::{Framed, LINE, small},
};

stories! {
    title: "Windows/Menus and toolbars",
    rows: {
        "CommandBar": [command_bar, command_bar_labels, command_bar_overflow, command_bar_open],
        "CommandBarFlyout": [command_bar_flyout, command_bar_flyout_open], "MenuBar": [menu_bar, menu_bar_open],
        "MenuFlyout": [context_menu, context_menu_open]
    }
}

fn commands() -> Vec<Command> {
    vec![
        Command::new("Add", icons::plus(), || {}),
        Command::new("Favourite", icons::star(), || {}).toggle(Value::new(true)),
        Command::new("Delete", icons::trash(), || {}).group(),
        Command::new("Notify", icons::bell(), || {}).disabled(true),
    ]
}

fn more() -> Vec<Entry> {
    vec![Entry::item("Settings", || {}), Entry::item("Help", || {})]
}

#[story]
fn command_bar() -> Story<Framed> {
    small(|| template! { <CommandBar label="Edit" commands={commands()} more={more()} /> }, 130.0)
}
#[story]
fn command_bar_labels() -> Story<Framed> {
    small(
        || {
            template! {
                <CommandBar label="Below" commands={commands()} more={more()} labels={LabelPosition::Bottom} />
                <CommandBar label="Icons" commands={commands()} more={more()} labels={LabelPosition::Collapsed} />
            }
        },
        180.0,
    )
}
/// Press it with the other button of the mouse.
#[story]
fn command_bar_flyout() -> Story<Framed> {
    small(
        || {
            template! {
                <CommandBarFlyout label="Photo" commands={commands()} more={more()}>
                    <Button>"Right click here"</Button>
                </CommandBarFlyout>
            }
        },
        220.0,
    )
}
#[story]
fn menu_bar() -> Story<Framed> {
    small(
        || {
            let file = vec![
                Entry::Item(MenuItem::new("New", || {}).keys("Ctrl+N")),
                Entry::sub("Open recent", vec![Entry::item("Notes.txt", || {})]),
                Entry::Separator,
                Entry::item("Exit", || {}),
            ];
            let view = vec![
                Entry::check("Status bar", Value::new(true)),
                Entry::Separator,
                Entry::radio("Small icons", Value::new(0), 0),
                Entry::radio("Large icons", Value::new(0), 1),
            ];
            template! { <MenuBar label="Menu" access_keys menus={vec![("File".to_owned(), file.clone()), ("View".to_owned(), view.clone())]} /> }
        },
        240.0,
    )
}
/// Press it with the other button of the mouse, or Shift+F10.
#[story]
fn context_menu() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={LINE}>
                    <ContextMenu label="File" entries={vec![
                        Entry::Item(MenuItem::new("Copy", || {}).keys("Ctrl+C")),
                        Entry::Item(MenuItem::new("Delete", || {}).icon(icons::trash()).danger()),
                    ]}>
                        <Button>"Right click here"</Button>
                    </ContextMenu>
                </box>
            }
        },
        160.0,
    )
}
/// What there is no room for is in the menu behind the three dots.
#[story]
fn command_bar_overflow() -> Story<Framed> {
    small(
        || template! { <box style={NARROW}><CommandBar label="Narrow" commands={commands()} more={more()} /></box> },
        130.0,
    )
}
const NARROW: Style = css! { display: flex; flex-direction: column; width: 250px; };
#[story]
fn command_bar_open() -> Story<Framed> {
    small(
        || {
            super::stage(
                360.0,
                || template! { <box style={super::PANEL}><CommandBar label="Open" commands={commands()} more={more()} open={Value::new(true)} style={ROOMY} /></box> },
            )
        },
        360.0,
    )
}
#[story]
fn command_bar_flyout_open() -> Story<Framed> {
    small(
        || {
            super::stage(250.0, || {
                template! { <CommandBarFlyout label="Photo, open" commands={commands()} more={more()} open>
                    <box style={SPOT} />
                </CommandBarFlyout> }
            })
        },
        250.0,
    )
}
const SPOT: Style = css! { width: 200px; height: 20px; };
#[story]
fn menu_bar_open() -> Story<Framed> {
    small(
        || {
            super::stage(300.0, || {
                template! { <box style={super::PANEL}><MenuBar label="Menu, open" open={Some(0usize)} menus={vec![("File".to_owned(), vec![
                    Entry::Item(MenuItem::new("New", || {}).keys("Ctrl+N")),
                    Entry::sub("Open recent", vec![Entry::item("Notes.txt", || {})]),
                    Entry::check("Autosave", Value::new(true)),
                    Entry::Separator,
                    Entry::item("Exit", || {}),
                ]), ("View".to_owned(), vec![])]} /></box> }
            })
        },
        300.0,
    )
}
#[story]
fn context_menu_open() -> Story<Framed> {
    small(
        || {
            super::stage(220.0, || {
                template! { <ContextMenu label="File, open" open entries={vec![
                    Entry::Item(MenuItem::new("Copy", || {}).keys("Ctrl+C")),
                    Entry::Item(MenuItem::new("Paste", || {}).keys("Ctrl+V").disabled(true)),
                    Entry::Separator,
                    Entry::Item(MenuItem::new("Delete", || {}).icon(icons::trash()).danger()),
                ]}>
                    <box style={SPOT} />
                </ContextMenu> }
            })
        },
        220.0,
    )
}
const ROOMY: Style = css! { width: 420px; };
