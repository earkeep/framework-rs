//! A GUI framework: views, ViewModels, dependency injection that the compiler checks, and CSS
//! without the cascade, drawn on the GPU.
//!
//! ```no_run
//! use earkeep_framework::prelude::*;
//!
//! #[derive(Default)]
//! struct Counter {
//!     count: Value<i32>,
//! }
//!
//! #[view]
//! impl View for Counter {
//!     fn render(self: Rc<Self>) -> Template {
//!         template! {
//!             <button style={css! { padding: 8px 16px; }} on:click={|_| self.count.update(|n| *n += 1)}>
//!                 "Clicked " {self.count.get()} " times"
//!             </button>
//!         }
//!     }
//! }
//!
//! fn main() {
//!     App::new(()).window(Window::titled("Counter").size(320.0, 200.0)).run::<Counter>();
//! }
//! ```
//!
//! The [guide] explains it step by step.
//!
//! This crate only gathers what the others hold; each can be used by itself.
//!
//! # What the compiler refuses
//!
//! A container that provides everything its services ask for compiles:
//!
//! ```
//! # use earkeep_framework::prelude::*;
//! pub struct Api;
//! #[service]
//! impl Api { pub fn new() -> Self { Self } }
//! pub struct Model { api: Rc<Api> }
//! #[service]
//! impl Model { pub fn new(api: Rc<Api>) -> Self { Self { api } } }
//! container! { pub App { provides: [Api, Model] } }
//! # fn main() {}
//! ```
//!
//! One that forgets a service does not:
//!
//! ```compile_fail
//! # use earkeep_framework::prelude::*;
//! pub struct Api;
//! #[service]
//! impl Api { pub fn new() -> Self { Self } }
//! pub struct Model { api: Rc<Api> }
//! #[service]
//! impl Model { pub fn new(api: Rc<Api>) -> Self { Self { api } } }
//! container! { pub App { provides: [Model] } }
//! # fn main() {}
//! ```
//!
//! A component with its props compiles:
//!
//! ```
//! # use earkeep_framework::prelude::*;
//! #[derive(Props)]
//! pub struct BadgeProps { pub text: String }
//! #[derive(Default)]
//! pub struct Badge;
//! #[view]
//! impl View for Badge {
//!     fn render(&self, props: Props<BadgeProps>) -> Template { template! { <text>{props.text()}</text> } }
//! }
//! fn page() -> Template { template! { <Badge text="New" /> } }
//! # fn main() {}
//! ```
//!
//! Without a required one it does not:
//!
//! ```compile_fail
//! # use earkeep_framework::prelude::*;
//! #[derive(Props)]
//! pub struct BadgeProps { pub text: String }
//! #[derive(Default)]
//! pub struct Badge;
//! #[view]
//! impl View for Badge {
//!     fn render(&self, props: Props<BadgeProps>) -> Template { template! { <text>{props.text()}</text> } }
//! }
//! fn page() -> Template { template! { <Badge /> } }
//! # fn main() {}
//! ```
//!
//! A button that says nothing to a screen reader is refused:
//!
//! ```compile_fail
//! # use earkeep_framework::prelude::*;
//! #[derive(Props)]
//! pub struct BadgeProps { pub text: String }
//! #[derive(Default)]
//! pub struct Badge;
//! #[view]
//! impl View for Badge {
//!     fn render(&self, props: Props<BadgeProps>) -> Template { template! { <text>{props.text()}</text> } }
//! }
//! fn page() -> Template { template! { <button><icon path="M0 0h8" /></button> } }
//! # fn main() {}
//! ```
//!
//! And so is a property that does not exist:
//!
//! ```compile_fail
//! # use earkeep_framework::prelude::*;
//! const ROW: Style = css! { colr: "#ff0000"; };
//! ```

/// How to write an app, in seven short chapters.
pub mod guide {
    #[doc = include_str!("../guide/start.md")]
    pub mod start {}
    #[doc = include_str!("../guide/views.md")]
    pub mod views {}
    #[doc = include_str!("../guide/services.md")]
    pub mod services {}
    #[doc = include_str!("../guide/styling.md")]
    pub mod styling {}
    #[doc = include_str!("../guide/motion.md")]
    pub mod motion {}
    #[doc = include_str!("../guide/desktop.md")]
    pub mod desktop {}
    #[doc = include_str!("../guide/testing.md")]
    pub mod testing {}
}

