//! What an app knows of a page of the web. The system draws it: the shell finds here what it is asked to do, and says
//! here what became of it.

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    fmt,
    rc::{Rc, Weak},
};

use earkeep_framework_reactive::Value;

use crate::{Tree, tree::Shared};

/// A page of the web, for a `webview`. Cheap to clone; every clone is the same page.
///
/// It lives as long as there is a handle to it: one that a ViewModel keeps goes on while its element is not there, and
/// is as it was when it comes back. It is seen in one place at a time.
#[derive(Clone)]
pub struct WebPage(Rc<State>);

struct State {
    id: u64,
    /// What it shows, or is about to.
    content: RefCell<Content>,
    orders: RefCell<Vec<Order>>,
    /// The tree that it was last put into, which draws the next frame when there is something to do.
    tree: RefCell<Weak<Shared>>,
    address: Value<String>,
    title: Value<String>,
    is_loading: Value<bool>,
    can_go_back: Value<bool>,
    can_go_forward: Value<bool>,
    error: Value<Option<String>>,
    allows: RefCell<Option<Rc<dyn Fn(&str) -> bool>>>,
    hears: RefCell<Option<Rc<dyn Fn(&str)>>>,
}

/// Where a page comes from.
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq)]
pub enum Content {
    Url(String),
    Html(String),
}

/// What the system is to do with a page.
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq)]
pub enum Order {
    Load(Content),
    Back,
    Forward,
    Reload,
    Stop,
    Run(String),
}

/// What the system says of a page.
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq)]
pub enum Heard {
    Is { address: String, title: String, is_loading: bool, can_go_back: bool, can_go_forward: bool },
    Failed(String),
    Message(String),
}

thread_local! {
    static PAGES: RefCell<HashMap<u64, Weak<State>>> = RefCell::default();
    static NEXT: Cell<u64> = const { Cell::new(1) };
}

impl Drop for State {
    fn drop(&mut self) {
        // The thread may be ending, and the list be gone.
        let _ = PAGES.try_with(|pages| pages.borrow_mut().remove(&self.id));
    }
}

impl WebPage {
    /// The page at an address, such as `https://example.com`.
    pub fn url(url: impl Into<String>) -> Self {
        Self::new(Content::Url(url.into()))
    }
    /// A page written in the app. It has no address, so links and pictures in it need whole ones.
    pub fn html(html: impl Into<String>) -> Self {
        Self::new(Content::Html(html.into()))
    }

    fn new(content: Content) -> Self {
        let id = NEXT.replace(NEXT.get() + 1);
        let address = match &content {
            Content::Url(url) => url.clone(),
            Content::Html(_) => String::new(),
        };
        let state = Rc::new(State {
            id,
            content: RefCell::new(content),
            orders: RefCell::default(),
            tree: RefCell::default(),
            address: Value::new(address),
            title: Value::default(),
            is_loading: Value::default(),
            can_go_back: Value::default(),
            can_go_forward: Value::default(),
            error: Value::default(),
            allows: RefCell::default(),
            hears: RefCell::default(),
        });
        PAGES.with_borrow_mut(|pages| pages.insert(id, Rc::downgrade(&state)));
        Self(state)
    }

    /// Asks before the page goes to another address: one that `f` returns false for is not opened. It is asked about the
    /// page itself and not about frames in it, and also about what [`go`](Self::go) opens.
    pub fn allow(self, f: impl Fn(&str) -> bool + 'static) -> Self {
        *self.0.allows.borrow_mut() = Some(Rc::new(f));
        self
    }
    /// Lets the page send texts to the app, with `window.earkeep.send("…")` in its scripts.
    ///
    /// Any site that is shown can do so. One that is not yours should not get to: see [`allow`](Self::allow).
    pub fn on_message(self, f: impl Fn(&str) + 'static) -> Self {
        *self.0.hears.borrow_mut() = Some(Rc::new(f));
        self
    }

