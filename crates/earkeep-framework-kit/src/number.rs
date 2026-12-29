//! A field for a number, with steps.
//!
//! The text is read when Enter is pressed or the field is left: a comma or a dot for decimals, spaces
//! between thousands and sums such as `3*(4+1)`. Arrows step, Page Up and Page Down step further, and
//! Escape takes back what was typed. Holding a button repeats it.

use std::cell::Cell;

use earkeep_framework::{lifecycle::clock, prelude::*, style::Str, tree::Range};

/// Before a held button repeats, and between repeats. Those of WinUI's `RepeatButton`.
const DELAY: Duration = Duration::from_millis(500);
const EVERY: Duration = Duration::from_millis(33);

#[derive(Props)]
pub struct NumberProps {
    pub label: Str,
    /// `None` while the field is empty.
    pub bind: Value<Option<f64>>,
    #[prop(default = f64::MIN)]
    pub min: f64,
    #[prop(default = f64::MAX)]
    pub max: f64,
    #[prop(default = 1.0)]
    pub step: f64,
    /// With Page Up and Page Down.
    #[prop(default = 10.0)]
    pub large_step: f64,
    /// How many to show, or as many as there are.
    #[prop(default)]
    pub decimals: Option<usize>,
    /// Whether going past one end comes in at the other.
    #[prop(default)]
    pub wrap: bool,
    /// Whether the buttons that step are shown, where the look has them.
    #[prop(default = true)]
    pub buttons: bool,
    /// The buttons are in a flyout beside the field while it has the focus, for a narrow field.
    #[prop(default)]
    pub compact: bool,
    #[prop(default = "".into())]
    pub placeholder: Str,
    #[prop(default = "".into())]
    pub hint: Str,
    #[prop(default)]
    pub error: Option<String>,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

pub struct NumberLook {
    pub column: Style,
    pub label: Style,
    /// The field and its buttons.
    pub row: Style,
    /// Added to the row while there is an error, for a kit whose frame goes around the buttons too.
    pub row_error: Style,
    pub input: Style,
    pub input_error: Style,
    pub button: Style,
    pub icon: Style,
    pub hint: Style,
    pub hint_error: Style,
    /// What the two buttons show: `-` and `+`, or two chevrons.
    pub down: &'static str,
    pub up: &'static str,
    /// Whether the buttons are there.
    pub has_buttons: bool,
    /// Whether the one that goes up comes first.
    pub up_first: bool,
}

/// A number as typed by a person, or the result of a sum. `None` if it is neither.
pub fn parse(text: &str) -> Option<f64> {
    let chars: Vec<char> = text.chars().filter(|c| !c.is_whitespace()).collect();
    let mut at = 0;
    let value = sum(&chars, &mut at, 0)?;
    (at == chars.len() && value.is_finite()).then_some(value)
}

/// How deep brackets and signs may go.
const DEPTH: usize = 32;

fn sum(c: &[char], at: &mut usize, depth: usize) -> Option<f64> {
    let mut value = product(c, at, depth)?;
    while let Some(op @ ('+' | '-' | '−')) = c.get(*at).copied() {
        *at += 1;
        let next = product(c, at, depth)?;
        value = if op == '+' { value + next } else { value - next };
    }
    Some(value)
}

fn product(c: &[char], at: &mut usize, depth: usize) -> Option<f64> {
    let mut value = power(c, at, depth)?;
    while let Some(op @ ('*' | '/' | '×' | '÷')) = c.get(*at).copied() {
        *at += 1;
        let next = power(c, at, depth)?;
        value = if matches!(op, '*' | '×') { value * next } else { value / next };
    }
    Some(value)
}

fn power(c: &[char], at: &mut usize, depth: usize) -> Option<f64> {
    let value = factor(c, at, depth)?;
    if c.get(*at) != Some(&'^') || depth > DEPTH {
        return Some(value);
    }
    *at += 1;
    Some(value.powf(power(c, at, depth + 1)?))
}

fn factor(c: &[char], at: &mut usize, depth: usize) -> Option<f64> {
    if depth > DEPTH {
        return None;
    }
    match c.get(*at)? {
        '-' | '−' => {
            *at += 1;
            Some(-factor(c, at, depth + 1)?)
        }
        '+' => {
            *at += 1;
            factor(c, at, depth + 1)
        }
        '(' => {
            *at += 1;
            let value = sum(c, at, depth + 1)?;
            (c.get(*at) == Some(&')')).then(|| *at += 1)?;
            Some(value)
        }
        _ => {
            let mut digits = String::new();
            while let Some(&d) = c.get(*at).filter(|d| d.is_ascii_digit() || matches!(d, '.' | ',')) {
                digits.push(if d == ',' { '.' } else { d });
                *at += 1;
            }
            digits.parse().ok()
        }
    }
}

/// As the field shows it.
pub fn format(value: f64, decimals: Option<usize>) -> String {
    match decimals {
        Some(n) => format!("{value:.n$}"),
        // Without the tail that adding tenths leaves.
        None => format!("{}", (value * 1e10).round() / 1e10),
    }
}

/// One step or more from `now`, inside the range.
pub fn step(now: Option<f64>, by: f64, min: f64, max: f64, wrap: bool) -> f64 {
    let Some(now) = now else { return 0f64.clamp(min.min(max), max.max(min)) };
    let to = now + by;
    if wrap && to > max && now >= max {
        min
    } else if wrap && to < min && now <= min {
        max
    } else {
        to.clamp(min.min(max), max.max(min))
    }
}

/// Calls `act` now, and again while it is held, until [`Held::release`].
#[derive(Clone, Default)]
pub struct Held(Rc<Cell<u64>>);
impl Held {
    pub fn press(&self, act: impl Fn() + 'static) {
        self.release();
        act();
        self.again(self.0.get(), Rc::new(act), DELAY);
    }
    pub fn release(&self) {
        self.0.set(self.0.get() + 1);
    }
    fn again(&self, turn: u64, act: Rc<dyn Fn()>, after: Duration) {
        let held = self.clone();
        clock::after(after, move || {
            // Let go, or the element is gone and nothing else holds it.
            if held.0.get() == turn && Rc::strong_count(&held.0) > 1 {
                act();
                held.again(turn, act.clone(), EVERY);
            }
        });
    }
}

/// No buttons inside the field to make room for.
const ALONE: Style = css! { flex: 1; min-width: 0; margin-right: 0px; padding-right: 30px; };
const ROOM: Style = css! { position: relative; };
/// Lucide `chevrons-up-down`: says that there are steps.
const BOTH: &str = "M7 15l5 5 5-5M7 9l5-5 5 5";
const MARKER: Style = css! { position: absolute; right: 8px; top: 50%; margin-top: -8px; };
const ASIDE: Style = css! {
    display: flex; flex-direction: column; align-items: center; position: absolute; right: -40px; top: 50%; margin-top: -34px;
    padding: 4px; z-index: 1; border: 1px solid $border; border-radius: 8px; background: $paper;
};

pub fn number_field(props: Props<NumberProps>, look: &'static NumberLook) -> Template {
    // What is typed and not yet read.
    let draft: Value<Option<String>> = Value::new(None);
    let shown = {
        let (props, draft) = (props.clone(), draft.clone());
        move || {
            draft.get().unwrap_or_else(|| props.bind().get().map(|v| format(v, props.decimals())).unwrap_or_default())
        }
    };
    let commit = {
        let (props, draft) = (props.clone(), draft.clone());
        move || {
            let Some(text) = draft.get() else { return };
            draft.set(None);
            if text.trim().is_empty() {
                props.bind().set(None);
            } else if let Some(value) = parse(&text) {
                let value = value.clamp(props.min().min(props.max()), props.max().max(props.min()));
                props.bind().set(Some(value));
            }
        }
    };
    let by = {
        let (props, commit) = (props.clone(), commit.clone());
        move |amount: f64| {
            if !props.disabled() {
                commit();
                let to = step(props.bind().get(), amount, props.min(), props.max(), props.wrap());
                props.bind().set(Some(to));
            }
        }
    };
    let keys = {
        let (props, by, commit, draft) = (props.clone(), by.clone(), commit.clone(), draft.clone());
        move |event: &Event| {
            let amount = match &*event.key.key {
                "ArrowUp" => props.step(),
                "ArrowDown" => -props.step(),
                "PageUp" => props.large_step(),
                "PageDown" => -props.large_step(),
                "Enter" => return commit(),
                "Escape" if draft.get().is_some() => {
                    event.prevent_default();
                    return draft.set(None);
                }
                _ => return,
            };
            event.prevent_default();
            by(amount);
        }
    };
    let held = Held::default();
    let button = {
        let (props, by, held) = (props.clone(), by.clone(), held.clone());
        move |name: &'static str, path: &'static str, sign: f64| {
            let (press, click) = (by.clone(), by.clone());
            let (props, held, up, out) = (props.clone(), held.clone(), held.clone(), held.clone());
            let amount = {
                let props = props.clone();
                move || sign * props.step()
            };
            let (at_press, at_click) = (amount.clone(), amount);
            let is_at_end = {
                let props = props.clone();
                move || {
                    let end = if sign > 0.0 { props.max() } else { props.min() };
                    !props.wrap() && props.bind().get().is_some_and(|v| v == end)
                }
            };
            // The field keeps the focus, and the keyboard has its own keys for this.
            template! {
                <button
                    label={format!("{name} {}", props.label())} focusable={false} style={look.button.clone()}
                    disabled={props.disabled() || is_at_end()}
                    on:pointerdown={|e| {
                        e.prevent_default();
                        let (press, amount) = (press.clone(), at_press());
                        held.press(move || press(amount));
                    }}
                    on:pointerup={|_| up.release()} on:pointerleave={|_| out.release()}
                    on:click={|e| {
                        // The pointer has stepped already.
                        if e.clicks == 0 {
                            click(at_click());
                        }
                    }}
                >
                    <icon path={path} stroke={1.6} style={look.icon.clone()} />
                </button>
            }
        }
    };
    let range = {
        let props = props.clone();
        move || {
            (props.min() > f64::MIN && props.max() < f64::MAX).then(|| Range {
                now: props.bind().get().unwrap_or(props.min()) as f32,
                min: props.min() as f32,
                max: props.max() as f32,
            })
        }
    };
    let message = {
        let props = props.clone();
        move || props.error().unwrap_or_else(|| props.hint().to_string())
    };
    let focused = Value::new(false);
    let (typed, left, submitted) = (draft.clone(), commit.clone(), commit.clone());
    let (entered, gone) = (focused.clone(), focused.clone());
    let pair = {
        let button = button.clone();
        move || {
            let down = button.clone()("Decrease", look.down, -1.0);
            let up = button.clone()("Increase", look.up, 1.0);
            let [first, second] = if look.up_first { [up, down] } else { [down, up] };
            Template::Fragment(vec![first, second])
        }
    };
    let compact = {
        let (focused, pair) = (focused.clone(), pair.clone());
        move || {
            let pair = pair.clone();
            template! {
                <icon path={BOTH} stroke={1.6} style={[look.icon.clone(), MARKER]} />
                {focused.get().then(|| {
                    let pair = pair.clone();
                    template! { <box style={ASIDE}>{pair()}</box> }
                })}
            }
        }
    };
    template! {
        <box style={[look.column.clone(), props.style()]}>
            <text decorative style={look.label.clone()}>{props.label()}</text>
            <box style={[look.row.clone(), if props.error().is_some() { look.row_error.clone() } else { Style::NONE }, ROOM]}>
                <input
                    label={props.label()} placeholder={props.placeholder()} disabled={props.disabled()} value={shown()}
                    inputmode={if props.min() < 0.0 { InputMode::Signed } else { InputMode::Decimal }}
                    range={range()}
                    style={[crate::parts::GROWS, look.input.clone(), if props.error().is_some() { look.input_error.clone() } else { Style::NONE },
                        if props.compact() { ALONE } else { Style::NONE }]}
                    on:input={|e| typed.set(Some(e.value()))} on:change={|_| submitted()} on:focus={|_| entered.set(true)}
                    on:blur={|_| {
                        gone.set(false);
                        left();
                    }}
                    on:keydown={|e| keys(e)}
                />
                {(look.has_buttons && props.buttons()).then(|| if props.compact() { compact() } else { pair() })}
            </box>
            {Some(message()).filter(|text| !text.is_empty()).map(|text| template! {
                <text
                    role={if props.error().is_some() { Role::Alert } else { Role::Text }}
                    style={[look.hint.clone(), if props.error().is_some() { look.hint_error.clone() } else { Style::NONE }]}
                >{text.clone()}</text>
            })}
        </box>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_read_as_people_write_it() {
        assert_eq!(parse("1 250,5"), Some(1250.5));
        assert_eq!(parse("-3*(4+1)"), Some(-15.0));
        assert_eq!(parse("2^3^2"), Some(512.0));
        assert_eq!(parse("10/4"), Some(2.5));
        assert_eq!(parse("1/0"), None);
        assert_eq!(parse("2+"), None);
        assert_eq!(parse("a"), None);
        assert_eq!(parse(&"(".repeat(100_000)), None);
        assert_eq!(parse(&"-".repeat(100_000)), None);
    }

    #[test]
    fn steps_stay_in_the_range_or_go_around() {
        assert_eq!(step(Some(9.5), 1.0, 0.0, 10.0, false), 10.0);
        assert_eq!(step(Some(10.0), 1.0, 0.0, 10.0, true), 0.0);
        assert_eq!(step(None, 1.0, 5.0, 10.0, false), 5.0);
        assert_eq!(format(0.1 + 0.2, None), "0.3");
        assert_eq!(format(2.0, Some(2)), "2.00");
    }
}
