//! The menus of a window, side by side, as in the ARIA menubar pattern.
//!
//! Left and Right go from one to the next, also while one is open. Down, Enter and Space open it at
//! its first line, Up at its last. While one is open, the pointer over another opens that one.

use std::cell::Cell;

use earkeep_framework::{prelude::*, reactive, scene::Point, style::Str};

use crate::menu::{self, Entry, First, MenuLook, Menus, Place};

#[derive(Props)]
pub struct MenuBarProps {
    /// Names the bar for screen readers.
    pub label: Str,
    /// Each menu with its name.
    pub menus: Vec<(String, Vec<Entry>)>,
    /// The menu that is down from the start.
    #[prop(default)]
    pub open: Option<usize>,
    /// Access keys: Alt with the first letter of a menu opens it, and so does the letter alone
    /// while the focus is on the bar.
    #[prop(default)]
    pub access_keys: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

pub struct MenuBarLook {
    pub bar: Style,
    pub title: Style,
    pub title_open: Style,
    pub menu: &'static MenuLook,
}

pub fn menu_bar(props: Props<MenuBarProps>, look: &'static MenuBarLook) -> Template {
    let open: Value<Option<(usize, First)>> =
        Value::new(reactive::untracked(|| props.open()).map(|i| (i, First::None)));
    let measured = Value::new(0u32);
    // The one that Tab goes to.
    let at = Value::new(0usize);
    let refs: Rc<std::cell::RefCell<Vec<ElementRef>>> = Rc::default();
    let title = move |i: usize| {
        let mut all = refs.borrow_mut();
        while all.len() <= i {
            all.push(ElementRef::default());
        }
        all[i].clone()
    };
    let count = {
        let props = props.clone();
        move || props.menus().len()
    };
    let go = {
        let (at, title) = (at.clone(), title.clone());
        move |i: usize| {
            at.set(i);
            reactive::flush();
            title(i).focus();
        }
    };
    let close: Rc<dyn Fn()> = {
        let (open, go) = (open.clone(), go.clone());
        Rc::new(move || {
            if let Some((i, _)) = open.get() {
                open.set(None);
                go(i);
            }
        })
    };
    let show = {
        let (open, at) = (open.clone(), at.clone());
        move |i: usize, first: First| {
            at.set(i);
            open.set(Some((i, first)));
        }
    };
    let keys = {
        let (at, go, show, count) = (at.clone(), go.clone(), show.clone(), count.clone());
        let props = props.clone();
        move |event: &Event| {
            let typed = event.key.text.as_ref().filter(|t| !t.trim().is_empty() && props.access_keys());
            if let Some(letter) = typed.map(|t| t.to_lowercase()) {
                let found = props.menus().iter().position(|(name, _)| name.to_lowercase().starts_with(&letter));
                if let Some(i) = found {
                    event.prevent_default();
                    return show(i, First::Top);
                }
            }
            let (now, count) = (at.get(), count().max(1));
            match &*event.key.key {
                "ArrowRight" => go((now + 1) % count),
                "ArrowLeft" => go((now + count - 1) % count),
                "Home" => go(0),
                "End" => go(count - 1),
                "ArrowDown" | "Enter" | " " => show(now, First::Top),
                "ArrowUp" => show(now, First::Bottom),
                _ => return,
            }
            event.prevent_default();
        }
    };
    // Which title is under a point.
    let under = {
        let (title, count) = (title.clone(), count.clone());
        move |p: Point| (0..count()).find(|i| title(*i).bounds().is_some_and(|r| r.contains(p)))
    };
    let pointed: Rc<Cell<Option<Point>>> = Rc::default();
    let dropped = {
        let (props, open, title, close, show, under) =
            (props.clone(), open.clone(), title.clone(), close.clone(), show.clone(), under.clone());
        let at = at.clone();
        let measured = measured.clone();
        move |i: usize| {
            measured.get();
            let (_, first) = open.get()?;
            let (name, entries) = props.menus().into_iter().nth(i)?;
            let count = props.menus().len();
            let moved: Rc<dyn Fn(Point)> = {
                let (under, show, pointed) = (under.clone(), show.clone(), pointed.clone());
                Rc::new(move |p| {
                    pointed.set(Some(p));
                    if let Some(other) = under(p).filter(|o| *o != i) {
                        show(other, First::None);
                    }
                })
            };
            let dismiss: Rc<dyn Fn()> = {
                let (under, close, show, pointed, open) =
                    (under.clone(), close.clone(), show.clone(), pointed.clone(), open.clone());
                Rc::new(move || match pointed.take().and_then(&under) {
                    Some(other) if other != i => show(other, First::None),
                    // A press on its own title closes it.
                    Some(_) => open.set(None),
                    None => close(),
                })
            };
            let side: Rc<dyn Fn(i32)> = {
                let (show, at) = (show.clone(), at.clone());
                Rc::new(move |by| show((at.get() + count).wrapping_add_signed(by as isize) % count, First::Top))
            };
            Some(menu::menus(Menus {
                entries,
                at: Place::Below(title(i).bounds().unwrap_or_default()),
                window: title(i).window().unwrap_or_default(),
                look: look.menu,
                label: name.into(),
                first,
                close: close.clone(),
                side: Some(side),
                pointer: Some(moved),
                dismiss: Some(dismiss),
            }))
        }
    };
    let shown = {
        let open = open.clone();
        move || open.get().map(|o| o.0).into_iter().collect::<Vec<_>>()
    };
    let titles = {
        let props = props.clone();
        move || props.menus().into_iter().map(|(name, _)| name).enumerate().collect::<Vec<_>>()
    };
    let one = {
        let (open, at, title, show) = (open.clone(), at.clone(), title.clone(), show.clone());
        let props = props.clone();
        move |(i, name): (usize, String)| {
            let is_open = {
                let open = open.clone();
                move || open.get().is_some_and(|(o, _)| o == i)
            };
            let (show, shut, open) = (show.clone(), open.clone(), is_open.clone());
            let focus = at.clone();
            let access = name.chars().next().filter(|_| props.access_keys()).map(|c| format!("alt+{c}"));
            template! {
                <button
                    ref={title(i)} role="menuitem" label={name.clone()} focusable={at.get() == i}
                    style={[look.title.clone(), if open() { look.title_open.clone() } else { Style::NONE }]}
                    on:click={|_| {
                        if shut.get().is_some() {
                            shut.set(None);
                        } else {
                            show(i, First::None);
                        }
                    }}
                    on:focus={|_| focus.set(i)} shortcut={access.clone().unwrap_or_default()}
                >
                    {name.clone()}
                </button>
            }
        }
    };
    template! {
        <box
            role="menubar" label={props.label()} style={[look.bar.clone(), props.style()]} on:keydown={|e| keys(e)}
            on:resize={|_| measured.update(|n| *n += 1)}
        >
            {repeat(titles(), |t| t.clone(), one.clone())}
            {repeat(shown(), |i| *i, dropped.clone())}
        </box>
    }
}
