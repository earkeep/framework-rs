//! Stories that are used once they are shown, on a phone with its keyboard and with larger text.

use std::panic::catch_unwind;

use earkeep_framework::{
    prelude::*,
    stories::phone,
    testing::{Ui, mount_story},
};

/// A list whose button comes late, and a sheet with a field.
#[derive(Default)]
struct Notes {
    is_loaded: Value<bool>,
    is_open: Value<bool>,
    text: Value<String>,
    taps: Value<u32>,
}
#[view]
impl View for Notes {
    fn connected(self: Rc<Self>, _: Rc<()>, life: Life) {
        life.after(Duration::from_secs(2), move || self.is_loaded.set(true));
    }
    fn render(self: Rc<Self>) -> Template {
        template! {
            <box style={PAGE}>
                <text style={css! { font-size: 20px; }}>"Notes"</text>
                {self.is_loaded.get().then(|| template! {
                    <button on:click={|_| { self.is_open.set(true); self.taps.update(|n| *n += 1) }}>"New note"</button>
                })}
                {self.is_open.get().then(|| template! {
                    <input label="Title" bind={self.text.clone()} on:submit={|_| self.is_open.set(false)} />
                })}
                <text>{format!("{} of {}", self.text.get(), self.taps.get())}</text>
                <text style={END}>"End"</text>
            </box>
        }
    }
}
const PAGE: Style = css! {
    display: flex; flex-direction: column; height: 100%;
    padding-bottom: env(keyboard-inset-height);
};
const END: Style = css! { margin-top: auto; };

fn notes() -> Story<Notes> {
    Story::plain(())
}
fn why(story: Story<Notes>) -> String {
    let panic = catch_unwind(std::panic::AssertUnwindSafe(|| drop(mount_story(story.into())))).unwrap_err();
    panic.downcast_ref::<String>().cloned().unwrap()
}

#[test]
fn steps_follow_each_other_and_wait_for_what_is_late() {
    let ui = mount_story(
        notes()
            .after(|page| page.tap(Role::Button, "New note"))
            .after(|page| page.tap(Role::TextBox, "Title"))
            .after(|page| page.type_text("Milk"))
            .into(),
    );
    assert!(ui.by_role(Role::TextBox, "Title").is_focused());
    assert_eq!(ui.by_role(Role::TextBox, "Title").value(), "Milk");
    assert!(ui.has_text("Milk of 1"), "the button was tapped once");
}

#[test]
fn a_field_can_have_the_focus_and_keys() {
    let ui = mount_story(
        notes()
            .after(|page| page.tap(Role::Button, "New note"))
            .after(|page| page.focus(Role::TextBox, "Title"))
            .after(|page| page.type_text("Tea"))
            .after(|page| page.press("Backspace"))
            .into(),
    );
    assert_eq!(ui.by_role(Role::TextBox, "Title").value(), "Te");
}

#[test]
fn a_step_that_never_works_says_why() {
    let text = why(notes().after(|page| page.tap(Role::Button, "New note")).after(|page| page.tap_text("Bread")));
    assert!(text.starts_with("step 2 ") && text.contains("there is no text \"Bread\""), "{text}");
    assert!(text.contains("New note"), "what is there: {text}");
    assert!(why(notes().after(|page| page.type_text("x"))).contains("nothing has the focus"));
}

#[test]
fn the_keyboard_is_over_the_page_of_its_story_or_below_it() {
    let end = |ui: &Ui| ui.by_text("End").semantics().bounds.bottom();
    let (width, height) = phone::SCREEN;
    let above = height - phone::IOS.keyboard;
    let ui = mount_story(notes().with_keyboard().under_keyboard().into());
    assert_eq!(ui.tree().size(), phone::SCREEN);
    assert_eq!(earkeep_framework::shell::keyboard_height(), phone::IOS.keyboard);
    assert_eq!(end(&ui), above, "the page leaves it room");
    drop(ui);
    let ui = mount_story(notes().with_keyboard().into());
    assert_eq!(ui.tree().size(), (width, above), "the page is lower");
    assert_eq!(earkeep_framework::shell::keyboard_height(), phone::IOS.keyboard);
    assert_eq!(end(&ui), above, "and has nothing to leave room for");
    drop(ui);
    let ui = mount_story(notes().into());
    assert_eq!(ui.tree().size(), (480.0, 640.0));
    assert_eq!(earkeep_framework::shell::keyboard_height(), 0.0);
}

#[test]
fn it_is_a_whole_window_in_whichever_order() {
    let of = |story: Story<Notes>| earkeep_framework::stories::AnyStory::from(story).window.unwrap();
    let window = of(notes().with_keyboard().titlebar_height(46.0));
    assert_eq!(window, of(notes().titlebar_height(46.0).without_titlebar().with_keyboard()));
    assert!(window.has_keyboard && window.titlebar_height == Some(46.0));
}

#[test]
fn text_is_larger() {
    let height = |story: Story<Notes>| mount_story(story.into()).by_text("Notes").semantics().bounds.h;
    let usual = height(notes());
    assert!((height(notes().text_scale(2.0)) - 2.0 * usual).abs() < 1.5);
}
