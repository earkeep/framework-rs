//! Common buttons, icon buttons, toggle buttons, button groups, segmented buttons, split buttons and floating action
//! buttons.

use earkeep_framework::{prelude::*, reactive, style::Str};
use earkeep_framework_kit::{
    ButtonProps, ChoiceProps, ControlSize, Corners, IconButtonProps, Kind, MenuButtonProps, MenuItem, RowsProps,
    looks::{ButtonLook, Surface},
    parts,
};

use crate::{macros::component, ripple::Ripple, style::paths, theme::token};

pub(crate) fn when(on: bool, style: &Style) -> Style {
    if on { style.clone() } else { Style::NONE }
}
fn step(size: Option<ControlSize>) -> usize {
    match size.unwrap_or_default() {
        ControlSize::ExtraSmall => 0,
        ControlSize::Small => 1,
        ControlSize::Medium => 2,
        ControlSize::Large => 3,
        ControlSize::ExtraLarge => 4,
    }
}

const BASE: Style = css! {
    position: relative; overflow: hidden; flex-shrink: 0; white-space: nowrap;
    transition: color 200ms cubic-bezier(0.34, 0.8, 0.34, 1), background 200ms cubic-bezier(0.34, 0.8, 0.34, 1), box-shadow 200ms cubic-bezier(0.34, 0.8, 0.34, 1),
        border-radius 350ms cubic-bezier(0.42, 1.67, 0.21, 0.9);
    &:focus-visible { outline: 3px solid $secondary; outline-offset: 2px; }
};

/// Height, padding, the space beside an icon and the label, from extra small to extra large.
const SIZES: [Style; 5] = [
    css! { height: 32px; padding: 0 12px; gap: 4px; font-family: $sans; font-size: $text-size; font-weight: 500; letter-spacing: 0.1px; },
    css! { height: 40px; padding: 0 16px; gap: 8px; font-family: $sans; font-size: $text-size; font-weight: 500; letter-spacing: 0.1px; },
    css! { height: 56px; padding: 0 24px; gap: 8px; font-family: $sans; font-size: $text-large; font-weight: 500; letter-spacing: 0.15px; },
    css! { height: 96px; padding: 0 48px; gap: 12px; font-family: $brand; font-size: 24px; font-weight: 400; },
    css! { height: 136px; padding: 0 64px; gap: 16px; font-family: $brand; font-size: 32px; font-weight: 400; },
];
const ICON_SIZES: [Style; 5] = [
    css! { width: 20px; height: 20px; flex-shrink: 0; },
    css! { width: 20px; height: 20px; flex-shrink: 0; },
    css! { width: 24px; height: 24px; flex-shrink: 0; },
    css! { width: 32px; height: 32px; flex-shrink: 0; },
    css! { width: 40px; height: 40px; flex-shrink: 0; },
];
/// Fully round, and less so while pressed.
const ROUND: [Style; 5] = [
    css! { border-radius: $radius-button; &:active { border-radius: $radius; } },
    css! { border-radius: $radius-button; &:active { border-radius: $radius; } },
    css! { border-radius: 50%; &:active { border-radius: $radius-medium; } },
    css! { border-radius: 50%; &:active { border-radius: $radius-large; } },
    css! { border-radius: 50%; &:active { border-radius: $radius-large; } },
];
const SQUARE: [Style; 5] = [
    css! { border-radius: $radius-medium; &:active { border-radius: $radius; } },
    css! { border-radius: $radius-medium; &:active { border-radius: $radius; } },
    css! { border-radius: $radius-large; &:active { border-radius: $radius-medium; } },
    css! { border-radius: $radius-extra-large; &:active { border-radius: $radius-large; } },
    css! { border-radius: $radius-extra-large; &:active { border-radius: $radius-large; } },
];
fn shape(corners: Corners, size: usize) -> Style {
    match corners {
        Corners::Round => ROUND[size].clone(),
        Corners::Square => SQUARE[size].clone(),
    }
}

/// A colour style of a button: its surface, its icon and its ripple.
struct Paint {
    base: Style,
    content: Style,
}

const FILLED: Paint = Paint {
    base: css! {
        background: $primary; color: $on-primary; &:hover { background: color-mix(in srgb, $primary, $on-primary 8%); }
        &:active { background: color-mix(in srgb, $primary, $on-primary 10%); }
        &:disabled { opacity: 0.38; background: color-mix(in srgb, transparent, $ink 26%); color: $ink; }
    },
    content: css! { color: $on-primary; },
};
const TONAL: Paint = Paint {
    base: css! {
        background: $secondary-container; color: $on-secondary-container; &:hover { background: color-mix(in srgb, $secondary-container, $on-secondary-container 8%); }
        &:active { background: color-mix(in srgb, $secondary-container, $on-secondary-container 10%); }
        &:disabled { opacity: 0.38; background: color-mix(in srgb, transparent, $ink 26%); color: $ink; }
    },
    content: css! { color: $on-secondary-container; },
};
const DANGER: Paint = Paint {
    base: css! {
        background: $danger; color: $on-danger; &:hover { background: color-mix(in srgb, $danger, $on-danger 8%); }
        &:active { background: color-mix(in srgb, $danger, $on-danger 10%); }
        &:disabled { opacity: 0.38; background: color-mix(in srgb, transparent, $ink 26%); color: $ink; }
    },
    content: css! { color: $on-danger; },
};
const SELECTED_TONAL: Paint = Paint {
    base: css! {
        background: $secondary; color: $on-secondary; &:hover { background: color-mix(in srgb, $secondary, $on-secondary 8%); }
        &:active { background: color-mix(in srgb, $secondary, $on-secondary 10%); }
        &:disabled { opacity: 0.38; background: color-mix(in srgb, transparent, $ink 26%); color: $ink; }
    },
    content: css! { color: $on-secondary; },
};
const PLAIN_UNSELECTED: Paint = Paint {
    base: css! {
        background: $surface-container; color: $text-2; &:hover { background: color-mix(in srgb, $surface-container, $text-2 8%); }
        &:active { background: color-mix(in srgb, $surface-container, $text-2 10%); }
        &:disabled { opacity: 0.38; background: color-mix(in srgb, transparent, $ink 26%); color: $ink; }
    },
    content: css! { color: $text-2; },
};
const INVERSE: Paint = Paint {
    base: css! {
        background: $inverse-surface; color: $inverse-ink; &:hover { background: color-mix(in srgb, $inverse-surface, $inverse-ink 8%); }
        &:active { background: color-mix(in srgb, $inverse-surface, $inverse-ink 10%); }
        &:disabled { opacity: 0.38; background: color-mix(in srgb, transparent, $ink 26%); color: $ink; }
    },
    content: css! { color: $inverse-ink; },
};
const TEXT: Paint = Paint {
    base: css! {
        padding: 0 12px; color: $primary; &:hover { background: color-mix(in srgb, transparent, $primary 8%); }
        &:active { background: color-mix(in srgb, transparent, $primary 10%); } &:disabled { opacity: 0.38; color: $ink; background: transparent; }
    },
    content: css! { color: $primary; },
};
const ELEVATED: Paint = Paint {
    base: css! {
        background: $surface-low; color: $primary; box-shadow: 0 1px 2px $shadow-strong, 0 1px 3px 1px $shadow;
        &:hover { background: color-mix(in srgb, $surface-low, $primary 8%); box-shadow: 0 1px 2px $shadow-strong, 0 2px 6px 2px $shadow; }
        &:active { background: color-mix(in srgb, $surface-low, $primary 10%); }
        &:disabled { opacity: 0.38; background: color-mix(in srgb, transparent, $ink 26%); color: $ink; box-shadow: 0 0 0 transparent; }
    },
    content: css! { color: $primary; },
};
const OUTLINED: Paint = Paint {
    base: css! {
        border: 1px solid $outline-variant; color: $text-2; &:hover { background: color-mix(in srgb, transparent, $text-2 8%); }
        &:active { background: color-mix(in srgb, transparent, $text-2 10%); } &:disabled { opacity: 0.38; color: $ink; background: transparent; }
    },
    content: css! { color: $text-2; },
};
const INK: Style = css! { color: $ink; };
/// Outlines grow with the size.
const OUTLINES: [Style; 5] = [
    css! { border-width: 1px; },
    css! { border-width: 1px; },
    css! { border-width: 1px; },
    css! { border-width: 2px; },
    css! { border-width: 3px; },
];

