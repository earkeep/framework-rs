use earkeep_framework::{prelude::*, view::fragment};

use crate::{
    stage::StageViewModel,
    theme::token,
    vm::{Card, GalleryViewModel},
};

/// The open comment, beside what it is about.
#[derive(Default)]
pub struct CommentCard {
    card: ElementRef,
}

#[view]
impl View for CommentCard {
    type Vm = dyn StageViewModel;

    fn connected(self: Rc<Self>, stage: Rc<Self::Vm>, life: Life) {
        let all = life.clone();
        life.effect(move || {
            stage.gallery().card();
            let (card, stage) = (self.card.clone(), stage.clone());
            all.after(Duration::ZERO, move || {
                if let Some(place) = card.bounds() {
                    stage.reveal(place);
                }
            });
        });
    }

    fn render(self: Rc<Self>, stage: Rc<Self::Vm>) -> Template {
        let vm = stage.gallery();
        template! {
            <box style={CARD} role="dialog" label="Comment" ref={self.card} on:pointerdown={|e| e.stop()}>
                {vm.card().map(|card| if card.editing { editor(&card, &vm) } else { reader(&card, &vm) })}
                {vm.error().map(|e| template! { <text style={ERROR} role="alert">{e.clone()}</text> })}
            </box>
        }
    }
}

fn head(card: &Card) -> Template {
    let name = card.comment.target.name();
    let name = card.number.map_or_else(|| name.clone(), |n| format!("#{n} · {name}"));
    let source = card.comment.target.source.clone();
    template! {
        <text style={NAME}>{name.clone()}</text>
        {source.clone().map(|s| template! { <text style={SOURCE}>{s.clone()}</text> })}
    }
}

fn reader(card: &Card, vm: &Rc<dyn GalleryViewModel>) -> Template {
    let (vm, comment) = (vm.clone(), card.comment.clone());
    let change = comment.proposed_text.clone().map(|new| (comment.target.text.clone().unwrap_or_default(), new));
    let head = head(card);
    let rest = template! {
        {(!comment.comment.is_empty()).then(|| template! { <text style={SAID}>{comment.comment.clone()}</text> })}
        {change.clone().map(|(old, new)| template! {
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
    let rest = template! {
        <box style={FIELDS} on:keydown$capture={|e| keys(e)}>
            <textarea style={FIELD} label="Comment" placeholder="What should change here?" bind={vm.text()} autofocus />
            {copy.then(|| template! {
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
    position: absolute; left: 24px; top: -24px; width: 320px; display: flex; flex-direction: column; gap: 8px; padding: 16px;
    background: $paper; border: 1px solid $border; border-radius: 12px; box-shadow: 0 8px 28px $shadow; cursor: default;
};
const FIELDS: Style = css! { display: flex; flex-direction: column; gap: 8px; };
const NAME: Style = css! { font-size: 12px; font-family: $mono; color: $text-3; };
const SOURCE: Style = css! { font-size: 11px; font-family: $mono; color: $text-3; };
const SAID: Style = css! { font-size: 13px; white-space: pre-wrap; };
const OLD: Style = css! { color: $text-3; text-decoration: line-through; };
const NEW: Style = css! { background: $success-soft; };
const HINT: Style = css! { font-size: 12px; font-weight: 600; color: $text-2; };
const FIELD: Style =
    css! { width: 100%; height: 76px; padding: 8px; font-size: 13px; background: $bg; border-color: $border-input; };
const COPY: Style =
    css! { width: 100%; height: 48px; padding: 8px; font-size: 13px; background: $bg; border-color: $border-input; };
const ACTIONS: Style = css! { display: flex; gap: 8px; justify-content: flex-end; };
const BUTTON: Style = css! {
    padding: 4px 8px; border: 1px solid $border; border-radius: 8px; font-size: 13px; font-weight: 400; color: $text-2;
    &:hover { background: $soft; color: $ink; }
};
const SAVE: Style = css! {
    background: $accent; border-color: $accent; color: $on-accent;
    &:hover { background: $accent-strong; color: $on-accent; }
};
const ERROR: Style = css! { color: $danger; font-size: 12px; };
