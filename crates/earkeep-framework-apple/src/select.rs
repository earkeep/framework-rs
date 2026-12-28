//! The pop-up button of macOS: its list opens with the chosen item over the button, so that the
//! pointer is already there.

use std::{cell::RefCell, collections::HashMap};

use earkeep_framework::{prelude::*, reactive, scene::Rect};
use earkeep_framework_kit::ChoiceProps;

use crate::looks;

/// Around the list, and from the edges of the window.
const PADDING: f32 = 5.0;
const EDGE: f32 = 8.0;
/// How much further right the text of an item is than the text of the button, and the list more left.
const INSET: f32 = 21.0;
/// Lucide `chevrons-up-down`, narrower.
const CHEVRONS: &str = "M8 9l4-4 4 4M8 15l4 4 4-4";
const CHECK: &str = "M20 6L9 17l-5-5";

/// The chosen item over the button, as far as the window lets it.
fn over(at: Rect, window: (f32, f32), chosen: usize, count: usize) -> Style {
    let row = looks::POPUP.item_height;
    let height = count as f32 * row + 2.0 * PADDING;
    let wanted = at.y + (at.h - row) / 2.0 - PADDING - chosen as f32 * row;
    let top = wanted.min(window.1 - height - EDGE).max(EDGE);
    let left = (at.x - INSET).max(EDGE);
    let width = at.w + INSET;
    css! {
        position: absolute; left: {left}px; top: {top}px; min-width: {width}px; max-height: {window.1 - top - EDGE}px;
        overflow-y: auto;
    }
}

type Refs = Rc<RefCell<HashMap<usize, ElementRef>>>;

fn at(refs: &Refs, i: usize) -> ElementRef {
    refs.borrow_mut().entry(i).or_default().clone()
}

fn line(props: Props<ChoiceProps>, open: Value<bool>, reference: ElementRef, i: usize, text: String) -> Template {
    let look = &looks::POPUP;
    let is_on = props.bind().get() == i;
    let label = text.clone();
    let choose = move || {
        open.set(false);
        props.bind().set(i);
        props.on_change().call(i);
    };
    template! {
        <button
            ref={reference.clone()} role="option" label={label.clone()} checked={is_on} autofocus={is_on}
            style={look.item.clone()} on:click={|_| choose()}
        >
            <icon path={CHECK} stroke={2.5} style={[look.icon.clone(), if is_on { Style::NONE } else { css! { opacity: 0; } }]} />
            <text style={look.text.clone()}>{text.clone()}</text>
        </button>
    }
}

fn list(props: Props<ChoiceProps>, open: Value<bool>, anchor: ElementRef) -> Template {
    let chosen = props.bind().get();
    let options = props.options();
    let place = over(anchor.bounds().unwrap_or_default(), anchor.window().unwrap_or_default(), chosen, options.len());
    let refs: Refs = Rc::default();
    let now = Rc::new(std::cell::Cell::new(chosen));
    let keys = {
        let (refs, options, open) = (refs.clone(), options.clone(), open.clone());
        move |event: &Event| {
            let (key, count) = (&*event.key.key, options.len());
            if key == "Tab" {
                event.prevent_default();
                return open.set(false);
            }
            let from = now.get();
            let to = match key {
                "ArrowDown" => Some((from + 1).min(count.saturating_sub(1))),
                "ArrowUp" => Some(from.saturating_sub(1)),
                "Home" => Some(0),
                "End" => count.checked_sub(1),
                // By its first letter, as every system does.
                _ => event.key.text.as_ref().filter(|t| !t.trim().is_empty()).and_then(|letter| {
                    let letter = letter.to_lowercase();
                    (1..=count).map(|by| (from + by) % count).find(|i| options[*i].to_lowercase().starts_with(&letter))
                }),
            };
            if let Some(to) = to {
                event.prevent_default();
                now.set(to);
                at(&refs, to).focus();
            }
        }
    };
    let lines = {
        let options = options.clone();
        move || options.clone().into_iter().enumerate().collect::<Vec<_>>()
    };
    let one = {
        let (props, open, refs) = (props.clone(), open.clone(), refs.clone());
        move |(i, text): (usize, String)| line(props.clone(), open.clone(), at(&refs, i), i, text)
    };
    let dismiss = open.clone();
    template! {
        <layer modal role="listbox" label={props.label()} on:dismiss={|_| dismiss.set(false)} on:keydown={|e| keys(e)}>
            <box style={[looks::POPUP.list.clone(), place.clone()]}>
                {repeat(lines(), |l| l.0, one.clone())}
            </box>
        </layer>
    }
}

/// One of many, in a list that opens: a pop-up button.
#[derive(Default)]
pub struct Select;

#[view]
impl View for Select {
    type Props = ChoiceProps;
    fn render(&self, props: Props<ChoiceProps>) -> Template {
        let look = &looks::SELECT;
        let (open, anchor) = (Value::new(reactive::untracked(|| props.open())), ElementRef::default());
        // One that is open from the start learns where its button is only after it was laid out.
        let measured = Value::new(0u32);
        let now = {
            let props = props.clone();
            move || props.options().get(props.bind().get()).cloned().unwrap_or_default()
        };
        let name = {
            let (props, now) = (props.clone(), now.clone());
            move || format!("{}, {}", props.label(), now())
        };
        let keys = {
            let open = open.clone();
            move |event: &Event| {
                if matches!(&*event.key.key, "ArrowDown" | "ArrowUp") && !open.get() {
                    event.prevent_default();
                    open.set(true);
                }
            }
        };
        let opened = {
            let (props, open, anchor) = (props.clone(), open.clone(), anchor.clone());
            move || list(props.clone(), open.clone(), anchor.clone())
        };
        let drop = {
            let (open, measured) = (open.clone(), measured.clone());
            move || {
                measured.get();
                open.get().then(&opened)
            }
        };
        template! {
            <box style={[look.column.clone(), props.style()]} on:resize={|_| measured.update(|n| *n += 1)}>
                <text decorative style={look.label.clone()}>{props.label()}</text>
                <button
                    ref={anchor} role="combobox" label={name()} disabled={props.disabled()} style={look.button.clone()}
                    on:click={|_| open.set(true)} on:keydown={|e| keys(e)}
                >
                    <text style={look.text.clone()}>{now()}</text>
                    <icon path={CHEVRONS} stroke={2.0} style={look.chevron.clone()} />
                </button>
                {drop()}
            </box>
        }
    }
}
