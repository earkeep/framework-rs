//! Date pickers: a field with a calendar that opens from it.

use earkeep_framework::{prelude::*, style::Str};
use earkeep_framework_kit::calendar::{Date, Names};

use crate::theme::token;

#[derive(Props)]
pub struct DatePickerProps {
    pub label: Str,
    pub bind: Value<Option<Date>>,
    #[prop(default)]
    pub min: Option<Date>,
    #[prop(default)]
    pub max: Option<Date>,
    #[prop(default = Date::today())]
    pub today: Date,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// The compact date picker: the date in a button, and the graphical picker in a popover.
#[derive(Default)]
pub struct DatePicker;

fn shown(date: Option<Date>) -> String {
    date.map_or_else(|| "No date".to_owned(), |date| Names::default().full(date))
}

fn button(props: Props<DatePickerProps>, open: Value<bool>) -> Template {
    let name = {
        let props = props.clone();
        move || format!("{}, {}", props.label(), shown(props.bind().get()))
    };
    let text = {
        let props = props.clone();
        move || shown(props.bind().get())
    };
    template! {
        <button label={name()} disabled={props.disabled()} style={FIELD} on:click={|_| open.toggle()}>
            <text style={TEXT}>{text()}</text>
        </button>
    }
}
const FIELD: Style = css! {
    height: $control-height; padding: 0 10px; border-radius: 999px; background: $control; cursor: default; &:disabled { opacity: 0.4; }
};
const TEXT: Style = css! { font-family: $sans; font-size: $text-size; color: $ink; white-space: nowrap; };

fn graphical(props: Props<DatePickerProps>, open: Value<bool>, month: Value<Date>) -> Template {
    let close = open.clone();
    template! {
        <crate::Calendar
            label={props.label()} month={month.clone()} selected={props.bind()} today={props.today()}
            min={props.min()} max={props.max()} on_select={Callback::new(move |_| close.set(false))}
        />
    }
}

#[view]
impl View for DatePicker {
    type Props = DatePickerProps;
    fn render(&self, props: Props<DatePickerProps>) -> Template {
        let open = Value::new(false);
        let month = Value::new(props.bind().get().unwrap_or_else(|| props.today()));
        let trigger = {
            let (props, open) = (props.clone(), open.clone());
            Children::new(move || button(props.clone(), open.clone()))
        };
        let inside = {
            let (props, open, month) = (props.clone(), open.clone(), month.clone());
            Children::new(move || graphical(props.clone(), open.clone(), month.clone()))
        };
        template! {
            <box style={props.style()}>
                <crate::Popover label={props.label()} open={open.clone()} trigger={trigger.clone()}>
                    {inside.clone()}
                </crate::Popover>
            </box>
        }
    }
}
