//! A text field that offers what could be meant.
//!
//! - [`suggest`]: a combo box or an auto-suggest box. Typing filters the list, arrows go through it
//!   while the focus stays in the field, Enter takes, Escape closes and then empties.
//! - [`token_field`]: several of them in one field. Enter or a comma adds what is typed, Backspace in
//!   an empty field goes to the last one, and Delete removes it.

use std::cell::Cell;

use earkeep_framework::{prelude::*, reactive, style::Str};

use crate::{looks::PopupLook, parts::beside};

#[derive(Props)]
pub struct SuggestProps {
    pub label: Str,
    /// What is in the field.
    pub bind: Value<String>,
    /// What can be offered.
    pub options: Vec<String>,
    /// Whether the list shows only what has the typed text in it. Leave out if `options` are
    /// already an answer to it.
    #[prop(default = true)]
    pub filter: bool,
    /// Only one of the options may stay in the field.
    #[prop(default)]
    pub strict: bool,
    /// An option was taken, or Enter pressed on what was typed.
    #[prop(default)]
    pub on_choose: Callback<String>,
    /// Said in the list when nothing matches. Empty closes the list instead.
    #[prop(default = "".into())]
    pub none: Str,
    #[prop(default = "".into())]
    pub placeholder: Str,
    /// The label is only told, not shown: the place or the placeholder says it already.
    #[prop(default)]
    pub bare: bool,
    #[prop(default)]
    pub disabled: bool,
    /// Whether the list is down.
    #[prop(default)]
    pub open: Value<bool>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

pub struct SuggestLook {
    pub column: Style,
    pub label: Style,
    /// The field and its button.
    pub row: Style,
    pub input: Style,
    pub button: Style,
    pub icon: Style,
    /// The button's picture, or no button.
    pub glyph: Option<&'static str>,
    /// Whether the button shows every option, as of a combo box, or sends what is typed, as of a search.
    pub is_toggle: bool,
    pub popup: &'static PopupLook,
}

/// Which of the options are offered for a text.
pub fn matching(options: &[String], text: &str) -> Vec<String> {
    let text = text.trim().to_lowercase();
    options.iter().filter(|o| o.to_lowercase().contains(&text)).cloned().collect()
}

/// The lines of an open list, to scroll to the one the arrows are on.
#[derive(Clone, Default)]
struct Seen(Rc<std::cell::RefCell<Vec<ElementRef>>>);
impl Seen {
    fn line(&self, i: usize) -> ElementRef {
        let mut all = self.0.borrow_mut();
        while all.len() <= i {
            all.push(ElementRef::default());
        }
        all[i].clone()
    }
    fn show(&self, i: usize) {
        reactive::flush();
        self.line(i).scroll_into_view();
    }
}

/// A list under a field that does not take the focus from it.
fn offers(
    look: &'static PopupLook,
    anchor: &ElementRef,
    label: Str,
    items: Vec<String>,
    active: Value<Option<usize>>,
    none: Str,
    take: Rc<dyn Fn(String)>,
    seen: Seen,
) -> Template {
    let lines = items.len().max(1);
    let place = beside(
        anchor.bounds().unwrap_or_default(),
        anchor.window().unwrap_or_default(),
        lines as f32 * look.item_height + look.edges,
    );
    let is_empty = items.is_empty();
    template! {
        <layer>
            <box role="listbox" label={label.clone()} style={[look.list.clone(), place.clone()]} on:pointerdown={|e| e.prevent_default()}>
                {is_empty.then(|| template! { <box style={look.item.clone()}><text style={look.text.clone()}>{none.clone()}</text></box> })}
                {repeat(items.clone().into_iter().enumerate(), |(i, o)| (*i, o.clone()), move |(i, option)| {
                    let (take, active, seen) = (take.clone(), active.clone(), seen.clone());
                    let is_on = {
                        let active = active.clone();
                        move || active.get() == Some(i)
                    };
                    let line = seen.line(i);
                    let text = option.clone();
                    let (checked, styled) = (is_on.clone(), is_on);
                    template! {
                        <button
                            ref={line.clone()} role="option" focusable={false} label={option.clone()} checked={checked()}
                            style={[look.item.clone(), if styled() { look.item_on.clone() } else { Style::NONE }]}
                            on:click={|_| take(text.clone())}
                        >
                            <text style={look.text.clone()}>{option.clone()}</text>
                        </button>
                    }
                })}
            </box>
        </layer>
    }
}

pub fn suggest(props: Props<SuggestProps>, look: &'static SuggestLook) -> Template {
    let (open, active, anchor) = (props.open(), Value::new(None::<usize>), ElementRef::default());
    // A list that is down from the start finds its place once there is a layout.
    let measured = Value::new(0u32);
    let field = ElementRef::default();
    let seen = Seen::default();
    // Whether the text narrows the list, which it does not before something is typed.
    let typed = Value::new(false);
    let offered = {
        let (props, typed) = (props.clone(), typed.clone());
        move || {
            if props.filter() && typed.get() {
                matching(&props.options(), &props.bind().get())
            } else {
                props.options()
            }
        }
    };
    // What a strict field goes back to.
    // Read without listening, or a new text would draw the whole field anew.
    let last: Value<String> = Value::new(reactive::untracked(|| props.bind().with(String::clone)));
    let take: Rc<dyn Fn(String)> = {
        let (props, open, active, typed, last) =
            (props.clone(), open.clone(), active.clone(), typed.clone(), last.clone());
        Rc::new(move |text: String| {
            open.set(false);
            active.set(None);
            typed.set(false);
            last.set(text.clone());
            props.bind().set(text.clone());
            props.on_choose().call(text);
        })
    };
    let show = {
        let (props, open, active, typed, offered) =
            (props.clone(), open.clone(), active.clone(), typed.clone(), offered.clone());
        move || {
            if !props.disabled() {
                typed.set(false);
                let now = props.bind().get();
                active.set(offered().iter().position(|o| *o == now));
                open.set(true);
            }
        }
    };
    let settle = {
        let (props, last, typed) = (props.clone(), last.clone(), typed.clone());
        move || {
            if !props.strict() || !typed.get() {
                return;
            }
            let now = props.bind().get().trim().to_lowercase();
            let found = props.options().into_iter().find(|o| o.to_lowercase() == now);
            props.bind().set(found.unwrap_or_else(|| last.get()));
            last.set(props.bind().get());
            typed.set(false);
        }
    };
    let keys = {
        let (props, open, active, offered, take, show) =
            (props.clone(), open.clone(), active.clone(), offered.clone(), take.clone(), show.clone());
        let (settle, seen) = (settle.clone(), seen.clone());
        move |event: &Event| {
            let key = &*event.key.key;
            let count = offered().len();
            match key {
                "ArrowDown" | "ArrowUp" => {
                    event.prevent_default();
                    if !open.get() {
                        show();
                    }
                    if event.modifiers.alt || count == 0 {
                        return;
                    }
                    let by = if key == "ArrowDown" { 1 } else { count - 1 };
                    let from = active.get().filter(|a| *a < count);
                    let to = match from {
                        Some(at) => (at + by) % count,
                        None if key == "ArrowDown" => 0,
                        None => count - 1,
                    };
                    active.set(Some(to));
                    seen.show(to);
                }
                "Enter" => {
                    let chosen = active.get().filter(|_| open.get()).and_then(|i| offered().get(i).cloned());
                    if let Some(text) = chosen {
                        event.prevent_default();
                        take(text);
                    } else if props.strict() {
                        settle();
                        open.set(false);
                    } else {
                        take(props.bind().get());
                    }
                }
                "Escape" => {
                    if open.get() {
                        event.prevent_default();
                        open.set(false);
                        active.set(None);
                    } else if !props.bind().with(String::is_empty) && !props.strict() {
                        event.prevent_default();
                        props.bind().set(String::new());
                    }
                }
                "Tab" => open.set(false),
                _ => {}
            }
        }
    };
    let list = {
        let (props, offered, anchor, active, take) =
            (props.clone(), offered.clone(), anchor.clone(), active.clone(), take.clone());
        let seen = seen.clone();
        move || {
            let items = offered();
            (!items.is_empty() || !props.none().is_empty()).then(|| {
                offers(
                    look.popup,
                    &anchor,
                    props.label(),
                    items,
                    active.clone(),
                    props.none(),
                    take.clone(),
                    seen.clone(),
                )
            })
        }
    };
    let input_name = {
        let props = props.clone();
        move || props.label()
    };
    let (edited, shown, hidden) = (typed.clone(), open.clone(), open.clone());
    let (at, left, edited_active) = (field.clone(), settle.clone(), active.clone());
    let press = {
        let (props, open, take, show, field) = (props.clone(), open.clone(), take.clone(), show.clone(), field.clone());
        move |event: &Event| {
            event.prevent_default();
            field.focus();
            if !look.is_toggle {
                take(props.bind().get());
            } else if open.get() {
                open.set(false);
            } else {
                reactive::flush();
                show();
            }
        }
    };
    // Set by the pointer, so that the click after it does not do it again.
    let pointed = Rc::new(Cell::new(false));
    let button = move |glyph: &'static str| {
        let (down, click, pointed, was) = (press.clone(), press.clone(), pointed.clone(), pointed.clone());
        template! {
            <button
                label={if look.is_toggle { "Show options" } else { "Search" }} focusable={false}
                style={look.button.clone()}
                on:pointerdown={|e| {
                    pointed.set(true);
                    down(e);
                }}
                on:click={|e| {
                    if !was.replace(false) {
                        click(e);
                    }
                }}
            >
                <icon path={glyph} stroke={1.6} style={look.icon.clone()} />
            </button>
        }
    };
    template! {
        <box style={[look.column.clone(), props.style()]}>
            {(!props.bare()).then(|| template! { <text decorative style={look.label.clone()}>{props.label()}</text> })}
            <box ref={anchor} style={look.row.clone()} on:resize={|_| measured.update(|n| *n += 1)}>
                <input
                    ref={at.clone()} role="combobox" label={input_name()} placeholder={props.placeholder()}
                    disabled={props.disabled()} bind={props.bind()} style={look.input.clone()}
                    on:input={|_| {
                        edited.set(true);
                        edited_active.set(None);
                        shown.set(true);
                    }}
                    on:blur={|_| {
                        hidden.set(false);
                        left();
                    }}
                    on:keydown={|e| keys(e)}
                />
                {look.glyph.map(|glyph| button.clone()(glyph))}
            </box>
            {{
                measured.get();
                open.get().then(&list)
            }}
        </box>
    }
}