pub use earkeep_framework_macros::{
    Boundary, Props, computed, container, css, service, services, stories, story, story_test, template, tokens, view,
    view_model,
};

pub use earkeep_framework_container as container;
pub use earkeep_framework_lifecycle as lifecycle;
pub use earkeep_framework_reactive as reactive;
pub use earkeep_framework_render as render;
pub use earkeep_framework_scene as scene;
pub use earkeep_framework_shell as shell;
pub use earkeep_framework_stories as stories;
pub use earkeep_framework_style as style;
pub use earkeep_framework_testing as testing;
pub use earkeep_framework_text as text;
pub use earkeep_framework_tree as tree;
pub use earkeep_framework_view as view;

/// An SVG that is part of the program, parsed once: `svg!(include_str!("gear.svg"))`.
///
/// Panics when it is first drawn if it is not an SVG.
#[macro_export]
macro_rules! svg {
    ($source:expr) => {{
        static PARSED: ::std::sync::LazyLock<$crate::scene::Svg> = ::std::sync::LazyLock::new(|| {
            $crate::scene::Svg::parse($source)
                .unwrap_or_else(|e| ::core::panic!("{}:{}: {e}", ::core::file!(), ::core::line!()))
        });
        ::std::clone::Clone::clone(&*PARSED)
    }};
}

/// Starts a program on Android, where it is a library. Beside the program, `android/my-app.rs` holds:
///
/// ```ignore
/// #[path = "../src/main.rs"]
/// mod program;
///
/// earkeep_framework::android_main!(program::main);
/// ```
///
/// and `Cargo.toml` names it: `[[example]]` with `name = "my-app-android"`, that `path`, and `crate-type = ["cdylib"]`.
/// `scripts/android.sh` in the repository makes an app of it. On other systems the library does nothing.
#[macro_export]
macro_rules! android_main {
    ($main:path) => {
        #[cfg(target_os = "android")]
        #[unsafe(no_mangle)]
        fn android_main(app: $crate::shell::android::AndroidApp) {
            $crate::shell::android::start(app, $main);
        }
        #[cfg(not(target_os = "android"))]
        const _: fn() = $main;
    };
}

/// Starts a program on iOS, in a folder where it may write. Beside the program, `ios/my-app.rs` holds:
///
/// ```ignore
/// #[path = "../src/main.rs"]
/// mod program;
///
/// earkeep_framework::ios_main!(program::main);
/// ```
///
/// and `Cargo.toml` names it: `[[example]]` with `name = "my-app-ios"` and that `path`. `scripts/ios.sh` in the repository
/// makes an app of it. On other systems it is the program itself.
#[macro_export]
macro_rules! ios_main {
    ($main:path) => {
        fn main() {
            #[cfg(target_os = "ios")]
            $crate::shell::ios::start($main);
            #[cfg(not(target_os = "ios"))]
            $main();
        }
    };
}

/// What the macros refer to. Not for use by hand.
#[doc(hidden)]
pub mod __rt {
    pub use earkeep_framework_container as container;
    pub use earkeep_framework_lifecycle as lifecycle;
    pub use earkeep_framework_reactive as reactive;
    pub use earkeep_framework_stories as stories;
    pub use earkeep_framework_style as style;
    pub use earkeep_framework_tree as tree;
    pub use earkeep_framework_view as view;
}

/// Everything a module with views usually needs.
pub mod prelude {
    pub use crate::svg;
    pub use std::{rc::Rc, time::Duration};

    pub use earkeep_framework_container::{Boundary, Factory, Lazy, Owned, Props};
    pub use earkeep_framework_lifecycle::{Life, Op, Task};
    pub use earkeep_framework_macros::{
        Boundary, Props, computed, container, css, service, services, stories, story, story_test, template, tokens,
        view, view_model,
    };
    pub use earkeep_framework_reactive::{Dict, List, Selector, Snapshot, Value};
    pub use earkeep_framework_scene::{Image, Picture, Svg};
    pub use earkeep_framework_shell::{App, Hotkey, MainMenu, MenuEntry, Tray, Window};
    pub use earkeep_framework_stories::Story;
    pub use earkeep_framework_style::{Style, Theme, Timing, token};
    pub use earkeep_framework_testing::Ui;
    pub use earkeep_framework_tree::{Capitals, ElementRef, Event, InputMode, Role, Spot, WebPage};
    pub use earkeep_framework_view::{
        Animated, Callback, Children, IntoTemplate, Motion, Spring, Template, View, repeat, repeat_near,
    };
}
