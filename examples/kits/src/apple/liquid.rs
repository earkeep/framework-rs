//! Liquid Glass where it can be seen: over pictures and over lists that scroll under it, and a whole
//! window as macOS 26 has it.

use earkeep_framework::prelude::*;
use earkeep_framework_apple::{token, *};

use super::texts;
use crate::{
    icons,
    page::{Framed, framed},
};

stories! {
    title: "Apple/Liquid Glass",
    rows: {
        "Window": [window],
        "Variants": [variants, held_knobs],
        "Bars": [toolbar_over_content, tab_bar_over_content, search_over_content, menu_over_content],
        "Panes": [popover_over_content, sheet_over_content, alert_over_content, panel_over_content],
    }
}

/// A picture of nothing: a sky, two suns and stripes, for glass to bend.
fn picture() -> Template {
    template! {
        <box style={SKY}>
            <box style={[SUN, css! { left: 40px; top: 20px; width: 130px; height: 130px; border-radius: 65px; }]} />
            <box style={[SEA, css! { left: 250px; top: 90px; width: 180px; height: 180px; border-radius: 90px; }]} />
            <box style={[SUN, css! { left: 470px; top: -30px; width: 150px; height: 150px; border-radius: 75px; }]} />
            <box style={STRIPES}>
                <box style={[STRIPE, css! { background: $success; }]} />
                <box style={[STRIPE, css! { background: $highlight; }]} />
                <box style={[STRIPE, css! { background: $danger; }]} />
                <box style={[STRIPE, css! { background: $accent; }]} />
            </box>
        </box>
    }
}
const SKY: Style = css! {
    position: absolute; left: 0px; right: 0px; top: 0px; bottom: 0px;
    background: linear-gradient(135deg, $accent, $danger);
};
const SUN: Style = css! { position: absolute; background: linear-gradient(to bottom, $highlight, $warning); };
const SEA: Style = css! { position: absolute; background: linear-gradient(to bottom, $success, $accent); };
const STRIPES: Style = css! {
    display: flex; flex-direction: column; gap: 14px; position: absolute; left: 0px; right: 0px; bottom: 10px;
};
const STRIPE: Style = css! { height: 14px; flex-shrink: 0; };

fn entry(colour: Style, title: &'static str, detail: &'static str) -> Template {
    template! {
        <box style={ENTRY}>
            <box style={[SWATCH, colour.clone()]} />
            <box style={ENTRY_TEXTS}>
                <text style={ENTRY_TITLE}>{title}</text>
                <text style={ENTRY_DETAIL}>{detail}</text>
            </box>
            <box style={[PEEK, colour.clone()]} />
        </box>
    }
}
const ENTRY: Style = css! { display: flex; align-items: center; gap: 12px; flex-shrink: 0; padding: 6px 14px; };
const SWATCH: Style = css! { width: 56px; height: 36px; flex-shrink: 0; border-radius: 8px; };
const PEEK: Style = css! { width: 90px; height: 36px; flex-shrink: 0; margin-left: auto; border-radius: 8px; };
const ENTRY_TEXTS: Style = css! { display: flex; flex-direction: column; gap: 1px; min-width: 0; };
const ENTRY_TITLE: Style = css! { font-family: $sans; font-size: 13px; font-weight: 600; color: $ink; };
const ENTRY_DETAIL: Style = css! { font-family: $sans; font-size: 11px; color: $text-2; };