fn glyph_of(picture: Option<Picture>, style: [Style; 3]) -> Option<Template> {
    picture.map(|picture| template! { <icon src={picture.clone()} style={style.clone()} /> })
}

fn button(props: Props<ButtonProps>, paint: fn(Kind) -> Paint, outlined: bool) -> Template {
    let ripple = Ripple::new();
    let (down, up, leave, layer) = (ripple.clone(), ripple.clone(), ripple.clone(), ripple);
    let size = {
        let props = props.clone();
        move || step(props.size())
    };
    let style = {
        let (props, size) = (props.clone(), size.clone());
        move || {
            let i = size();
            let paint = paint(props.kind());
            // A text button is as tight as its words.
            let tight = (props.kind() == Kind::Plain && i > 1).then_some(Style::NONE);
            vec![
                BASE,
                SIZES[i].clone(),
                tight.unwrap_or(Style::NONE),
                shape(props.corners().unwrap_or_default(), i),
                paint.base,
                when(outlined, &OUTLINES[i]),
                props.style(),
            ]
        }
    };
    let color = {
        let props = props.clone();
        move || paint(props.kind()).content
    };
    let icon = {
        let (props, color) = (props.clone(), color.clone());
        move || [ICON_SIZES[size()].clone(), color(), when(props.disabled(), &INK)]
    };
    template! {
        <button
            style={style()} label={props.label()} disabled={props.disabled()} shortcut={props.shortcut()}
            on:click={|_| props.on_click().call(())} on:pointerdown={|e| down.press(e)} on:pointerup={|_| up.release()}
            on:pointerleave={|_| leave.release()}
        >
            {layer.layer(color())}
            {glyph_of(props.icon(), icon())}
            {props.children()}
        </button>
    }
}

fn of_kind(kind: Kind) -> Paint {
    match kind {
        Kind::Primary => FILLED,
        Kind::Normal => TONAL,
        Kind::Plain => TEXT,
        Kind::Danger => DANGER,
    }
}

component! {
    /// A button. `Primary` is Material's filled button, `Normal` the tonal one, `Plain` the text
    /// button and `Danger` a filled one in the error colour. It has five sizes and two shapes, and
    /// its corners tighten while it is pressed.
    Button(ButtonProps) => |props| button(props, of_kind, false);
    /// A button that stands out from a busy background by its shadow. `kind` is not used.
    ElevatedButton(ButtonProps) => |props| button(props, |_| ELEVATED, false);
    /// A button with an outline. `kind` is not used.
    OutlinedButton(ButtonProps) => |props| button(props, |_| OUTLINED, true);
}

#[derive(Props)]
pub struct ToggleButtonProps {
    pub label: Str,
    pub bind: Value<bool>,
    #[prop(default)]
    pub icon: Option<Picture>,
    #[prop(default)]
    pub size: Option<ControlSize>,
    #[prop(default)]
    pub corners: Option<Corners>,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default)]
    pub on_change: Callback<bool>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

component! {
    /// A button that stays chosen. Its colour and its shape say which of the two it is.
    ToggleButton(ToggleButtonProps) => |props| {
        let ripple = Ripple::new();
        let (down, up, leave, layer) = (ripple.clone(), ripple.clone(), ripple.clone(), ripple);
        let paint = {
            let props = props.clone();
            move || if props.bind().get() { FILLED } else { PLAIN_UNSELECTED }
        };
        let style = {
            let (props, paint) = (props.clone(), paint.clone());
            move || {
                let i = step(props.size());
                // Chosen, a round one turns square and a square one round.
                let corners = match (props.corners().unwrap_or_default(), props.bind().get()) {
                    (corners, false) => corners,
                    (Corners::Round, true) => Corners::Square,
                    (Corners::Square, true) => Corners::Round,
                };
                [BASE, SIZES[i].clone(), shape(corners, i), paint().base, props.style()]
            }
        };
        let color = move || paint().content;
        let icon = {
            let (props, color) = (props.clone(), color.clone());
            move || [ICON_SIZES[step(props.size())].clone(), color(), when(props.disabled(), &INK)]
        };
        template! {
            <button
                style={style()} label={props.label()} checked={props.bind().get()} disabled={props.disabled()}
                on:click={|_| { props.bind().update(|on| *on = !*on); props.on_change().call(props.bind().get()) }}
                on:pointerdown={|e| down.press(e)} on:pointerup={|_| up.release()} on:pointerleave={|_| leave.release()}
            >
                {layer.layer(color())}
                {glyph_of(props.icon(), icon())}
                {props.label()}
            </button>
        }
    };
}

