//! The components, from a look and their props.

use std::cell::RefCell;

use earkeep_framework::{
    prelude::*,
    reactive,
    scene::{Point, Rect},
    style::{Decl, Length, Str},
    tree::{Draw, Painter, Range},
};

use crate::{
    looks::*,
    press::{Touch, touch},
    props::*,
};

// So that `component!` finds the parts that have a module of their own.
pub use crate::{calendar::calendar, outline::outline, sheet::popover, sheet::sheet, split::split};
pub use crate::{
    context_menu::context_menu,
    menu_bar::menu_bar,
    number::number_field,
    suggest::{suggest, token_field},
    time::{time_field, time_picker},
};

const CHECK: &str = "M5 12.5l4.5 4.5L19 7.5";
const DASH: &str = "M6 12h12";
const CHEVRON: &str = "M6 9l6 6 6-6";
const CROSS: &str = "M6 6l12 12M18 6L6 18";
const INFO: &str = "M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18M12 11v5M12 7.6v.2";
const WARNING: &str = "M12 4L2.8 20h18.4zM12 10v4.5M12 17.2v.2";

fn when(on: bool, style: &Style) -> Style {
    if on { style.clone() } else { Style::NONE }
}
fn tone(tone: Tone) -> usize {
    Tone::ALL.iter().position(|t| *t == tone).unwrap_or(0)
}

/// Elements that take the focus from each other.
#[derive(Clone, Default)]
struct Refs(Rc<RefCell<Vec<ElementRef>>>);
impl Refs {
    fn get(&self, i: usize) -> ElementRef {
        let mut all = self.0.borrow_mut();
        while all.len() <= i {
            all.push(ElementRef::default());
        }
        all[i].clone()
    }
}

/// Where an arrow key goes from `now` among `count` items, around the ends.
fn arrow(key: &str, now: usize, count: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    Some(match key {
        "ArrowDown" | "ArrowRight" => (now + 1) % count,
        "ArrowUp" | "ArrowLeft" => (now + last) % count,
        "Home" => 0,
        "End" => last,
        _ => return None,
    })
}

pub fn button(props: Props<ButtonProps>, look: &'static ButtonLook) -> Template {
    let of = |kind: Kind| &look.kinds[Kind::ALL.iter().position(|k| *k == kind).unwrap_or(1)];
    template! {
        <button
            style={[GROWS, look.base.clone(), of(props.kind()).base.clone(), props.style()]} label={props.label()}
            disabled={props.disabled()} shortcut={props.shortcut()} on:click={|_| props.on_click().call(())}
        >
            {props.icon().map(|icon| template! { <icon src={icon.clone()} style={of(props.kind()).icon.clone()} /> })}
            {props.children()}
        </button>
    }
}

pub fn icon_button(props: Props<IconButtonProps>, look: &'static IconButtonLook) -> Template {
    template! {
        <button
            style={[look.base.clone(), when(props.chosen(), &look.on), props.style()]} label={props.label()}
            disabled={props.disabled()} shortcut={props.shortcut()} on:click={|_| props.on_click().call(())}
        >
            <icon src={props.icon()} style={[look.icon.clone(), when(props.chosen(), &look.icon_on)]} />
        </button>
    }
}

fn flip(props: &Props<ToggleProps>) {
    let bind = props.bind();
    bind.update(|on| *on = !*on);
    props.on_change().call(bind.get());
}

pub fn switch(props: Props<ToggleProps>, look: &'static SwitchLook) -> Template {
    let is_on = {
        let props = props.clone();
        move || props.bind().get()
    };
    template! {
        <button
            role="switch" label={props.label()} checked={props.bind().get()} disabled={props.disabled()}
            style={[look.track.clone(), when(props.bind().get(), &look.track_on), props.style()]}
            on:click={|_| flip(&props)}
        >
            <box style={[look.thumb.clone(), when(is_on(), &look.thumb_on)]} />
        </button>
    }
}

pub fn checkbox(props: Props<ToggleProps>, look: &'static CheckboxLook) -> Template {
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
            if props.indeterminate().get() {
                props.indeterminate().set(false);
                props.bind().set(false);
            }
            flip(&props);
        }
    };
    let tick = {
        let is_mixed = is_mixed.clone();
        move || {
            let path = if is_mixed() { DASH } else { CHECK };
            template! { <icon path={path} stroke={3.0} style={look.check.clone()} /> }
        }
    };
    let (marked, drawn) = (is_marked.clone(), is_marked);
    let mixed = is_mixed;
    template! {
        <button
            role="checkbox" label={props.label()} checked={props.bind().get()} indeterminate={mixed()}
            disabled={props.disabled()} style={[look.row.clone(), props.style()]} on:click={|_| click()}
        >
            <box style={[look.mark.clone(), when(marked(), &look.mark_on)]}>
                {drawn().then(&tick)}
            </box>
            {(!props.bare()).then(|| template! { <text style={look.text.clone()}>{props.label()}</text> })}
        </button>
    }
}

/// What radio buttons, segments and tabs are to a screen reader.
#[derive(Clone, Copy, PartialEq)]
pub enum ChoiceRole {
    Radio,
    Tab,
}

