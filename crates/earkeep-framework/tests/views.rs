//! Views, ViewModels and containers through the macros, as an app uses them.

use std::cell::Cell;

use earkeep_framework::{container::Container, prelude::*, testing::mount, testing::mount_plain};

pub struct Todo {
    pub id: u32,
    pub title: Value<String>,
    pub done: Value<bool>,
}

pub trait TodoApi {
    fn list(&self) -> Task<Vec<Rc<Todo>>>;
}
#[derive(Default)]
pub struct FakeApi;
#[service]
impl FakeApi {
    pub fn new() -> Self {
        Self
    }
}
impl TodoApi for FakeApi {
    fn list(&self) -> Task<Vec<Rc<Todo>>> {
        Box::pin(async {
            earkeep_framework::lifecycle::sleep(Duration::from_secs(1)).await;
            let todo = |id, title: &str| Rc::new(Todo { id, title: Value::new(title.into()), done: Value::new(false) });
            vec![todo(1, "Buy milk"), todo(2, "Write docs")]
        })
    }
}

pub struct TodoModel {
    items: List<Rc<Todo>>,
    loading: Value<bool>,
    api: Rc<dyn TodoApi>,
}
#[service]
impl TodoModel {
    pub fn new(api: Rc<dyn TodoApi>) -> Self {
        Self { items: List::default(), loading: Value::new(false), api }
    }
    fn start(self: Rc<Self>, life: Life) {
        life.spawn(async move {
            self.loading.set(true);
            self.items.replace(self.api.list().await);
            self.loading.set(false);
        });
    }
}

#[view_model]
pub trait TodoListViewModel {
    fn items(&self) -> Snapshot<Rc<Todo>>;
    fn remaining(&self) -> usize;
    fn loading(&self) -> bool;
    fn draft(&self) -> &Value<String>;
    fn add(&self);
}
pub struct TodoListVm {
    draft: Value<String>,
    todos: Rc<TodoModel>,
}
#[service]
impl TodoListVm {
    pub fn new(todos: Rc<TodoModel>) -> Self {
        Self { draft: Value::default(), todos }
    }
}
impl TodoListViewModel for TodoListVm {
    fn items(&self) -> Snapshot<Rc<Todo>> {
        self.todos.items.snapshot()
    }
    fn loading(&self) -> bool {
        self.todos.loading.get()
    }
    fn draft(&self) -> &Value<String> {
        &self.draft
    }
    #[computed]
    fn remaining(&self) -> usize {
        self.items().iter().filter(|t| !t.done.get()).count()
    }
    fn add(&self) {
        let title = self.draft.take();
        let id = self.todos.items.len() as u32 + 1;
        self.todos.items.push(Rc::new(Todo { id, title: Value::new(title), done: Value::new(false) }));
    }
}