#[derive(Clone, Copy)]
enum Fill {
    Standard,
    Filled,
    Tonal,
    Outlined,
    /// The standard one in a vibrant toolbar.
    Vibrant,
}

const ON_VIBRANT: Paint = Paint {
    base: css! {
        color: $on-primary-container; &:hover { background: color-mix(in srgb, transparent, $on-primary-container 8%); }
        &:active { background: color-mix(in srgb, transparent, $on-primary-container 10%); }
        &:disabled { opacity: 0.38; background: transparent; }
    },
    content: css! { color: $on-primary-container; },
};
const ON_VIBRANT_CHOSEN: Paint = Paint {
    base: css! { background: $surface-container; color: $ink; &:disabled { opacity: 0.38; } },
    content: css! { color: $ink; },
};

const STANDARD: Paint = Paint {
    base: css! {
        color: $text-2; &:hover { background: color-mix(in srgb, transparent, $text-2 8%); }
        &:active { background: color-mix(in srgb, transparent, $text-2 10%); } &:disabled { opacity: 0.38; background: transparent; }
    },
    content: css! { color: $text-2; },
};
const STANDARD_ON: Paint = Paint {
    base: css! {
        color: $primary; &:hover { background: color-mix(in srgb, transparent, $primary 8%); }
        &:active { background: color-mix(in srgb, transparent, $primary 10%); } &:disabled { opacity: 0.38; background: transparent; }
    },
    content: css! { color: $primary; },
};

const BOXES: [Style; 5] = [
    css! { width: 32px; height: 32px; },
    css! { width: 40px; height: 40px; },
    css! { width: 56px; height: 56px; },
    css! { width: 96px; height: 96px; },
    css! { width: 136px; height: 136px; },
];
const GLYPHS: [Style; 5] = [
    css! { width: 20px; height: 20px; },
    css! { width: 24px; height: 24px; },
    css! { width: 24px; height: 24px; },
    css! { width: 32px; height: 32px; },
    css! { width: 40px; height: 40px; },
];

fn icon_button(props: Props<IconButtonProps>, fill: Fill) -> Template {
    let ripple = Ripple::new();
    let (down, up, leave, layer) = (ripple.clone(), ripple.clone(), ripple.clone(), ripple);
    let paint = {
        let props = props.clone();
        move || match (fill, props.chosen()) {
            (Fill::Standard, false) => STANDARD,
            (Fill::Standard, true) => STANDARD_ON,
            (Fill::Filled, _) => FILLED,
            (Fill::Tonal, false) => TONAL,
            (Fill::Tonal, true) => SELECTED_TONAL,
            (Fill::Outlined, false) => OUTLINED,
            (Fill::Outlined, true) => INVERSE,
            (Fill::Vibrant, false) => ON_VIBRANT,
            (Fill::Vibrant, true) => ON_VIBRANT_CHOSEN,
        }
    };
    let style = {
        let (props, paint) = (props.clone(), paint.clone());
        move || {
            let i = step(props.size());
            let corners = match (props.corners().unwrap_or_default(), props.chosen()) {
                (Corners::Round, true) => Corners::Square,
                (Corners::Square, true) => Corners::Round,
                (corners, false) => corners,
            };
            let outline = when(matches!(fill, Fill::Outlined), &OUTLINES[i]);
            [BASE, BOXES[i].clone(), shape(corners, i), paint().base, outline, props.style()]
        }
    };
    let color = move || paint().content;
    let glyph = {
        let (props, color) = (props.clone(), color.clone());
        move || [GLYPHS[step(props.size())].clone(), color(), when(props.disabled(), &INK)]
    };
    template! {
        <button
            style={style()} label={props.label()} disabled={props.disabled()} shortcut={props.shortcut()}
            on:click={|_| props.on_click().call(())} on:pointerdown={|e| down.press(e)} on:pointerup={|_| up.release()}
            on:pointerleave={|_| leave.release()}
        >
            {layer.layer(color())}
            <icon src={props.icon()} style={glyph()} />
        </button>
    }
}

component! {
    /// A button with only an icon.
    IconButton(IconButtonProps) => |props| icon_button(props, Fill::Standard);
    FilledIconButton(IconButtonProps) => |props| icon_button(props, Fill::Filled);
    TonalIconButton(IconButtonProps) => |props| icon_button(props, Fill::Tonal);
    OutlinedIconButton(IconButtonProps) => |props| icon_button(props, Fill::Outlined);
    /// For a vibrant [`Toolbar`](crate::Toolbar), which cannot colour what is in it.
    VibrantIconButton(IconButtonProps) => |props| icon_button(props, Fill::Vibrant);
}

const GROUP: Style = css! { display: flex; flex-wrap: wrap; align-items: center; gap: 12px; };

component! {
    /// A standard button group: buttons that belong together, in a row.
    ButtonGroup(RowsProps) => |props| template! {
        <box role="group" label={props.label()} style={[GROUP, props.style()]}>{props.children()}</box>
    };
}

/// One of a few side by side: what the two designs that Material has for it differ in.
struct Segments {
    group: Style,
    group_disabled: Style,
    item: Style,
    first: Style,
    /// Any but the first.
    next: Style,
    last: Style,
    on: Style,
    paint: Paint,
    paint_on: Paint,
    has_check: bool,
}

