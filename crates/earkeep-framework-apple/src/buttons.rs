//! Buttons, with the control sizes and border shapes of macOS.

use earkeep_framework::prelude::*;
use earkeep_framework_kit::{ButtonProps, ControlSize, Corners, IconButtonProps, Kind};

use crate::{looks, size};

/// What `size` and `corners` add to a button. `None` is the regular size, as is `Medium`.
fn shaped(size: Option<ControlSize>, corners: Option<Corners>) -> Style {
    let size = match size {
        Some(ControlSize::ExtraSmall) => size::MINI,
        Some(ControlSize::Small) => size::SMALL,
        Some(ControlSize::Large) => size::LARGE,
        Some(ControlSize::ExtraLarge) => size::EXTRA_LARGE,
        Some(ControlSize::Medium) | None => Style::NONE,
    };
    size.then(&match corners {
        Some(Corners::Round) => css! { border-radius: 999px; },
        Some(Corners::Square) => css! { border-radius: $radius; },
        None => Style::NONE,
    })
}

fn symbol(icon: Picture, style: Style) -> Template {
    template! { <icon src={icon.clone()} style={style.clone()} /> }
}

/// A button: `<Button kind={Kind::Primary} on:click={vm.save}>"Save"</Button>`. See [`size`] for how large.
#[derive(Default)]
pub struct Button;

#[view]
impl View for Button {
    type Props = ButtonProps;
    fn render(&self, props: Props<ButtonProps>) -> Template {
        let look = &looks::BUTTON;
        let kind = {
            let props = props.clone();
            move || &look.kinds[Kind::ALL.iter().position(|k| *k == props.kind()).unwrap_or(1)]
        };
        let (surface, tint) = (kind.clone(), kind);
        template! {
            <button
                style={[look.base.clone(), surface().base.clone(), shaped(props.size(), props.corners()), props.style()]}
                label={props.label()} disabled={props.disabled()} shortcut={props.shortcut()}
                on:click={|_| props.on_click().call(())}
            >
                {props.icon().map(|icon| symbol(icon, tint().icon.clone()))}
                {props.children()}
            </button>
        }
    }
}

/// A button with only a symbol.
#[derive(Default)]
pub struct IconButton;

#[view]
impl View for IconButton {
    type Props = IconButtonProps;
    fn render(&self, props: Props<IconButtonProps>) -> Template {
        let look = &looks::ICON_BUTTON;
        let (on, tinted) = (props.clone(), props.clone());
        template! {
            <button
                style={[
                    look.base.clone(), if on.chosen() { look.on.clone() } else { Style::NONE },
                    shaped(props.size(), props.corners()), props.style(),
                ]}
                label={props.label()} disabled={props.disabled()} shortcut={props.shortcut()}
                on:click={|_| props.on_click().call(())}
            >
                <icon src={props.icon()} style={[look.icon.clone(), if tinted.chosen() { look.icon_on.clone() } else { Style::NONE }]} />
            </button>
        }
    }
}
