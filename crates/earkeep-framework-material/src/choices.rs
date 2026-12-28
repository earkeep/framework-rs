//! Checkboxes, radio buttons, tabs, fields, selects, menus and lists.

use earkeep_framework::{prelude::*, reactive};
use earkeep_framework_kit::{
    CardProps, ChoiceProps, ContextMenuProps, MenuBarProps, MenuButtonProps, NumberProps, RowProps, RowsProps,
    SuggestProps, TextFieldProps, TimeProps, ToggleProps, TokensProps, parts,
};

use crate::{buttons::when, looks, macros::component, ripple::Ripple, style::paths, theme::token};

/// The state layer around a checkbox or a radio button, 40 pixels across.
const HALO: Style = css! {
    display: flex; align-items: center; justify-content: center; position: relative; overflow: hidden; flex-shrink: 0;
    width: 40px; height: 40px; border-radius: 20px; &:hover { background: $state-hover; }
};
const ROW: Style = css! {
    gap: 4px; justify-content: flex-start; border-radius: 20px; &:focus-visible { outline: 3px solid $secondary; }
    &:disabled { opacity: 0.38; }
};
const TEXT: Style = css! { font-family: $sans; font-size: $text-large; letter-spacing: 0.5px; color: $ink; font-weight: 400; white-space: nowrap; };
const INK: Style = css! { color: $ink; };
const PRIMARY: Style = css! { color: $primary; };

const BOX: Style = css! {
    display: flex; align-items: center; justify-content: center; width: 18px; height: 18px; border: 2px solid $text-2;
    border-radius: 2px; transition: background 150ms ease, border-color 150ms ease;
};
const BOX_ON: Style = css! { background: $primary; border-color: $primary; };
const CHECK: Style = css! { width: 16px; height: 16px; color: $on-primary; };

const DASH: &str = "M5 12h14";

fn checkbox(props: Props<ToggleProps>) -> Template {
    let ripple = Ripple::new();
    let (down, up, leave, layer) = (ripple.clone(), ripple.clone(), ripple.clone(), ripple);
    let is_mixed = {
        let props = props.clone();
        move || props.indeterminate().get()
    };
    let is_marked = {
        let props = props.clone();
        move || props.indeterminate().get() || props.bind().get()
    };
    let click = {
        let props = props.clone();
        move || {
            // A mixed one turns all of them on.
            if props.indeterminate().get() {
                props.indeterminate().set(false);
                props.bind().set(false);
            }
            props.bind().update(|on| *on = !*on);
            props.on_change().call(props.bind().get());
        }
    };
    let color = {
        let is_marked = is_marked.clone();
        move || if is_marked() { PRIMARY } else { INK }
    };
    let mark = move || {
        let is_mixed = is_mixed.clone();
        is_marked().then(
            || template! { <icon path={if is_mixed() { DASH } else { paths::CHECK }} stroke={3.0} style={CHECK} /> },
        )
    };
    let (mixed, boxed) = (props.clone(), props.clone());
    template! {
        <button
            role="checkbox" label={props.label()} checked={props.bind().get()} indeterminate={mixed.indeterminate().get()}
            disabled={props.disabled()} style={[ROW, props.style()]} on:click={|_| click()}
            on:pointerdown={|e| down.press(e)} on:pointerup={|_| up.release()} on:pointerleave={|_| leave.release()}
        >
            <box style={HALO}>
                {layer.layer(color())}
                <box style={[BOX, when(boxed.indeterminate().get() || boxed.bind().get(), &BOX_ON)]}>{mark()}</box>
            </box>
            {(!props.bare()).then(|| template! { <text style={TEXT}>{props.label()}</text> })}
        </button>
    }
}

component! {
    /// On or off, or mixed, as part of a form. It shows its label.
    Checkbox(ToggleProps) => checkbox;
}

const GROUP: Style = css! { display: flex; flex-direction: column; align-items: flex-start; };
const RING: Style = css! {
    display: flex; align-items: center; justify-content: center; width: 20px; height: 20px; border: 2px solid $text-2;
    border-radius: 10px;
};
const RING_ON: Style = css! { border-color: $primary; };
const DOT: Style = css! {
    width: 10px; height: 10px; border-radius: 5px; background: $primary;
    transition: transform 350ms cubic-bezier(0.42, 1.67, 0.21, 0.9); @starting { transform: scale(0); } @leaving { transform: scale(0); transition: opacity 150ms ease, transform 200ms cubic-bezier(0.3, 0, 0.8, 0.15); }
};

