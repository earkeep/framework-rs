use crate::{
    comments::{Comment, CommentStore, stamp},
    memory::{Memory, remember},
    search::parts,
};
use earkeep_framework::{
    prelude::*,
    stories::{self, Entry, Titled},
};
use serde::{Deserialize, Serialize};

/// The app's two looks.
pub struct Themes {
    pub light: fn() -> Theme,
    pub dark: fn() -> Theme,
    /// Whether the system is dark now.
    pub system_is_dark: Value<bool>,
    pub look: Value<Look>,
    /// What the titles of the stories on show start with.
    pub titled: &'static str,
}

impl Default for Themes {
    fn default() -> Self {
        Self::new()
    }
}
#[service]
impl Themes {
    /// The framework's own looks.
    pub fn new() -> Self {
        Self::of(Theme::light, Theme::dark)
    }
}
impl Themes {
    pub fn of(light: fn() -> Theme, dark: fn() -> Theme) -> Self {
        Self { light, dark, system_is_dark: Value::default(), look: Value::default(), titled: "" }
    }
    pub fn is_dark(&self) -> bool {
        match self.look.get() {
            Look::System => self.system_is_dark.get(),
            look => look == Look::Dark,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Look {
    #[default]
    System,
    Light,
    Dark,
}

/// A canvas on the index.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CanvasRow {
    pub title: String,
    pub count: usize,
    pub rows: Vec<&'static str>,
    /// How many comments are open on its stories.
    pub comments: usize,
}

/// A comment and its number in its group.
#[derive(Clone, Debug, PartialEq)]
pub struct Numbered {
    pub number: usize,
    pub comment: Comment,
}

/// The one comment that is being read or written.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub comment: Comment,
    /// `None` for one that is not saved yet.
    pub number: Option<usize>,
    pub editing: bool,
}

/// Deleting a file resolves its comment, which should show soon.
const LOOK_EVERY: Duration = Duration::from_secs(1);

/// A story is the same one if it is written in the same place.
#[derive(Clone, Copy)]
pub struct StoryRef(pub &'static Entry);
impl std::fmt::Debug for StoryRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0.name)
    }
}
impl PartialEq for StoryRef {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}

#[view_model]
pub trait GalleryViewModel {
    /// Every canvas, group by group.
    fn canvases(&self) -> Vec<CanvasRow>;
    /// The canvas on show, or nothing on the index.
    fn canvas(&self) -> Option<&'static Titled>;
    fn canvas_named(&self, title: &str) -> Option<&'static Titled>;
    /// Its title, or an empty one.
    fn title(&self) -> String;
    fn go(&self, title: Option<String>);
    /// To the next canvas, or the previous one.
    fn step(&self, by: isize);

    fn look(&self) -> &Value<Look>;
    /// From light to dark, or back.
    fn flip(&self);
    fn narrow(&self) -> &Value<bool>;
    /// What the stories are drawn with.
    fn theme(&self) -> Theme;

    /// A click on a story comments on what is there.
    fn commenting(&self) -> bool;
    fn set_commenting(&self, on: bool);
    /// Closes the card, or else leaves comment mode. Returns whether there was either.
    fn escape(&self) -> bool;
    /// Those of the canvas on show.
    fn comments(&self) -> Vec<Numbered>;
    fn card(&self) -> Option<Card>;
    fn error(&self) -> Option<String>;
    /// What is typed into the card.
    fn text(&self) -> &Value<String>;
    fn copy(&self) -> &Value<String>;
    /// Opens a card for a new comment, unless one with something in it is open.
    fn begin(&self, comment: Comment);
    fn open(&self, id: String);
    fn edit(&self);
    fn cancel(&self);
    fn save(&self);
    fn delete(&self);
}

pub struct GalleryVm {
    all: &'static [Titled],
    chosen: Value<Option<usize>>,
    narrow: Value<bool>,
    themes: Rc<Themes>,
    memory: Rc<dyn Memory>,
    store: Rc<dyn CommentStore>,
    every_comment: Value<Vec<Comment>>,
    commenting: Value<bool>,
    card: Value<Option<Card>>,
    error: Value<Option<String>>,
    text: Value<String>,
    copy: Value<String>,
}