/// A list with colour and text, as one that has been scrolled a little: its top is cut.
fn list() -> Template {
    template! {
        {entry(css! { background: linear-gradient(to right, $accent, $success); }, "Harbour at dawn", "Recorded on Monday, 42 minutes")}
        {entry(css! { background: linear-gradient(to right, $warning, $danger); }, "Quarterly numbers", "Recorded on Tuesday, 18 minutes")}
        {entry(css! { background: linear-gradient(to right, $highlight, $warning); }, "Garden plan", "Recorded on Wednesday, 7 minutes")}
        {entry(css! { background: linear-gradient(to right, $success, $highlight); }, "Interview with Sam", "Recorded on Thursday, 1 hour")}
        {entry(css! { background: linear-gradient(to right, $danger, $accent); }, "Design review", "Recorded on Friday, 25 minutes")}
        {entry(css! { background: linear-gradient(to right, $accent, $danger); }, "Notes for Monday", "Recorded on Friday, 3 minutes")}
        {entry(css! { background: linear-gradient(to right, $success, $accent); }, "Weekly planning", "Recorded on Saturday, 12 minutes")}
    }
}

/// A part of a window with something in it that glass floats over.
fn scene(behind: Children, height: f32, over: Children) -> Template {
    template! {
        <box style={[SCENE, css! { height: {height}px; }]}>
            {behind.clone()}
            {over.clone()}
        </box>
    }
}
const SCENE: Style =
    css! { display: block; position: relative; overflow: hidden; border-radius: 12px; background: $card; };
const UNDER: Style = css! {
    display: flex; flex-direction: column; position: absolute; left: 0px; right: 0px; top: -14px;
};
const TOP_EDGE: Style = css! { position: absolute; left: 0px; right: 0px; top: 0px; };
/// The soft scroll edge: the content fades where the toolbar is over it.
const FADE: Style = css! { background: linear-gradient(to bottom, $paper, transparent); };
const MIDDLE: Style = css! {
    display: flex; justify-content: center; align-items: center; position: absolute; left: 0px; right: 0px; bottom: 16px;
};

fn under() -> Template {
    template! { <box style={UNDER}>{list()}</box> }
}

fn tools() -> Template {
    template! {
        <ToolbarGroup label="History">
            <ToolbarButton icon={icons::star()} label="Favourite" />
            <ToolbarButton icon={icons::bell()} label="Notify" />
            <ToolbarButton icon={icons::trash()} label="Delete" />
        </ToolbarGroup>
        <ToolbarSpacer />
        <Button style={glass::PROMINENT}>"New"</Button>
    }
}

/// The sidebar floats over the content, the groups of the toolbar do too, and the content runs under
/// both.
#[story]
fn window() -> Story<Framed> {
    framed(
        || {
            let behind = Children::new(|| {
                template! {
                    <box style={PHOTO}>{picture()}</box>
                    <box style={ROLL}>{list()} {list()}</box>
                }
            });
            let over = Children::new(|| {
                template! {
                    <box style={SIDE}>
                        <Sidebar
                            label="Library" bind={Value::new(0)} style={FULL}
                            sections={vec![
                                SidebarSection::new("", vec![Place::new("All", icons::rows()).count(14), Place::new("Today", icons::star())]),
                                SidebarSection::new("Folders", vec![Place::new("Work", icons::form()), Place::new("Home", icons::message())]),
                            ]}
                        />
                    </box>
                    <box style={[HEAD, FADE]}>
                        <Toolbar label="Library" title="Meetings">{tools()}</Toolbar>
                    </box>
                }
            });
            scene(behind, 420.0, over)
        },
        460.0,
    )
}
const PHOTO: Style = css! { position: absolute; left: 0px; right: 0px; top: 0px; height: 190px; overflow: hidden; };
const ROLL: Style = css! {
    display: flex; flex-direction: column; position: absolute; left: 0px; right: 0px; top: 190px; padding-left: 130px;
};
const SIDE: Style = css! { display: flex; position: absolute; left: 0px; top: 0px; bottom: 0px; };
const FULL: Style = css! { width: 180px; };
const HEAD: Style = css! { position: absolute; left: 0px; right: 0px; top: 0px; padding-left: 196px; };