/// Radio buttons, segments and tabs. Tab goes to the chosen one, the arrow keys choose another.
pub fn choice(props: Props<ChoiceProps>, look: &'static ChoiceLook, role: ChoiceRole) -> Template {
    let (group, item) = match role {
        ChoiceRole::Radio => (Role::RadioGroup, Role::Radio),
        ChoiceRole::Tab => (Role::TabList, Role::Tab),
    };
    let refs = Refs::default();
    let keys = {
        let (props, refs) = (props.clone(), refs.clone());
        move |event: &Event| {
            if let Some(to) = arrow(&event.key.key, props.bind().get(), props.options().len()) {
                event.prevent_default();
                props.bind().set(to);
                // Only the chosen one takes the focus, and it has to know that it is.
                reactive::flush();
                refs.get(to).focus();
                props.on_change().call(to);
            }
        }
    };
    let options = {
        let props = props.clone();
        move || props.options().into_iter().enumerate().collect::<Vec<_>>()
    };
    template! {
        <box role={group} label={props.label()} style={[look.group.clone(), props.style()]} on:keydown={|e| keys(e)}>
            {repeat(options(), |o| o.clone(), |(i, text)| template! {
                <button
                    ref={refs.get(i)} role={item} checked={props.bind().get() == i} disabled={props.disabled()}
                    focusable={props.bind().get() == i} label={text.clone()}
                    style={[look.item.clone(), when(props.bind().get() == i, &look.item_on)]}
                    on:click={|_| { props.bind().set(i); props.on_change().call(i) }}
                >
                    {look.mark.as_ref().map(|mark| template! {
                        <box style={[mark.clone(), when(props.bind().get() == i, &look.mark_on)]} />
                    })}
                    {look.check.as_ref().filter(|_| props.bind().get() == i).map(|check| template! {
                        <icon path={CHECK} stroke={2.5} style={check.clone()} />
                    })}
                    <text style={[look.text.clone(), when(props.bind().get() == i, &look.text_on)]}>{text.clone()}</text>
                </button>
            })}
        </box>
    }
}

fn count_of(props: &Props<NavigationProps>, i: usize) -> Option<usize> {
    props.places().get(i).and_then(|place| place.count)
}

pub fn navigation(props: Props<NavigationProps>, look: &'static NavigationLook) -> Template {
    let refs = Refs::default();
    let keys = {
        let (props, refs) = (props.clone(), refs.clone());
        move |event: &Event| {
            if let Some(to) = arrow(&event.key.key, props.bind().get(), props.places().len()) {
                event.prevent_default();
                props.bind().set(to);
                // Only the chosen one takes the focus, and it has to know that it is.
                reactive::flush();
                refs.get(to).focus();
                props.on_change().call(to);
            }
        }
    };
    let places = {
        let props = props.clone();
        move || props.places().into_iter().enumerate().collect::<Vec<_>>()
    };
    template! {
        <box role="navigation" label={props.label()} style={[look.group.clone(), props.style()]} on:keydown={|e| keys(e)}>
            {repeat(places(), |p| (p.0, p.1.label.clone()), |(i, place)| template! {
                <button
                    ref={refs.get(i)} checked={props.bind().get() == i} focusable={props.bind().get() == i}
                    label={match count_of(&props, i) { Some(n) => format!("{}, {n}", place.label), None => place.label.clone() }}
                    style={[look.item.clone(), when(props.bind().get() == i, &look.item_on)]}
                    on:click={|_| { props.bind().set(i); props.on_change().call(i) }}
                >
                    {look.mark.as_ref().map(|mark| template! {
                        <box style={[mark.clone(), when(props.bind().get() == i, &look.mark_on)]} />
                    })}
                    <box style={[look.pill.clone(), when(props.bind().get() == i, &look.pill_on)]}>
                        <icon
                            src={place.icon.clone()}
                            style={[look.icon.clone(), when(props.bind().get() == i, &look.icon_on)]}
                        />
                    </box>
                    // Beside the label: under the icon in a rail, and at the far end of a wide row.
                    <box style={LABELLED}>
                        <text style={[look.text.clone(), when(props.bind().get() == i, &look.text_on)]}>{place.label.clone()}</text>
                        {count_of(&props, i).map(|n| template! {
                            <text style={[look.text.clone(), when(props.bind().get() == i, &look.text_on), AT_END]}>{n}</text>
                        })}
                    </box>
                </button>
            })}
        </box>
    }
}

const LABELLED: Style = css! { display: flex; align-items: center; flex-grow: 1; gap: 6px; };
const AT_END: Style = css! { margin-left: auto; };

/// The nearest step to a value, inside the range.
pub fn stepped(value: f32, min: f32, max: f32, step: f32) -> f32 {
    let value = if step > 0.0 { min + ((value - min) / step).round() * step } else { value };
    value.clamp(min.min(max), max.max(min))
}

pub fn slider(props: Props<SliderProps>, look: &'static SliderLook) -> Template {
    let rail = ElementRef::default();
    let part = {
        let props = props.clone();
        move || {
            let size = props.max() - props.min();
            if size == 0.0 { 0.0 } else { ((props.bind().get() - props.min()) / size).clamp(0.0, 1.0) }
        }
    };
    let put = {
        let props = props.clone();
        move |value: f32| {
            let value = stepped(value, props.min(), props.max(), props.step());
            if value != props.bind().get() {
                props.bind().set(value);
            }
        }
    };
    let point = {
        let (props, put, rail) = (props.clone(), put.clone(), rail.clone());
        move |at: Point| {
            if let Some(room) = rail.bounds().filter(|room| room.w > 0.0) {
                put(props.min() + (at.x - room.x) / room.w * (props.max() - props.min()));
            }
        }
    };
    let held = Rc::new(std::cell::Cell::new(false));
    let press = {
        let (props, point, held) = (props.clone(), point.clone(), held.clone());
        move |event: &Event| {
            if !props.disabled() {
                event.capture_pointer();
                held.set(true);
                point(event.position);
            }
        }
    };
    let drag = {
        let held = held.clone();
        move |event: &Event| {
            if held.get() {
                point(event.position)
            }
        }
    };
    let keys = {
        let props = props.clone();
        move |event: &Event| {
            let size = props.max() - props.min();
            let step = if props.step() > 0.0 { props.step() } else { size / 100.0 };
            let now = props.bind().get();
            let to = match &*event.key.key {
                "ArrowRight" | "ArrowUp" => now + step,
                "ArrowLeft" | "ArrowDown" => now - step,
                "PageUp" => now + (size / 10.0).max(step),
                "PageDown" => now - (size / 10.0).max(step),
                "Home" => props.min(),
                "End" => props.max(),
                _ => return,
            };
            if !props.disabled() {
                event.prevent_default();
                put(to);
            }
        }
    };
    let (fill, thumb) = (part.clone(), part);
    template! {
        <box
            role="slider" label={props.label()} focusable={!props.disabled()}
            range={Range { now: props.bind().get(), min: props.min(), max: props.max() }}
            style={[look.area.clone(), when(props.disabled(), &look.disabled), props.style()]}
            on:pointerdown={|e| press(e)} on:pointermove={|e| drag(e)} on:pointerup={|_| held.set(false)}
            on:keydown={|e| keys(e)}
        >
            <box ref={rail} style={look.rail.clone()}>
                <box style={look.track.clone()} />
                <box style={[look.fill.clone(), css! { width: {fill() * 100.0}%; }]} />
                <box style={[look.thumb.clone(), css! { left: {thumb() * 100.0}%; }]} />
            </box>
        </box>
    }
}

