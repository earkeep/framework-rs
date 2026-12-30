//! The gallery's phones with their keyboard open, over a page and below it.

use earkeep_framework::{prelude::*, stories::phone, testing::mount};
use earkeep_framework_gallery::{
    Gallery, Themes,
    comments::{CommentStore, InMemory},
    light,
    memory::{Forgetful, Memory},
    reload::Reload,
};

container! { Outside { provides: [Themes, InMemory => dyn CommentStore, Forgetful => dyn Memory, Reload] } }

fn settle(ui: &Ui) {
    ui.advance(Duration::from_millis(500));
}

/// A window that the keyboard makes lower, with a bar at its end.
#[derive(Default)]
struct Lower;
#[view]
impl View for Lower {
    fn render(self: Rc<Self>) -> Template {
        template! {
            <box style={css! { display: flex; flex-direction: column; height: 100%; padding: 70px 16px 0; background: #ffe0b0; }}>
                <text>"A window that gets lower"</text>
                <box style={css! { margin-top: auto; height: 40px; background: #123456; }} />
            </box>
        }
    }
}
#[story]
fn lower_window() -> Story<Lower> {
    Story::plain(()).size(393.0, 852.0).with_keyboard()
}

#[story]
fn over_the_page() -> Story<Lower> {
    lower_window().under_keyboard()
}

/// As the shell does it, unless the story says that its window is under the keyboard.
#[test]
fn a_page_ends_above_the_keyboard() {
    let ui = mount::<Gallery, Outside>(());
    ui.set_theme(light());
    ui.resize(1500.0, 1000.0);
    settle(&ui);
    ui.by_role(Role::Button, "keyboard").click();
    settle(&ui);
    ui.by_role(Role::Button, "Phone").click();
    settle(&ui);
    let height = |story: &str| {
        ui.press("/");
        ui.by_role(Role::TextBox, "Search stories").type_text(story);
        ui.press("Enter");
        settle(&ui);
        ui.press("0");
        settle(&ui);
        ui.by_role(Role::Group, story).semantics().bounds.h
    };
    for (name, keyboard) in [("Phone with iOS", phone::IOS.keyboard), ("Phone with Android", phone::ANDROID.keyboard)] {
        ui.by_role(Role::Button, name).click();
        settle(&ui);
        let (whole, lower) = (height("Over the page"), height("Lower window"));
        if let Some(folder) = std::env::var_os("SCREENSHOTS") {
            let file = format!("lower-{}.png", name.rsplit(' ').next().unwrap());
            std::fs::write(std::path::Path::new(&folder).join(file), ui.screenshot().to_png()).unwrap();
        }
        assert!((whole - lower - keyboard).abs() < 3.0, "{name}: {whole} {lower}");
    }
    ui.by_role(Role::Button, "None: only the app").click();
    assert!((height("Over the page") - height("Lower window")).abs() < 1.0, "there is no keyboard");
}
