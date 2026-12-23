//! The switch of macOS 26: a capsule of a knob that turns into glass while it is held.

use earkeep_framework::prelude::*;
use earkeep_framework_kit::ToggleProps;

use crate::looks;

pub struct GlassSwitchLook {
    pub track: Style,
    pub track_on: Style,
    pub thumb: Style,
    pub thumb_on: Style,
    pub thumb_held: Style,
    pub thumb_held_on: Style,
}

fn switch(props: Props<ToggleProps>, look: &'static GlassSwitchLook) -> Template {
    let is_held = Value::new(false);
    let flip = {
        let props = props.clone();
        move || {
            let bind = props.bind();
            bind.update(|on| *on = !*on);
            props.on_change().call(bind.get());
        }
    };
    let thumb = {
        let (props, is_held) = (props.clone(), is_held.clone());
        move || {
            let (on, held) = (props.bind().get(), is_held.get());
            match (on, held) {
                (false, false) => Style::NONE,
                (true, false) => look.thumb_on.clone(),
                (false, true) => look.thumb_held.clone(),
                (true, true) => look.thumb_held_on.clone(),
            }
        }
    };
    let (down, up, out) = (is_held.clone(), is_held.clone(), is_held);
    view! {
        <button
            role="switch" label={props.label()} checked={props.bind().get()} disabled={props.disabled()}
            style={[look.track.clone(), if props.bind().get() { look.track_on.clone() } else { Style::NONE }, props.style()]}
            on:click={|_| flip()} on:pointerdown={|_| down.set(true)} on:pointerup={|_| up.set(false)}
            on:pointerleave={|_| out.set(false)}
        >
            <box style={[look.thumb.clone(), thumb()]} />
        </button>
    }
}

/// On or off, at once.
#[derive(Default)]
pub struct Switch;

#[component]
impl View for Switch {
    type Props = ToggleProps;
    fn render(&self, props: Props<ToggleProps>) -> Template {
        switch(props, &looks::SWITCH)
    }
}

/// The small switch for a row of a grouped form.
#[derive(Default)]
pub struct MiniSwitch;

#[component]
impl View for MiniSwitch {
    type Props = ToggleProps;
    fn render(&self, props: Props<ToggleProps>) -> Template {
        switch(props, &looks::MINI_SWITCH)
    }
}