fn below(props: &Props<TextFieldProps>) -> String {
    props.error().unwrap_or_else(|| props.hint().to_string())
}

/// Above and below the text of a field with several lines.
const LINES_PAD: f32 = 8.0;
/// The least height of what has a line of text and a height of its own: it gives way once the text is so large that it
/// would be cut off.
pub(crate) const GROWS: Style = css! { min-height: em(1.25); };
const LINES: Style = css! { height: 96px; padding-top: 8px; padding-bottom: 8px; };
const PASSWORD: Style = css! { display: flex; flex-direction: column; position: relative; min-width: 0; };
const BEFORE_EYE: Style = css! { padding-right: 40px; };
const EYE: Style = css! {
    position: absolute; right: 4px; top: 50%; width: 32px; height: 28px; margin-top: -14px; border-radius: 4px; cursor: pointer;
    &:disabled { opacity: 0.4; }
    &:focus-visible { outline: 2px solid $accent; outline-offset: -2px; }
};
const EYE_ICON: Style = css! { width: 16px; height: 16px; color: $text-2; };
/// Lucide `eye` and `eye-off`.
const EYE_OPEN: &str = "M 2.062 12.348 a 1 1 0 0 1 0 -0.696 a 10.75 10.75 0 0 1 19.876 0 a 1 1 0 0 1 0 0.696 a 10.75 10.75 0 0 1 -19.876 0 M 15 12 a 3 3 0 1 1 -6 0 a 3 3 0 1 1 6 0";
const EYE_SHUT: &str = "M 10.733 5.076 a 10.744 10.744 0 0 1 11.205 6.575 a 1 1 0 0 1 0 0.696 a 10.747 10.747 0 0 1 -1.444 2.49 M 14.084 14.158 a 3 3 0 0 1 -4.242 -4.242 M 17.479 17.499 a 10.75 10.75 0 0 1 -15.417 -5.151 a 1 1 0 0 1 0 -0.696 a 10.75 10.75 0 0 1 4.446 -5.143 M 2 2 l 20 20";

/// Whether the field has text or the focus, for a label that moves out of the way.
fn is_up(props: &Props<TextFieldProps>, has_focus: &Value<bool>) -> bool {
    has_focus.get() || props.bind().with(|text| !text.is_empty())
}
fn placeholder(props: &Props<TextFieldProps>, has_focus: &Value<bool>, look: &FieldLook) -> Str {
    let is_covered = look.is_label_inside && !props.bare() && !is_up(props, has_focus);
    if is_covered { "".into() } else { props.placeholder() }
}

const ADORNED: Style = css! { display: flex; flex-direction: column; position: relative; min-width: 0; };
const LEADING: Style = css! {
    position: absolute; left: 12px; top: 50%; width: 24px; height: 24px; margin-top: -12px; color: $text-2; pointer-events: none;
};
const TRAILING: Style = css! {
    display: flex; align-items: center; position: absolute; right: 8px; top: 0; bottom: 0;
};
/// The room that what is inside a field besides its text takes.
struct Inside {
    /// Between the edge of the field and the text.
    pad: f32,
    leading: f32,
    trailing: f32,
    icon: Style,
    button: Style,
    affix: Style,
}
/// For a field of 40 pixels or so.
static ROOMY: Inside =
    Inside { pad: 16.0, leading: 36.0, trailing: 48.0, icon: LEADING, button: TRAILING, affix: Style::NONE };
/// For a field of the height of a line of a form, as on a desktop.
static COMPACT: Inside = Inside {
    pad: 8.0,
    leading: 20.0,
    trailing: 28.0,
    affix: css! { font-size: 13px; },
    icon: css! {
        position: absolute; left: 7px; top: 50%; width: 14px; height: 14px; margin-top: -7px; color: $text-2;
        pointer-events: none;
    },
    button: css! { display: flex; align-items: center; position: absolute; right: 3px; top: 0; bottom: 0; },
};
/// Where the label goes while an icon is in its way.
const PAST_ICON: Style = css! { margin-left: 36px; };
const AFFIX: Style = css! {
    position: absolute; top: 50%; height: 20px; font-family: $sans; font-size: 14px; line-height: 20px; color: $text-2;
    white-space: nowrap; pointer-events: none;
};
const COUNTED: Style = css! { display: flex; justify-content: space-between; align-items: flex-start; gap: 16px; };

