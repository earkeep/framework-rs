use std::{
    cell::RefCell,
    panic::{AssertUnwindSafe, catch_unwind},
};

use earkeep_framework::{
    container::Store,
    prelude::*,
    tree::Tree,
    view::{Root, dynamic},
};

use crate::vm::{GalleryViewModel, StoryRef};

#[derive(Props)]
pub struct StoryFrameProps {
    pub story: StoryRef,
}

/// One story, in a window within the window: its size, theme, focus and dialogs are its own.
#[derive(Default)]
pub struct StoryFrame {
    tree: Tree,
    shown: RefCell<Option<Root>>,
    size: Value<(f32, f32)>,
    failed: Value<Option<String>>,
}

impl StoryFrame {
    /// A story that panics is shown as such, and the others stay.
    fn show(&self, story: StoryRef) {
        let made = catch_unwind(AssertUnwindSafe(|| {
            let story = (story.0.make)();
            let store = Store::root("story", |_| ());
            (Root::new(&self.tree, &store, story.template), story.size)
        }));
        match made {
            Ok((root, size)) => {
                self.size.set(size.unwrap_or((420.0, 300.0)));
                *self.shown.borrow_mut() = Some(root);
            }
            Err(panic) => {
                let text = panic.downcast_ref::<String>().cloned();
                let text = text.or_else(|| panic.downcast_ref::<&str>().map(|s| (*s).to_owned()));
                self.failed.set(Some(text.unwrap_or_else(|| "The story panicked.".into())));
            }
        }
    }
}

#[component]
impl View for StoryFrame {
    type Vm = dyn GalleryViewModel;

    fn connected(self: Rc<Self>, vm: Rc<Self::Vm>, life: Life) {
        let tree = self.tree.clone();
        life.effect(move || tree.set_theme(vm.theme()));
    }

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>, props: Props<StoryFrameProps>) -> Template {
        let story = props.story();
        earkeep_framework::reactive::untracked(|| self.show(story));
        let entry = story.0;
        view! {
            <box style={CARD} role="group" label={entry.label}>
                <box style={HEAD}>
                    <text style={LABEL}>{entry.label}</text>
                    {entry.variant_of.map(|of| view! { <text style={NOTE}>"instead of " {of.replace('_', " ")}</text> })}
                    <text style={PLACE}>{entry.file} ":" {entry.line}</text>
                </box>
                {match self.failed.get() {
                    Some(text) => view! { <text style={FAILED}>{text}</text> },
                    None => dynamic(move || {
                        let (width, height) = self.size.get();
                        let width = if vm.narrow().get() { width.min(320.0) } else { width };
                        let size = css! { width: {width}px; height: {height}px; max-width: 100%; };
                        view! { <embed style={[SURFACE, size]} label={entry.label} tree={self.tree.clone()} /> }
                    }),
                }}
            </box>
        }
    }
}

const CARD: Style = css! { display: flex; flex-direction: column; gap: 8px; max-width: 100%; };
const HEAD: Style = css! { display: flex; gap: 10px; align-items: baseline; };
const LABEL: Style = css! { font-weight: 600; };
const NOTE: Style = css! { color: $text-2; font-size: 12px; };
const PLACE: Style = css! {
    flex: 1; min-width: 0; text-align: end; color: $text-3; font-size: 11px; font-family: $mono;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
};
const SURFACE: Style = css! {
    border: 1px solid $border; border-radius: 10px; overflow: hidden; box-shadow: 0 2px 8px $shadow;
    &:focus-visible { outline: none; border-color: $accent; }
};
const FAILED: Style = css! {
    padding: 16px; border: 1px solid $danger; border-radius: 10px; color: $danger; font-family: $mono; font-size: 12px;
};
