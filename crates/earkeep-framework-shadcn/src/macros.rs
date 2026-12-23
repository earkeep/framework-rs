/// Components that are a function of their props.
macro_rules! component {
    ($($(#[$doc:meta])* $name:ident($props:ty) => $render:expr;)+) => { $(
        $(#[$doc])*
        #[derive(Default)]
        pub struct $name;
        #[::earkeep_framework::component]
        impl ::earkeep_framework::view::View for $name {
            type Props = $props;
            fn render(&self, props: ::earkeep_framework::container::Props<$props>) -> ::earkeep_framework::view::Template {
                let render: fn(::earkeep_framework::container::Props<$props>) -> ::earkeep_framework::view::Template = $render;
                render(props)
            }
        }
    )+ };
}
pub(crate) use component;