/// How wide what is inside the field besides the text is.
#[derive(Clone)]
struct Beside {
    prefix: Value<f32>,
    suffix: Value<f32>,
}

/// How far below the middle of the input its line of text is: half of what its padding is off by.
fn drop_of(input: &Style) -> f32 {
    let (mut top, mut bottom) = (0.0, 0.0);
    for decl in input.decls.iter() {
        match decl {
            Decl::PaddingTop(Length::Px(px)) => top = *px,
            Decl::PaddingBottom(Length::Px(px)) => bottom = *px,
            _ => {}
        }
    }
    (top - bottom) / 2.0
}

/// How far the text is moved down for the label above it. Without a label it is in the middle.
fn drop_in(props: &Props<TextFieldProps>, look: &FieldLook) -> f32 {
    if look.is_label_inside && props.bare() { 0.0 } else { drop_of(&look.input) }
}

/// Keeps the text below a label inside the field, and in the middle if there is none.
fn upright(props: &Props<TextFieldProps>, look: &FieldLook) -> Style {
    if !look.is_label_inside {
        return Style::NONE;
    }
    match (props.multiline(), props.bare()) {
        // The label above the text grows with it. At its usual size the text of such a field has 16 pixels.
        (true, false) => css! { padding-top: em({(LINES_PAD + 2.0 * drop_of(&look.input)) / 16.0}); },
        (false, true) => css! { padding-top: 0; padding-bottom: 0; },
        _ => Style::NONE,
    }
}

/// Room for what is inside the field besides the text.
fn room(props: &Props<TextFieldProps>, beside: &Beside, inside: &Inside) -> Style {
    let (pad, start) = (inside.pad, if props.leading().is_some() { inside.leading } else { 0.0 });
    let (prefix, suffix) = (beside.prefix.get(), beside.suffix.get());
    let mut room = Style::NONE;
    if start > 0.0 || !props.prefix().is_empty() {
        room = room.then(&css! { padding-left: {pad + start + prefix}px; });
    }
    if !props.suffix().is_empty() {
        room = room.then(&css! { padding-right: {pad + suffix}px; });
    }
    if props.trailing().is_some() {
        room = room.then(&css! { padding-right: {inside.trailing + suffix}px; });
    }
    room
}

/// A prefix or a suffix. It shows once a label inside the field has moved out of its way.
fn affix(text: Str, shown: bool, at: Style, wide: Value<f32>, size: Style) -> Template {
    let ruler = ElementRef::default();
    let seen = if shown {
        Style::NONE
    } else {
        css! { opacity: 0; }
    };
    template! {
        <text ref={ruler.clone()} style={[AFFIX, size.clone(), at.clone(), seen.clone()]}
            on:resize={|_| wide.set(ruler.bounds().map_or(0.0, |b| b.w + 4.0))}>{text.clone()}</text>
    }
}

/// The input with its icons, its prefix and its suffix.
fn adorned(
    props: &Props<TextFieldProps>,
    look: &'static FieldLook,
    has_focus: &Value<bool>,
    beside: &Beside,
    inside: &'static Inside,
    input: Children,
) -> Template {
    let bare = props.leading().is_none()
        && props.trailing().is_none()
        && props.prefix().is_empty()
        && props.suffix().is_empty();
    if bare {
        return template! { {input.clone()} };
    }
    let pad = inside.pad;
    let start = if props.leading().is_some() { inside.leading } else { 0.0 };
    let shown = {
        let (props, has_focus) = (props.clone(), has_focus.clone());
        move || !look.is_label_inside || props.bare() || is_up(&props, &has_focus)
    };
    let (before, after) = (beside.prefix.clone(), beside.suffix.clone());
    let also_shown = shown.clone();
    let end = if props.trailing().is_none() { pad } else { inside.trailing };
    let (icon, trailing) = (props.leading(), props.clone());
    let low = drop_in(props, look) - 10.0;
    let (prefix, suffix) = (props.prefix(), props.suffix());
    template! {
        <box style={ADORNED}>
            {input.clone()}
            {icon.clone().map(|icon| template! { <icon src={icon.clone()} style={inside.icon.clone()} /> })}
            {(!prefix.is_empty()).then(|| affix(prefix.clone(), shown(), css! { left: {pad + start}px; margin-top: {low}px; }, before.clone(), inside.affix.clone()))}
            {(!suffix.is_empty()).then(|| affix(suffix.clone(), also_shown(), css! { right: {end}px; margin-top: {low}px; }, after.clone(), inside.affix.clone()))}
            {trailing.trailing().map(|within| template! { <box style={inside.button.clone()}>{within.clone()}</box> })}
        </box>
    }
}

/// The hint or the error, and the count, under the field.
fn under(props: &Props<TextFieldProps>, look: &'static FieldLook) -> Template {
    let text = {
        let props = props.clone();
        move || {
            let text = below(&props);
            let role = if props.error().is_some() { Role::Alert } else { Role::Text };
            (!text.is_empty()).then(|| template! {
                <text role={role} style={[look.hint.clone(), when(props.error().is_some(), &look.hint_error)]}>{text.clone()}</text>
            })
        }
    };
    let Some(most) = props.counter() else { return template! { {text()} } };
    let props = props.clone();
    let count = move || props.bind().with(|text| text.chars().count());
    let over = {
        let count = count.clone();
        move || (count() > most).then_some(&look.hint_error)
    };
    template! {
        <box style={COUNTED}>
            {text()}
            <text style={[Some(&look.hint), over(), Some(&AT_END)]}>{format!("{}/{most}", count())}</text>
        </box>
    }
}

pub fn text_field(props: Props<TextFieldProps>, look: &'static FieldLook) -> Template {
    field(props, look, &ROOMY)
}