#[derive(Props)]
pub struct TokensProps {
    pub label: Str,
    pub bind: Value<Vec<String>>,
    /// Offered while something is typed.
    #[prop(default)]
    pub options: Vec<String>,
    #[prop(default = "".into())]
    pub placeholder: Str,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

pub struct TokensLook {
    pub column: Style,
    pub label: Style,
    /// What the tokens and the input are in. It should wrap.
    pub field: Style,
    pub token: Style,
    pub text: Style,
    pub remove: Style,
    pub icon: Style,
    pub input: Style,
    pub popup: &'static PopupLook,
}

pub fn token_field(props: Props<TokensProps>, look: &'static TokensLook) -> Template {
    let (text, active) = (Value::new(String::new()), Value::new(None::<usize>));
    let (anchor, field) = (ElementRef::default(), ElementRef::default());
    let seen = Seen::default();
    // The token that the arrows are on.
    let at_token = Value::new(None::<usize>);
    let refs: Rc<std::cell::RefCell<Vec<ElementRef>>> = Rc::default();
    let token = move |i: usize| {
        let mut all = refs.borrow_mut();
        while all.len() <= i {
            all.push(ElementRef::default());
        }
        all[i].clone()
    };
    let go = {
        let (at_token, token) = (at_token.clone(), token.clone());
        move |i: usize| {
            at_token.set(Some(i));
            reactive::flush();
            token(i).focus();
        }
    };
    let add = {
        let (props, text, active) = (props.clone(), text.clone(), active.clone());
        Rc::new(move |new: String| {
            let new = new.trim().to_owned();
            if !new.is_empty() && !props.bind().with(|all| all.contains(&new)) {
                props.bind().update(|all| all.push(new));
            }
            text.set(String::new());
            active.set(None);
        })
    };
    let remove = {
        let (props, field, go) = (props.clone(), field.clone(), go.clone());
        move |i: usize| {
            if props.disabled() {
                return;
            }
            props.bind().update(|all| {
                if i < all.len() {
                    all.remove(i);
                }
            });
            reactive::flush();
            if i < props.bind().with(Vec::len) {
                go(i);
            } else {
                field.focus();
            }
        }
    };
    let offered = {
        let (props, text) = (props.clone(), text.clone());
        move || {
            if text.with(|t| t.trim().is_empty()) {
                return Vec::new();
            }
            let taken = props.bind().get();
            matching(&props.options(), &text.get()).into_iter().filter(|o| !taken.contains(o)).collect::<Vec<_>>()
        }
    };
    let keys = {
        let (props, text, active, offered, add, go) =
            (props.clone(), text.clone(), active.clone(), offered.clone(), add.clone(), go.clone());
        let seen = seen.clone();
        move |event: &Event| {
            let key = &*event.key.key;
            let items = offered();
            let count = items.len();
            match key {
                "ArrowDown" | "ArrowUp" if count > 0 => {
                    let by = if key == "ArrowDown" { 1 } else { count - 1 };
                    let to = match active.get().filter(|a| *a < count) {
                        Some(at) => (at + by) % count,
                        None if key == "ArrowDown" => 0,
                        None => count - 1,
                    };
                    active.set(Some(to));
                    seen.show(to);
                }
                "Enter" | "," => {
                    let chosen = active.get().and_then(|i| items.get(i).cloned()).unwrap_or_else(|| text.get());
                    add(chosen);
                }
                "Escape" if !text.with(String::is_empty) => {
                    text.set(String::new());
                    active.set(None);
                }
                "Backspace" | "ArrowLeft" if text.with(String::is_empty) => {
                    if let Some(last) = props.bind().with(Vec::len).checked_sub(1) {
                        go(last);
                    }
                }
                _ => return,
            }
            event.prevent_default();
        }
    };
    let list = {
        let (props, offered, anchor, active, add) =
            (props.clone(), offered.clone(), anchor.clone(), active.clone(), add.clone());
        let seen = seen.clone();
        move || {
            let items = offered();
            let add = add.clone();
            (!items.is_empty()).then(|| {
                let take: Rc<dyn Fn(String)> = Rc::new(move |o| add(o));
                offers(look.popup, &anchor, props.label(), items, active.clone(), "".into(), take, seen.clone())
            })
        }
    };
    let tokens = {
        let props = props.clone();
        move || props.bind().get().into_iter().enumerate().collect::<Vec<_>>()
    };
    let one = {
        let (props, token, remove, field) = (props.clone(), token.clone(), remove.clone(), field.clone());
        let (go, at_token) = (go.clone(), at_token.clone());
        move |(i, name): (usize, String)| {
            let keys = {
                let (props, go, remove, field) = (props.clone(), go.clone(), remove.clone(), field.clone());
                move |event: &Event| {
                    let count = props.bind().with(Vec::len);
                    match &*event.key.key {
                        "ArrowLeft" if i > 0 => go(i - 1),
                        "ArrowRight" if i + 1 < count => go(i + 1),
                        "ArrowRight" => field.focus(),
                        "Delete" | "Backspace" => remove(i),
                        _ => return,
                    }
                    event.prevent_default();
                }
            };
            let remove = remove.clone();
            template! {
                <box style={look.token.clone()}>
                    <button
                        ref={token(i)} label={name.clone()} focusable={at_token.get() == Some(i)} disabled={props.disabled()}
                        style={look.text.clone()} on:keydown={|e| keys(e)}
                    >
                        {name.clone()}
                    </button>
                    <button
                        label={format!("Remove {name}")} focusable={false} disabled={props.disabled()}
                        style={look.remove.clone()} on:click={|_| remove(i)}
                    >
                        <icon path="M6 6l12 12M18 6L6 18" stroke={1.8} style={look.icon.clone()} />
                    </button>
                </box>
            }
        }
    };
    let (typing, edited, hidden) = (text.clone(), active.clone(), text.clone());
    let at = field.clone();
    template! {
        <box style={[look.column.clone(), props.style()]}>
            <text decorative style={look.label.clone()}>{props.label()}</text>
            <box ref={anchor} role="group" label={props.label()} style={look.field.clone()}>
                {repeat(tokens(), |t| t.clone(), one.clone())}
                <input
                    ref={at.clone()} role="combobox" label={props.label()} disabled={props.disabled()} bind={text.clone()}
                    placeholder={if props.bind().with(Vec::is_empty) { props.placeholder() } else { "".into() }}
                    style={look.input.clone()} on:input={|_| edited.set(None)}
                    on:blur={|_| {
                        if !typing.with(String::is_empty) && hidden.with(|t| !t.is_empty()) {
                            add(typing.get());
                        }
                    }}
                    on:keydown={|e| keys(e)}
                />
            </box>
            {list()}
        </box>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matching_takes_any_part_and_any_case() {
        let all = ["Apple", "Pear", "Grape"].map(str::to_owned);
        assert_eq!(matching(&all, "AP"), ["Apple", "Grape"]);
        assert_eq!(matching(&all, ""), all);
        assert!(matching(&all, "kiwi").is_empty());
    }
}
