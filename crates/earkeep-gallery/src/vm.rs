use crate::comments::{Comment, CommentStore, stamp};
use earkeep_framework::{
    prelude::*,
    stories::{self, Entry, Titled},
};

/// The app's two looks.
pub struct Themes {
    pub light: fn() -> Theme,
    pub dark: fn() -> Theme,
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
        Self { light: Theme::light, dark: Theme::dark }
    }
}

/// A group of stories in the sidebar.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GroupRow {
    pub index: usize,
    pub title: &'static str,
    pub count: usize,
    pub chosen: bool,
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
impl PartialEq for StoryRef {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}

#[view_model]
pub trait GalleryViewModel {
    fn groups(&self) -> Vec<GroupRow>;
    fn stories(&self) -> Vec<StoryRef>;
    fn title(&self) -> String;
    fn search(&self) -> &Value<String>;
    fn dark(&self) -> &Value<bool>;
    fn narrow(&self) -> &Value<bool>;
    fn theme(&self) -> Theme;
    fn choose(&self, index: usize);

    /// A click on a story comments on what is there and does not press it.
    fn commenting(&self) -> bool;
    fn toggle_commenting(&self);
    /// Closes the card, or else leaves comment mode. Returns whether there was either.
    fn escape(&self) -> bool;
    /// Those of the group on show.
    fn comments(&self) -> Vec<Numbered>;
    fn count(&self) -> usize;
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
    chosen: Value<usize>,
    search: Value<String>,
    dark: Value<bool>,
    narrow: Value<bool>,
    themes: Rc<Themes>,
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
    pub fn new(themes: Rc<Themes>, store: Rc<dyn CommentStore>) -> Self {
        Self {
            // What is linked into the program does not change while it runs.
            all: Vec::leak(stories::all()),
            chosen: Value::new(0),
            search: Value::default(),
            dark: Value::default(),
            narrow: Value::default(),
            themes,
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
        self.look();
        life.every(LOOK_EVERY, move || self.look());
    }
}

impl GalleryVm {
    fn look(&self) {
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
    fn groups(&self) -> Vec<GroupRow> {
        let (search, chosen) = (self.search.get().to_lowercase(), self.chosen.get());
        let comments = self.every_comment.get();
        let fits = |group: &Titled| {
            group.title.to_lowercase().contains(&search)
                || group.stories.iter().any(|s| s.label.to_lowercase().contains(&search))
        };
        let row = |(index, group): (usize, &'static Titled)| GroupRow {
            index,
            title: &group.title,
            count: group.stories.len(),
            chosen: index == chosen,
            comments: comments.iter().filter(|c| c.canvas == group.title).count(),
        };
        self.all.iter().enumerate().filter(|(_, g)| fits(g)).map(row).collect()
    }
    fn stories(&self) -> Vec<StoryRef> {
        self.all.get(self.chosen.get()).map(|g| g.stories.iter().map(|s| StoryRef(s)).collect()).unwrap_or_default()
    }
    fn title(&self) -> String {
        self.all.get(self.chosen.get()).map_or_else(|| "No stories".to_owned(), |g| g.title.clone())
    }
    fn search(&self) -> &Value<String> {
        &self.search
    }
    fn dark(&self) -> &Value<bool> {
        &self.dark
    }
    fn narrow(&self) -> &Value<bool> {
        &self.narrow
    }
    fn theme(&self) -> Theme {
        if self.dark.get() { (self.themes.dark)() } else { (self.themes.light)() }
    }
    fn choose(&self, index: usize) {
        self.chosen.set(index);
        self.show(None);
    }

    fn commenting(&self) -> bool {
        self.commenting.get()
    }
    fn toggle_commenting(&self) {
        self.commenting.update(|on| *on = !*on);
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
    fn count(&self) -> usize {
        self.every_comment.get().len()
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
        let shown = [(self.dark.get(), "dark"), (self.narrow.get(), "narrow")];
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
        self.look();
    }
    fn delete(&self) {
        let Some(card) = self.card.get() else { return };
        if let Err(error) = self.store.remove(&card.comment.id) {
            self.error.set(Some(error));
            return;
        }
        self.show(None);
        self.look();
    }
}