/// [`text_field`] with less room around what is inside the field, for a low one.
pub fn compact_text_field(props: Props<TextFieldProps>, look: &'static FieldLook) -> Template {
    field(props, look, &COMPACT)
}

fn field(props: Props<TextFieldProps>, look: &'static FieldLook, inside: &'static Inside) -> Template {
    let has_focus = Value::new(false);
    let beside = Beside { prefix: Value::new(0.0), suffix: Value::new(0.0) };
    template! {
        <box style={[look.column.clone(), props.style()]}>
            {(!props.bare()).then(|| template! {
                <text decorative style={[
                    look.label.clone(), when(look.is_label_inside && props.leading().is_some(), &PAST_ICON),
                    when(is_up(&props, &has_focus), &look.label_up), when(has_focus.get(), &look.label_focus),
                    when(props.error().is_some(), &look.label_error),
                ]}>{props.label()}</text>
            })}
            {adorned(&props, look, &has_focus, &beside, inside, Children::new({
            let (props, has_focus, beside) = (props.clone(), has_focus.clone(), beside.clone());
            move || template! {
            {if props.multiline() {
                template! {
                    <textarea
                        label={props.label()} placeholder={placeholder(&props, &has_focus, look)} disabled={props.disabled()} bind={props.bind()}
                        autofocus={props.autofocus()} shortcut={props.shortcut()} inputmode={props.inputmode()} autocapitalize={props.autocapitalize()} autocorrect={props.autocorrect()}
                        style={[look.input.clone(), LINES, upright(&props, look), when(props.error().is_some(), &look.input_error), room(&props, &beside, inside)]}
                        on:focus={|_| has_focus.set(true)} on:blur={|_| has_focus.set(false)}
                        on:change={|e| props.on_change().call(e.value())}
                    />
                }
            } else if props.password() {
                template! {
                    <box style={PASSWORD}>
                        <input
                            label={props.label()} placeholder={placeholder(&props, &has_focus, look)} disabled={props.disabled()} bind={props.bind()}
                            autofocus={props.autofocus()} shortcut={props.shortcut()} inputmode={props.inputmode()} autocapitalize={props.autocapitalize()} autocorrect={props.autocorrect()} masked={!props.shown().get()}
                            style={[GROWS, look.input.clone(), upright(&props, look), when(props.error().is_some(), &look.input_error), room(&props, &beside, inside), BEFORE_EYE]}
                            on:focus={|_| has_focus.set(true)} on:blur={|_| has_focus.set(false)}
                            on:change={|e| props.on_change().call(e.value())}
                        />
                        <button
                            label={if props.shown().get() { "Hide password" } else { "Show password" }} disabled={props.disabled()}
                            style={EYE} on:click={|_| props.shown().update(|on| *on = !*on)}
                        >
                            <icon path={if props.shown().get() { EYE_SHUT } else { EYE_OPEN }} stroke={1.6} style={EYE_ICON} />
                        </button>
                    </box>
                }
            } else {
                template! {
                    <input
                        label={props.label()} placeholder={placeholder(&props, &has_focus, look)} disabled={props.disabled()} bind={props.bind()}
                        autofocus={props.autofocus()} shortcut={props.shortcut()} inputmode={props.inputmode()} autocapitalize={props.autocapitalize()} autocorrect={props.autocorrect()}
                        style={[GROWS, look.input.clone(), upright(&props, look), when(props.error().is_some(), &look.input_error), room(&props, &beside, inside)]}
                        on:focus={|_| has_focus.set(true)} on:blur={|_| has_focus.set(false)}
                        on:change={|e| props.on_change().call(e.value())}
                    />
                }
            }}
            }
            }))}
            {under(&props, look)}
        </box>
    }
}

/// How far a popup is from what opened it, and from the edges of the window.
const APART: f32 = 4.0;
const EDGE: f32 = 8.0;

/// Below what opened it, or above it when there is more room.
pub(crate) fn beside(anchor: Rect, window: (f32, f32), height: f32) -> Style {
    let (below, above) = (window.1 - anchor.bottom() - APART - EDGE, anchor.y - APART - EDGE);
    // In the right half it lines up with the right edge, so that a list wider than what opened it stays inside.
    let across = if anchor.center().x > window.0 / 2.0 {
        css! { right: {(window.0 - anchor.right()).max(EDGE)}px; }
    } else {
        css! { left: {anchor.x.min(window.0 - anchor.w - EDGE).max(EDGE)}px; }
    };
    let width = anchor.w;
    let along = if height > below && above > below {
        css! { bottom: {window.1 - anchor.y + APART}px; max-height: {above.max(0.0)}px; }
    } else {
        css! { top: {anchor.bottom() + APART}px; max-height: {below.max(0.0)}px; }
    };
    css! { position: absolute; min-width: {width}px; overflow-y: auto; }.then(&across).then(&along)
}

/// Between two groups of a menu.
const RULE: Style = css! { flex-shrink: 0; height: 1px; margin: 4px 0; background: $border; };
const APART_GROUPS: f32 = 9.0;
/// What a second line adds to an item.
const DETAIL: f32 = 18.0;
const TALL: Style = css! { height: auto; padding-top: 6px; padding-bottom: 6px; };
const TWO_LINES: Style =
    css! { display: flex; flex-direction: column; align-items: flex-start; flex: 1; min-width: 0; };
const UNDER: Style = css! { margin-left: 0; };

struct Popup {
    open: Value<bool>,
    anchor: ElementRef,
    look: &'static PopupLook,
    label: Str,
    /// Of the list and of what is in it.
    roles: (Role, Role),
    /// The line that has the focus first.
    first: usize,
}

