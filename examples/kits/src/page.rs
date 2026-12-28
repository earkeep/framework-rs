//! One page, written once, for whichever kit it is given.

/// Views of a page made with the components of one kit. What is only in that kit goes in `extras`.
macro_rules! page {
    ($kit:ident, $components:ident, $title:literal, $canvas:literal, $extras:ident) => {
        pub mod $kit {
            use $components::*;
            use earkeep_framework::prelude::*;

            use crate::{icons, page::*, settings::{BRANDS, KITS, Settings}};

            #[derive(Props)]
            pub struct PageProps {
                pub settings: Settings,
                #[prop(default)]
                pub place: Value<usize>,
            }

            #[derive(Default)]
            pub struct Page;

            #[view]
            impl View for Page {
                type Props = PageProps;
                fn render(&self, props: Props<PageProps>) -> Template {
                    let places = || vec![
                        Place::new("Controls", icons::sliders()), Place::new("Forms", icons::form()),
                        Place::new("Messages", icons::message()), Place::new("Lists", icons::rows()),
                    ];
                    template! {
                        <box style={WINDOW}>
                            <Navigation label="Places" places={places()} bind={props.place()} style={UNDER_BUTTONS} />
                            <box style={MAIN}>
                                <Bar settings={props.settings()} />
                                <box style={SCROLL}>
                                    {match props.place().get() {
                                        0 => template! { <Controls /> },
                                        1 => template! { <Forms /> },
                                        2 => template! { <Messages /> },
                                        _ => template! { <Lists /> },
                                    }}
                                </box>
                            </box>
                        </box>
                    }
                }
            }

            #[derive(Props)]
            pub struct BarProps {
                pub settings: Settings,
            }
            /// What the window looks like, chosen with the controls of the kit.
            #[derive(Default)]
            pub struct Bar;
            #[view]
            impl View for Bar {
                type Props = BarProps;
                fn render(&self, props: Props<BarProps>) -> Template {
                    template! {
                        <box style={BAR}>
                            <Segmented
                                label="Kit" bind={props.settings().kit} style={LOW}
                                options={KITS.map(str::to_owned).to_vec()}
                            />
                            <Select
                                label="Brand" bind={props.settings().brand} style={WIDE}
                                options={BRANDS.iter().map(|b| b.name.to_owned()).collect::<Vec<_>>()}
                            />
                            <box style={LABELLED}>
                                <text style={SMALL}>"Roundness"</text>
                                <Slider label="Roundness" bind={props.settings().roundness} max={2.0} />
                            </box>
                            <box style={LABELLED}>
                                <text style={SMALL}>"Dark"</text>
                                <Switch label="Dark" bind={props.settings().is_dark} />
                            </box>
                        </box>
                    }
                }
            }

            /// The same in a narrow place, a line for each.
            #[derive(Default)]
            pub struct Options;
            #[view]
            impl View for Options {
                type Props = BarProps;
                fn render(&self, props: Props<BarProps>) -> Template {
                    template! {
                        <box role="group" label="Settings" style={OPTIONS}>
                            <Select label="Kit" bind={props.settings().kit} options={KITS.map(str::to_owned).to_vec()} />
                            <Select
                                label="Brand" bind={props.settings().brand}
                                options={BRANDS.iter().map(|b| b.name.to_owned()).collect::<Vec<_>>()}
                            />
                            <box style={LABELLED}>
                                <text style={SMALL}>"Roundness"</text>
                                <Slider label="Roundness" bind={props.settings().roundness} max={2.0} />
                            </box>
                            <box style={OPTION}>
                                <text style={SMALL}>"Dark"</text>
                                <Switch label="Dark" bind={props.settings().is_dark} />
                            </box>
                        </box>
                    }
                }
            }

            /// A component to hold in one of its states, if it has any.
            pub fn state(component: &str, is_disabled: bool) -> Option<Template> {
                let two = || ["Day", "Week"].map(str::to_owned).to_vec();
                Some(match component {
                    "Button" => template! { <Button kind={Kind::Primary} disabled={is_disabled}>"Save"</Button> },
                    "Icon button" => template! { <IconButton icon={icons::bell()} label="Notifications" disabled={is_disabled} /> },
                    "Menu button" => template! { <MenuButton text="More" items={Vec::new()} disabled={is_disabled} /> },
                    "Switch" => template! { <Switch label="Sync" bind={Value::new(true)} disabled={is_disabled} /> },
                    "Checkbox" => template! { <Checkbox label="Copy" bind={Value::new(true)} disabled={is_disabled} /> },
                    "Radio group" => template! { <RadioGroup label="View" options={two()} bind={Value::new(0)} disabled={is_disabled} /> },
                    "Segmented" => template! { <Segmented label="View" options={two()} bind={Value::new(0)} disabled={is_disabled} /> },
                    "Tabs" => template! { <Tabs label="View" options={two()} bind={Value::new(0)} disabled={is_disabled} /> },
                    "Select" => template! { <Select label="View" options={two()} bind={Value::new(0)} disabled={is_disabled} /> },
                    "Slider" => template! { <Slider label="Volume" bind={Value::new(0.5)} disabled={is_disabled} /> },
                    "Text field" => template! { <TextField label="Name" bind={Value::new("Sam".to_owned())} disabled={is_disabled} /> },
                    "Number field" => template! { <NumberField label="Seats" bind={Value::new(Some(4.0))} disabled={is_disabled} /> },
                    _ => return None,
                })
            }

            pub struct Controls {
                is_on: Value<bool>,
                is_checked: Value<bool>,
                size: Value<usize>,
                view: Value<usize>,
                volume: Value<f32>,
                is_starred: Value<bool>,
            }
            impl Default for Controls {
                fn default() -> Self {
                    Self {
                        is_on: Value::new(true), is_checked: Value::new(true), size: Value::new(1), view: Value::default(),
                        volume: Value::new(0.6), is_starred: Value::new(true),
                    }
                }
            }
            #[view]
            impl View for Controls {
                fn render(self: Rc<Self>) -> Template {
                    let sizes = || ["Small", "Medium", "Large"].map(str::to_owned).to_vec();
                    let views = || ["Day", "Week", "Month"].map(str::to_owned).to_vec();
                    template! {
                        <Card>
                            <text role="heading" style={HEADING}>"Buttons"</text>
                            <box style={LINE}>
                                <Button kind={Kind::Primary}>"Primary"</Button>
                                <Button>"Normal"</Button>
                                <Button kind={Kind::Plain}>"Plain"</Button>
                                <Button kind={Kind::Danger}>"Delete"</Button>
                                <Button kind={Kind::Primary} icon={icons::plus()}>"New"</Button>
                                <Button disabled>"Disabled"</Button>
                                <MenuButton text="More" items={vec![
                                    MenuItem::new("Rename", || {}).keys("⌘R"), MenuItem::new("Duplicate", || {}).keys("⌘D"),
                                    MenuItem::new("Share", || {}).disabled(true),
                                    MenuItem::new("Delete", || {}).icon(icons::trash()).danger(),
                                ]} />
                                <Tooltip text="Only the important ones">
                                    <IconButton
                                        icon={icons::star()} label="Starred" chosen={self.is_starred.get()}
                                        on:click={|_| self.is_starred.update(|on| *on = !*on)}
                                    />
                                </Tooltip>
                                <IconButton icon={icons::bell()} label="Notifications" />
                            </box>
                        </Card>
                        <Card>
                            <text role="heading" style={HEADING}>"Choices"</text>
                            <box style={LINE}>
                                <Switch label="Sync" bind={self.is_on.clone()} />
                                <Switch label="Sync, disabled" bind={self.is_on.clone()} disabled />
                                <Checkbox label="Send a copy" bind={self.is_checked.clone()} />
                                <Checkbox label="Not now" bind={Value::new(false)} disabled />
                            </box>
                            <RadioGroup label="Size" options={sizes()} bind={self.size.clone()} />
                            <Segmented label="View" options={views()} bind={self.view.clone()} />
                            <Tabs label="Range" options={views()} bind={self.view.clone()} />
                            <Slider label="Volume" bind={self.volume.clone()} />
                        </Card>
                        <Card>
                            <text role="heading" style={HEADING}>{concat!("Only in ", $title)}</text>
                            <crate::$extras />
                        </Card>
                    }
                }
            }

            pub struct Forms {
                name: Value<String>,
                email: Value<String>,
                note: Value<String>,
                role: Value<usize>,
            }
            impl Default for Forms {
                fn default() -> Self {
                    Self {
                        name: Value::new("Sam Field".into()), email: Value::new("sam@".into()), note: Value::default(),
                        role: Value::new(1),
                    }
                }
            }
            #[view]
            impl View for Forms {
                fn render(self: Rc<Self>) -> Template {
                    template! {
                        <Card style={ROOMY}>
                            <TextField label="Name" bind={self.name.clone()} hint="As others see it" />
                            <TextField label="Email" bind={self.email.clone()} error={
                                self.email.with(|e| (!e.contains('.')).then(|| "This is not a whole address".to_owned()))
                            } />
                            <TextField label="Note" bind={self.note.clone()} placeholder="Anything else" />
                            <TextField label="Team" bind={Value::new("Design".to_owned())} disabled />
                            <Select
                                label="Role" bind={self.role.clone()}
                                options={["Viewer", "Editor", "Owner"].map(str::to_owned).to_vec()}
                            />
                            <box style={END}>
                                <Button kind={Kind::Plain}>"Cancel"</Button>
                                <Button kind={Kind::Primary} disabled={self.email.with(|e| !e.contains('.'))}>"Save"</Button>
                            </box>
                        </Card>
                    }
                }
            }

            #[derive(Default)]
            pub struct Messages {
                is_asking: Value<bool>,
            }
            #[view]
            impl View for Messages {
                fn render(self: Rc<Self>) -> Template {
                    template! {
                        <Banner tone={Tone::Neutral} title="A new version is ready" text="It installs when you quit." on:close={|_| {}} />
                        <Banner tone={Tone::Accent} title="Three people are here" />
                        <Banner tone={Tone::Success} title="Everything is saved" />
                        <Banner tone={Tone::Warning} title="Almost full" text="2 GB left."><Button>"Clean up"</Button></Banner>
                        <Banner tone={Tone::Danger} title="Could not connect" text="Check the network." />
                        <Card>
                            <box style={LINE}>
                                {repeat(Tone::ALL, |t| *t as usize, |tone| template! { <Badge tone={tone} text={format!("{tone:?}")} /> })}
                            </box>
                            <Progress label="Upload" value={Some(0.4)} />
                            <Progress label="Preparing" />
                            <box style={LINE}>
                                <Spinner />
                                <Button kind={Kind::Danger} on:click={|_| self.is_asking.set(true)}>"Delete the project"</Button>
                            </box>
                        </Card>
                        <Dialog title="Delete the project?" open={self.is_asking.clone()} actions={Children::new({
                            let is_asking = self.is_asking.clone();
                            move || {
                                let (no, yes) = (is_asking.clone(), is_asking.clone());
                                template! {
                                    <Button on:click={|_| no.set(false)}>"Cancel"</Button>
                                    <Button kind={Kind::Danger} on:click={|_| yes.set(false)}>"Delete"</Button>
                                }
                            }
                        })}>
                            <text style={BODY}>"Its 12 files go too. This cannot be undone."</text>
                        </Dialog>
                    }
                }
            }

            pub struct Lists {
                is_on: Value<bool>,
            }
            impl Default for Lists {
                fn default() -> Self {
                    Self { is_on: Value::new(true) }
                }
            }
            #[view]
            impl View for Lists {
                fn render(self: Rc<Self>) -> Template {
                    template! {
                        <Rows label="Settings">
                            <Row title="Wi-Fi" detail="Office" icon={icons::wifi()}>
                                <Switch label="Wi-Fi" bind={self.is_on.clone()} />
                            </Row>
                            <Row title="Notifications" detail="Sounds and badges" icon={icons::bell()} on:click={|_| {}} />
                            <Row title="Favourites" icon={icons::star()} on:click={|_| {}}>
                                <Badge text="3" tone={Tone::Accent} />
                            </Row>
                        </Rows>
                    }
                }
            }

            stories! {
                title: $canvas,
                rows: { "Whole": [page], "Parts": [controls, forms, messages], "Short": [lists, only_here] }
            }

            /// The whole window.
            #[story]
            fn page() -> Story<Page> {
                Story::plain(PageProps { settings: Settings::default(), place: Value::default() }).size(860.0, 820.0)
            }
            #[story]
            fn controls() -> Story<Framed> {
                framed(|| template! { <Controls /> }, 660.0)
            }
            #[story]
            fn forms() -> Story<Framed> {
                framed(|| template! { <Forms /> }, 480.0)
            }
            #[story]
            fn messages() -> Story<Framed> {
                framed(|| template! { <Messages /> }, 580.0)
            }
            #[story]
            fn lists() -> Story<Framed> {
                framed(|| template! { <Lists /> }, 260.0)
            }
            /// What the other kits do not have.
            #[story]
            fn only_here() -> Story<Framed> {
                framed(|| template! { <crate::$extras /> }, 200.0)
            }
        }
    };
}
pub(crate) use page;