#[view_model]
pub trait TodoItemViewModel {
    fn title(&self) -> String;
    fn done(&self) -> &Value<bool>;
    fn rename(&self, to: String);
}
#[derive(Props)]
pub struct TodoItemProps {
    pub todo: Rc<Todo>,
    #[prop(default)]
    pub on_pick: Callback,
}
pub struct TodoItemVm {
    todo: Props<TodoItemProps>,
}
#[service]
impl TodoItemVm {
    pub fn new(todo: Props<TodoItemProps>) -> Self {
        Self { todo }
    }
}
impl TodoItemViewModel for TodoItemVm {
    fn title(&self) -> String {
        self.todo.todo().title.get()
    }
    fn done(&self) -> &Value<bool> {
        // Lives as long as the todo, which lives as long as this.
        thread_local!(static KEEP: &'static Value<bool> = Box::leak(Box::default()));
        KEEP.with(|k| *k)
    }
    fn rename(&self, to: String) {
        self.todo.todo().title.set(to);
    }
}

#[derive(Default)]
pub struct TodoItem {
    renders: Cell<u32>,
}
#[view]
impl View for TodoItem {
    type Vm = dyn TodoItemViewModel;
    fn render(self: Rc<Self>, vm: Rc<Self::Vm>, props: Props<TodoItemProps>) -> Template {
        self.renders.set(self.renders.get() + 1);
        let todo = props.todo();
        template! {
            <box role="listitem" label={vm.title()} style={css! { display: flex; gap: 8px; align-items: center; }}>
                <checkbox label="Done" checked={todo.done.get()} on:change={|e| todo.done.set(e.checked())} />
                <text style={[TITLE, if todo.done.get() { DONE } else { Style::NONE }]}>{vm.title()}</text>
                <button style={SMALL} label="Rename" on:click={|_| vm.rename(format!("{}!", vm.title()))}>"R"</button>
                <button style={SMALL} label="Pick" on:click={props.on_pick()}>"P"</button>
            </box>
        }
    }
}
const TITLE: Style = css! { flex: 1; font-size: 16px; };
const SMALL: Style = css! { padding: 4px 8px; };
const DONE: Style = css! { color: $text-3; text-decoration: line-through; };

#[derive(Default)]
pub struct TodoList {
    picked: Value<u32>,
}
#[view(needs(dyn TodoItemViewModel))]
impl View for TodoList {
    type Vm = dyn TodoListViewModel;
    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        template! {
            <box style={PANEL}>
                {if vm.loading() {
                    template! { <text>"Loading…"</text> }
                } else {
                    template! {
                        <form style={css! { display: flex; gap: 8px; }} on:submit={vm.add}>
                            <input label="New todo" bind={vm.draft()} style={css! { flex: 1; }} />
                            <button style={BUTTON} disabled={vm.draft().get().is_empty()}>"Add"</button>
                        </form>
                        {repeat(vm.items(), |t| t.id, |t| {
                            let id = t.id;
                            template! { <TodoItem todo={t} on:pick={|_| self.picked.set(id)} /> }
                        })}
                        <text>{vm.remaining()} " left"</text>
                        <text>{format!("picked {}", self.picked.get())}</text>
                    }
                }}
            </box>
        }
    }
}
const PANEL: Style = css! { display: flex; flex-direction: column; gap: 12px; padding: 16px; };
const BUTTON: Style = css! {
    padding: 8px 16px; border-radius: 8px; background: $accent; color: $on-accent;
    transition: background 120ms ease-out;
    &:hover { background: $accent-strong; }
    &:disabled { opacity: 0.5; }
};

container! {
    pub Test {
        needs: [],
        provides: [
            FakeApi => dyn TodoApi,
            TodoModel,
            TodoListVm => dyn TodoListViewModel,
            TodoItemVm => dyn TodoItemViewModel,
        ],
    }
}

stories! { title: "Components/Todo list" }

#[story]
fn empty() -> Story<TodoList> {
    Story::of(TodoListStub::default())
}
#[story]
fn with_items() -> Story<TodoList> {
    let todo = |id, title: &str| Rc::new(Todo { id, title: Value::new(title.into()), done: Value::new(false) });
    Story::of(TodoListStub { items: [todo(1, "A"), todo(2, "B")].into(), remaining: 2.into(), ..Default::default() })
        .nested::<TodoItem, _>(|p| TodoItemStub { title: p.todo().title.get().into(), ..Default::default() })
}
#[story(label = "Over a fake API", variant_of = with_items)]
fn from_api() -> Story<TodoList> {
    Story::real::<Test>()
}

#[test]
fn an_app_from_end_to_end() {
    let ui = mount::<TodoList, Test>(());
    assert!(ui.has_text("Loading…"));
    ui.advance(Duration::from_secs(1));
    assert!(!ui.has_text("Loading…"));
    assert!(ui.has_text("2 left"));
    assert!(ui.by_role(Role::Button, "Add").is_disabled());
    ui.by_role(Role::TextBox, "New todo").type_text("Bread");
    ui.press("Enter");
    assert!(ui.has_text("3 left"));
    assert_eq!(ui.by_role(Role::TextBox, "New todo").value(), "");
    let checks = ui.all_by_role(Role::Checkbox);
    checks[1].click();
    assert!(ui.has_text("2 left"));
    assert!(ui.all_by_role(Role::Checkbox)[1].is_checked());
    ui.all_by_role(Role::Button).iter().filter(|b| b.name() == "Rename").nth(2).unwrap().click();
    assert!(ui.has_text("Bread!"));
    ui.all_by_role(Role::Button).iter().filter(|b| b.name() == "Pick").nth(1).unwrap().click();
    assert!(ui.has_text("picked 2"));
    ui.close();
    assert_eq!(ui.tree().len(), 1, "only the window is left");
}

#[test]
fn rows_keep_their_elements_when_the_list_changes() {
    let ui = mount::<TodoList, Test>(());
    ui.advance(Duration::from_secs(1));
    let ids = || ui.all_by_role(Role::ListItem).iter().map(|r| (r.name().to_owned(), r.id())).collect::<Vec<_>>();
    let before = ids();
    let model = ui.get::<TodoListVm>().todos.clone();
    model.items.move_item(1, 0);
    ui.settle();
    let after = ids();
    assert_eq!(after, [before[1].clone(), before[0].clone()]);
    model.items.remove(0);
    ui.settle();
    assert_eq!(ids(), [before[0].clone()]);
}