fn popup(popup: Popup, items: Vec<MenuItem>, chosen: Option<usize>) -> Template {
    let Popup { open, anchor, look, label, roles, first } = popup;
    let place = beside(
        anchor.bounds().unwrap_or_default(),
        anchor.window().unwrap_or_default(),
        items.len() as f32 * look.item_height
            + items.iter().filter(|i| !i.detail.is_empty()).count() as f32 * DETAIL
            + items.iter().filter(|i| i.starts_group).count() as f32 * APART_GROUPS
            + look.edges,
    );
    let refs = Refs::default();
    let now = Rc::new(std::cell::Cell::new(first));
    let has_icons = chosen.is_some() || items.iter().any(|i| i.icon.is_some() || i.is_chosen);
    let keys = {
        let (refs, now, items, open) = (refs.clone(), now.clone(), items.clone(), open.clone());
        move |event: &Event| {
            let key = &*event.key.key;
            if key == "Tab" {
                event.prevent_default();
                return open.set(false);
            }
            let mut to = now.get();
            // Past what cannot be chosen; after one round there is nothing else.
            for _ in 0..items.len() {
                let Some(next) = arrow(
                    if matches!(key, "Home" | "End") && to != now.get() {
                        if key == "Home" { "ArrowDown" } else { "ArrowUp" }
                    } else {
                        key
                    },
                    to,
                    items.len(),
                ) else {
                    break;
                };
                to = next;
                if !items[to].is_disabled {
                    event.prevent_default();
                    now.set(to);
                    return refs.get(to).focus();
                }
            }
            // By its first letter, as every system does.
            if let Some(letter) = event.key.text.as_ref().filter(|t| !t.trim().is_empty()) {
                let starts =
                    |i: &MenuItem| !i.is_disabled && i.label.to_lowercase().starts_with(&*letter.to_lowercase());
                let count = items.len();
                if let Some(to) = (1..=count).map(|by| (now.get() + by) % count).find(|i| starts(&items[*i])) {
                    event.prevent_default();
                    now.set(to);
                    refs.get(to).focus();
                }
            }
        }
    };
    let lines: Vec<_> = items.into_iter().enumerate().collect();
    template! {
        <layer modal role={roles.0} label={label.clone()} on:dismiss={|_| open.set(false)} on:keydown={|e| keys(e)}>
            <box style={[look.list.clone(), place.clone()]}>
                {repeat(lines.clone(), |l| l.0, |(i, item)| {
                    let (is_on, is_danger) = (chosen == Some(i) || item.is_chosen, item.is_danger);
                    let pick = |on: &Style, danger: &Style| [when(is_on, on), when(is_danger, danger)];
                    let action = item.action.clone();
                    let icon_style = [look.icon.clone()].into_iter().chain(pick(&look.icon_on, &look.icon_danger)).collect::<Vec<_>>();
                    let tall = if item.detail.is_empty() { Style::NONE } else { TALL };
                    let ruled = item.starts_group && i > 0;
                    let Touch { press, release, layer } = touch(look.press);
                    let leave = release.clone();
                    let line = [look.item.clone()].into_iter().chain(pick(&look.item_on, &look.item_danger)).chain([tall]).collect::<Vec<_>>();
                    let text = [look.text.clone()].into_iter().chain(pick(&look.text_on, &look.text_danger)).collect::<Vec<_>>();
                    template! {
                        {ruled.then(|| template! { <box style={RULE} /> })}
                        <button
                            ref={refs.get(i)} role={roles.1} label={item.label.clone()} checked={is_on}
                            disabled={item.is_disabled} autofocus={i == first} style={line.clone()}
                            on:click={|_| { open.set(false); action.call(()); }}
                            on:pointerdown={|e| press(e)} on:pointerup={|_| release()} on:pointerleave={|_| leave()}
                        >
                            {layer.clone()}
                            {match item.icon.clone() {
                                Some(icon) => template! { <icon src={icon.clone()} style={icon_style.clone()} /> },
                                None if is_on => template! { <icon path={CHECK} stroke={2.5} style={icon_style.clone()} /> },
                                // Keeps the texts in one column.
                                None if has_icons => template! { <box style={icon_style.clone()} /> },
                                None => ().into_template(),
                            }}
                            {if item.detail.is_empty() {
                                template! { <text style={text.clone()}>{item.label.clone()}</text> }
                            } else {
                                template! {
                                    <box style={TWO_LINES}>
                                        <text style={text.clone()}>{item.label.clone()}</text>
                                        <text style={[look.keys.clone(), UNDER]}>{item.detail.clone()}</text>
                                    </box>
                                }
                            }}
                            {(!item.keys.is_empty()).then(|| template! { <text style={look.keys.clone()}>{item.keys.clone()}</text> })}
                        </button>
                    }
                })}
            </box>
        </layer>
    }
}

pub fn select(props: Props<ChoiceProps>, look: &'static SelectLook) -> Template {
    let (open, anchor) = (Value::new(reactive::untracked(|| props.open())), ElementRef::default());
    // The list is placed by the button, which has to be laid out first.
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
    let list = {
        let (props, open, anchor) = (props.clone(), open.clone(), anchor.clone());
        move || {
            let chosen = props.bind().get();
            let items = props.options().into_iter().enumerate().map(|(i, option)| {
                let bind = props.bind();
                MenuItem::new(option, move || bind.set(i))
            });
            let at = Popup {
                open: open.clone(),
                anchor: anchor.clone(),
                look: look.popup,
                label: props.label(),
                roles: (Role::ListBox, Role::Option),
                first: chosen,
            };
            popup(at, items.collect(), Some(chosen))
        }
    };
    template! {
        <box style={[look.column.clone(), props.style()]}>
            <text decorative style={look.label.clone()}>{props.label()}</text>
            <button
                ref={anchor} role="combobox" label={name()} disabled={props.disabled()} style={[GROWS, look.button.clone()]}
                on:click={|_| open.set(true)} on:keydown={|e| keys(e)} on:resize={|_| measured.update(|n| *n += 1)}
            >
                <text style={look.text.clone()}>{now()}</text>
                <icon path={CHEVRON} stroke={2.0} style={look.chevron.clone()} />
            </button>
            {{ measured.get(); open.get().then(&list) }}
        </box>
    }
}

