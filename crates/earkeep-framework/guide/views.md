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

#[view]
impl View for Person {
    fn render(&self, props: Props<PersonProps>) -> Template {
        template! {
            <text>{props.name()}</text>
            {(!props.title().is_empty()).then(|| template! { <text>{props.title()}</text> })}
        }
    }
}

fn page() -> Template {
    template! { <Person name="Robin" title="Editor" /> }
}
# fn main() {}
```

A prop that is required and missing is an error of the compiler. `props.name()` is read live: when the parent passes another name, only the text with it changes.

## Conditions and lists

A hole takes anything that becomes a template: text, numbers, an `Option`, a `match` whose arms are `template!`, a `Vec`. For lists that change, use `repeat` with a key, so that a row keeps its state when it moves:

```
# use earkeep_framework::prelude::*;
#[derive(Default)]
struct Names {
    names: List<String>,
}
#[view]
impl View for Names {
    fn render(self: Rc<Self>) -> Template {
        template! {
            <box role="list">
                {repeat(self.names.snapshot(), |name| name.clone(), |name| template! { <text role="listitem">{name.clone()}</text> })}
            </box>
        }
    }
}
# fn main() {}
```

There is no list yet that makes only the rows in sight. A thousand rows are fine; for a hundred thousand, page them.

## Elements

`<box>`, `<text>`, `<button>`, `<input>`, `<textarea>`, `<form>`, `<icon>`, `<image>`, `<layer>` for what lies over the page, and `<canvas>` to draw by hand. `role`, `label` and the state attributes are what a screen reader hears. A button without words or a `label` does not compile.

The state attributes are `checked`, `disabled`, `range`, and:

- `indeterminate`: a checkbox that is neither on nor off. Styles ask with `&:indeterminate`, a screen reader hears "mixed", and a click means on.
- `masked`, on an `<input>`: dots instead of the text, as for a password. The bound value has the text. Copy and cut give nothing, and screen readers, snapshots and agents see only dots. Set it to `false` to show the password.
- `expanded`, `chosen` (ARIA's `selected`), `level` (from 1, in a tree) and `sort={Sort::Ascending}` (on a column header).

Roles are ARIA's names, such as `menubar`, `menuitemcheckbox`, `menuitemradio`, `spinbutton`, `tree`, `treeitem`, `grid`, `row`, `gridcell` and `columnheader`. A role says what an element is; the keyboard of it is the component's work.
