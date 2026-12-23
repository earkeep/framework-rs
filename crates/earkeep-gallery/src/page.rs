use earkeep_framework::prelude::*;

use crate::{GalleryContainer, card::BUTTON, frame::StoryFrame, vm::GalleryViewModel};

#[derive(Default)]
pub struct Gallery;

#[component(container = GalleryContainer)]
impl View for Gallery {
    type Vm = dyn GalleryViewModel;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        view! {
            <box style={PAGE} on:keydown$window={|e| {
                let m = e.modifiers;
                let plain = !(m.ctrl || m.alt || m.meta || e.is_typing());
                let did = match &*e.key.key {
                    "c" if plain => { vm.toggle_commenting(); true }
                    "Escape" => vm.escape(),
                    _ => false,
                };
                if did {
                    e.prevent_default();
                }
            }}>
                <box style={SIDE} role="navigation" label="Stories">
                    <input label="Search" placeholder="Search" bind={vm.search()} shortcut="cmd+k" />
                    <box style={GROUPS} role="list" label="Groups">
                        {repeat(vm.groups(), |g| g.index, |g| view! {
                            <button
                                style={[GROUP, if g.chosen { CHOSEN } else { Style::NONE }]}
                                on:click={|_| vm.choose(g.index)}
                            >
                                <text style={GROUP_TITLE}>{g.title}</text>
                                {(g.comments > 0).then(|| view! {
                                    <text style={OPEN}>{g.comments}</text>
                                })}
                                <text style={COUNT}>{g.count}</text>
                            </button>
                        })}
                    </box>
                </box>
                <box style={MAIN} role="main" label={vm.title()}>
                    <box style={BAR}>
                        <text role="heading" style={TITLE}>{vm.title()}</text>
                        <box style={OPTION}>
                            <checkbox label="Dark" bind={vm.dark()} />
                            <text>"Dark"</text>
                        </box>
                        <box style={OPTION}>
                            <checkbox label="Narrow" bind={vm.narrow()} />
                            <text>"Narrow"</text>
                        </box>
                        <button
                            style={[BUTTON, if vm.commenting() { ON } else { Style::NONE }]}
                            checked={vm.commenting()}
                            on:click={vm.toggle_commenting}
                        >
                            "Comment (C)"
                            {(vm.count() > 0).then(|| view! { <text style={OPEN}>{vm.count()}</text> })}
                        </button>
                    </box>
                    <box style={FRAMES}>
                        {repeat(vm.stories(), |s| (s.0.module, s.0.name), |s| view! { <StoryFrame story={s} /> })}
                    </box>
                </box>
            </box>
        }
    }
}

const PAGE: Style = css! { display: grid; grid-template-columns: 240px minmax(0, 1fr); height: 100%; };
const SIDE: Style = css! {
    display: flex; flex-direction: column; gap: 12px; padding: 14px; min-height: 0;
    background: $soft; border-right: 1px solid $border;
};
const GROUPS: Style =
    css! { display: flex; flex-direction: column; gap: 2px; flex: 1; min-height: 0; overflow-y: auto; };
const GROUP: Style = css! {
    justify-content: space-between; padding: 7px 10px; border-radius: 7px; font-weight: 400; flex-shrink: 0;
    &:hover { background: $border; }
};
const CHOSEN: Style = css! { background: $accent-soft; font-weight: 600; &:hover { background: $accent-soft; } };
const GROUP_TITLE: Style = css! { min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; };
const COUNT: Style = css! { color: $text-2; font-size: 12px; };
const MAIN: Style = css! { display: flex; flex-direction: column; min-width: 0; min-height: 0; };
const BAR: Style = css! {
    display: flex; gap: 18px; align-items: center; padding: 14px 20px; border-bottom: 1px solid $border;
};
const OPEN: Style = css! {
    padding: 0 6px; border-radius: 9px; background: $accent; color: $on-accent; font-size: 11px; line-height: 18px;
};
const ON: Style = css! { background: $accent-soft; border-color: $accent; &:hover { background: $accent-soft; } };
const TITLE: Style = css! { flex: 1; font-size: 18px; font-weight: 600; };
const OPTION: Style = css! { display: flex; gap: 7px; align-items: center; };
const FRAMES: Style = css! {
    display: flex; flex-wrap: wrap; align-content: flex-start; gap: 24px; padding: 20px; flex: 1; min-height: 0;
    overflow-y: auto;
};
