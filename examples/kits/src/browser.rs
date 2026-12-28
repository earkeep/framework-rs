//! The window: a page for each component, with what it is for, its states, and every way to use it.

use std::cell::{Cell, RefCell};

use earkeep_framework::{
    container::Store,
    prelude::*,
    reactive::{self, untracked},
    scene::Point,
    stories::{AnyStory, Entry},
    tree::{Button, Modifiers, Tree},
    view::Root,
};

use crate::{
    apple,
    docs::{self, EXAMPLES, GROUPS, Page},
    fluent, icons,
    links::{Link, SITES, links},
    material,
    page::{MAIN, WINDOW},
    settings::{KITS, Settings},
    shadcn,
    source::{Example, example},
};

/// The crates of the kits, in the order of [`KITS`].
const CRATES: [&str; 4] =
    ["earkeep_framework_apple", "earkeep_framework_material", "earkeep_framework_fluent", "earkeep_framework_shadcn"];

#[derive(Props)]
pub struct BrowserProps {
    pub settings: Settings,
    /// The name of a component. It stays when the kit changes, if that one has it too.
    pub chosen: Value<String>,
    /// Whether the navigation is open where there is no room for it beside the page.
    #[prop(default)]
    pub menu: Value<bool>,
}

#[derive(Default)]
pub struct Browser;

/// The pages whose name, group or explanation has every word.
fn found(pages: &[Page], query: &str) -> Vec<Page> {
    let words: Vec<_> = query.split_whitespace().map(str::to_lowercase).collect();
    let fits = |page: &Page| {
        let text = format!("{} {} {}", page.doc.name, page.doc.group, page.doc.what).to_lowercase();
        words.iter().all(|word| text.contains(word))
    };
    let mut found: Vec<_> = pages.iter().filter(|page| fits(page)).cloned().collect();
    // What is called that comes before what only mentions it.
    let is_named = |page: &Page| words.iter().all(|word| page.doc.name.to_lowercase().contains(word));
    if !words.is_empty() {
        found.sort_by_key(|page| !is_named(page));
    }
    found
}

/// The list of components, and which one is chosen.
#[derive(Clone)]
struct Places {
    query: Value<String>,
    settings: Settings,
    chosen: Value<String>,
    refs: Rc<RefCell<Vec<(&'static str, ElementRef)>>>,
}
impl Places {
    fn new(settings: Settings, chosen: Value<String>, query: Value<String>) -> Self {
        Self { query, settings, chosen, refs: Rc::default() }
    }
    fn kit(&self) -> usize {
        self.settings.kit.get()
    }
    fn current(&self) -> Page {
        let (pages, chosen) = (docs::pages(self.kit()), self.chosen.get());
        pages.iter().find(|page| page.doc.name == chosen).unwrap_or(&pages[0]).clone()
    }
    fn name(&self) -> &'static str {
        self.current().doc.name
    }
    /// In groups, with their names.
    fn groups(&self) -> Vec<(&'static str, Vec<&'static str>)> {
        grouped(&found(docs::pages(self.kit()), &self.query.get()))
    }
    fn names(&self) -> Vec<&'static str> {
        self.groups().into_iter().flat_map(|group| group.1).collect()
    }
    /// One of them has to, though the chosen one is filtered out.
    fn takes_focus(&self, own: &'static str) -> bool {
        let (names, name) = (self.names(), self.name());
        if names.contains(&name) { own == name } else { names.first() == Some(&own) }
    }
    fn part(&self, name: &'static str) -> ElementRef {
        let mut refs = self.refs.borrow_mut();
        if let Some((_, part)) = refs.iter().find(|(n, _)| *n == name) {
            return part.clone();
        }
        let part = ElementRef::default();
        refs.push((name, part.clone()));
        part
    }
    fn move_by(&self, event: &Event) {
        let names = self.names();
        let Some(last) = names.len().checked_sub(1) else { return };
        let at = names.iter().position(|n| *n == self.name());
        let to = match (&*event.key.key, at) {
            ("ArrowDown", Some(at)) => (at + 1).min(last),
            ("ArrowUp", Some(at)) => at.saturating_sub(1),
            ("ArrowDown" | "ArrowUp" | "Home", _) => 0,
            ("End", _) => last,
            _ => return,
        };
        event.prevent_default();
        self.chosen.set(names[to].to_owned());
        // Only the chosen one takes the focus, and it has to know that it is.
        reactive::flush();
        self.part(names[to]).focus();
    }
    /// Enter in the field takes the best one.
    fn take_first(&self, event: &Event) -> bool {
        if &*event.key.key == "Enter"
            && !self.query.with(|q| q.trim().is_empty())
            && let Some(page) = found(docs::pages(self.kit()), &self.query.get()).first()
        {
            event.prevent_default();
            self.chosen.set(page.doc.name.to_owned());
            return true;
        }
        false
    }
}

