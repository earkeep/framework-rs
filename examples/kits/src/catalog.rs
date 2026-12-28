//! Each component by itself, once for every kit.

macro_rules! catalog {
    ($kit:ident, $components:ident, $buttons:literal, $choices:literal, $fields:literal, $messages:literal, $lists:literal) => {
        mod $kit {
            mod buttons {
                use $components::*;
                use earkeep_framework::prelude::*;
                use crate::{icons, page::{Framed, LINE, small}};

                stories! {
                    title: $buttons,
                    rows: { "Button": [button_kinds, button_with_an_icon, button_disabled], "Others": [icon_button, tooltip, menu_button] }
                }

                #[story]
                fn button_kinds() -> Story<Framed> {
                    small(|| template! {
                        <box style={LINE}>
                            <Button kind={Kind::Primary}>"Primary"</Button>
                            <Button>"Normal"</Button>
                            <Button kind={Kind::Plain}>"Plain"</Button>
                            <Button kind={Kind::Danger}>"Delete"</Button>
                        </box>
                    }, 90.0)
                }
                #[story]
                fn button_with_an_icon() -> Story<Framed> {
                    small(|| template! {
                        <box style={LINE}>
                            <Button kind={Kind::Primary} icon={icons::plus()}>"New"</Button>
                            <Button icon={icons::star()}>"Favourite"</Button>
                            <Button kind={Kind::Danger} icon={icons::trash()}>"Delete"</Button>
                        </box>
                    }, 90.0)
                }
                #[story]
                fn button_disabled() -> Story<Framed> {
                    small(|| template! {
                        <box style={LINE}>
                            <Button kind={Kind::Primary} disabled>"Primary"</Button>
                            <Button disabled>"Normal"</Button>
                            <Button kind={Kind::Plain} disabled>"Plain"</Button>
                            <Button kind={Kind::Danger} disabled>"Delete"</Button>
                        </box>
                    }, 90.0)
                }
                #[story]
                fn icon_button() -> Story<Framed> {
                    small(|| template! {
                        <box style={LINE}>
                            <IconButton icon={icons::bell()} label="Notifications" />
                            <IconButton icon={icons::star()} label="Starred" chosen />
                            <IconButton icon={icons::trash()} label="Delete" disabled />
                        </box>
                    }, 90.0)
                }
                /// Press it for the menu.
                #[story]
                fn menu_button() -> Story<Framed> {
                    small(|| template! {
                        <box style={LINE}>
                            <MenuButton text="More" items={vec![
                                MenuItem::new("Rename", || {}).keys("⌘R"), MenuItem::new("Share", || {}).disabled(true),
                                MenuItem::new("Delete", || {}).icon(icons::trash()).danger(),
                            ]} />
                        </box>
                    }, 220.0)
                }
                /// Rest the pointer on it.
                #[story]
                fn tooltip() -> Story<Framed> {
                    small(|| template! {
                        <box style={LINE}><Tooltip text="Only the important ones"><Button>"Rest here"</Button></Tooltip></box>
                    }, 130.0)
                }
            }

            mod choices {
                use $components::*;
                use earkeep_framework::prelude::*;
                use crate::page::{Framed, LINE, small};

                stories! {
                    title: $choices,
                    rows: { "On or off": [switch, checkbox], "One of several": [radio_group, segmented, tabs], "How much": [slider] }
                }

                fn three(names: [&str; 3]) -> Vec<String> {
                    names.map(str::to_owned).to_vec()
                }
                #[story]
                fn switch() -> Story<Framed> {
                    small(|| template! {
                        <box style={LINE}>
                            <Switch label="On" bind={Value::new(true)} />
                            <Switch label="Off" bind={Value::new(false)} />
                            <Switch label="On, disabled" bind={Value::new(true)} disabled />
                            <Switch label="Off, disabled" bind={Value::new(false)} disabled />
                        </box>
                    }, 90.0)
                }
                #[story]
                fn checkbox() -> Story<Framed> {
                    small(|| template! {
                        <box style={LINE}>
                            <Checkbox label="Send a copy" bind={Value::new(true)} />
                            <Checkbox label="Keep it" bind={Value::new(false)} />
                            <Checkbox label="Not now" bind={Value::new(true)} disabled />
                        </box>
                    }, 90.0)
                }
                #[story]
                fn radio_group() -> Story<Framed> {
                    small(|| template! {
                        <RadioGroup label="Size" options={three(["Small", "Medium", "Large"])} bind={Value::new(1)} />
                    }, 160.0)
                }
                #[story]
                fn segmented() -> Story<Framed> {
                    small(|| template! {
                        <Segmented label="View" options={three(["Day", "Week", "Month"])} bind={Value::new(0)} />
                    }, 90.0)
                }
                #[story]
                fn tabs() -> Story<Framed> {
                    small(|| template! {
                        <Tabs label="Range" options={three(["Day", "Week", "Month"])} bind={Value::new(1)} />
                    }, 100.0)
                }
                #[story]
                fn slider() -> Story<Framed> {
                    small(|| template! {
                        <Slider label="Volume" bind={Value::new(0.6)} />
                        <Slider label="Volume, disabled" bind={Value::new(0.3)} disabled />
                    }, 140.0)
                }
            }

            mod fields {
                use $components::*;
                use earkeep_framework::prelude::*;
                use crate::page::{Framed, small};

                stories! {
                    title: $fields,
                    rows: { "Text": [text_field, text_field_empty], "States": [text_field_with_an_error, text_field_disabled], "Choice": [select] }
                }

                #[story]
                fn text_field() -> Story<Framed> {
                    small(|| template! {
                        <TextField label="Name" bind={Value::new("Sam Field".to_owned())} hint="As others see it" />
                    }, 140.0)
                }
                #[story]
                fn text_field_empty() -> Story<Framed> {
                    small(|| template! {
                        <TextField label="Note" bind={Value::new(String::new())} placeholder="Anything else" />
                    }, 120.0)
                }
                #[story]
                fn text_field_with_an_error() -> Story<Framed> {
                    small(|| template! {
                        <TextField
                            label="Email" bind={Value::new("sam@".to_owned())} error={Some("This is not a whole address".to_owned())}
                        />
                    }, 140.0)
                }
                #[story]
                fn text_field_disabled() -> Story<Framed> {
                    small(|| template! { <TextField label="Team" bind={Value::new("Design".to_owned())} disabled /> }, 120.0)
                }
                /// Press it for the options.
                #[story]
                fn select() -> Story<Framed> {
                    small(|| template! {
                        <Select
                            label="Role" bind={Value::new(1)} options={["Viewer", "Editor", "Owner"].map(str::to_owned).to_vec()}
                        />
                    }, 230.0)
                }
            }

            mod messages {
                use $components::*;
                use earkeep_framework::prelude::*;
                use crate::page::{BODY, Framed, LINE, small};

                stories! {
                    title: $messages,
                    rows: { "Said": [banner, dialog], "Shown": [badge, progress, spinner] }
                }

                #[story]
                fn banner() -> Story<Framed> {
                    small(|| template! {
                        {repeat(Tone::ALL, |t| *t as usize, |tone| template! {
                            <Banner tone={tone} title={format!("{tone:?}")} text="What happened, and what to do." />
                        })}
                    }, 420.0)
                }
                #[story]
                fn badge() -> Story<Framed> {
                    small(|| template! {
                        <box style={LINE}>
                            {repeat(Tone::ALL, |t| *t as usize, |tone| template! { <Badge tone={tone} text={format!("{tone:?}")} /> })}
                        </box>
                    }, 80.0)
                }
                #[story]
                fn progress() -> Story<Framed> {
                    small(|| template! {
                        <Progress label="Upload" value={Some(0.4)} />
                        <Progress label="Preparing" />
                    }, 100.0)
                }
                #[story]
                fn spinner() -> Story<Framed> {
                    small(|| template! { <box style={LINE}><Spinner /></box> }, 90.0)
                }
                #[story]
                fn dialog() -> Story<Framed> {
                    small(|| template! {
                        <Dialog title="Delete the project?" open={Value::new(true)} actions={Children::new(|| template! {
                            <Button>"Cancel"</Button>
                            <Button kind={Kind::Danger}>"Delete"</Button>
                        })}>
                            <text style={BODY}>"Its 12 files go too. This cannot be undone."</text>
                        </Dialog>
                    }, 320.0)
                }
            }

            mod lists {
                use $components::*;
                use earkeep_framework::prelude::*;
                use crate::{icons, page::{BODY, Framed, small}};

                stories! {
                    title: $lists,
                    rows: { "Lists": [rows, card], "Places": [navigation] }
                }

                #[story]
                fn rows() -> Story<Framed> {
                    small(|| template! {
                        <Rows label="Settings">
                            <Row title="Wi-Fi" detail="Office" icon={icons::wifi()}><Switch label="Wi-Fi" bind={Value::new(true)} /></Row>
                            <Row title="Notifications" detail="Sounds and badges" icon={icons::bell()} on:click={|_| {}} />
                            <Row title="Favourites" icon={icons::star()} on:click={|_| {}}><Badge text="3" tone={Tone::Accent} /></Row>
                        </Rows>
                    }, 260.0)
                }
                #[story]
                fn card() -> Story<Framed> {
                    small(|| template! { <Card><text style={BODY}>"Anything can go into a card."</text></Card> }, 110.0)
                }
                #[story]
                fn navigation() -> Story<Framed> {
                    small(|| template! {
                        <Navigation label="Places" bind={Value::new(0)} places={vec![
                            Place::new("Controls", icons::sliders()), Place::new("Forms", icons::form()),
                            Place::new("Messages", icons::message()), Place::new("Lists", icons::rows()),
                        ]} />
                    }, 320.0)
                }
            }
        }
    };
}
catalog!(
    apple,
    earkeep_framework_apple,
    "Apple/Buttons",
    "Apple/Choices",
    "Apple/Fields",
    "Apple/Messages",
    "Apple/Lists"
);
catalog!(
    material,
    earkeep_framework_material,
    "Material/Buttons",
    "Material/Choices",
    "Material/Fields",
    "Material/Messages",
    "Material/Lists"
);
catalog!(
    fluent,
    earkeep_framework_fluent,
    "Windows/Buttons",
    "Windows/Choices",
    "Windows/Fields",
    "Windows/Messages",
    "Windows/Lists"
);
catalog!(
    shadcn,
    earkeep_framework_shadcn,
    "shadcn/Buttons",
    "shadcn/Choices",
    "shadcn/Fields",
    "shadcn/Messages",
    "shadcn/Lists"
);