static SEGMENTED: Segments = Segments {
    group: css! { display: flex; height: 40px; border: 1px solid $outline; border-radius: 20px; },
    group_disabled: css! { border-color: color-mix(in srgb, transparent, $ink 12%); },
    item: css! {
        flex: 1; height: 38px; padding: 0 12px; gap: 8px; font-family: $sans; font-size: $text-size; font-weight: 500; letter-spacing: 0.1px;
        /* The ring is over the neighbours. */
        &:focus-visible { z-index: 1; }
    },
    first: css! { border-top-left-radius: 19px; border-bottom-left-radius: 19px; },
    next: css! { border-left: 1px solid $outline; &:disabled { border-left-color: color-mix(in srgb, transparent, $ink 32%); } },
    last: css! { border-top-right-radius: 19px; border-bottom-right-radius: 19px; },
    on: Style::NONE,
    paint: Paint {
        base: css! {
            background: transparent; color: $ink; &:hover { background: color-mix(in srgb, transparent, $ink 8%); }
            &:active { background: color-mix(in srgb, transparent, $ink 10%); } &:disabled { opacity: 0.38; background: transparent; }
        },
        content: css! { color: $ink; },
    },
    paint_on: TONAL,
    has_check: true,
};

static CONNECTED: Segments = Segments {
    group: css! { display: flex; gap: 2px; },
    group_disabled: Style::NONE,
    item: css! {
        flex: 1; height: 40px; padding: 0 16px; gap: 8px; border-radius: $radius; font-family: $sans; font-size: $text-size; font-weight: 500;
        &:active { border-radius: $radius-extra-small; } &:focus-visible { z-index: 1; }
    },
    first: css! { border-top-left-radius: 20px; border-bottom-left-radius: 20px; },
    next: Style::NONE,
    last: css! { border-top-right-radius: 20px; border-bottom-right-radius: 20px; },
    on: css! { border-radius: 20px; &:active { border-radius: 20px; } },
    paint: PLAIN_UNSELECTED,
    paint_on: FILLED,
    has_check: false,
};

component! {
    /// Segmented buttons: one of a few side by side, in one outline, with a check at the chosen one.
    Segmented(ChoiceProps) => |props| segments(props, &SEGMENTED);
    /// A connected button group: one of a few side by side, each a button of its own. The chosen one gets round.
    /// Material 3 Expressive has it in place of [`Segmented`].
    ConnectedButtonGroup(ChoiceProps) => |props| segments(props, &CONNECTED);
}

fn segments(props: Props<ChoiceProps>, look: &'static Segments) -> Template {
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
            // Only the chosen one takes the focus, and it has to know that it is.
            reactive::flush();
            at(to).focus();
        }
    };
    let options = {
        let props = props.clone();
        move || props.options().into_iter().enumerate().collect::<Vec<_>>()
    };
    let segment = {
        let (props, at, choose) = (props.clone(), at.clone(), choose.clone());
        move |(i, text): (usize, String)| segment(props.clone(), look, i, text, at(i), Rc::new(choose.clone()))
    };
    template! {
        <box role="radiogroup" label={props.label()} style={[look.group.clone(), when(props.disabled(), &look.group_disabled), props.style()]} on:keydown={|e| keys(e)}>
            {repeat(options(), |o| o.clone(), segment.clone())}
        </box>
    }
}

fn segment(
    props: Props<ChoiceProps>,
    look: &'static Segments,
    i: usize,
    text: String,
    at: ElementRef,
    choose: Rc<dyn Fn(usize)>,
) -> Template {
    let ripple = Ripple::new();
    let (down, up, leave, layer) = (ripple.clone(), ripple.clone(), ripple.clone(), ripple);
    let is_on = {
        let props = props.clone();
        move || props.bind().get() == i
    };
    let paint = {
        let is_on = is_on.clone();
        move || if is_on() { &look.paint_on } else { &look.paint }
    };
    let style = {
        let (props, is_on, paint) = (props.clone(), is_on.clone(), paint.clone());
        move || {
            let paint = paint();
            [
                BASE,
                look.item.clone(),
                when(i == 0, &look.first),
                when(i > 0, &look.next),
                when(i + 1 == props.options().len(), &look.last),
                when(is_on(), &look.on),
                paint.base.clone(),
            ]
        }
    };
    let color = move || paint().content.clone();
    let (checked, focusable, has_check) = (is_on.clone(), is_on.clone(), move || look.has_check && is_on());
    template! {
        <button
            ref={at} role="radio" checked={checked()} disabled={props.disabled()} focusable={focusable()}
            label={text.clone()} style={style()} on:click={|_| choose(i)} on:pointerdown={|e| down.press(e)}
            on:pointerup={|_| up.release()} on:pointerleave={|_| leave.release()}
        >
            {layer.layer(color())}
            {has_check().then(|| template! { <icon path={paths::CHECK} stroke={2.0} style={SEGMENT_CHECK} /> })}
            {text.clone()}
        </button>
    }
}
const SEGMENT_CHECK: Style = css! { width: 18px; height: 18px; flex-shrink: 0; };

