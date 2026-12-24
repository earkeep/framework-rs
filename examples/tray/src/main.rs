//! A timer beside the clock. Closing its window hides it; the tray, a hotkey and the menus of macOS work on.

use earkeep_framework::{
    lifecycle::clock,
    prelude::*,
    shell::{hide_window, quit, show_window, toggle_window},
};
use earkeep_framework_native::{Button, Kind, Switch, token};

const HOTKEY: &str = "ctrl+alt+cmd+t";

/// All that the window, the tray and the menus show.
pub struct Timer {
    minutes: Value<u64>,
    /// When it is over, while it runs.
    until: Value<Option<Duration>>,
    left: Value<Duration>,
    is_in_dock: Value<bool>,
    has_hotkey: Value<bool>,
    problem: Value<String>,
    life: Life,
}
impl Default for Timer {
    fn default() -> Self {
        Self::new()
    }
}
#[service]
impl Timer {
    pub fn new() -> Self {
        let timer = Self {
            minutes: Value::new(25),
            until: Value::default(),
            left: Value::default(),
            is_in_dock: Value::new(true),
            has_hotkey: Value::new(true),
            problem: Value::default(),
            life: Life::new(),
        };
        let (until, left) = (timer.until.clone(), timer.left.clone());
        timer.life.every(Duration::from_millis(250), move || {
            let Some(end) = until.get() else { return };
            left.set(Duration::from_secs(end.saturating_sub(clock::now()).as_secs_f64().ceil() as u64));
            if left.get().is_zero() {
                until.set(None);
                show_window();
            }
        });
        timer
    }
}
impl Timer {
    fn is_running(&self) -> bool {
        self.until.get().is_some()
    }
    fn toggle(&self) {
        let length = Duration::from_secs(60 * self.minutes.get());
        self.left.set(length);
        self.until.set((!self.is_running()).then(|| clock::now() + length));
    }
    fn action(&self) -> &'static str {
        if self.is_running() { "Stop" } else { "Start" }
    }
    fn time(&self) -> String {
        let left = if self.is_running() { self.left.get().as_secs() } else { 60 * self.minutes.get() };
        format!("{}:{:02}", left / 60, left % 60)
    }

    fn lengths(&self) -> Vec<MenuEntry> {
        let length =
            |n: u64| MenuEntry::radio(format!("{n} minutes"), self.minutes.clone(), n).disabled(self.is_running());
        [5, 25, 50].map(length).into()
    }
    fn start(self: &Rc<Self>) -> MenuEntry {
        let timer = self.clone();
        MenuEntry::new(self.action(), move || timer.toggle())
    }
    fn tray(self: &Rc<Self>) -> Tray {
        let tray = Tray::new(svg!(include_str!("clock.svg")))
            .mac_icon(if self.is_running() {
                svg!(include_str!("running.svg"))
            } else {
                svg!(include_str!("idle.svg"))
            })
            .tooltip(format!("Timer: {}", self.time()))
            .menu([
                self.start(),
                MenuEntry::sub("Length", self.lengths()),
                MenuEntry::separator(),
                MenuEntry::check("In the Dock", self.is_in_dock.clone()),
                MenuEntry::new("Show window", show_window),
                MenuEntry::new("Quit", quit),
            ]);
        if self.is_running() { tray.title(self.time()) } else { tray }
    }
    fn hotkeys(self: &Rc<Self>) -> Option<Hotkey> {
        let problem = self.problem.clone();
        let hotkey = Hotkey::new(HOTKEY, toggle_window).on_failed(move |error| problem.set(error.into()));
        self.has_hotkey.get().then_some(hotkey)
    }
    fn main_menu(self: &Rc<Self>) -> MainMenu {
        let mut timer = vec![self.start().keys("cmd+Enter"), MenuEntry::separator()];
        timer.extend(self.lengths());
        MainMenu::new()
            .app([MenuEntry::check("Show in the Dock", self.is_in_dock.clone())])
            .menu("Timer", timer)
            .edit()
            .window()
    }
}

#[derive(Boundary)]
pub struct Outside {
    timer: Rc<Timer>,
}

container! {
    pub Page { needs: [Timer], provides: [] }
}

#[derive(Default)]
pub struct Main;
#[component(container = Page)]
impl View for Main {
    type Vm = Timer;

    fn render(self: Rc<Self>, timer: Rc<Timer>) -> Template {
        view! {
            <box style={PAGE}>
                <text style={TIME}>{timer.time()}</text>
                <Button kind={Kind::Primary} on:click={|_| timer.toggle()}>{timer.action()}</Button>
                <box style={LINE}><Switch label="In the Dock" bind={timer.is_in_dock.clone()} />"In the Dock (macOS)"</box>
                <box style={LINE}><Switch label="Hotkey" bind={timer.has_hotkey.clone()} />{HOTKEY} " shows and hides"</box>
                <text style={PROBLEM} role="status">{timer.problem.get()}</text>
                <Button on:click={|_| hide_window()}>"Hide"</Button>
            </box>
        }
    }
}

const PAGE: Style = css! {
    display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 14px;
    height: 100%; padding: 24px;
};
const LINE: Style = css! { display: flex; align-items: center; gap: 8px; width: 260px; };
const TIME: Style = css! { font-size: 56px; font-weight: 600; };
const PROBLEM: Style = css! { font-size: 12px; text-align: center; };

fn main() {
    let timer = Rc::new(Timer::new());
    let (tray, hotkeys, menus, dock) = (timer.clone(), timer.clone(), timer.clone(), timer.clone());
    let window = Window::titled("Timer").size(360.0, 380.0).hides_when_closed();
    let window = if std::env::args().any(|a| a == "--hidden") { window.starts_hidden() } else { window };
    App::new(Outside { timer })
        .window(window)
        .tray(move || tray.tray())
        .hotkeys(move || hotkeys.hotkeys())
        .main_menu(move || menus.main_menu())
        .dock(move || dock.is_in_dock.get())
        .themes(token::light, token::dark)
        .tokens(token::find)
        .run::<Main>();
}