/// Regular, clear, tinted and prominent glass, and a toolbar over content that scrolls.
#[story]
fn variants() -> Story<Framed> {
    framed(
        || {
            let over_list = Children::new(|| {
                template! {
                    {under()}
                    <box style={[TOP_EDGE, FADE]}><Toolbar label="Recordings" title="Recordings">{tools()}</Toolbar></box>
                }
            });
            let buttons = Children::new(|| {
                template! {
                    <box style={SAMPLES}>
                        <Button style={glass::BUTTON}>"Regular"</Button>
                        <Button style={glass::BUTTON.then(&glass::CLEAR)}>"Clear"</Button>
                        <Button style={glass::TINTED}>"Tinted"</Button>
                        <Button style={glass::PROMINENT}>"Prominent"</Button>
                        <box style={glass::CONTAINER}>
                            <ToolbarButton icon={icons::star()} label="Favourite" />
                            <ToolbarButton icon={icons::trash()} label="Delete" />
                        </box>
                    </box>
                }
            });
            template! {
                {scene(Children::new(picture), 110.0, buttons.clone())}
                {scene(Children::default(), 200.0, over_list.clone())}
            }
        },
        370.0,
    )
}
const SAMPLES: Style = css! {
    display: flex; flex-wrap: wrap; justify-content: center; align-items: center; gap: 14px; position: absolute;
    left: 0px; right: 0px; top: 0px; bottom: 0px;
};

/// What a switch, a slider and a segmented control show while the pointer holds them.
#[story]
fn held_knobs() -> Story<Framed> {
    framed(
        || {
            let knobs = Children::new(|| {
                template! {
                    <box style={SAMPLES}>
                        <box style={[looks::SWITCH.track.clone(), looks::SWITCH.track_on.clone()]}>
                            <box style={[looks::SWITCH.thumb.clone(), looks::SWITCH.thumb_held_on.clone()]} />
                        </box>
                        <box style={looks::SWITCH.track.clone()}>
                            <box style={[looks::SWITCH.thumb.clone(), looks::SWITCH.thumb_held.clone()]} />
                        </box>
                        <box style={RAIL}>
                            <box style={looks::SLIDER.track.clone()} />
                            <box style={[looks::SLIDER.thumb.clone(), looks::SLIDER.thumb_held.clone(), css! { left: 50%; }]} />
                        </box>
                        <box style={[looks::SEGMENTED.group.clone(), css! { width: 180px; height: 24px; background: $glass-field; }]}>
                            <box style={[looks::SEGMENTED.pill.clone(), looks::SEGMENTED.item_held.clone(), css! { width: 50%; transform: scale(1.12); }]} />
                            <box style={HALF}><text style={looks::SEGMENTED.text.clone()}>"Day"</text></box>
                            <box style={HALF}><text style={looks::SEGMENTED.text.clone()}>"Week"</text></box>
                        </box>
                    </box>
                }
            });
            scene(Children::new(picture), 150.0, knobs)
        },
        190.0,
    )
}
const RAIL: Style = css! { display: block; position: relative; width: 120px; height: 22px; };
const HALF: Style =
    css! { display: flex; position: relative; justify-content: center; align-items: center; height: 24px; };

#[story]
fn toolbar_over_content() -> Story<Framed> {
    framed(
        || {
            let over = Children::new(|| {
                template! {
                    {under()}
                    <box style={[TOP_EDGE, FADE]}><Toolbar label="Recordings" title="Recordings">{tools()}</Toolbar></box>
                }
            });
            scene(Children::default(), 200.0, over)
        },
        240.0,
    )
}

#[story]
fn tab_bar_over_content() -> Story<Framed> {
    framed(
        || {
            let over = Children::new(|| {
                template! {
                    {under()}
                    <box style={MIDDLE}>
                        <TabBar
                            label="Main" bind={Value::new(0)}
                            places={vec![Place::new("Home", icons::form()), Place::new("Inbox", icons::message()).count(3), Place::new("Saved", icons::star())]}
                        />
                    </box>
                }
            });
            scene(Children::default(), 220.0, over)
        },
        260.0,
    )
}