// The half of a split button that opens the menu is a menu button with these looks: round
// outside, nearly square towards the other half.
static TRAILING: [ButtonLook; 5] = [
    ButtonLook {
        base: css! {
            height: 32px; padding: 0 13px; border-radius: 50%; border-top-left-radius: 4px;
            border-bottom-left-radius: 4px; font-family: $sans; font-size: 1px;
            transition: border-radius 350ms cubic-bezier(0.42, 1.67, 0.21, 0.9);
            &:focus-visible { outline: 3px solid $secondary; outline-offset: 2px; }
        },
        kinds: [
            Surface {
                base: css! {
                    background: $primary; color: $on-primary; &:hover { background: color-mix(in srgb, $primary, $on-primary 8%); }
                    &:disabled { opacity: 0.38; background: color-mix(in srgb, transparent, $ink 26%); color: $ink; }
                },
                text: Style::NONE,
                icon: css! { width: 22px; height: 22px; color: $on-primary; },
            },
            Surface {
                base: css! {
                    background: $secondary-container; color: $on-secondary-container;
                    &:hover { background: color-mix(in srgb, $secondary-container, $on-secondary-container 8%); }
                    &:disabled { opacity: 0.38; background: color-mix(in srgb, transparent, $ink 26%); color: $ink; }
                },
                text: Style::NONE,
                icon: css! { width: 22px; height: 22px; color: $on-secondary-container; },
            },
            Surface {
                base: css! {
                    border: 1px solid $outline-variant; color: $text-2;
                    &:hover { background: color-mix(in srgb, transparent, $text-2 8%); } &:disabled { opacity: 0.38; }
                },
                text: Style::NONE,
                icon: css! { width: 22px; height: 22px; color: $text-2; },
            },
            Surface {
                base: css! {
                    background: $danger; color: $on-danger; &:hover { background: color-mix(in srgb, $danger, $on-danger 8%); }
                    &:disabled { opacity: 0.38; background: color-mix(in srgb, transparent, $ink 26%); color: $ink; }
                },
                text: Style::NONE,
                icon: css! { width: 22px; height: 22px; color: $on-danger; },
            },
        ],
    },
    ButtonLook {
        base: css! {
            height: 40px; padding: 0 13px; border-radius: 50%; border-top-left-radius: 4px;
            border-bottom-left-radius: 4px; font-family: $sans; font-size: 1px;
            transition: border-radius 350ms cubic-bezier(0.42, 1.67, 0.21, 0.9);
            &:focus-visible { outline: 3px solid $secondary; outline-offset: 2px; }
        },
        kinds: [
            Surface {
                base: css! {
                    background: $primary; color: $on-primary; &:hover { background: color-mix(in srgb, $primary, $on-primary 8%); }
                    &:disabled { opacity: 0.38; background: color-mix(in srgb, transparent, $ink 26%); color: $ink; }
                },
                text: Style::NONE,
                icon: css! { width: 22px; height: 22px; color: $on-primary; },
            },
            Surface {
                base: css! {
                    background: $secondary-container; color: $on-secondary-container;
                    &:hover { background: color-mix(in srgb, $secondary-container, $on-secondary-container 8%); }
                    &:disabled { opacity: 0.38; background: color-mix(in srgb, transparent, $ink 26%); color: $ink; }
                },
                text: Style::NONE,
                icon: css! { width: 22px; height: 22px; color: $on-secondary-container; },
            },
            Surface {
                base: css! {
                    border: 1px solid $outline-variant; color: $text-2;
                    &:hover { background: color-mix(in srgb, transparent, $text-2 8%); } &:disabled { opacity: 0.38; }
                },
                text: Style::NONE,
                icon: css! { width: 22px; height: 22px; color: $text-2; },
            },
            Surface {
                base: css! {
                    background: $danger; color: $on-danger; &:hover { background: color-mix(in srgb, $danger, $on-danger 8%); }
                    &:disabled { opacity: 0.38; background: color-mix(in srgb, transparent, $ink 26%); color: $ink; }
                },
                text: Style::NONE,
                icon: css! { width: 22px; height: 22px; color: $on-danger; },
            },
        ],
    },
    ButtonLook {
        base: css! {
            height: 56px; padding: 0 15px; border-radius: 50%; border-top-left-radius: 4px;
            border-bottom-left-radius: 4px; font-family: $sans; font-size: 1px;
            transition: border-radius 350ms cubic-bezier(0.42, 1.67, 0.21, 0.9);
            &:focus-visible { outline: 3px solid $secondary; outline-offset: 2px; }
        },
        kinds: [
            Surface {
                base: css! {
                    background: $primary; color: $on-primary; &:hover { background: color-mix(in srgb, $primary, $on-primary 8%); }
                    &:disabled { opacity: 0.38; background: color-mix(in srgb, transparent, $ink 26%); color: $ink; }
                },
                text: Style::NONE,
                icon: css! { width: 26px; height: 26px; color: $on-primary; },
            },
            Surface {
                base: css! {
                    background: $secondary-container; color: $on-secondary-container;
                    &:hover { background: color-mix(in srgb, $secondary-container, $on-secondary-container 8%); }
                    &:disabled { opacity: 0.38; background: color-mix(in srgb, transparent, $ink 26%); color: $ink; }
                },
                text: Style::NONE,
                icon: css! { width: 26px; height: 26px; color: $on-secondary-container; },
            },
            Surface {
                base: css! {
                    border: 1px solid $outline-variant; color: $text-2;
                    &:hover { background: color-mix(in srgb, transparent, $text-2 8%); } &:disabled { opacity: 0.38; }
                },
                text: Style::NONE,
                icon: css! { width: 26px; height: 26px; color: $text-2; },
            },
            Surface {
                base: css! {
                    background: $danger; color: $on-danger; &:hover { background: color-mix(in srgb, $danger, $on-danger 8%); }
                    &:disabled { opacity: 0.38; background: color-mix(in srgb, transparent, $ink 26%); color: $ink; }
                },
                text: Style::NONE,
                icon: css! { width: 26px; height: 26px; color: $on-danger; },
            },
        ],
    },
    ButtonLook {
        base: css! {
            height: 96px; padding: 0 29px; border-radius: 50%; border-top-left-radius: 8px;
            border-bottom-left-radius: 8px; font-family: $sans; font-size: 1px;
            transition: border-radius 350ms cubic-bezier(0.42, 1.67, 0.21, 0.9);
            &:focus-visible { outline: 3px solid $secondary; outline-offset: 2px; }
        },
        kinds: [
            Surface {
                base: css! {
                    background: $primary; color: $on-primary; &:hover { background: color-mix(in srgb, $primary, $on-primary 8%); }
                    &:disabled { opacity: 0.38; background: color-mix(in srgb, transparent, $ink 26%); color: $ink; }
                },
                text: Style::NONE,
                icon: css! { width: 38px; height: 38px; color: $on-primary; },
            },
            Surface {
                base: css! {
                    background: $secondary-container; color: $on-secondary-container;
                    &:hover { background: color-mix(in srgb, $secondary-container, $on-secondary-container 8%); }
                    &:disabled { opacity: 0.38; background: color-mix(in srgb, transparent, $ink 26%); color: $ink; }
                },
                text: Style::NONE,
                icon: css! { width: 38px; height: 38px; color: $on-secondary-container; },
            },
            Surface {
                base: css! {
                    border: 1px solid $outline-variant; color: $text-2;
                    &:hover { background: color-mix(in srgb, transparent, $text-2 8%); } &:disabled { opacity: 0.38; }
                },
                text: Style::NONE,
                icon: css! { width: 38px; height: 38px; color: $text-2; },
            },
            Surface {
                base: css! {
                    background: $danger; color: $on-danger; &:hover { background: color-mix(in srgb, $danger, $on-danger 8%); }
                    &:disabled { opacity: 0.38; background: color-mix(in srgb, transparent, $ink 26%); color: $ink; }
                },
                text: Style::NONE,
                icon: css! { width: 38px; height: 38px; color: $on-danger; },
            },
        ],
    },
    ButtonLook {
        base: css! {
            height: 136px; padding: 0 43px; border-radius: 50%; border-top-left-radius: 12px;
            border-bottom-left-radius: 12px; font-family: $sans; font-size: 1px;
            transition: border-radius 350ms cubic-bezier(0.42, 1.67, 0.21, 0.9);
            &:focus-visible { outline: 3px solid $secondary; outline-offset: 2px; }
        },
        kinds: [
            Surface {
                base: css! {
                    background: $primary; color: $on-primary; &:hover { background: color-mix(in srgb, $primary, $on-primary 8%); }
                    &:disabled { opacity: 0.38; background: color-mix(in srgb, transparent, $ink 26%); color: $ink; }
                },
                text: Style::NONE,
                icon: css! { width: 50px; height: 50px; color: $on-primary; },
            },
            Surface {
                base: css! {
                    background: $secondary-container; color: $on-secondary-container;
                    &:hover { background: color-mix(in srgb, $secondary-container, $on-secondary-container 8%); }
                    &:disabled { opacity: 0.38; background: color-mix(in srgb, transparent, $ink 26%); color: $ink; }
                },
                text: Style::NONE,
                icon: css! { width: 50px; height: 50px; color: $on-secondary-container; },
            },
            Surface {
                base: css! {
                    border: 1px solid $outline-variant; color: $text-2;
                    &:hover { background: color-mix(in srgb, transparent, $text-2 8%); } &:disabled { opacity: 0.38; }
                },
                text: Style::NONE,
                icon: css! { width: 50px; height: 50px; color: $text-2; },
            },
            Surface {
                base: css! {
                    background: $danger; color: $on-danger; &:hover { background: color-mix(in srgb, $danger, $on-danger 8%); }
                    &:disabled { opacity: 0.38; background: color-mix(in srgb, transparent, $ink 26%); color: $ink; }
                },
                text: Style::NONE,
                icon: css! { width: 50px; height: 50px; color: $on-danger; },
            },
        ],
    },
];
/// The inner corners of the leading half, and the padding towards the other.
const LEADING: [Style; 5] = [
    css! { border-top-right-radius: 4px; border-bottom-right-radius: 4px; padding: 0 10px 0 12px; },
    css! { border-top-right-radius: 4px; border-bottom-right-radius: 4px; padding: 0 12px 0 16px; },
    css! { border-top-right-radius: 4px; border-bottom-right-radius: 4px; },
    css! { border-top-right-radius: 8px; border-bottom-right-radius: 8px; },
    css! { border-top-right-radius: 12px; border-bottom-right-radius: 12px; },
];