#[view]
impl View for Browser {
    type Props = BrowserProps;
    fn render(&self, props: Props<BrowserProps>) -> Template {
        let places = untracked(|| Places::new(props.settings(), props.chosen(), Value::default()));
        let menu = untracked(|| props.menu());
        template! {
            <box style={WINDOW}>
                <box style={ASIDE}><Side settings={places.settings.clone()} chosen={places.chosen.clone()} /></box>
                {menu.get().then(|| template! {
                    <layer modal label="Components" style={SHADE} on:dismiss={|_| menu.set(false)}>
                        <box style={DRAWER}>
                            <Side
                                settings={places.settings.clone()} chosen={places.chosen.clone()}
                                is_menu on:choose={|_| menu.set(false)}
                            />
                        </box>
                    </layer>
                })}
                <box style={MAIN}>
                    <box style={TOP}>
                        <button label="Components" expanded={menu.get()} style={MENU} on:click={|_| menu.set(true)}>
                            <icon src={icons::menu()} style={MENU_ICON} />
                        </button>
                    </box>
                    // A new one for each component, so that it begins at its top.
                    {repeat([(places.kit(), places.name())], |k| *k, |(kit, _)| template! {
                        <Explained page={places.current()} kit={kit} settings={places.settings.clone()} />
                    })}
                </box>
            </box>
        }
    }
}

#[derive(Props)]
pub struct SideProps {
    pub settings: Settings,
    pub chosen: Value<String>,
    /// What is in the field.
    #[prop(default)]
    pub query: Value<String>,
    /// Told when a component was chosen by a click or with Enter.
    #[prop(default)]
    pub on_choose: Callback,
    /// It has opened over the page, and takes the focus. The field does not, or a phone would bring up its keyboard.
    #[prop(default)]
    pub is_menu: bool,
}
/// The navigation: every component of the kit in groups, with a field that finds one. Below it is what the window
/// looks like.
#[derive(Default)]
pub struct Side;
#[view]
impl View for Side {
    type Props = SideProps;
    fn render(&self, props: Props<SideProps>) -> Template {
        let places = untracked(|| Places::new(props.settings(), props.chosen(), props.query()));
        template! {
            <box style={SIDE}>
                <box style={UNDER_BUTTONS} />
                <box style={FIND} on:keydown={|e| if places.take_first(e) { props.on_choose().call(()) }}>
                    {finder(places.kit(), places.query.clone())}
                </box>
                <box role="navigation" label="Components" style={LIST} on:keydown={|e| places.move_by(e)}>
                    {places.names().is_empty().then(|| template! { <text role="status" style={[SMALL, NOTHING]}>"Nothing is called that."</text> })}
                    {repeat(places.groups(), |g| g.clone(), |(group, names)| template! {
                        <text style={GROUP}>{group}</text>
                        {repeat(names.clone(), |n| *n, |own| template! {
                            <button
                                ref={places.part(own)} checked={places.name() == own} focusable={places.takes_focus(own)}
                            autofocus={props.is_menu() && places.takes_focus(own)}
                                style={[PLACE, if places.name() == own { HERE } else { Style::NONE }]}
                                on:click={|_| { places.chosen.set(own.to_owned()); props.on_choose().call(()) }}
                            >{own}</button>
                        })}
                    })}
                </box>
                {match places.kit() {
                    0 => template! { <apple::Options settings={places.settings.clone()} /> },
                    1 => template! { <material::Options settings={places.settings.clone()} /> },
                    2 => template! { <fluent::Options settings={places.settings.clone()} /> },
                    _ => template! { <shadcn::Options settings={places.settings.clone()} /> },
                }}
            </box>
        }
    }
}

