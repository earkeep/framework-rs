//! Fields.

use earkeep_framework::{prelude::*, style::Str};
use earkeep_framework_kit::{TextFieldProps, calendar::Date, parts};

use crate::{
    Calendar, Popover,
    looks::{LABEL, TEXT, TEXT_FIELD},
    macros::component,
    theme::token,
};

component! {
    /// Input, Textarea (`multiline`) and InputGroup (`leading`, `trailing`, `prefix`, `suffix`), with their Field.
    TextField(TextFieldProps) => |props| parts::compact_text_field(props, &TEXT_FIELD);
}

#[derive(Props)]
pub struct InputOtpProps {
    pub label: Str,
    pub bind: Value<String>,
    #[prop(default = 6)]
    pub length: usize,
    /// A dash after every so many, or none.
    #[prop(default = 3)]
    pub group: usize,
    #[prop(default)]
    pub disabled: bool,
    /// All of it has been typed.
    #[prop(default)]
    pub on_complete: Callback<String>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// What of a text can be part of a code of that length.
fn code(text: &str, length: usize) -> String {
    text.chars().filter(|c| c.is_ascii_alphanumeric()).take(length).collect()
}

/// InputOTP: a code from a message, one box for each letter. It is one field, so that pasting works.
#[derive(Default)]
pub struct InputOtp;
#[view]
impl View for InputOtp {
    type Props = InputOtpProps;
    fn render(&self, props: Props<InputOtpProps>) -> Template {
        let has_focus = Value::new(false);
        let typed = {
            let props = props.clone();
            move |text: String| {
                let code = code(&text, props.length());
                props.bind().set(code.clone());
                if code.len() == props.length() {
                    props.on_complete().call(code);
                }
            }
        };
        template! {
            <box style={[OTP, props.style()]}>
                <text decorative style={LABEL}>{props.label()}</text>
                <box style={[SLOTS, if props.disabled() { OFF } else { Style::NONE }]}>
                    {repeat(0..props.length(), |i| *i, |i| {
                        let group = props.group();
                        let is_first = i == 0 || (group > 0 && i % group == 0);
                        let is_last = i + 1 == props.length() || (group > 0 && (i + 1) % group == 0);
                        let is_next = {
                            let (props, has_focus) = (props.clone(), has_focus.clone());
                            move || has_focus.get() && props.bind().with(|t| t.len().min(props.length() - 1)) == i
                        };
                        template! {
                            {(is_first && i > 0).then(|| template! { <box style={DASH} /> })}
                            <box style={[
                                SLOT, if is_first { FIRST } else { Style::NONE }, if is_last { LAST } else { Style::NONE },
                                if is_next() { NEXT } else { Style::NONE },
                            ]}>
                                <text decorative style={TEXT}>{props.bind().with(|t| t.chars().nth(i).map(String::from).unwrap_or_default())}</text>
                            </box>
                        }
                    })}
                    <input
                        label={props.label()} bind={props.bind()} disabled={props.disabled()} style={OVER}
                        autocapitalize={Capitals::None} autocorrect={false}
                        on:input={|e| typed(e.value())} on:focus={|_| has_focus.set(true)} on:blur={|_| has_focus.set(false)}
                    />
                </box>
            </box>
        }
    }
}
const OTP: Style = css! { display: flex; flex-direction: column; align-items: flex-start; gap: 8px; };
const SLOTS: Style = css! { display: flex; align-items: center; position: relative; };
const OFF: Style = css! { opacity: 0.5; };
const SLOT: Style = css! {
    display: flex; align-items: center; justify-content: center; width: 36px; height: 36px; border: 1px solid $input; border-left-width: 0px;
    background: $field; box-shadow: 0 1px 2px $shadow-low;
};
const FIRST: Style =
    css! { border-left-width: 1px; border-top-left-radius: $radius; border-bottom-left-radius: $radius; };
const LAST: Style = css! { border-top-right-radius: $radius; border-bottom-right-radius: $radius; };
const NEXT: Style = css! { outline: 3px solid $focus-ring; outline-offset: 0px; z-index: 1; };
const DASH: Style = css! { width: 10px; height: 2px; margin: 0 11px; border-radius: 1px; background: $ink; };
/// Over the boxes and not seen, so that they are one field to the keyboard and to screen readers.
const OVER: Style = css! {
    position: absolute; inset: 0; border: 0px solid transparent; background: transparent; color: transparent; caret-color: transparent; opacity: 0; z-index: 2;
    &:focus { outline: 0px solid transparent; }
};

#[derive(Props)]
pub struct DatePickerProps {
    pub label: Str,
    /// `None` until one is chosen.
    pub bind: Value<Option<Date>>,
    #[prop(default)]
    pub open: Value<bool>,
    #[prop(default = Date::today())]
    pub today: Date,
    #[prop(default = "Pick a date".into())]
    pub placeholder: Str,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// DatePicker: a button that shows the day and opens a calendar.
#[derive(Default)]
pub struct DatePicker;
#[view]
impl View for DatePicker {
    type Props = DatePickerProps;
    fn render(&self, props: Props<DatePickerProps>) -> Template {
        let month = Value::new(earkeep_framework::reactive::untracked(|| props.bind().get()).unwrap_or(props.today()));
        let shown = {
            let props = props.clone();
            move || props.bind().get().map(|d| format!("{:04}-{:02}-{:02}", d.year, d.month, d.day))
        };
        let trigger = Children::new({
            let props = props.clone();
            move || {
                let (told, has) = (shown.clone(), shown.clone());
                let shown = shown.clone();
                template! {
                    <button
                        label={format!("{}, {}", props.label(), told().unwrap_or_else(|| props.placeholder().to_string()))}
                        disabled={props.disabled()} style={PICK} on:click={|_| props.open().set(true)}
                    >
                        <icon path={CALENDAR_ICON} stroke={2.0} style={PICK_ICON} />
                        <text style={[TEXT, if has().is_none() { FAINT } else { Style::NONE }]}>
                            {shown().unwrap_or_else(|| props.placeholder().to_string())}
                        </text>
                    </button>
                }
            }
        });
        let open = props.open();
        template! {
            <box style={[OTP, props.style()]}>
                <text decorative style={LABEL}>{props.label()}</text>
                <Popover label={props.label()} open={props.open()} trigger={trigger.clone()} style={AROUND}>
                    <Calendar
                        label={props.label()} month={month.clone()} selected={props.bind()} today={props.today()} style={BARE} autofocus
                        on:select={|_| open.set(false)}
                    />
                </Popover>
            </box>
        }
    }
}
/// Lucide `calendar`
const CALENDAR_ICON: &str =
    "M8 2v4M16 2v4M5 4h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2M3 10h18";
const PICK: Style = css! {
    justify-content: flex-start; gap: 8px; min-width: 212px; height: $control-height; padding: 0 12px; border: 1px solid $input;
    border-radius: $radius; background: $field; box-shadow: 0 1px 2px $shadow-low; cursor: default; &:hover { background: $field-hover; }
    &:disabled { opacity: 0.5; } &:focus-visible { border-color: $ring; outline: 3px solid $focus-ring; outline-offset: 0px; }
};
const PICK_ICON: Style = css! { width: 16px; height: 16px; color: $text-2; };
const FAINT: Style = css! { color: $text-2; };
const AROUND: Style = css! { width: 250px; padding: 0; };
const BARE: Style = css! { border: 0px solid $border; background: transparent; };

#[cfg(test)]
mod tests {
    use super::code;

    #[test]
    fn a_code_is_taken_out_of_what_was_pasted() {
        assert_eq!(code("123-456", 6), "123456");
        assert_eq!(code(" 12 34 56 78", 6), "123456");
        assert_eq!(code("", 6), "");
    }
}
