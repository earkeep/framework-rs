//! A menu at the pointer, for what is in it: by the right button, Shift+F10 or the menu key.

use earkeep_framework::{prelude::*, scene::Point, style::Str};

use crate::menu::{self, Entry, First, MenuLook, Menus, Place};

#[derive(Props)]
pub struct ContextMenuProps {
    /// Names the menu for screen readers.
    pub label: Str,
    pub entries: Vec<Entry>,
    /// Shown from the start, under the children, as for a picture of it.
    #[prop(default)]
    pub open: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
    #[prop(default)]
    pub children: Children,
}

pub fn context_menu(props: Props<ContextMenuProps>, look: &'static MenuLook) -> Template {
    let open: Value<Option<(Point, First)>> = Value::new(None);
    let area = ElementRef::default();
    let (at_start, measured) = (Value::new(props.open()), Value::new(0u32));
    let at_pointer = open.clone();
    let keys = {
        let open = open.clone();
        move |event: &Event| {
            let key = &*event.key.key;
            if key == "ContextMenu" || (key == "F10" && event.modifiers.shift) {
                event.prevent_default();
                // Under what has the focus, or what is around it.
                let by = event.bounds();
                open.set(Some((Point::new(by.x, by.y), First::Top)));
            }
        }
    };
    let menu = {
        let (props, open, area) = (props.clone(), open.clone(), area.clone());
        let (at_start, measured) = (at_start.clone(), measured.clone());
        move || {
            measured.get();
            let under = at_start.get().then(|| area.bounds()).flatten();
            let (at, first) = open.get().or_else(|| under.map(|r| (Point::new(r.x, r.bottom()), First::Top)))?;
            let close: Rc<dyn Fn()> = {
                let open = open.clone();
                let at_start = at_start.clone();
                Rc::new(move || {
                    at_start.set(false);
                    open.set(None);
                })
            };
            Some(menu::menus(Menus {
                entries: props.entries(),
                at: Place::At(at),
                window: area.window().unwrap_or_default(),
                look,
                label: props.label(),
                first,
                close,
                side: None,
                pointer: None,
                dismiss: None,
            }))
        }
    };
    template! {
        <box
            ref={area} style={props.style()} on:keydown={|e| keys(e)} on:resize={|_| measured.update(|n| *n += 1)}
            on:contextmenu={|e| {
                e.prevent_default();
                e.stop();
                at_pointer.set(Some((e.position, First::None)));
            }}
        >
            {props.children()}
            {menu()}
        </box>
    }
}

/// The same menu under something, for a button that opens one. Draw it while `open`:
/// `{open.get().then(|| flyout_menu(open.clone(), &anchor, label, entries, LOOK))}`.
pub fn flyout_menu(
    open: Value<bool>,
    anchor: &ElementRef,
    label: Str,
    entries: Vec<Entry>,
    look: &'static MenuLook,
) -> Template {
    menu::menus(Menus {
        entries,
        at: Place::Below(anchor.bounds().unwrap_or_default()),
        window: anchor.window().unwrap_or_default(),
        look,
        label,
        first: First::Top,
        close: Rc::new(move || open.set(false)),
        side: None,
        pointer: None,
        dismiss: None,
    })
}
