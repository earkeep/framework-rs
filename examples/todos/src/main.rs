use std::rc::Rc;

use earkeep_framework::prelude::*;
use todos::{
    app::{Outside, TodoApp},
    model::Appearance,
    storage::FileStorage,
    theme::token,
};

pub fn main() {
    let appearance = Rc::new(Appearance::default());
    let (light, dark) = (appearance.clone(), appearance.clone());
    let storage = Rc::new(FileStorage::in_home());
    App::new(Outside { storage, appearance })
        .window(Window::titled("Todos").size(860.0, 620.0).min_size(420.0, 320.0).without_titlebar().under_keyboard())
        .themes(move || light.theme(false), move || dark.theme(true))
        .tokens(token::find)
        .run::<TodoApp>();
}