#[derive(Props)]
pub struct SplitButtonProps {
    pub text: Str,
    /// What the other half opens.
    pub items: Vec<MenuItem>,
    #[prop(default)]
    pub icon: Option<Picture>,
    #[prop(default)]
    pub kind: Kind,
    #[prop(default)]
    pub size: Option<ControlSize>,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default)]
    pub on_click: Callback,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

mod trailing_halves {
    use super::*;

    component! {
        ExtraSmall(MenuButtonProps) => |props| parts::menu_button(props, &TRAILING[0], &crate::looks::POPUP);
        Small(MenuButtonProps) => |props| parts::menu_button(props, &TRAILING[1], &crate::looks::POPUP);
        Medium(MenuButtonProps) => |props| parts::menu_button(props, &TRAILING[2], &crate::looks::POPUP);
        Large(MenuButtonProps) => |props| parts::menu_button(props, &TRAILING[3], &crate::looks::POPUP);
        ExtraLarge(MenuButtonProps) => |props| parts::menu_button(props, &TRAILING[4], &crate::looks::POPUP);
    }
}
use trailing_halves as halves;

const SPLIT: Style = css! { display: flex; flex-shrink: 0; gap: 2px; };
/// The half that has its menu open is round again, and its chevron points up.
const SPLIT_OPENED: Style = css! { border-top-left-radius: 50%; border-bottom-left-radius: 50%; };
const HALF_TURN: Style = css! { transform: rotate(180deg); };

fn trailing(props: &Props<SplitButtonProps>) -> Template {
    macro_rules! half {
        ($view:ident) => {{
            let (name, items) = (format!("More: {}", props.text()), props.items());
            let props = props.clone();
            template! {
                <halves::$view text="" label={name.clone()} items={items.clone()} kind={props.kind()} disabled={props.disabled()}
                    opened={SPLIT_OPENED} opened_chevron={HALF_TURN} />
            }
        }};
    }
    match step(props.size()) {
        0 => half!(ExtraSmall),
        1 => half!(Small),
        2 => half!(Medium),
        3 => half!(Large),
        _ => half!(ExtraLarge),
    }
}

