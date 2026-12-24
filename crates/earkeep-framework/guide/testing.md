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
#[component]
impl View for Badge {
    fn render(&self, props: Props<BadgeProps>) -> Template {
        view! { <text role="status">{props.text()}</text> }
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
#[component]
impl View for Counter {
    fn render(self: Rc<Self>) -> Template {
        view! {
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
