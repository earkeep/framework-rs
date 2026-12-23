//! The macros of `earkeep-framework`. Use them from there: what they write refers to that crate.

mod container;
mod css;
mod free;
mod markup;
mod props;
mod service;
mod story;
mod template;
mod tokens;
mod view;
mod view_model;

use proc_macro::TokenStream;
use syn::parse_macro_input;

fn done(result: syn::Result<proc_macro2::TokenStream>) -> TokenStream {
    result.unwrap_or_else(|e| e.into_compile_error()).into()
}

/// Markup for a view. A hole, `{…}`, holds any expression. It runs again on its own when
/// something it read changes.
#[proc_macro]
pub fn view(input: TokenStream) -> TokenStream {
    done(template::expand(input.into()))
}

/// CSS declarations for one element, checked when the crate compiles.
///
/// Rust reads the text before the macro does, and refuses numbers followed by `e`. Quote those:
/// `"1.5em"`, `"#0ea5e9"`.
#[proc_macro]
pub fn css(input: TokenStream) -> TokenStream {
    done(css::expand(input.into()))
}

/// A module of design tokens: the framework's, with some replaced and others added.
#[proc_macro]
pub fn tokens(input: TokenStream) -> TokenStream {
    done(tokens::expand(input.into()))
}

/// What a part of the app provides, and what it needs from above.
#[proc_macro]
pub fn container(input: TokenStream) -> TokenStream {
    done(container::expand(input.into()))
}

/// A list of services for containers to include.
#[proc_macro]
pub fn services(input: TokenStream) -> TokenStream {
    done(container::expand_services(input.into()))
}

/// On the `impl` block with `new`: lets a container build the type, and calls `start` if there
/// is one.
#[proc_macro_attribute]
pub fn service(_args: TokenStream, input: TokenStream) -> TokenStream {
    done(service::expand(parse_macro_input!(input as syn::ItemImpl)))
}

/// A getter that remembers its answer until something it read changes.
#[proc_macro_attribute]
pub fn computed(_args: TokenStream, input: TokenStream) -> TokenStream {
    done(service::expand_computed(parse_macro_input!(input as syn::ImplItemFn)))
}

/// On a ViewModel's trait: also writes a stub of it, for stories and tests.
#[proc_macro_attribute]
pub fn view_model(_args: TokenStream, input: TokenStream) -> TokenStream {
    done(view_model::expand(parse_macro_input!(input as syn::ItemTrait)))
}

/// On `impl View for …`. `needs(…)` lists the ViewModels of the views inside; `container = …`
/// opens a container for them.
#[proc_macro_attribute]
pub fn component(args: TokenStream, input: TokenStream) -> TokenStream {
    done(view::expand(parse_macro_input!(args as view::Args), parse_macro_input!(input as syn::ItemImpl)))
}

/// Props are required unless marked `#[prop(default)]` or `#[prop(default = …)]`.
#[proc_macro_derive(Props, attributes(prop))]
pub fn props(input: TokenStream) -> TokenStream {
    done(props::expand(parse_macro_input!(input as syn::DeriveInput)))
}

/// What the app gets from outside: each field is an `Rc` that containers may need.
#[proc_macro_derive(Boundary)]
pub fn boundary(input: TokenStream) -> TokenStream {
    done(props::expand_boundary(parse_macro_input!(input as syn::DeriveInput)))
}

/// A view in one state. It is a frame in the gallery and a test.
#[proc_macro_attribute]
pub fn story(args: TokenStream, input: TokenStream) -> TokenStream {
    done(story::expand(args.into(), parse_macro_input!(input as syn::ItemFn)))
}

/// Where the stories of this module are shown in the gallery.
#[proc_macro]
pub fn stories(input: TokenStream) -> TokenStream {
    done(story::expand_group(input.into()))
}

/// A test that starts from a story: `#[story_test(with_items)] fn …(ui: Ui)`.
#[proc_macro_attribute]
pub fn story_test(args: TokenStream, input: TokenStream) -> TokenStream {
    done(story::expand_test(args.into(), parse_macro_input!(input as syn::ItemFn)))
}