/// The field to search with, as each kit has it. shadcn has none of its own: there it is a field with an icon.
fn finder(kit: usize, query: Value<String>) -> Template {
    use earkeep_framework_apple::SearchField;
    use earkeep_framework_fluent::AutoSuggestBox;
    use earkeep_framework_material::SearchBar;
    use earkeep_framework_shadcn::TextField;
    const FIND: &str = "Find a component";
    match kit {
        0 => template! { <SearchField label={FIND} bind={query} /> },
        1 => template! { <SearchBar label={FIND} placeholder={FIND} bind={query} /> },
        // What it finds is in the list below, so it suggests nothing itself.
        2 => template! { <AutoSuggestBox label={FIND} placeholder={FIND} bare bind={query} options={Vec::new()} /> },
        _ => template! { <TextField label={FIND} placeholder={FIND} bare leading={icons::search()} bind={query} /> },
    }
}

fn grouped(pages: &[Page]) -> Vec<(&'static str, Vec<&'static str>)> {
    let of = |group: &'static str| {
        let names: Vec<_> = pages.iter().filter(|p| p.doc.group == group).map(|p| p.doc.name).collect();
        (!names.is_empty()).then_some((group, names))
    };
    GROUPS.into_iter().filter_map(of).collect()
}

impl PartialEq for Page {
    fn eq(&self, other: &Self) -> bool {
        self.doc == other.doc
            && self.stories.iter().map(|s| (s.module, s.name)).eq(other.stories.iter().map(|s| (s.module, s.name)))
    }
}

#[derive(Props)]
pub struct ExplainedProps {
    pub page: Page,
    pub kit: usize,
    pub settings: Settings,
}

/// Everything about one component.
#[derive(Default)]
pub struct Explained;
#[view]
impl View for Explained {
    type Props = ExplainedProps;
    fn render(&self, props: Props<ExplainedProps>) -> Template {
        let (page, kit) = untracked(|| (props.page(), props.kit()));
        let doc = page.doc;
        // Too long to stand before what it shows, which has it below.
        let is_example = doc.group == EXAMPLES;
        let used = usage(&page, kit);
        let copied = used.clone();
        let stories: Vec<_> = page.stories.iter().map(|s| Of(s)).collect();
        let states: Vec<_> = Forced::ALL.into_iter().filter(|s| state(kit, doc.name, *s).is_some()).collect();
        template! {
            <box role="main" label={doc.name} style={SCROLL}>
                <box style={HEAD}>
                    <text style={SMALL}>{format!("{} · {}", KITS[kit], doc.group)}</text>
                    <text role="heading" style={TITLE}>{doc.name}</text>
                    <text style={WHAT}>{plain(doc.what)}</text>
                    <box role="group" label="Documentation" style={LINKS}>
                        <text style={SMALL}>{format!("{}:", SITES[kit].title)}</text>
                        {repeat(pages_about(kit, doc.name), |l| l.url, |l| template! {
                            <button role="link" style={LINKED} on:click={|e| e.open(l.url)}>
                                {l.title}<icon src={icons::outside()} style={LINK_ICON} />
                            </button>
                        })}
                    </box>
                </box>
                {(!doc.when.is_empty()).then(|| template! {
                    <box style={ABOUT}><text role="heading" style={HEADING}>{if is_example { "Good to know" } else { "When to use it" }}</text><text style={BODY}>{plain(doc.when)}</text></box>
                })}
                {(!doc.keys.is_empty()).then(|| template! {
                    <box style={ABOUT}><text role="heading" style={HEADING}>"Keyboard"</text><text style={BODY}>{plain(doc.keys)}</text></box>
                })}
                {(!is_example).then(|| template! {
                    <box style={ABOUT}>
                        <box style={LINE}>
                            <text role="heading" style={HEADING}>"How to use it"</text>
                            <Copy text={copied.clone()} label="Copy the code" />
                        </box>
                        <text style={CODE}>{used.clone()}</text>
                    </box>
                })}
                {(!states.is_empty()).then(|| template! {
                    <box style={ABOUT}>
                        <text role="heading" style={HEADING}>"States"</text>
                        <box style={STATES}>
                            {repeat(states.clone(), |s| *s, |forced| template! {
                                <State component={doc.name} kit={kit} forced={forced} settings={props.settings()} />
                            })}
                        </box>
                    </box>
                })}
                <text role="heading" style={HEADING}>{if stories.len() == 1 { "Example" } else { "Variants and examples" }}</text>
                <box style={STORIES}>
                    {repeat(stories.clone(), |s| *s, |story| template! { <Shows story={story} settings={props.settings()} /> })}
                </box>
            </box>
        }
    }
}