const TURNS: Style = css! { transition: transform 200ms ease; };

pub fn menu_button(props: Props<MenuButtonProps>, button: &'static ButtonLook, look: &'static PopupLook) -> Template {
    let (open, anchor) = (props.open().unwrap_or_else(|| Value::new(false)), ElementRef::default());
    let measured = Value::new(0u32);
    let of = |kind: Kind| &button.kinds[Kind::ALL.iter().position(|k| *k == kind).unwrap_or(1)];
    let list = {
        let (props, open, anchor) = (props.clone(), open.clone(), anchor.clone());
        move || {
            let items = props.items();
            let first = items.iter().position(|i| !i.is_disabled).unwrap_or(0);
            let at = Popup {
                open: open.clone(),
                anchor: anchor.clone(),
                look,
                label: if props.label().is_empty() { props.text() } else { props.label() },
                roles: (Role::Menu, Role::MenuItem),
                first,
            };
            popup(at, items, None)
        }
    };
    template! {
        <box style={props.style()}>
            <button
                ref={anchor} style={[GROWS, button.base.clone(), of(props.kind()).base.clone(), when(open.get(), &props.opened())]}
                disabled={props.disabled()} label={props.label()}
                on:click={|_| open.set(true)} on:resize={|_| measured.update(|n| *n += 1)}
            >
                {props.text()}
                <icon path={CHEVRON} stroke={2.0} style={[of(props.kind()).icon.clone(), TURNS, when(open.get(), &props.opened_chevron())]} />
            </button>
            {{ measured.get(); open.get().then(&list) }}
        </box>
    }
}

/// A bar that comes and goes, for a progress nobody knows. `seconds` is one round.
pub fn draw_waiting(p: &mut Painter, seconds: f64) {
    let t = (p.animate() / seconds).fract() as f32;
    let ((w, h), color) = (p.size(), p.foreground());
    // The front runs ahead of the back and waits for it at the end.
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (from, to) = (ease((t * 1.5 - 0.5).clamp(0.0, 1.0)), ease((t * 1.5).clamp(0.0, 1.0)));
    p.rect(Rect::new(from * w, 0.0, (to - from) * w, h), color, h / 2.0);
}

/// The framework has no token for it, every kit does, and a theme goes by the name.
mod warning {
    use earkeep_framework::prelude::*;

    tokens! { pub token { warning: color = light_dark("#9d5d00", "#fce100") } }

    pub fn fill() -> Style {
        css! { background: $warning; }
    }
}

fn filled(tone: Tone) -> Style {
    match tone {
        Tone::Neutral | Tone::Accent => Style::NONE,
        Tone::Success => css! { background: $success; },
        Tone::Warning => warning::fill(),
        Tone::Danger => css! { background: $danger; },
    }
}

