//! A small browser, with a page of its own that talks to the app. The menu lies over the page, as anything does.

use earkeep_framework::prelude::*;
use earkeep_framework_native::{Button, Kind, token};

/// The page of the app itself. It greets the app when it is there, and each time its button is clicked.
const OWN: &str = r#"<!doctype html>
<meta name="viewport" content="width=device-width">
<title>A page of the app</title>
<style>
    :root { color-scheme: light dark; }
    body { font: 16px system-ui; margin: 32px; }
    input, button { font: inherit; padding: 6px 10px; }
</style>
<h1>Written in the app</h1>
<p>It has been greeted <b id="count">0</b> times.</p>
<p><input id="text" aria-label="Text" value="Hello"> <button onclick="earkeep.send(text.value)">Send to the app</button></p>
<p><a href="https://example.com">A link</a>, and <a href="https://example.com" target="_blank">one to the browser</a>.</p>
<script>
    let count = 0;
    function greet() { document.getElementById("count").textContent = ++count; }
    earkeep.send("ready");
</script>"#;

pub struct Browser {
    page: WebPage,
    typed: Value<String>,
    said: Value<String>,
    is_open: Value<bool>,
}
impl Default for Browser {
    fn default() -> Self {
        let said = Value::<String>::default();
        let hears = said.clone();
        // An address on the command line is opened first.
        let page = match std::env::args().nth(1).filter(|a| a.starts_with("http")) {
            Some(url) => WebPage::url(url),
            None => WebPage::html(OWN),
        };
        // Other sites could send texts too, which would be shown and nothing more.
        let page = page.on_message(move |text| hears.set(text.into()));
        Self { page, typed: Value::default(), said, is_open: Value::default() }
    }
}
impl Browser {
    fn go(&self) {
        let typed = self.typed.get().trim().to_owned();
        if !typed.is_empty() {
            self.page.go(if typed.contains("://") { typed } else { format!("https://{typed}") });
        }
    }
    fn open(&self, url: Option<&str>) {
        self.is_open.set(false);
        match url {
            Some(url) => self.page.go(url),
            None => self.page.show(OWN),
        }
    }
    fn status(&self) -> String {
        match (self.page.error(), self.page.is_loading(), self.said.get()) {
            (Some(error), ..) => error,
            (_, true, _) => "Loading…".into(),
            (.., said) if said.is_empty() => self.page.title(),
            (.., said) => format!("{}: {said}", self.page.title()),
        }
    }
}

#[derive(Default)]
pub struct Main {
    browser: Browser,
    address: ElementRef,
}
#[view]
impl View for Main {
    fn render(self: Rc<Self>) -> Template {
        let page = self.browser.page.clone();
        template! {
            <box style={PAGE}>
                <form style={BAR} on:submit={|_| self.browser.go()}>
                    <Button disabled={!page.can_go_back()} on:click={|_| page.back()}>"Back"</Button>
                    <Button disabled={!page.can_go_forward()} on:click={|_| page.forward()}>"Forward"</Button>
                    <input
                        style={ADDRESS} label="Address" bind={self.browser.typed} ref={self.address} inputmode={InputMode::Url}
                        placeholder={if page.address().is_empty() { "Address".into() } else { page.address() }}
                    />
                    <button style={HIDDEN} label="Go to the address" shortcut="cmd+l" on:click={|_| self.address.focus()} />
                    <Button on:click={|_| page.reload()}>"Reload"</Button>
                    <Button on:click={|_| self.browser.is_open.toggle()}>"Places"</Button>
                </form>
                <webview label="Page" page={page.clone()} style={WEB} />
                <box style={BAR}>
                    <Button kind={Kind::Primary} on:click={|_| page.run("greet()")}>"Greet the page"</Button>
                    <text role="status" style={STATUS}>{self.browser.status()}</text>
                </box>
                {self.browser.is_open.get().then(|| template! {
                    <layer on:dismiss={|_| self.browser.is_open.set(false)}>
                        <box style={MENU} role="menu" label="Places">
                            <Button on:click={|_| self.browser.open(None)}>"The app's own page"</Button>
                            <Button on:click={|_| self.browser.open(Some("https://example.com"))}>"example.com"</Button>
                            <Button on:click={|_| self.browser.open(Some("https://www.rust-lang.org"))}>"rust-lang.org"</Button>
                        </box>
                    </layer>
                })}
            </box>
        }
    }
}

const PAGE: Style = css! { display: flex; flex-direction: column; height: 100%; };
const BAR: Style = css! { display: flex; align-items: center; gap: 8px; padding: 8px 12px; };
const ADDRESS: Style = css! { flex: 1; min-width: 0; };
const HIDDEN: Style = css! { position: absolute; width: 0; height: 0; };
const WEB: Style = css! { flex: 1; min-height: 0; margin: 0 12px; border-radius: 12px; };
const STATUS: Style = css! { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; };
const MENU: Style = css! {
    position: absolute; top: 48px; right: 24px; display: flex; flex-direction: column; gap: 8px; padding: 12px;
    border-radius: 14px; background: color-mix(in srgb, $card 70%, transparent); backdrop-filter: blur(12px);
    box-shadow: 0 8px 32px #00000040;
};

pub fn main() {
    App::new(())
        .window(Window::titled("Browser").size(900.0, 640.0))
        .themes(token::light, token::dark)
        .tokens(token::find)
        .run::<Main>();
}