/// Where the original is described, or else what there is instead.
fn pages_about(kit: usize, component: &str) -> Vec<Link> {
    match links(kit, component) {
        [] => vec![Link { title: "All components", ..SITES[kit] }],
        all => all.to_vec(),
    }
}

/// Without the marks around code, as a text has one font.
fn plain(text: &str) -> String {
    text.replace('`', "")
}

/// The first example as it stands in an app, with its import.
fn usage(page: &Page, kit: usize) -> String {
    let Example { mut code, names, helpers, .. } = page.stories.first().map(|s| example(s)).unwrap_or_default();
    // Long ones only make something to look at, and stand with the example.
    if (1..=24).contains(&helpers.lines().count()) {
        code = format!("{code}\n\n{helpers}");
    }
    match &names[..] {
        [] => code,
        [one] => format!("use {}::{one};\n\n{code}", CRATES[kit]),
        many => format!("use {}::{{{}}};\n\n{code}", CRATES[kit], many.join(", ")),
    }
}

#[derive(Props)]
pub struct CopyProps {
    text: String,
    label: String,
}
/// Puts some code on the clipboard, and says so for a while.
#[derive(Default)]
pub struct Copy {
    times: Value<u32>,
    is_done: Value<bool>,
}
#[view]
impl View for Copy {
    type Props = CopyProps;
    fn connected(self: Rc<Self>, life: Life) {
        let own = life.clone();
        life.effect(move || {
            if self.times.get() > 0 {
                self.is_done.set(true);
                let (this, now) = (self.clone(), self.times.get());
                own.after(Duration::from_secs(2), move || {
                    if this.times.get() == now {
                        this.is_done.set(false);
                    }
                });
            }
        });
    }
    fn render(self: Rc<Self>, props: Props<CopyProps>) -> Template {
        template! {
            <button label={if self.is_done.get() { "Copied".to_owned() } else { props.label() }} style={QUIET} on:click={|e| { e.copy(&props.text()); self.times.update(|n| *n += 1) }}>
                {if self.is_done.get() { "Copied" } else { "Copy" }}
            </button>
        }
    }
}

/// A story is the same as itself.
#[derive(Clone, Copy)]
pub struct Of(&'static Entry);
impl PartialEq for Of {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}
impl Eq for Of {}
impl std::hash::Hash for Of {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (self.0.module, self.0.name).hash(state);
    }
}

