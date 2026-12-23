//! The gallery, showing the app's stories.

use earkeep_framework::{prelude::*, testing::mount};
use earkeep_gallery::{Gallery, Themes};
// Links the app, and so its stories.
use todos as _;

container! { Outside { provides: [Themes] } }

#[test]
fn shows_every_group() {
    let ui = mount::<Gallery, Outside>(());
    ui.resize(1180.0, 800.0);
    for title in ["App", "Components/Edit dialog", "Components/Sidebar", "Components/Todo", "Components/Todo list"] {
        let row = ui
            .all_by_role(Role::Button)
            .into_iter()
            .find(|b| b.name().rsplit_once(' ').is_some_and(|(t, _)| t == title));
        row.unwrap_or_else(|| panic!("no {title}:\n{}", ui.semantics().to_text())).click();
        ui.advance(Duration::from_secs(1));
        assert!(ui.has_role(Role::Heading, title));
        assert!(!ui.has_text("panicked"));
        if let Some(folder) = std::env::var_os("SCREENSHOTS") {
            let file = format!("gallery-{}.png", title.replace(['/', ' '], "-").to_lowercase());
            std::fs::write(std::path::Path::new(&folder).join(file), ui.screenshot().to_png()).unwrap();
        }
    }
    ui.by_role(Role::TextBox, "Search").type_text("sideb");
    assert!(!ui.has_text("Components/Edit dialog"));
    assert!(ui.has_text("Components/Sidebar"));
    ui.by_role(Role::Checkbox, "Dark").click();
    ui.by_role(Role::Checkbox, "Narrow").click();
    ui.close();
}
