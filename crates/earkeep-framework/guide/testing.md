# Stories and tests

A story shows a view in one state. It is a frame in the gallery and a test at the same time.

```
use earkeep_framework::prelude::*;

#[derive(Props)]
pub struct BadgeProps {
    pub text: String,
}
#[derive(Default)]
pub struct Badge;
#[view]
impl View for Badge {
    fn render(&self, props: Props<BadgeProps>) -> Template {
        template! { <text role="status">{props.text()}</text> }
    }
}

stories! { title: "Components/Badge" }

#[story]
fn new() -> Story<Badge> {
    Story::plain(BadgeProps { text: "New".into() }).size(120.0, 40.0)
}
# fn main() {}
```

`earkeep_framework::testing::check_all_stories(light, dark)` in a test draws every story in both themes and fails for text with too little contrast (below 3 to 1), controls too small to hit, controls without a name, and views that panic.

A state that a view only comes to by itself is made by doing something on the page. Each step runs once the page rests after the one before, and is tried again for a while if what it looks for is not there yet:

```ignore
Story::real::<TestOutside>()
    .without_titlebar()
    .with_keyboard() // The keyboard of a phone is open, and the page ends above it.
    .under_keyboard() // It lies over the page, as with `Window::under_keyboard`: `env(keyboard-inset-height)`.
    .text_scale(2.0) // The size of text that the person has set.
    .after(|page| page.tap(Role::Button, "New note"))
    .after(|page| page.type_text("Milk"))
```

There are also `tap_text`, `focus` and `press`. If a step never works, a test panics and the gallery shows why.

## The gallery

A second binary shows them:

```ignore
fn main() {
    earkeep_framework_gallery::run(token::light, token::dark, token::find);
}
```

## Tests of behaviour

`mount` gives a view real layout and real events, without a window. Time stands still until the test moves it.

```
# use earkeep_framework::prelude::*;
use earkeep_framework::testing::mount_plain;

#[derive(Default)]
struct Counter {
    count: Value<u32>,
}
#[view]
impl View for Counter {
    fn render(self: Rc<Self>) -> Template {
        template! {
            <button on:click={|_| self.count.update(|n| *n += 1)}>"Add"</button>
            <text role="status">{self.count.get()} " so far"</text>
        }
    }
}

let ui = mount_plain::<Counter>(());
ui.by_role(Role::Button, "Add").click();
ui.press("Enter");
assert!(ui.has_text("2 so far"));
```

`ui.advance(…)` lets time pass, `ui.type_text(…)` and `ui.press(…)` are the keyboard, `assert_screenshot` compares pictures.

## An agent in the real window

`earkeep-framework-mcp` is an MCP server that reads the page of a running debug build as an outline, clicks, types, takes pictures and records videos. It also tells the agent of comments in the gallery. Debug builds join it by themselves, however they were started. See its [README](https://github.com/earkeep/framework-rs/tree/main/crates/earkeep-framework-mcp).
