//! A panel that comes in from an edge of the window: a navigation drawer, a side or bottom sheet.
//!
//! A modal one lies over the page, keeps the focus inside and closes with Escape or a press beside
//! it. A standard one is part of the page and stays until the app closes it.

use earkeep_framework::{prelude::*, style::Str};

/// Which edge the panel is at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Side {
    #[default]
    Start,
    End,
    Bottom,
}

#[derive(Props)]
pub struct DrawerProps {
    /// What the panel is, for screen readers.
    pub label: Str,
    pub open: Value<bool>,
    #[prop(default)]
    pub side: Side,
    /// Part of the page instead of over it.
    #[prop(default)]
    pub standard: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
    #[prop(default)]
    pub children: Children,
}

pub struct DrawerLook {
    /// Over the whole window, behind a modal panel. It lays the panel out: `flex`.
    pub backdrop: Style,
    /// In the order of [`Side`]: start, end, bottom. Each says where it is in the backdrop.
    pub panels: [Style; 3],
    /// The same for standard ones, which are in the page.
    pub standard: [Style; 3],
}

pub fn drawer(props: Props<DrawerProps>, look: &'static DrawerLook) -> Template {
    let side = |side: Side| match side {
        Side::Start => 0,
        Side::End => 1,
        Side::Bottom => 2,
    };
    let over = {
        let props = props.clone();
        move || props.open().get() && !props.standard()
    };
    let beside = {
        let props = props.clone();
        move || props.open().get() && props.standard()
    };
    template! {
        {over().then(|| template! {
            <layer modal label={props.label()} style={look.backdrop.clone()} on:dismiss={|_| props.open().set(false)}>
                <box style={[look.panels[side(props.side())].clone(), props.style()]}>{props.children()}</box>
            </layer>
        })}
        {beside().then(|| template! {
            <box role="group" label={props.label()} style={[look.standard[side(props.side())].clone(), props.style()]}>
                {props.children()}
            </box>
        })}
    }
}