/// For a progress that is drawn: goes from one value to the next bit by bit.
pub fn gliding(value: impl Fn() -> Option<f32> + Clone + 'static) -> impl Fn() -> Option<f32> + Clone + 'static {
    let target = value.clone();
    let now =
        Animated::follow(move || target().unwrap_or(0.0).clamp(0.0, 1.0)).by(Motion::ms(300).ease(Timing::EASE_OUT));
    move || value().map(|_| now.get())
}

pub fn progress(props: Props<ProgressProps>, look: &'static ProgressLook) -> Template {
    let range = {
        let props = props.clone();
        move || props.value().map(|now| Range { now: now.clamp(0.0, 1.0), min: 0.0, max: 1.0 })
    };
    template! {
        <box role="progressbar" label={props.label()} range={range()} style={[look.track.clone(), props.style()]}>
            {match props.value() {
                Some(value) => {
                    let part = value.clamp(0.0, 1.0) * 100.0;
                    template! { <box style={[look.fill.clone(), filled(props.tone()), css! { width: {part}%; }]} /> }
                }
                None => template! { <canvas style={look.canvas.clone()} draw={Draw::new(|p| draw_waiting(p, 1.8))} /> },
            }}
        </box>
    }
}

pub fn spinner(props: Props<SpinnerProps>, look: &'static SpinnerLook) -> Template {
    let draw = look.draw;
    template! {
        <box role="progressbar" label={props.label()} style={props.style()}>
            <canvas style={look.canvas.clone()} draw={Draw::new(draw)} />
        </box>
    }
}

pub fn card(props: Props<CardProps>, look: &'static Style) -> Template {
    template! { <box style={[look.clone(), props.style()]}>{props.children()}</box> }
}

pub fn rows(props: Props<RowsProps>, look: &'static Style) -> Template {
    template! { <box role="list" label={props.label()} style={[look.clone(), props.style()]}>{props.children()}</box> }
}

fn in_row(props: Props<RowProps>, look: &'static RowLook) -> Template {
    template! {
        {props.leading()}
        {props.icon().map(|icon| template! { <icon src={icon.clone()} style={look.icon.clone()} /> })}
        <box style={look.texts.clone()}>
            <text style={[look.title.clone(), props.title_style()]}>{props.title()}</text>
            {(!props.detail().is_empty()).then(|| template! { <text style={look.detail.clone()}>{props.detail()}</text> })}
        </box>
        {props.children()}
    }
}

fn row_button(props: Props<RowProps>, look: &'static RowLook) -> Template {
    let Touch { press, release, layer } = touch(look.press);
    let leave = release.clone();
    template! {
        <button
            style={[look.row.clone(), look.button.clone(), props.style()]} label={props.title()}
            on:click={|_| props.on_click().call(())}
            on:pointerdown={|e| press(e)} on:pointerup={|_| release()} on:pointerleave={|_| leave()}
        >
            {layer.clone()}
            {in_row(props.clone(), look)}
        </button>
    }
}

pub fn row(props: Props<RowProps>, look: &'static RowLook) -> Template {
    let is_button = {
        let props = props.clone();
        move || props.on_click().is_set()
    };
    template! {
        <box role="listitem" label={props.title()}>
            {if is_button() {
                row_button(props.clone(), look)
            } else {
                template! { <box style={[look.row.clone(), props.style()]}>{in_row(props.clone(), look)}</box> }
            }}
        </box>
    }
}

pub fn dialog(props: Props<DialogProps>, look: &'static DialogLook) -> Template {
    template! {
        {props.open().get().then(|| template! {
            <layer
                modal label={props.title()} style={look.backdrop.clone()}
                on:dismiss={|_| { props.open().set(false); props.on_dismiss().call(()) }}
            >
                <box style={[look.panel.clone(), props.style()]}>
                    <text role="heading" style={look.title.clone()}>{props.title()}</text>
                    <box style={look.body.clone()}>{props.children()}</box>
                    <box style={look.actions.clone()}>{props.actions()}</box>
                </box>
            </layer>
        })}
    }
}

pub fn badge(props: Props<BadgeProps>, look: &'static BadgeLook) -> Template {
    template! { <text style={[look.base.clone(), look.tones[tone(props.tone())].clone(), props.style()]}>{props.text()}</text> }
}

pub fn banner(props: Props<BannerProps>, look: &'static BannerLook) -> Template {
    let icon = |tone: Tone| match tone {
        Tone::Neutral | Tone::Accent => INFO,
        Tone::Success => CHECK,
        Tone::Warning | Tone::Danger => WARNING,
    };
    template! {
        <box
            role={if props.tone() == Tone::Danger { Role::Alert } else { Role::Status }} label={props.title()}
            style={[look.base.clone(), look.tones[tone(props.tone())].base.clone(), props.style()]}
        >
            <icon path={icon(props.tone())} stroke={2.0} style={look.tones[tone(props.tone())].icon.clone()} />
            <box style={look.texts.clone()}>
                <text style={[look.title.clone(), look.tones[tone(props.tone())].text.clone()]}>{props.title()}</text>
                {(!props.text().is_empty()).then(|| template! {
                    <text style={[look.text.clone(), look.tones[tone(props.tone())].text.clone()]}>{props.text()}</text>
                })}
            </box>
            {props.children()}
            {props.on_close().is_set().then(|| template! {
                <button label="Close" style={look.close.clone()} on:click={|_| props.on_close().call(())}>
                    <icon path={CROSS} stroke={2.0} style={[look.close_icon.clone(), look.tones[tone(props.tone())].icon.clone()]} />
                </button>
            })}
        </box>
    }
}

/// In the middle of the anchor, as far as a bubble of that width stays in the window. It is moved there from the left
/// edge: with `left`, the room for its words and so its width would depend on where it is, and that on its width.
fn near(anchor: &ElementRef, width: f32) -> Style {
    let (at, window) = (anchor.bounds().unwrap_or_default(), anchor.window().unwrap_or_default());
    let x = (at.center().x - width / 2.0).min(window.0 - width - EDGE).max(EDGE).round();
    let across = css! { position: absolute; left: 0; transform: translate({x}px, 0px); };
    let along = if at.bottom() + 40.0 < window.1 {
        css! { top: {at.bottom() + 6.0}px; }
    } else {
        css! { bottom: {window.1 - at.y + 6.0}px; }
    };
    across.then(&along)
}

pub fn tooltip(props: Props<TooltipProps>, look: &'static TooltipLook) -> Template {
    let (open, anchor) = (Value::new(reactive::untracked(|| props.open())), ElementRef::default());
    let (measured, width) = (Value::new(0u32), Value::new(0.0f32));
    template! {
        <box
            ref={anchor} on:pointerenter={|_| open.set(true)} on:pointerleave={|_| open.set(false)}
            on:pointerdown={|_| open.set(false)} on:resize={|_| measured.update(|n| *n += 1)}
            // `focus` does not bubble, but the keys that move it do: Tab is let go of by what it went to.
            on:keydown={|e| if matches!(&*e.key.key, "Tab" | "Escape") { open.set(false) }}
            on:keyup={|e| if &*e.key.key == "Tab" { open.set(true) }}
        >
            {props.children()}
            {{
                measured.get();
                open.get().then(|| template! {
                    <layer style={css! { pointer-events: none; }}>
                        <text
                            role="tooltip" style={[look.bubble.clone(), near(&anchor, width.get())]}
                            on:resize={|e| width.set(e.bounds().w)}
                        >{props.text()}</text>
                    </layer>
                })
            }}
        </box>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_go_around() {
        assert_eq!(arrow("ArrowDown", 2, 3), Some(0));
        assert_eq!(arrow("ArrowLeft", 0, 3), Some(2));
        assert_eq!(arrow("End", 0, 3), Some(2));
        assert_eq!(arrow("ArrowDown", 0, 0), None);
        assert_eq!(arrow("a", 0, 3), None);
    }

    #[test]
    fn values_stay_on_steps_and_in_range() {
        assert_eq!(stepped(0.34, 0.0, 1.0, 0.25), 0.25);
        assert_eq!(stepped(12.0, 0.0, 10.0, 0.0), 10.0);
        assert_eq!(stepped(-3.0, -2.0, 2.0, 1.0), -2.0);
    }
}