fn radio(props: Props<ChoiceProps>, i: usize, text: String, at: ElementRef, choose: Rc<dyn Fn(usize)>) -> Template {
    let ripple = Ripple::new();
    let (down, up, leave, layer) = (ripple.clone(), ripple.clone(), ripple.clone(), ripple);
    let is_on = {
        let props = props.clone();
        move || props.bind().get() == i
    };
    let color = {
        let is_on = is_on.clone();
        move || if is_on() { PRIMARY } else { INK }
    };
    let (checked, focusable, ring, dot) = (is_on.clone(), is_on.clone(), is_on.clone(), is_on);
    template! {
        <button
            ref={at} role="radio" checked={checked()} disabled={props.disabled()} focusable={focusable()} label={text.clone()}
            style={ROW} on:click={|_| choose(i)} on:pointerdown={|e| down.press(e)} on:pointerup={|_| up.release()}
            on:pointerleave={|_| leave.release()}
        >
            <box style={HALO}>
                {layer.layer(color())}
                <box style={[RING, when(ring(), &RING_ON)]}>{dot().then(|| template! { <box style={DOT} /> })}</box>
            </box>
            <text style={TEXT}>{text.clone()}</text>
        </button>
    }
}

component! {
    /// Radio buttons: one of a few, all of them on show.
    RadioGroup(ChoiceProps) => |props| {
        let refs: Rc<std::cell::RefCell<Vec<ElementRef>>> = Rc::default();
        let at = move |i: usize| {
            let mut all = refs.borrow_mut();
            while all.len() <= i {
                all.push(ElementRef::default());
            }
            all[i].clone()
        };
        let choose = {
            let props = props.clone();
            move |i: usize| {
                props.bind().set(i);
                props.on_change().call(i);
            }
        };
        let keys = {
            let (props, at, choose) = (props.clone(), at.clone(), choose.clone());
            move |event: &Event| {
                let (now, count) = (props.bind().get(), props.options().len());
                if count == 0 {
                    return;
                }
                let to = match &*event.key.key {
                    "ArrowDown" | "ArrowRight" => (now + 1) % count,
                    "ArrowUp" | "ArrowLeft" => (now + count - 1) % count,
                    "Home" => 0,
                    "End" => count - 1,
                    _ => return,
                };
                event.prevent_default();
                choose(to);
                reactive::flush();
                at(to).focus();
            }
        };
        let options = {
            let props = props.clone();
            move || props.options().into_iter().enumerate().collect::<Vec<_>>()
        };
        let line = {
            let props = props.clone();
            move |(i, text): (usize, String)| radio(props.clone(), i, text, at(i), Rc::new(choose.clone()))
        };
        template! {
            <box role="radiogroup" label={props.label()} style={[GROUP, props.style()]} on:keydown={|e| keys(e)}>
                {repeat(options(), |o| o.clone(), line.clone())}
            </box>
        }
    };
}

component! {
    /// The filled text field.
    TextField(TextFieldProps) => |props| parts::text_field(props, &looks::TEXT_FIELD);
    OutlinedTextField(TextFieldProps) => |props| parts::text_field(props, &looks::OUTLINED_TEXT_FIELD);
    /// One of many, in a list that opens: the exposed dropdown menu.
    Select(ChoiceProps) => |props| parts::select(props, &looks::SELECT);
    /// A button that opens a menu.
    MenuButton(MenuButtonProps) => |props| parts::menu_button(props, &looks::BUTTON, &looks::POPUP);
    /// A menu button whose menu is in the tertiary colours.
    VibrantMenuButton(MenuButtonProps) => |props| parts::menu_button(props, &looks::BUTTON, &looks::VIBRANT_POPUP);
    MenuBar(MenuBarProps) => |props| parts::menu_bar(props, &looks::MENU_BAR);
    ContextMenu(ContextMenuProps) => |props| parts::context_menu(props, &looks::MENU);
    NumberField(NumberProps) => |props| parts::number_field(props, &looks::NUMBER);
    ComboBox(SuggestProps) => |props| parts::suggest(props, &looks::COMBO);
    TokenField(TokensProps) => |props| parts::token_field(props, &looks::TOKENS);
    /// The time input: typed hours and minutes.
    TimeField(TimeProps) => |props| parts::time_field(props, &looks::TIME_FIELD);
    /// Columns of hours and minutes. [`TimePickerDialog`](crate::TimePickerDialog) is Material's dial.
    TimePicker(TimeProps) => |props| parts::time_picker(props, &looks::TIME);
    /// The outlined card.
    Card(CardProps) => |props| parts::card(props, &looks::CARD);
    FilledCard(CardProps) => |props| parts::card(props, &looks::FILLED_CARD);
    ElevatedCard(CardProps) => |props| parts::card(props, &looks::ELEVATED_CARD);
    /// A list: rows that belong together.
    Rows(RowsProps) => |props| parts::rows(props, &looks::ROWS);
    /// A line of [`Rows`].
    Row(RowProps) => |props| parts::row(props, &looks::ROW);
}