#[derive(Props)]
pub struct ShowsProps {
    story: Of,
    settings: Settings,
}
/// A story in a window of its own, so that what opens stays in it, with its code below.
#[derive(Default)]
pub struct Shows {
    tree: Tree,
    root: RefCell<Option<Root>>,
    is_open: Value<bool>,
    button: ElementRef,
}
#[view]
impl View for Shows {
    type Props = ShowsProps;
    fn render(self: Rc<Self>, props: Props<ShowsProps>) -> Template {
        let entry = untracked(|| props.story()).0;
        let AnyStory { template, size, .. } = untracked(|| (entry.make)());
        self.root.replace(Some(Root::new(&self.tree, &Store::root("story", |_| ()), template)));
        let (width, height) = size.unwrap_or((500.0, 200.0));
        let Example { note, code, helpers, .. } = example(entry);
        let code = if helpers.is_empty() { code } else { format!("{code}\n\n{helpers}") };
        let copied = code.clone();
        template! {
            <box style={[STORY, css! { width: {width + 2.0}px; }]}>
                <box style={LINE}>
                    <text style={LABEL}>{entry.label}</text>
                    {self.is_open.get().then(|| template! { <Copy text={copied.clone()} label={format!("Copy the code of {}", entry.label)} /> })}
                    <button
                        ref={self.button} label={format!("Code of {}", entry.label)} expanded={self.is_open.get()} style={QUIET}
                        on:click={|_| self.is_open.update(|on| *on = !*on)}
                    >{if self.is_open.get() { "Hide the code" } else { "Code" }}</button>
                </box>
                {(!note.is_empty()).then(|| template! { <text style={BODY}>{plain(&note)}</text> })}
                // Tab goes around in what is shown. Escape that it has no use for leaves it.
                <box on:keydown={|e| if &*e.key.key == "Escape" { self.button.focus() }}>
                    <Themed tree={self.tree.clone()} settings={props.settings()} />
                    <embed tree={self.tree.clone()} label={entry.label} focusable style={[EMBED, css! { height: {height + 2.0}px; }]} />
                </box>
                {self.is_open.get().then(|| template! { <text style={CODE}>{code.clone()}</text> })}
            </box>
        }
    }
}

#[derive(Props)]
pub struct ThemedProps {
    tree: Handle,
    settings: Settings,
}
/// Two of these are the same if they are of one tree.
#[derive(Clone)]
pub struct Handle(Tree);
impl PartialEq for Handle {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl From<Tree> for Handle {
    fn from(tree: Tree) -> Self {
        Self(tree)
    }
}
/// Keeps what is embedded in the colours of the window.
#[derive(Default)]
pub struct Themed;
#[view]
impl View for Themed {
    type Props = ThemedProps;
    fn render(&self, props: Props<ThemedProps>) -> Template {
        template! {
            {{
                props.tree().0.set_theme(props.settings().theme());
                Template::Fragment(Vec::new())
            }}
        }
    }
}

/// What a pointer and a keyboard do to a control.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Forced {
    Normal,
    Hovered,
    Pressed,
    Focused,
    Disabled,
}
impl Forced {
    const ALL: [Self; 5] = [Self::Normal, Self::Hovered, Self::Pressed, Self::Focused, Self::Disabled];
}

/// A control in one state, if the component has such.
fn state(kit: usize, component: &str, forced: Forced) -> Option<Template> {
    let is_disabled = forced == Forced::Disabled;
    match kit {
        0 => apple::state(component, is_disabled),
        1 => material::state(component, is_disabled),
        2 => fluent::state(component, is_disabled),
        _ => shadcn::state(component, is_disabled),
    }
}
/// What there is to press in it, and where.
fn control(tree: &Tree) -> Option<Point> {
    let (mut at, all) = (None, tree.semantics());
    all.walk(&mut |s| {
        if s.focusable && at.is_none() {
            at = Some(s.bounds.center());
        }
    });
    at
}

