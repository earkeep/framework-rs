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

`<box>`, `<text>`, `<button>`, `<input>`, `<textarea>`, `<form>`, `<icon>`, `<image>`, `<layer>` for what lies over the page, `<canvas>` to draw by hand, and `<webview>` for [a page of the web](#pages-of-the-web). `role`, `label` and the state attributes are what a screen reader hears. A button without words or a `label` does not compile.

The state attributes are `checked`, `disabled`, `range`, and:

- `indeterminate`: a checkbox that is neither on nor off. Styles ask with `&:indeterminate`, a screen reader hears "mixed", and a click means on.
- `masked`, on an `<input>`: dots instead of the text, as for a password. The bound value has the text. Copy and cut give nothing, and screen readers, snapshots and agents see only dots. Set it to `false` to show the password.
- `inputmode`, `autocapitalize` and `autocorrect`, on an `<input>` or `<textarea>`: what the keyboard on the screen of a phone is to do. `inputmode={InputMode::Decimal}` asks for the keys of a number; there are also `Numeric`, `Signed` with a minus, `Tel`, `Search`, `Email` and `Url`. In all but text and `Search`, no word is corrected and none starts with a capital. `autocapitalize={Capitals::None}` and `autocorrect={false}` ask for the same elsewhere, as in a field for a user name. They are wishes: anything can still be pasted. The keyboard for numbers has no Enter on iOS, so give such a form a button. The kits' `TextField` takes all three. A focusable `<box>` that writes by itself with `on:commit` takes `autocapitalize` and `autocorrect`, also while it has the focus: an editor turns both off where its caret is in code.
- `expanded`, `chosen` (ARIA's `selected`), `level` (from 1, in a tree) and `sort={Sort::Ascending}` (on a column header).

Roles are ARIA's names, such as `menubar`, `menuitemcheckbox`, `menuitemradio`, `spinbutton`, `tree`, `treeitem`, `grid`, `row`, `gridcell` and `columnheader`. A role says what an element is; the keyboard of it is the component's work.

### Pages of the web

`<webview>` shows a `WebPage`, drawn by what the system has for it: WebKit on macOS and iOS, WebView2 on Windows, WebKitGTK on Linux and the `WebView` of Android. It is laid out and styled as any element, and needs a `label`.

```rust
# use earkeep_framework::prelude::*;
pub struct Help {
    page: WebPage,
}
impl Default for Help {
    fn default() -> Self {
        let page = WebPage::url("https://docs.example.com/")
            .allow(|url| url.starts_with("https://docs.example.com/"))
            .on_message(|text| println!("the page says {text}"));
        Self { page }
    }
}
#[view]
impl View for Help {
    fn render(self: Rc<Self>) -> Template {
        template! {
            <box style={css! { display: flex; flex-direction: column; height: 100%; }}>
                <button disabled={!self.page.can_go_back()} on:click={|_| self.page.back()}>"Back"</button>
                <text>{self.page.error().unwrap_or_else(|| self.page.title())}</text>
                <webview label="Help" page={self.page.clone()} style={css! { flex: 1; border-radius: 12px; }} />
            </box>
        }
    }
}
# fn main() {}
```

- `WebPage::html("…")` is a page written in the app. `go` and `show` replace what is there; `back`, `forward`, `reload` and `stop` are what a browser has.
- `address()`, `title()`, `is_loading()`, `can_go_back()`, `can_go_forward()` and `error()` are read live.
- `run("…")` runs a script in the page. With `on_message`, the page has `window.earkeep.send("…")`. Any site that is shown can call it, so take its texts as you would take those of a stranger, and use `allow` to stay on sites that are yours.
- The page lives as long as its `WebPage`. Keep that in the view or a ViewModel, and it is as it was when its element comes back. It is seen in one place at a time.
- Menus, dialogs and anything else can lie over the page. Links that want a window of their own open in the person's browser.
- Screenshots, recordings, tests and the gallery have a box with a globe in its place, except on Linux, where screenshots and recordings of a window have the page. Elsewhere glass over a page shows a plain colour and not the page.
- On Linux a person needs WebKitGTK (`libwebkit2gtk-4.1-0` on Debian and Ubuntu), and on Windows the WebView2 Runtime, which Windows 11 has. They are only looked for when there is a page to show, and it takes nothing more to build the app. Without them `error()` says what is missing.
- On Android the frames in a page can call `window.earkeep.send("…")` too. Elsewhere only the page itself can.