#[story]
fn search_over_content() -> Story<Framed> {
    framed(
        || {
            let over = Children::new(|| {
                template! {
                    <box style={FLOATS}>
                        <SearchField bind={Value::default()} />
                        <SearchField label="Search recordings" bind={Value::new("harbour".to_owned())} />
                    </box>
                }
            });
            scene(Children::new(picture), 130.0, over)
        },
        170.0,
    )
}
const FLOATS: Style = css! {
    display: flex; flex-direction: column; gap: 16px; position: absolute; left: 60px; right: 60px; top: 24px;
};

#[story]
fn menu_over_content() -> Story<Framed> {
    framed(
        || {
            let entries = vec![
                Entry::item("Open", || {}),
                Entry::Item(MenuItem::new("Copy", || {}).keys("⌘C")),
                Entry::sub("Share", vec![Entry::item("Mail", || {})]),
                Entry::Separator,
                Entry::check("Show hidden files", Value::new(true)),
                Entry::Item(MenuItem::new("Move to Trash", || {}).icon(icons::trash()).danger()),
            ];
            let over = Children::new(move || {
                template! {
                    <box style={TOP_EDGE}>
                        <MenuBar label="Main menu" open={Some(0)} menus={vec![("File".to_owned(), entries.clone()), ("Edit".to_owned(), entries.clone())]} />
                    </box>
                }
            });
            scene(Children::new(picture), 260.0, over)
        },
        300.0,
    )
}

/// What opens a pane stands on the list that the pane then covers.
fn behind_pane(pane: Children) -> Template {
    let over = Children::new(move || template! { {under()} {pane.clone()} });
    scene(Children::default(), 330.0, over)
}

#[story]
fn popover_over_content() -> Story<Framed> {
    framed(
        || {
            let trigger = Children::new(|| template! { <Button style={glass::BUTTON}>"Format"</Button> });
            behind_pane(Children::new(move || {
                template! {
                    <box style={ANCHOR}>
                        <Popover label="Format" open={Value::new(true)} trigger={trigger.clone()}>
                            <Segmented label="Align" options={texts(["Left", "Centre", "Right"])} bind={Value::new(0)} />
                            <Checkbox label="Wrap lines" bind={Value::new(true)} />
                        </Popover>
                    </box>
                }
            }))
        },
        370.0,
    )
}

const ANCHOR: Style = css! { display: flex; position: absolute; left: 120px; top: 12px; };

fn answer(yes: &'static str) -> Children {
    Children::new(move || {
        template! {
            <Button size={ControlSize::Large}>"Cancel"</Button>
            <Button kind={Kind::Primary} size={ControlSize::Large}>{yes}</Button>
        }
    })
}

#[story]
fn sheet_over_content() -> Story<Framed> {
    framed(
        || {
            behind_pane(Children::new(move || {
                template! {
                    <Sheet title="New folder" open={Value::new(true)} actions={answer("Create")}>
                        <TextField label="Name" bind={Value::new("Invoices".to_owned())} />
                    </Sheet>
                }
            }))
        },
        370.0,
    )
}

#[story]
fn alert_over_content() -> Story<Framed> {
    framed(
        || {
            behind_pane(Children::new(move || {
                template! {
                    <Alert
                        title="Install the update?" message="The app restarts when it is done." open={Value::new(true)}
                        icon={Some(icons::bell().into())} actions={answer("Install")}
                    />
                }
            }))
        },
        370.0,
    )
}

#[story]
fn panel_over_content() -> Story<Framed> {
    framed(
        || {
            behind_pane(Children::new(move || {
                template! {
                    <Panel title="Inspector" open={Value::new(true)} at={Value::new((60.0, 50.0))}>
                        <Slider label="Opacity" bind={Value::new(0.7)} />
                        <Switch label="Shadow" bind={Value::new(true)} />
                    </Panel>
                    <Panel title="Video" hud open={Value::new(true)} at={Value::new((330.0, 100.0))}>
                        <Slider label="Volume" bind={Value::new(0.4)} />
                    </Panel>
                }
            }))
        },
        370.0,
    )
}