#[derive(Props)]
pub struct StateProps {
    component: &'static str,
    kit: usize,
    forced: Forced,
    settings: Settings,
}
/// A control held in a state by input of its own. The pointer of the window does not reach it.
#[derive(Default)]
pub struct State {
    tree: Tree,
    root: RefCell<Option<Root>>,
    forced: Cell<Option<Forced>>,
    size: Cell<(f32, f32)>,
}
#[view]
impl View for State {
    type Props = StateProps;
    fn connected(self: Rc<Self>, life: Life) {
        life.after(Duration::ZERO, move || {
            // It gets its size only once it is in sight, and has to know where things are before that.
            self.tree.resize(self.size.get(), 1.0);
            self.tree.frame();
            let Some(at) = control(&self.tree) else { return };
            match self.forced.get() {
                Some(Forced::Hovered) => self.tree.pointer_moved(at, Modifiers::NONE),
                Some(Forced::Pressed) => {
                    self.tree.pointer_moved(at, Modifiers::NONE);
                    self.tree.pointer_pressed(at, Button::Left, Modifiers::NONE);
                }
                Some(Forced::Focused) => self.tree.focus_next(false),
                _ => {}
            }
        });
    }
    fn render(self: Rc<Self>, props: Props<StateProps>) -> Template {
        let (component, kit, forced) = untracked(|| (props.component(), props.kit(), props.forced()));
        self.forced.set(Some(forced));
        // Fields are as wide as there is room.
        let is_wide = ["Text field", "Number field", "Select", "Slider"].contains(&component);
        let held = template! { <box style={[HELD, if is_wide { FILLED } else { Style::NONE }]}>{state(kit, component, forced)}</box> };
        self.root.replace(Some(Root::new(&self.tree, &Store::root("state", |_| ()), held)));
        let (width, height) = match component {
            "Text field" | "Number field" | "Select" => (150.0, 110.0),
            "Radio group" => (130.0, 120.0),
            // Room above for the value that some show while they are held.
            "Slider" => (150.0, 130.0),
            "Segmented" | "Tabs" => (150.0, 80.0),
            _ => (130.0, 80.0),
        };
        self.size.set((width, height));
        // With its edge around it.
        let size = css! { width: {width + 2.0}px; height: {height + 2.0}px; };
        template! {
            <box style={HOLD}>
                <Themed tree={self.tree.clone()} settings={props.settings()} />
                <embed tree={self.tree.clone()} label={format!("{component}, {forced:?}")} style={[EMBED, INERT, size.clone()]} />
                <text style={SMALL}>{format!("{forced:?}")}</text>
            </box>
        }
    }
}

const SIDE: Style = css! {
    display: flex; flex-direction: column; flex: 1; min-width: 0; min-height: 0; border-right: 1px solid $border; background: $paper;
};
/// Beside a page that is wide enough for the examples, which most are 500 pixels wide. Else it opens over the page.
const ASIDE: Style = css! { display: flex; flex-shrink: 0; width: 240px; @media (max-width: 800px) { display: none; } };
/// The navigation over the page, where there is no room beside it.
const SHADE: Style = css! {
    display: flex; background: #00000066; transition: opacity 200ms ease; @starting { opacity: 0; } @leaving { opacity: 0; }
};
/// Its ground goes on under the bars of a phone.
const DRAWER: Style = css! {
    display: flex; width: 280px; max-width: 85%; background: $paper; padding-top: env(safe-area-inset-top);
    padding-bottom: env(safe-area-inset-bottom); padding-left: env(safe-area-inset-left);
    transition: transform 250ms ease-out; @starting { transform: translate(-100%, 0px); } @leaving { transform: translate(-100%, 0px); }
};
/// Room for the buttons of Windows, which are on this side, in the same way. Where the navigation is in a menu, all
/// buttons are over this, and its own is beside them.
const TOP: Style = css! {
    display: flex; align-items: center; flex-shrink: 0; height: env(titlebar-height); max-height: env(titlebar-inset-right); app-region: drag;
    @media (max-width: 800px) {
        max-height: none; height: max(48px, env(titlebar-height)); padding-left: max(8px, env(titlebar-inset-left)); border-bottom: 1px solid $border;
    }
};
const MENU: Style = css! {
    display: none; align-items: center; justify-content: center; width: 40px; height: 40px; border-radius: 8px; cursor: default;
    &:hover { background: $soft; } &:focus-visible { outline: 2px solid $accent; outline-offset: -2px; }
    @media (max-width: 800px) { display: flex; }
};
const MENU_ICON: Style = css! { width: 20px; height: 20px; color: $ink; };
/// Room for the buttons of macOS, which are on this side. Those of Windows are on the other one, and take nothing here:
/// the strip is no higher than what they take on the left is wide.
const UNDER_BUTTONS: Style =
    css! { flex-shrink: 0; height: env(titlebar-height); max-height: env(titlebar-inset-left); app-region: drag; };