    /// Opens an address.
    pub fn go(&self, url: impl Into<String>) {
        let url = url.into();
        self.0.address.set(url.clone());
        self.load(Content::Url(url));
    }
    /// Shows a page written in the app.
    pub fn show(&self, html: impl Into<String>) {
        self.0.address.set(String::new());
        self.load(Content::Html(html.into()));
    }
    fn load(&self, content: Content) {
        *self.0.content.borrow_mut() = content.clone();
        self.0.error.set(None);
        self.order(Order::Load(content));
    }
    pub fn back(&self) {
        self.order(Order::Back);
    }
    pub fn forward(&self) {
        self.order(Order::Forward);
    }
    pub fn reload(&self) {
        self.order(Order::Reload);
    }
    pub fn stop(&self) {
        self.order(Order::Stop);
    }
    /// Runs a script in the page as it is now. Before the page was seen for the first time, there is none to run it in,
    /// and nothing happens. What it has to say comes with [`on_message`](Self::on_message).
    pub fn run(&self, script: impl Into<String>) {
        self.order(Order::Run(script.into()));
    }
    fn order(&self, order: Order) {
        self.0.orders.borrow_mut().push(order);
        if let Some(tree) = self.0.tree.borrow().upgrade() {
            Tree(tree).request_frame();
        }
    }

    /// Where it is now, also after a link was followed. Empty for a page written in the app. As the others below, it is
    /// read live.
    pub fn address(&self) -> String {
        self.0.address.get()
    }
    pub fn title(&self) -> String {
        self.0.title.get()
    }
    pub fn is_loading(&self) -> bool {
        self.0.is_loading.get()
    }
    pub fn can_go_back(&self) -> bool {
        self.0.can_go_back.get()
    }
    pub fn can_go_forward(&self) -> bool {
        self.0.can_go_forward.get()
    }
    /// Why the last address could not be opened, in the words of the system.
    pub fn error(&self) -> Option<String> {
        self.0.error.get()
    }

    #[doc(hidden)]
    pub fn id(&self) -> u64 {
        self.0.id
    }
    #[doc(hidden)]
    pub fn find(id: u64) -> Option<Self> {
        PAGES.with_borrow(|pages| pages.get(&id)?.upgrade()).map(Self)
    }
    /// What to do, once.
    #[doc(hidden)]
    pub fn orders(&self) -> Vec<Order> {
        self.0.orders.take()
    }
    #[doc(hidden)]
    pub fn content(&self) -> Content {
        self.0.content.borrow().clone()
    }
    #[doc(hidden)]
    pub fn allows(&self, url: &str) -> bool {
        // Taken out first: it may change what it is asked by.
        let allows = self.0.allows.borrow().clone();
        allows.is_none_or(|allows| allows(url))
    }
    /// Whether it has to be asked before it goes anywhere.
    #[doc(hidden)]
    pub fn is_choosy(&self) -> bool {
        self.0.allows.borrow().is_some()
    }
    #[doc(hidden)]
    pub fn takes_messages(&self) -> bool {
        self.0.hears.borrow().is_some()
    }
    #[doc(hidden)]
    pub fn heard(&self, heard: Heard) {
        let state = &self.0;
        match heard {
            Heard::Is { address, title, is_loading, can_go_back, can_go_forward } => {
                if is_loading {
                    state.error.set(None);
                }
                state.address.set(address);
                state.title.set(title);
                state.is_loading.set(is_loading);
                state.can_go_back.set(can_go_back);
                state.can_go_forward.set(can_go_forward);
            }
            Heard::Failed(error) => state.error.set(Some(error)),
            Heard::Message(text) => {
                let hears = state.hears.borrow().clone();
                hears.into_iter().for_each(|hears| hears(&text));
            }
        }
    }
    pub(crate) fn set_tree(&self, tree: &Tree) {
        *self.0.tree.borrow_mut() = Rc::downgrade(&tree.0);
    }
}

impl PartialEq for WebPage {
    fn eq(&self, other: &Self) -> bool {
        self.0.id == other.0.id
    }
}
impl fmt::Debug for WebPage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("WebPage").field(&self.0.id).field(&*self.0.content.borrow()).finish()
    }
}
