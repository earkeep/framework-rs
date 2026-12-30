//! The stories of this app itself: its window, its navigation and its pages. The components have theirs too, but those are
//! what the pages show, so the gallery leaves them out.

use std::cell::RefCell;

use earkeep_framework::{prelude::*, reactive::untracked};
use earkeep_framework_gallery::{Look, Themes};

use crate::{
    KITS, TITLEBAR, apple,
    browser::{Browser, Explained, Side},
    docs, fluent, material,
    page::{MAIN, WINDOW},
    settings::Settings,
    shadcn,
};

thread_local! {
    static THEMES: RefCell<Rc<Themes>> = RefCell::new(themes(""));
}

/// The gallery with the kit named `first`, unless another one was left.
pub fn themes(first: &'static str) -> Rc<Themes> {
    let shows = |title: &str| KITS.iter().all(|kit| title.split('/').next() != Some(kit.name));
    Rc::new(Themes { kits: &KITS, first, shows, ..Themes::new() })
}
/// From now on the stories are in the kit and the light or dark of `themes`.
pub fn follow(themes: &Rc<Themes>) {
    THEMES.set(themes.clone());
}

#[derive(Props)]
pub struct ShownProps {
    make: fn(Settings) -> Template,
}
/// A part of the app that is set like the gallery. The switches in it set the gallery.
pub struct Shown {
    themes: Rc<Themes>,
    settings: Settings,
}
impl Default for Shown {
    fn default() -> Self {
        let themes = THEMES.with_borrow(Rc::clone);
        let is_dark = Value::new(untracked(|| themes.is_dark()));
        let settings = Settings { kit: themes.kit.clone(), is_dark, ..Settings::default() };
        Self { themes, settings }
    }
}
#[view]
impl View for Shown {
    type Props = ShownProps;
    fn connected(self: Rc<Self>, life: Life) {
        let this = self.clone();
        life.effect(move || this.settings.is_dark.set(this.themes.is_dark()));
        life.effect(move || {
            let is_dark = self.settings.is_dark.get();
            if is_dark != untracked(|| self.themes.is_dark()) {
                self.themes.look.set(if is_dark { Look::Dark } else { Look::Light });
            }
        });
    }
    fn render(&self, props: Props<ShownProps>) -> Template {
        (untracked(|| props.make()))(self.settings.clone())
    }
}
fn shown(make: fn(Settings) -> Template) -> Story<Shown> {
    Story::plain(ShownProps { make })
}

fn window(settings: Settings, chosen: &str) -> Template {
    let chosen = Value::new(chosen.to_owned());
    template! { <Browser settings={settings} chosen={chosen} /> }
}
fn side(settings: Settings, chosen: &str, query: &str) -> Template {
    let (chosen, query) = (Value::new(chosen.to_owned()), Value::new(query.to_owned()));
    template! { <box style={WINDOW}><Side settings={settings} chosen={chosen} query={query} /></box> }
}
fn options(settings: Settings) -> Template {
    template! {
        <box style={[WINDOW, STACKED]}>
            {match settings.kit.get() {
                0 => template! { <apple::Options settings={settings.clone()} /> },
                1 => template! { <material::Options settings={settings.clone()} /> },
                2 => template! { <fluent::Options settings={settings.clone()} /> },
                _ => template! { <shadcn::Options settings={settings.clone()} /> },
            }}
        </box>
    }
}
const STACKED: Style = css! { flex-direction: column; };
/// What is said and shown of the component of this name.
fn explained(settings: Settings, name: &'static str) -> Template {
    template! {
        <box style={WINDOW}>
            <box style={MAIN}>
                {repeat([settings.kit.get()], |kit| *kit, |kit| {
                    let page = docs::pages(kit).iter().find(|page| page.doc.name == name).expect("every kit has it").clone();
                    template! { <Explained page={page} kit={kit} settings={settings.clone()} /> }
                })}
            </box>
        </box>
    }
}

mod screens {
    use super::*;

    stories! {
        title: "Screens/Window",
        rows: { "Pages": [a_component, an_example], "Without room for the navigation": [a_small_window, a_narrow_window, a_narrow_window_with_the_menu] }
    }

    #[story]
    fn a_component() -> Story<Shown> {
        shown(|settings| window(settings, "Button")).size(1340.0, 900.0).titlebar_height(TITLEBAR)
    }
    #[story]
    fn an_example() -> Story<Shown> {
        shown(|settings| window(settings, "Settings")).size(1340.0, 900.0).titlebar_height(TITLEBAR)
    }
    #[story]
    fn a_small_window() -> Story<Shown> {
        shown(|settings| window(settings, "Button")).size(700.0, 600.0).titlebar_height(TITLEBAR)
    }
    #[story]
    fn a_narrow_window() -> Story<Shown> {
        shown(|settings| window(settings, "Button")).size(400.0, 800.0).titlebar_height(TITLEBAR)
    }
    #[story]
    fn a_narrow_window_with_the_menu() -> Story<Shown> {
        shown(|settings| {
            let (chosen, menu) = (Value::new("Button".to_owned()), Value::new(true));
            template! { <Browser settings={settings} chosen={chosen} menu={menu} /> }
        })
        .size(400.0, 800.0)
        .titlebar_height(TITLEBAR)
    }
}

mod navigation {
    use super::*;

    stories! {
        title: "Components/Navigation",
        rows: { "All": [first_chosen, another_chosen], "Finding": [found, others_found, nothing_found] }
    }

    #[story]
    fn first_chosen() -> Story<Shown> {
        shown(|settings| side(settings, "Button", "")).size(240.0, 1000.0)
    }
    #[story]
    fn another_chosen() -> Story<Shown> {
        shown(|settings| side(settings, "Slider", "")).size(240.0, 1000.0)
    }
    /// What is called that comes first.
    #[story]
    fn found() -> Story<Shown> {
        shown(|settings| side(settings, "Button", "button")).size(240.0, 720.0)
    }
    /// The chosen one is not among them. Its page stays open.
    #[story]
    fn others_found() -> Story<Shown> {
        shown(|settings| side(settings, "Button", "date")).size(240.0, 720.0)
    }
    #[story]
    fn nothing_found() -> Story<Shown> {
        shown(|settings| side(settings, "Button", "nothing like it")).size(240.0, 720.0)
    }
}

mod options {
    use super::*;

    stories! { title: "Components/Settings" }

    #[story]
    fn all_of_them() -> Story<Shown> {
        shown(options).size(240.0, 280.0)
    }
}

mod pages {
    use super::*;

    stories! { title: "Components/Page of a component" }

    #[story]
    fn with_states() -> Story<Shown> {
        shown(|settings| explained(settings, "Button")).size(1120.0, 1400.0)
    }
    #[story]
    fn without_states() -> Story<Shown> {
        shown(|settings| explained(settings, "Dialog")).size(1120.0, 1100.0)
    }
    #[story]
    fn an_example() -> Story<Shown> {
        shown(|settings| explained(settings, "Settings")).size(1120.0, 600.0)
    }
}