#[test]
fn a_stub_counts_calls() {
    let ui = earkeep_framework::testing::mount_story(with_items().into());
    ui.by_role(Role::TextBox, "New todo").type_text("x");
    ui.by_role(Role::Button, "Add").click();
    assert_eq!(ui.stub::<TodoListStub>().add.calls(), 1);
    ui.stub::<TodoListStub>().remaining.set(7);
    ui.settle();
    assert!(ui.has_text("7 left"));
}

#[story_test(with_items)]
fn a_story_can_be_a_test(ui: Ui) {
    assert_eq!(ui.all_by_role(Role::ListItem).len(), 2);
}

#[test]
fn stories_are_found_and_sound() {
    let all = earkeep_framework::stories::all();
    assert_eq!(all[0].title, "Components/Todo list");
    let labels: Vec<_> = all[0].stories.iter().map(|s| s.label).collect();
    assert_eq!(labels, ["Empty", "With items", "Over a fake API"]);
    earkeep_framework::testing::check_all_stories(Theme::light(), Theme::dark());
}

#[derive(Props)]
pub struct CardProps {
    title: String,
    #[prop(default = 2)]
    level: u32,
    children: Children,
}
#[derive(Default)]
struct Card;
#[view]
impl View for Card {
    fn render(&self, props: Props<CardProps>) -> Template {
        template! { <box role="group" label={format!("{} {}", props.title(), props.level())}>{props.children()}</box> }
    }
}

#[derive(Default)]
struct Page {
    count: Value<u32>,
    outer: Cell<u32>,
    field: ElementRef,
}
#[view]
impl View for Page {
    fn render(self: Rc<Self>) -> Template {
        self.outer.set(self.outer.get() + 1);
        let runs = self.outer.get();
        template! {
            <Card title={format!("Card {}", self.count.get())}>
                <text>"count " {self.count.get()} ", rendered " {runs}</text>
                <input label="Kept" ref={self.field} />
            </Card>
            <button on:click={|_| self.count.update(|n| *n += 1)}>"More"</button>
            <button on:click={|_| self.field.focus()}>"Focus"</button>
            {(self.count.get() > 1).then(|| template! { <text>"many"</text> })}
            {match self.count.get() { 0 => "none".to_owned(), n => format!("some: {n}") }}
        }
    }
}

#[test]
fn only_what_read_a_value_runs_again() {
    let ui = mount_plain::<Page>(());
    ui.by_role(Role::TextBox, "Kept").type_text("typed");
    ui.by_role(Role::Button, "More").click();
    ui.by_role(Role::Button, "More").click();
    assert!(ui.has_text("count 2, rendered 1"));
    assert!(ui.has_text("many"));
    assert!(ui.has_text("some: 2"));
    assert!(ui.has_role(Role::Group, "Card 2 2"));
    assert_eq!(ui.by_role(Role::TextBox, "Kept").value(), "typed", "the element inside stayed");
    ui.by_role(Role::Button, "Focus").click();
    assert!(ui.by_role(Role::TextBox, "Kept").is_focused());
}

#[test]
fn a_page_can_be_drawn() {
    let ui = mount::<TodoList, Test>(());
    ui.advance(Duration::from_secs(1));
    ui.all_by_role(Role::Checkbox)[0].click();
    let image = ui.screenshot();
    if let Some(path) = std::env::var_os("SCREENSHOT") {
        std::fs::write(path, image.to_png()).unwrap();
    }
    assert_eq!((image.width(), image.height()), (960, 1280));
    assert_eq!(image.pixel(959, 1279), image.pixel(0, 1279), "the corners show the background");
}

const _: fn() = || {
    fn is<C: Container>() {}
    is::<Test>();
};

#[derive(Default)]
struct Notices;
#[view]
impl View for Notices {
    fn render(&self) -> Template {
        template! {
            <text role="status">"Saved"</text>
            <button style={BUTTON}>"Go"</button>
        }
    }
}

#[test]
fn text_with_a_role_keeps_its_text() {
    let ui = mount_plain::<Notices>(());
    assert!(ui.has_role(Role::Status, "Saved"));
}

#[test]
fn a_theme_is_switched_at_once() {
    let ui = mount_plain::<Notices>(());
    ui.set_theme(Theme::dark());
    let at_once = ui.scene().to_text();
    ui.advance(Duration::from_secs(1));
    assert_eq!(at_once, ui.scene().to_text());
}