use earkeep_framework::{prelude::*, style::token};

/// A section on the page's own background, for its story.
#[derive(Props)]
pub struct FramedProps {
    pub children: Children,
}
#[derive(Default)]
pub struct Framed;
#[view]
impl View for Framed {
    type Props = FramedProps;
    fn render(&self, props: Props<FramedProps>) -> Template {
        template! { <box style={SECTION}>{props.children()}</box> }
    }
}
pub fn framed(f: impl Fn() -> Template + 'static, height: f32) -> Story<Framed> {
    Story::plain(FramedProps { children: Children::new(f) }).size(640.0, height)
}

/// The same for one component.
pub fn small(f: impl Fn() -> Template + 'static, height: f32) -> Story<Framed> {
    framed(f, height).size(500.0, height)
}

/// Its ground goes on under the bars of a phone.
pub const WINDOW: Style = css! {
    display: flex; height: 100%; background: $paper;
    padding-top: env(safe-area-inset-top); padding-bottom: env(safe-area-inset-bottom);
    padding-left: env(safe-area-inset-left); padding-right: env(safe-area-inset-right);
};
/// The window has no title bar, and macOS puts its buttons here.
pub const UNDER_BUTTONS: Style = css! { padding-top: max(8px, env(titlebar-height)); app-region: drag; };
pub const MAIN: Style = css! { display: flex; flex-direction: column; flex: 1; min-width: 0; };
pub const BAR: Style = css! {
    display: flex; flex-wrap: wrap; align-items: flex-end; gap: 16px 20px; padding: 20px 20px 16px; border-bottom: 1px solid $border;
    padding-right: max(20px, env(titlebar-inset-right)); app-region: drag;
};
pub const OPTIONS: Style = css! {
    display: flex; flex-direction: column; flex-shrink: 0; gap: 12px; padding: 12px 16px 16px; border-top: 1px solid $border;
};
pub const OPTION: Style =
    css! { display: flex; align-items: center; justify-content: space-between; min-height: 24px; };
/// On one line with the fields that have a label above.
pub const LOW: Style = css! { align-self: flex-end; };
pub const LABELLED: Style = css! { display: flex; flex-direction: column; gap: 6px; };
pub const WIDE: Style = css! { width: 170px; };
pub const SCROLL: Style = css! {
    display: flex; flex-direction: column; gap: 16px; flex: 1; min-height: 0; padding: 20px; overflow-y: auto;
};
pub const SECTION: Style =
    css! { display: flex; flex-direction: column; gap: 16px; padding: 20px; background: $paper; };
pub const ROOMY: Style = css! { gap: 20px; };
pub const LINE: Style = css! { display: flex; flex-wrap: wrap; align-items: center; gap: 12px 16px; };
pub const END: Style = css! { display: flex; justify-content: flex-end; gap: 8px; };
pub const HEADING: Style = css! { font-family: $sans; font-size: 15px; font-weight: 600; };
pub const SMALL: Style = css! { font-family: $sans; font-size: 12px; color: $text-2; };
pub const BODY: Style = css! { font-family: $sans; font-size: 13px; };
