use earkeep_framework::prelude::*;
use earkeep_framework_material::*;

use super::{ROW, WIDE, texts};
use crate::{
    icons,
    page::{Framed, framed, small},
};

const BOTTOM: Style = css! { display: flex; justify-content: flex-end; align-items: flex-end; height: 280px; };

fn created() -> Vec<MenuItem> {
    vec![
        MenuItem::new("Meeting", || {}).icon(icons::form()),
        MenuItem::new("Note", || {}).icon(icons::plus()),
        MenuItem::new("Upload", || {}).icon(icons::sliders()),
    ]
}

stories! {
    title: "Material/Actions",
    rows: {
        "Buttons": [buttons, buttons_with_icons, buttons_disabled, button_sizes, buttons_square],
        "Toggle buttons": [toggle_buttons],
        "Icon buttons": [icon_buttons, icon_buttons_chosen, icon_button_sizes],
        "Button groups": [button_group, connected_group, segmented_buttons],
        "Split buttons": [split_buttons],
        "Floating action buttons": [fabs, fab_colours, extended_fabs],
        "FAB menu": [fab_menu_closed, fab_menu_open],
    }
}

#[story]
fn buttons() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Button kind={Kind::Primary}>"Filled"</Button>
                    <Button>"Tonal"</Button>
                    <ElevatedButton>"Elevated"</ElevatedButton>
                    <OutlinedButton>"Outlined"</OutlinedButton>
                    <Button kind={Kind::Plain}>"Text"</Button>
                    <Button kind={Kind::Danger}>"Delete"</Button>
                </box>
            }
        },
        130.0,
    )
}

#[story]
fn buttons_with_icons() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Button kind={Kind::Primary} icon={icons::plus()}>"New"</Button>
                    <Button icon={icons::form()}>"Edit"</Button>
                    <OutlinedButton icon={icons::plus()}>"Add"</OutlinedButton>
                </box>
            }
        },
        130.0,
    )
}

#[story]
fn buttons_disabled() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Button kind={Kind::Primary} disabled>"Filled"</Button>
                    <Button disabled>"Tonal"</Button>
                    <ElevatedButton disabled>"Elevated"</ElevatedButton>
                    <OutlinedButton disabled>"Outlined"</OutlinedButton>
                    <Button kind={Kind::Plain} disabled>"Text"</Button>
                </box>
            }
        },
        130.0,
    )
}

#[story]
fn button_sizes() -> Story<Framed> {
    framed(
        || {
            template! {
                <box style={ROW}>
                    <Button kind={Kind::Primary} size={ControlSize::ExtraSmall} icon={icons::plus()}>"Extra small"</Button>
                    <Button kind={Kind::Primary} size={ControlSize::Small} icon={icons::plus()}>"Small"</Button>
                    <Button kind={Kind::Primary} size={ControlSize::Medium} icon={icons::plus()}>"Medium"</Button>
                    <Button kind={Kind::Primary} size={ControlSize::Large} icon={icons::plus()}>"Large"</Button>
                    <Button kind={Kind::Primary} size={ControlSize::ExtraLarge} icon={icons::plus()}>"Extra large"</Button>
                </box>
            }
        },
        300.0,
    )
}

#[story]
fn buttons_square() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Button kind={Kind::Primary} corners={Corners::Square}>"Small"</Button>
                    <Button corners={Corners::Square} size={ControlSize::Medium}>"Medium"</Button>
                    <OutlinedButton corners={Corners::Square} size={ControlSize::Large}>"Large"</OutlinedButton>
                </box>
            }
        },
        160.0,
    )
}

#[story]
fn toggle_buttons() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <ToggleButton label="Bold" bind={Value::new(false)} />
                    <ToggleButton label="Italic" bind={Value::new(true)} />
                    <ToggleButton label="Starred" icon={icons::plus()} bind={Value::new(true)} size={ControlSize::Medium} />
                    <ToggleButton label="Locked" bind={Value::new(false)} disabled />
                </box>
            }
        },
        130.0,
    )
}

#[story]
fn icon_buttons() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <IconButton label="Edit" icon={icons::form()} />
                    <FilledIconButton label="Add" icon={icons::plus()} />
                    <TonalIconButton label="Settings" icon={icons::sliders()} />
                    <OutlinedIconButton label="Write" icon={icons::form()} />
                    <IconButton label="Off" icon={icons::plus()} disabled />
                </box>
            }
        },
        130.0,
    )
}