#[service]
impl GalleryVm {
    pub fn new(themes: Rc<Themes>, store: Rc<dyn CommentStore>, memory: Rc<dyn Memory>) -> Self {
        let mut all = stories::all();
        all.retain(|t| t.title.starts_with(themes.titled));
        // As one reads an app: its screens, the dialogs over them, then what they are made of.
        let order = ["Screens", "Dialogs", "Components"];
        all.sort_by_key(|t| {
            let group = parts(&t.title).0.to_owned();
            (order.iter().position(|o| *o == group).unwrap_or(order.len()), group)
        });
        let picks = memory.read();
        themes.look.set(picks.look);
        Self {
            chosen: Value::new(picks.canvas.and_then(|c| all.iter().position(|t| t.title == c))),
            // What is linked into the program does not change while it runs.
            all: Vec::leak(all),
            narrow: Value::new(picks.narrow),
            themes,
            memory,
            store,
            every_comment: Value::default(),
            commenting: Value::default(),
            card: Value::default(),
            error: Value::default(),
            text: Value::default(),
            copy: Value::default(),
        }
    }
    fn start(self: Rc<Self>, life: Life) {
        self.look_for_comments();
        let this = self.clone();
        life.effect(move || {
            let (canvas, look, narrow) = (this.canvas().map(|t| t.title.clone()), this.look().get(), this.narrow.get());
            remember(&*this.memory, |p| (p.canvas, p.look, p.narrow) = (canvas, look, narrow));
        });
        life.every(LOOK_EVERY, move || self.look_for_comments());
    }
}

impl GalleryVm {
    fn look_for_comments(&self) {
        let mut all = self.store.list();
        all.sort_by(|a, b| (&a.created_at, &a.id).cmp(&(&b.created_at, &b.id)));
        if all == self.every_comment.get() {
            return;
        }
        // Resolved while it was open. What is being written to it stays.
        let gone = |card: &Card| card.number.is_some() && !card.editing && all.iter().all(|c| c.id != card.comment.id);
        if self.card.get().as_ref().is_some_and(gone) {
            self.card.set(None);
        }
        self.every_comment.set(all);
    }
    fn show(&self, card: Option<Card>) {
        if let Some(Card { comment, .. }) = &card {
            self.text.set(comment.comment.clone());
            self.copy.set(comment.proposed_text.clone().or(comment.target.text.clone()).unwrap_or_default());
        }
        self.error.set(None);
        self.card.set(card);
    }
    /// The text that the card proposes for the element, if it is another one.
    fn proposed(&self, comment: &Comment) -> Option<String> {
        let text = self.copy.get().split_whitespace().collect::<Vec<_>>().join(" ");
        (comment.target.copy && !text.is_empty() && Some(&text) != comment.target.text.as_ref()).then_some(text)
    }
}