component! {
    /// A button with a second half that opens a menu of related actions.
    SplitButton(SplitButtonProps) => |props| {
        let ripple = Ripple::new();
        let (down, up, leave, layer) = (ripple.clone(), ripple.clone(), ripple.clone(), ripple);
        let paint = {
            let props = props.clone();
            move || match props.kind() {
                Kind::Plain => OUTLINED,
                kind => of_kind(kind),
            }
        };
        let style = {
            let (props, paint) = (props.clone(), paint.clone());
            move || {
                let i = step(props.size());
                [BASE, SIZES[i].clone(), ROUND[i].clone(), LEADING[i].clone(), paint().base]
            }
        };
        let color = move || paint().content;
        let icon = {
            let (props, color) = (props.clone(), color.clone());
            move || [ICON_SIZES[step(props.size())].clone(), color(), when(props.disabled(), &INK)]
        };
        let other = {
            let props = props.clone();
            move || trailing(&props)
        };
        template! {
            <box role="group" label={props.text()} style={[SPLIT, props.style()]}>
                <button
                    style={style()} disabled={props.disabled()} on:click={|_| props.on_click().call(())}
                    on:pointerdown={|e| down.press(e)} on:pointerup={|_| up.release()} on:pointerleave={|_| leave.release()}
                >
                    {layer.layer(color())}
                    {glyph_of(props.icon(), icon())}
                    {props.text()}
                </button>
                {other()}
            </box>
        }
    };
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FabColor {
    #[default]
    PrimaryContainer,
    SecondaryContainer,
    TertiaryContainer,
    Primary,
    Secondary,
    Tertiary,
}

impl FabColor {
    pub const ALL: [FabColor; 6] = [
        FabColor::PrimaryContainer,
        FabColor::SecondaryContainer,
        FabColor::TertiaryContainer,
        FabColor::Primary,
        FabColor::Secondary,
        FabColor::Tertiary,
    ];
    fn paint(self) -> Paint {
        match self {
            FabColor::PrimaryContainer => Paint {
                base: css! {
                    background: $primary-container; color: $on-primary-container; &:hover { background: color-mix(in srgb, $primary-container, $on-primary-container 8%); }
                    &:active { background: color-mix(in srgb, $primary-container, $on-primary-container 10%); }
                },
                content: css! { color: $on-primary-container; },
            },
            FabColor::SecondaryContainer => Paint {
                base: css! {
                    background: $secondary-container; color: $on-secondary-container; &:hover { background: color-mix(in srgb, $secondary-container, $on-secondary-container 8%); }
                    &:active { background: color-mix(in srgb, $secondary-container, $on-secondary-container 10%); }
                },
                content: css! { color: $on-secondary-container; },
            },
            FabColor::TertiaryContainer => Paint {
                base: css! {
                    background: $tertiary-container; color: $on-tertiary-container; &:hover { background: color-mix(in srgb, $tertiary-container, $on-tertiary-container 8%); }
                    &:active { background: color-mix(in srgb, $tertiary-container, $on-tertiary-container 10%); }
                },
                content: css! { color: $on-tertiary-container; },
            },
            FabColor::Primary => Paint {
                base: css! {
                    background: $primary; color: $on-primary; &:hover { background: color-mix(in srgb, $primary, $on-primary 8%); }
                    &:active { background: color-mix(in srgb, $primary, $on-primary 10%); }
                },
                content: css! { color: $on-primary; },
            },
            FabColor::Secondary => Paint {
                base: css! {
                    background: $secondary; color: $on-secondary; &:hover { background: color-mix(in srgb, $secondary, $on-secondary 8%); }
                    &:active { background: color-mix(in srgb, $secondary, $on-secondary 10%); }
                },
                content: css! { color: $on-secondary; },
            },
            FabColor::Tertiary => Paint {
                base: css! {
                    background: $tertiary; color: $on-tertiary; &:hover { background: color-mix(in srgb, $tertiary, $on-tertiary 8%); }
                    &:active { background: color-mix(in srgb, $tertiary, $on-tertiary 10%); }
                },
                content: css! { color: $on-tertiary; },
            },
        }
    }
}

#[derive(Props)]
pub struct FabProps {
    pub icon: Picture,
    /// Shown when `extended`, and told otherwise.
    pub label: Str,
    #[prop(default)]
    pub extended: bool,
    /// `Small` is the FAB, `Medium` and `Large` the larger ones; `ExtraSmall` the old small FAB.
    #[prop(default)]
    pub size: Option<ControlSize>,
    #[prop(default)]
    pub color: FabColor,
    #[prop(default)]
    pub on_click: Callback,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

const FAB: Style = css! {
    flex-shrink: 0; position: relative; overflow: hidden; white-space: nowrap;
    box-shadow: 0 1px 3px $shadow-strong, 0 4px 8px 3px $shadow;
    transition: box-shadow 200ms cubic-bezier(0.34, 0.8, 0.34, 1), background 200ms cubic-bezier(0.34, 0.8, 0.34, 1);
    &:hover { box-shadow: 0 2px 3px $shadow-strong, 0 6px 10px 4px $shadow; }
    &:focus-visible { outline: 3px solid $secondary; outline-offset: 2px; }
};
const FAB_SIZES: [Style; 5] = [
    css! { width: 40px; height: 40px; border-radius: $radius-medium; },
    css! { width: 56px; height: 56px; border-radius: $radius-fab; },
    css! { width: 80px; height: 80px; border-radius: $radius-large-increased; },
    css! { width: 96px; height: 96px; border-radius: $radius-extra-large; },
    css! { width: 96px; height: 96px; border-radius: $radius-extra-large; },
];
const FAB_WIDE: [Style; 5] = [
    css! { width: auto; padding: 0 12px; gap: 8px; },
    css! { width: auto; padding: 0 16px; gap: 8px; font-family: $sans; font-size: $text-size; font-weight: 500; },
    css! { width: auto; padding: 0 26px; gap: 12px; font-family: $brand; font-size: $title-size; font-weight: 400; },
    css! { width: auto; padding: 0 28px; gap: 16px; font-family: $brand; font-size: 24px; font-weight: 400; },
    css! { width: auto; padding: 0 28px; gap: 16px; font-family: $brand; font-size: 24px; font-weight: 400; },
];
const FAB_GLYPHS: [Style; 5] = [
    css! { width: 24px; height: 24px; flex-shrink: 0; },
    css! { width: 24px; height: 24px; flex-shrink: 0; },
    css! { width: 28px; height: 28px; flex-shrink: 0; },
    css! { width: 36px; height: 36px; flex-shrink: 0; },
    css! { width: 36px; height: 36px; flex-shrink: 0; },
];

component! {
    /// A floating action button: the main thing to do on a screen.
    Fab(FabProps) => |props| {
        let ripple = Ripple::new();
        let (down, up, leave, layer) = (ripple.clone(), ripple.clone(), ripple.clone(), ripple);
        let style = {
            let props = props.clone();
            move || {
                let i = step(props.size());
                [FAB, FAB_SIZES[i].clone(), when(props.extended(), &FAB_WIDE[i]), props.color().paint().base, props.style()]
            }
        };
        let color = {
            let props = props.clone();
            move || props.color().paint().content
        };
        let glyph = {
            let (props, color) = (props.clone(), color.clone());
            move || [FAB_GLYPHS[step(props.size())].clone(), color()]
        };
        template! {
            <button
                label={props.label()} style={style()} on:click={|_| props.on_click().call(())}
                on:pointerdown={|e| down.press(e)} on:pointerup={|_| up.release()} on:pointerleave={|_| leave.release()}
            >
                {layer.layer(color())}
                <icon src={props.icon()} style={glyph()} />
                {props.extended().then(|| props.label())}
            </button>
        }
    };
}

#[derive(Props)]
pub struct FabMenuProps {
    pub icon: Picture,
    /// What the button and its menu are called.
    pub label: Str,
    pub items: Vec<MenuItem>,
    #[prop(default)]
    pub open: Value<bool>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

const FAB_MENU: Style = css! { display: flex; flex-direction: column; align-items: flex-end; flex-shrink: 0; };
const FAB_ITEMS: Style =
    css! { display: flex; flex-direction: column; align-items: flex-end; gap: 4px; overflow-y: auto; };
const FAB_ITEM: Style = css! {
    flex-shrink: 0; height: 56px; padding: 0 24px; gap: 8px; border-radius: 50%; background: $primary-container;
    color: $on-primary-container; font-family: $sans; font-size: $text-large; font-weight: 500; white-space: nowrap;
    transition: transform 350ms cubic-bezier(0.42, 1.67, 0.21, 0.9), opacity 150ms ease;
    @starting { opacity: 0; transform: translate(0px, 24px) scale(0.8); } @leaving { opacity: 0; transform: translate(0px, 24px) scale(0.8); transition: opacity 150ms ease, transform 200ms cubic-bezier(0.3, 0, 0.8, 0.15); }
    &:hover { background: color-mix(in srgb, $primary-container, $on-primary-container 8%); }
    &:focus { background: color-mix(in srgb, $primary-container, $on-primary-container 10%); }
    &:focus-visible { outline: 3px solid $secondary; outline-offset: 2px; } &:disabled { opacity: 0.38; }
};
const FAB_ITEM_ICON: Style = css! { width: 24px; height: 24px; color: $on-primary-container; };
const FAB_CLOSE: Style = css! {
    flex-shrink: 0; width: 56px; height: 56px; border-radius: 50%; background: $primary; box-shadow: 0 1px 3px $shadow-strong;
    &:focus-visible { outline: 3px solid $secondary; outline-offset: 2px; }
};
const FAB_CLOSE_ICON: Style = css! { width: 20px; height: 20px; color: $on-primary; };

/// The items above the button, their right edges and its in one line.
fn fab_menu(props: Props<FabMenuProps>, anchor: ElementRef) -> Template {
    let (at, window) = (anchor.bounds().unwrap_or_default(), anchor.window().unwrap_or_default());
    // Above the button, where the FAB of a page has its room; below one that stands at the top.
    let along = if at.y >= window.1 - at.bottom() {
        css! { position: absolute; bottom: {window.1 - at.bottom()}px; max-height: {at.bottom() - 8.0}px; }
    } else {
        css! { position: absolute; top: {at.y}px; max-height: {window.1 - at.y - 8.0}px; flex-direction: column-reverse; }
    };
    // Items are wider than the button: they reach to the side that has room.
    let across = if at.center().x >= window.0 / 2.0 {
        css! { right: {window.0 - at.right()}px; }
    } else {
        css! { left: {at.x}px; align-items: flex-start; }
    };
    let place = along.then(&across);
    let start = when(at.center().x < window.0 / 2.0, &css! { align-items: flex-start; });
    let items = props.items();
    let refs: Vec<ElementRef> = items.iter().map(|_| ElementRef::default()).collect();
    let keys = {
        let (refs, props) = (refs.clone(), props.clone());
        let now = Rc::new(std::cell::Cell::new(0usize));
        move |event: &Event| {
            let count = refs.len();
            let to = match &*event.key.key {
                "Tab" => {
                    event.prevent_default();
                    return props.open().set(false);
                }
                "ArrowDown" => now.get() + 1,
                "ArrowUp" => now.get() + count.saturating_sub(1),
                "Home" => 0,
                "End" => count.saturating_sub(1),
                _ => return,
            };
            if count > 0 {
                event.prevent_default();
                now.set(to % count);
                refs[to % count].focus();
            }
        }
    };
    let (lines, close) = (props.clone(), props.clone());
    template! {
        <layer modal role="menu" label={props.label()} on:dismiss={|_| props.open().set(false)} on:keydown={|e| keys(e)}>
            <box style={[FAB_MENU, place.clone()]}>
                <box style={[FAB_ITEMS, css! { margin: 8px 0; }, start.clone()]}>{fab_items(&lines, &refs)}</box>
                <button label="Close" style={FAB_CLOSE} on:click={|_| close.open().set(false)}>
                    <icon path={paths::CROSS} stroke={2.0} style={FAB_CLOSE_ICON} />
                </button>
            </box>
        </layer>
    }
}

fn fab_items(props: &Props<FabMenuProps>, refs: &[ElementRef]) -> Template {
    let line = |(i, (item, at)): (usize, (MenuItem, &ElementRef))| {
        let (open, action, at) = (props.open(), item.action.clone(), at.clone());
        template! {
            <button
                ref={at} role="menuitem" label={item.label.clone()} disabled={item.is_disabled} autofocus={i == 0}
                style={FAB_ITEM} on:click={|_| { open.set(false); action.call(()) }}
            >
                {item.icon.clone().map(|picture| template! { <icon src={picture.clone()} style={FAB_ITEM_ICON} /> })}
                {item.label.clone()}
            </button>
        }
    };
    Template::Fragment(props.items().into_iter().zip(refs).enumerate().map(line).collect())
}

component! {
    /// A floating action button that opens a short menu of actions above itself.
    FabMenu(FabMenuProps) => |props| {
        let anchor = ElementRef::default();
        // Where the button is, is known only after the first layout.
        let placed = Value::new(0u32);
        let menu = {
            let (props, anchor, placed) = (props.clone(), anchor.clone(), placed.clone());
            move || {
                placed.get();
                fab_menu(props.clone(), anchor.clone())
            }
        };
        template! {
            <box ref={anchor} style={[css! { flex-shrink: 0; }, props.style()]} on:resize={|_| placed.update(|n| *n += 1)}>
                // The button that closes the menu stands where this one is.
                <Fab icon={props.icon()} label={props.label()} on:click={|_| props.open().set(true)}
                    style={if props.open().get() { css! { opacity: 0; } } else { Style::NONE }} />
                {props.open().get().then(&menu)}
            </box>
        }
    };
}