const FIND: Style = css! { flex-shrink: 0; padding: 12px; app-region: drag; };
/// The keyboard of a phone lies over its end and what is below it, so there is room to scroll that much further.
const LIST: Style = css! { display: flex; flex-direction: column; flex: 1; min-height: 0; padding: 0 8px; padding-bottom: max(12px, env(keyboard-inset-height)); overflow-y: auto; };
const GROUP: Style = css! { flex-shrink: 0; padding: 14px 8px 4px; font-family: $sans; font-size: 12px; font-weight: 600; color: $text-2; };
const PLACE: Style = css! {
    flex-shrink: 0; justify-content: flex-start; height: 28px; padding: 0 8px; border-radius: 6px; font-family: $sans; font-size: 13px;
    color: $ink; cursor: default; &:hover { background: $soft; } &:focus-visible { outline: 2px solid $accent; outline-offset: -2px; }
};
const HERE: Style = css! { background: $soft; font-weight: 600; };
const NOTHING: Style = css! { padding: 12px 8px; };
const SCROLL: Style = css! {
    display: flex; flex-direction: column; gap: 24px; flex: 1; min-height: 0; padding: 0 28px; padding-bottom: max(48px, env(keyboard-inset-height)); overflow-y: auto;
    @media (max-width: 560px) { padding-left: 16px; padding-right: 16px; }
};
/// The window can be moved by it, as there is no bar above it on macOS.
const HEAD: Style =
    css! { display: flex; flex-direction: column; flex-shrink: 0; gap: 6px; padding-top: 20px; app-region: drag; };
const LINKS: Style = css! { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 12px; };
const LINKED: Style = css! {
    display: flex; align-items: center; gap: 2px; height: 24px; border-radius: 4px; font-family: $sans; font-size: 13px; color: $ink;
    text-decoration: underline; cursor: pointer; &:hover { color: $text-2; } &:focus-visible { outline: 2px solid $accent; outline-offset: 2px; }
};
const LINK_ICON: Style = css! { width: 14px; height: 14px; color: $text-2; };
const ABOUT: Style = css! { display: flex; flex-direction: column; flex-shrink: 0; gap: 8px; };
const TITLE: Style = css! { font-family: $sans; font-size: 28px; font-weight: 700; color: $ink; };
const WHAT: Style = css! { max-width: 680px; font-family: $sans; font-size: 16px; line-height: 24px; color: $ink; };
const HEADING: Style = css! { flex-shrink: 0; font-family: $sans; font-size: 15px; font-weight: 600; color: $ink; };
const BODY: Style = css! { max-width: 680px; font-family: $sans; font-size: 14px; line-height: 21px; color: $text-2; };
const SMALL: Style = css! { font-family: $sans; font-size: 12px; color: $text-2; };
const LABEL: Style = css! { flex: 1; font-family: $sans; font-size: 13px; font-weight: 600; color: $ink; };
const LINE: Style = css! { display: flex; align-items: center; gap: 8px; min-height: 24px; };
const CODE: Style = css! {
    flex-shrink: 0; padding: 12px 14px; border: 1px solid $border; border-radius: 8px; background: $soft; font-family: $mono; font-size: 12px;
    line-height: 18px; color: $ink; white-space: pre-wrap;
};
const QUIET: Style = css! {
    height: 24px; padding: 0 8px; border-radius: 6px; font-family: $sans; font-size: 12px; color: $text-2; cursor: default;
    &:hover { background: $soft; color: $ink; } &:focus-visible { outline: 2px solid $accent; }
};
const STATES: Style = css! { display: flex; flex-wrap: wrap; gap: 12px; };
const HOLD: Style = css! { display: flex; flex-direction: column; gap: 6px; };
const HELD: Style = css! {
    display: flex; flex-direction: column; align-items: center; justify-content: center; height: 100%; padding: 12px; background: $paper;
};
const FILLED: Style = css! { align-items: stretch; };
const STORIES: Style =
    css! { display: flex; flex-wrap: wrap; align-items: flex-start; flex-shrink: 0; gap: 28px 24px; };
const STORY: Style = css! { display: flex; flex-direction: column; flex-shrink: 0; gap: 8px; max-width: 100%; };
const EMBED: Style = css! { width: 100%; border: 1px solid $border; border-radius: 10px; overflow: hidden; };
const INERT: Style = css! { pointer-events: none; };