impl GalleryViewModel for GalleryVm {
    #[computed]
    fn canvases(&self) -> Vec<CanvasRow> {
        let comments = self.every_comment.get();
        let row = |t: &Titled| CanvasRow {
            title: t.title.clone(),
            count: t.stories.len(),
            rows: t.rows.iter().map(|(label, _)| *label).collect(),
            comments: comments.iter().filter(|c| c.canvas == t.title).count(),
        };
        self.all.iter().map(row).collect()
    }
    fn canvas(&self) -> Option<&'static Titled> {
        self.all.get(self.chosen.get()?)
    }
    fn canvas_named(&self, title: &str) -> Option<&'static Titled> {
        self.all.iter().find(|t| t.title == title)
    }
    fn title(&self) -> String {
        self.canvas().map(|t| t.title.clone()).unwrap_or_default()
    }
    fn go(&self, title: Option<String>) {
        let to = title.and_then(|title| self.all.iter().position(|t| t.title == title));
        if to == self.chosen.get() {
            return;
        }
        self.show(None);
        if to.is_none() {
            self.commenting.set(false);
        }
        self.chosen.set(to);
    }
    fn step(&self, by: isize) {
        let count = self.all.len() as isize;
        if count > 0 {
            // From the index, forwards to the first and backwards to the last.
            let at = self.chosen.get().map_or(if by > 0 { -1 } else { 0 }, |i| i as isize);
            self.go(Some(self.all[(at + by).rem_euclid(count) as usize].title.clone()));
        }
    }

    fn look(&self) -> &Value<Look> {
        &self.themes.look
    }
    fn flip(&self) {
        self.themes.look.set(if self.themes.is_dark() { Look::Light } else { Look::Dark });
    }
    fn narrow(&self) -> &Value<bool> {
        &self.narrow
    }
    fn theme(&self) -> Theme {
        if self.themes.is_dark() { (self.themes.dark)() } else { (self.themes.light)() }
    }

    fn commenting(&self) -> bool {
        self.commenting.get()
    }
    fn set_commenting(&self, on: bool) {
        if !on {
            self.show(None);
        }
        self.commenting.set(on && self.chosen.get().is_some());
    }
    fn escape(&self) -> bool {
        if self.card.get().is_some() {
            self.show(None);
            return true;
        }
        let was = self.commenting.get();
        self.commenting.set(false);
        was
    }
    #[computed]
    fn comments(&self) -> Vec<Numbered> {
        let (title, all) = (self.title(), self.every_comment.get());
        let here = all.into_iter().filter(|c| c.canvas == title);
        here.enumerate().map(|(i, comment)| Numbered { number: i + 1, comment }).collect()
    }
    fn card(&self) -> Option<Card> {
        self.card.get()
    }
    fn error(&self) -> Option<String> {
        self.error.get()
    }
    fn text(&self) -> &Value<String> {
        &self.text
    }
    fn copy(&self) -> &Value<String> {
        &self.copy
    }
    fn begin(&self, comment: Comment) {
        let busy = |card: Card| {
            let old = &card.comment;
            card.editing && (self.text.get().trim() != old.comment || self.proposed(old) != old.proposed_text)
        };
        if self.card.get().is_some_and(busy) {
            return;
        }
        let (id, created_at) = stamp();
        let shown = [(self.themes.is_dark(), "dark"), (self.narrow.get(), "narrow")];
        let shown_as = shown.into_iter().filter(|(on, _)| *on).map(|(_, name)| name.to_owned()).collect();
        let comment = Comment { id, created_at, canvas: self.title(), shown_as, ..comment };
        self.show(Some(Card { comment, number: None, editing: true }));
    }
    fn open(&self, id: String) {
        let is_open = self.card.get().is_some_and(|c| c.comment.id == id);
        let found = self.comments().into_iter().find(|c| c.comment.id == id && !is_open);
        self.show(found.map(|c| Card { comment: c.comment, number: Some(c.number), editing: false }));
    }
    fn edit(&self) {
        self.show(self.card.get().map(|card| Card { editing: true, ..card }));
    }
    fn cancel(&self) {
        self.show(self.card.get().filter(|c| c.number.is_some() && c.editing).map(|c| Card { editing: false, ..c }));
    }
    fn save(&self) {
        let Some(card) = self.card.get() else { return };
        let (comment, proposed_text) = (self.text.get().trim().to_owned(), self.proposed(&card.comment));
        if comment.is_empty() && proposed_text.is_none() {
            return;
        }
        let comment = Comment { comment, proposed_text, ..card.comment };
        if let Err(error) = self.store.save(&comment) {
            self.error.set(Some(error));
            return;
        }
        self.show(card.number.is_some().then_some(Card { comment, number: card.number, editing: false }));
        self.look_for_comments();
    }
    fn delete(&self) {
        let Some(card) = self.card.get() else { return };
        if let Err(error) = self.store.remove(&card.comment.id) {
            self.error.set(Some(error));
            return;
        }
        self.show(None);
        self.look_for_comments();
    }
}
