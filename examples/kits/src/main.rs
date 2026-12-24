use earkeep_framework::prelude::*;
use kits::{KitsApp, settings::Settings};

#[derive(Boundary)]
struct Outside {
    settings: Rc<Settings>,
}

pub fn main() {
    let settings = Rc::new(Settings::default());
    // The window's own switch says whether it is dark, not the system.
    let theme = {
        let settings = settings.clone();
        move || settings.theme()
    };
    App::new(Outside { settings })
        .window(Window::titled("UI kits").size(1340.0, 900.0).min_size(520.0, 400.0).titlebar_height(52.0))
        .themes(theme.clone(), theme)
        .run::<KitsApp>();
}