#[story]
fn icon_buttons_chosen() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <IconButton label="Edit" icon={icons::form()} chosen />
                    <TonalIconButton label="Settings" icon={icons::sliders()} chosen />
                    <OutlinedIconButton label="Write" icon={icons::form()} chosen />
                </box>
            }
        },
        130.0,
    )
}

#[story]
fn icon_button_sizes() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <FilledIconButton label="Extra small" icon={icons::plus()} size={ControlSize::ExtraSmall} />
                    <FilledIconButton label="Small" icon={icons::plus()} />
                    <FilledIconButton label="Medium" icon={icons::plus()} size={ControlSize::Medium} />
                    <FilledIconButton label="Large" icon={icons::plus()} size={ControlSize::Large} />
                    <FilledIconButton label="Extra large" icon={icons::plus()} size={ControlSize::ExtraLarge} corners={Corners::Square} />
                </box>
            }
        },
        180.0,
    )
}

#[story]
fn button_group() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <ButtonGroup label="Message">
                        <Button kind={Kind::Primary}>"Reply"</Button>
                        <Button>"Forward"</Button>
                        <TonalIconButton label="Add" icon={icons::plus()} />
                    </ButtonGroup>
                </box>
            }
        },
        130.0,
    )
}

#[story]
fn connected_group() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <ConnectedButtonGroup label="View" options={texts(["Day", "Week", "Month"])} bind={Value::new(1)} style={WIDE} />
                    <ConnectedButtonGroup label="Off" options={texts(["One", "Two"])} bind={Value::new(0)} style={WIDE} disabled />
                </box>
            }
        },
        130.0,
    )
}

#[story]
fn segmented_buttons() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Segmented label="View" options={texts(["Day", "Week", "Month"])} bind={Value::new(1)} style={WIDE} />
                    <Segmented label="Off" options={texts(["One", "Two"])} bind={Value::new(0)} style={WIDE} disabled />
                </box>
            }
        },
        130.0,
    )
}

#[story]
fn split_buttons() -> Story<Framed> {
    framed(
        || {
            template! {
                <box style={ROW}>
                    <SplitButton text="Send" kind={Kind::Primary} items={vec![MenuItem::new("Send later", || {})]} />
                    <SplitButton text="Save" icon={icons::form()} items={vec![MenuItem::new("Save as", || {})]} />
                    <SplitButton text="Export" kind={Kind::Plain} items={vec![MenuItem::new("As PDF", || {})]} />
                    <SplitButton text="Large" kind={Kind::Primary} size={ControlSize::Large} items={vec![]} />
                </box>
            }
        },
        200.0,
    )
}

#[story]
fn fabs() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Fab label="Add" icon={icons::plus()} />
                    <Fab label="Add, medium" icon={icons::plus()} size={ControlSize::Medium} />
                    <Fab label="Add, large" icon={icons::plus()} size={ControlSize::Large} />
                </box>
            }
        },
        170.0,
    )
}

#[story]
fn fab_colours() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <Fab label="Primary container" icon={icons::plus()} />
                    <Fab label="Secondary container" icon={icons::plus()} color={FabColor::SecondaryContainer} />
                    <Fab label="Tertiary container" icon={icons::plus()} color={FabColor::TertiaryContainer} />
                    <Fab label="Primary" icon={icons::plus()} color={FabColor::Primary} />
                    <Fab label="Secondary" icon={icons::plus()} color={FabColor::Secondary} />
                    <Fab label="Tertiary" icon={icons::plus()} color={FabColor::Tertiary} />
                </box>
            }
        },
        130.0,
    )
}

#[story]
fn extended_fabs() -> Story<Framed> {
    framed(
        || {
            template! {
                <box style={ROW}>
                    <Fab label="Compose" icon={icons::plus()} extended />
                    <Fab label="Write" icon={icons::form()} extended size={ControlSize::Medium} />
                    <Fab label="New form" icon={icons::form()} extended size={ControlSize::Large} />
                </box>
            }
        },
        170.0,
    )
}

#[story]
fn fab_menu_closed() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={ROW}>
                    <FabMenu label="Create" icon={icons::plus()} items={created()} />
                </box>
            }
        },
        130.0,
    )
}

#[story]
fn fab_menu_open() -> Story<Framed> {
    small(
        || {
            template! {
                <box style={BOTTOM}>
                    <FabMenu label="Create" icon={icons::plus()} items={created()} open={Value::new(true)} />
                </box>
            }
        },
        320.0,
    )
}
