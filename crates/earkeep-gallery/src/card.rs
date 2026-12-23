use earkeep_framework::{prelude::*, view::fragment};

use crate::vm::{Card, GalleryViewModel};

/// The open comment, beside what it is about.
#[derive(Props)]
pub struct CommentCardProps {
    pub x: f32,
    pub y: f32,
    /// The story it is in.
    pub surface: ElementRef,
}

#[derive(Default)]
pub struct CommentCard {
    card: ElementRef,
}

const WIDTH: f32 = 300.0;

#[component]
impl View for CommentCard {
    type Vm = dyn GalleryViewModel;

    fn connected(self: Rc<Self>, vm: Rc<Self::Vm>, life: Life) {
        let all = life.clone();
        life.effect(move || {
            vm.card();
            let card = self.card.clone();
            all.after(Duration::ZERO, move || card.scroll_into_view());
        });
    }

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>, props: Props<CommentCardProps>) -> Template {
        view! {
            <box style={[CARD, place(props.x(), props.y(), &props.surface())]} role="dialog" label="Comment" ref={self.card}>
                {vm.card().map(|card| if card.editing { editor(&card, &vm) } else { reader(&card, &vm) })}
                {vm.error().map(|e| view! { <text style={ERROR} role="alert">{e.clone()}</text> })}
            </box>
        }
    }
}

/// Below and right of the pin, but in the window.
fn place(x: f32, y: f32, surface: &ElementRef) -> Style {
    let (left, window) = (surface.bounds().map_or(0.0, |r| r.x), surface.window().map_or(f32::MAX, |w| w.0));
    let x = (x + 14.0).min(window - left - WIDTH - 24.0);
    css! { left: {x}px; top: {y + 14.0}px; width: {WIDTH}px; }
}

fn head(card: &Card) -> Template {
    let name = card.comment.target.name();
    let name = card.number.map_or_else(|| name.clone(), |n| format!("#{n} · {name}"));
    let source = card.comment.target.source.clone();
    view! {
        <text style={NAME}>{name.clone()}</text>
        {source.clone().map(|s| view! { <text style={SOURCE}>{s.clone()}</text> })}
    }
}

fn reader(card: &Card, vm: &Rc<dyn GalleryViewModel>) -> Template {
    let (vm, comment) = (vm.clone(), card.comment.clone());
    let change = comment.proposed_text.clone().map(|new| (comment.target.text.clone().unwrap_or_default(), new));
    let head = head(card);
    let rest = view! {
        {(!comment.comment.is_empty()).then(|| view! { <text style={SAID}>{comment.comment.clone()}</text> })}
        {change.clone().map(|(old, new)| view! {
            <text style={SAID}><span style={OLD}>{old.clone()}</span>" "<span style={NEW}>{new.clone()}</span></text>
        })}
        <box style={ACTIONS}>
            <button style={BUTTON} on:click={vm.delete}>"Delete"</button>
            <button style={BUTTON} on:click={vm.edit}>"Edit"</button>
            <button style={BUTTON} on:click={|_| vm.escape()}>"Close"</button>
        </box>
    };
    fragment([head, rest])
}

fn editor(card: &Card, vm: &Rc<dyn GalleryViewModel>) -> Template {
    let (vm, is_new, copy) = (vm.clone(), card.number.is_none(), card.comment.target.copy);
    let keys = {
        let vm = vm.clone();
        move |e: &Event| match &*e.key.key {
            "Enter" if e.modifiers.cmd() => {
                e.prevent_default();
                vm.save();
            }
            // Only the card's: the gallery would also leave comment mode.
            "Escape" => {
                e.stop();
                e.prevent_default();
                vm.cancel();
            }
            _ => {}
        }
    };
    let head = head(card);
    let rest = view! {
        <box style={FIELDS} on:keydown$capture={|e| keys(e)}>
            <textarea style={FIELD} label="Comment" placeholder="What should change here?" bind={vm.text()} autofocus />
            {copy.then(|| view! {
                <text style={HINT}>"Text: edit it to propose another one"</text>
                <textarea style={COPY} label="Proposed text" bind={vm.copy()} />
            })}
            <box style={ACTIONS}>
                <button style={BUTTON} on:click={vm.cancel}>"Cancel"</button>
                <button style={[BUTTON, SAVE]} on:click={vm.save}>{if is_new { "Comment" } else { "Save" }}</button>
            </box>
        </box>
    };
    fragment([head, rest])
}

const CARD: Style = css! {
    position: absolute; display: flex; flex-direction: column; gap: 8px; padding: 12px; z-index: 2;
    background: $card; border: 1px solid $border; border-radius: 10px; box-shadow: 0 8px 28px $shadow;
};
const FIELDS: Style = css! { display: flex; flex-direction: column; gap: 8px; };
const NAME: Style = css! { font-size: 12px; font-weight: 600; };
const SOURCE: Style = css! { font-size: 11px; font-family: $mono; color: $text-2; };
const SAID: Style = css! { white-space: pre-wrap; };
const OLD: Style = css! { color: $danger; text-decoration: line-through; };
const NEW: Style = css! { color: $accent-strong; text-decoration: underline; };
const HINT: Style = css! { font-size: 11px; color: $text-2; };
const FIELD: Style = css! { width: 100%; height: 76px; };
const COPY: Style = css! { width: 100%; height: 48px; };
const ACTIONS: Style = css! { display: flex; gap: 8px; justify-content: flex-end; };
pub const BUTTON: Style = css! {
    display: flex; gap: 7px; align-items: center; padding: 5px 11px; border: 1px solid $border; border-radius: 7px;
    background: $card; font-size: 13px;
    &:hover { background: $soft; }
};
const SAVE: Style = css! {
    background: $accent; border-color: $accent; color: $on-accent; &:hover { background: $accent-strong; }
};
const ERROR: Style = css! { color: $danger; font-size: 12px; };
