# Views

A view is a struct with `impl View`. The struct holds what only the view cares about, such as whether a menu is open.

## Props

```
use earkeep_framework::prelude::*;

#[derive(Props)]
pub struct PersonProps {
    pub name: String,
    /// Left out, it is empty.
    #[prop(default)]
    pub title: String,
}

#[derive(Default)]
pub struct Person;

#[component]
impl View for Person {
    fn render(&self, props: Props<PersonProps>) -> Template {
        view! {
            <text>{props.name()}</text>
            {(!props.title().is_empty()).then(|| view! { <text>{props.title()}</text> })}
        }
    }
}

fn page() -> Template {
    view! { <Person name="Robin" title="Editor" /> }
}
# fn main() {}
```

A prop that is required and missing is an error of the compiler. `props.name()` is read live: when the parent passes another name, only the text with it changes.

## Conditions and lists

A hole takes anything that becomes a template: text, numbers, an `Option`, a `match` whose arms are `view!`, a `Vec`. For lists that change, use `repeat` with a key, so that a row keeps its state when it moves:

```
# use earkeep_framework::prelude::*;
#[derive(Default)]
struct Names {
    names: List<String>,
}
#[component]
impl View for Names {
    fn render(self: Rc<Self>) -> Template {
        view! {
            <box role="list">
                {repeat(self.names.snapshot(), |name| name.clone(), |name| view! { <text role="listitem">{name.clone()}</text> })}
            </box>
        }
    }
}
# fn main() {}
```

There is no list yet that makes only the rows in sight. A thousand rows are fine; for a hundred thousand, page them.

## Elements

`<box>`, `<text>`, `<button>`, `<input>`, `<textarea>`, `<form>`, `<icon>`, `<image>`, `<layer>` for what lies over the page, and `<canvas>` to draw by hand. `role`, `label` and the state attributes are what a screen reader hears. A button without words or a `label` does not compile.
