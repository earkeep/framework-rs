use crate::{
    comments::{Comment, CommentStore, stamp},
    memory::{Memory, remember},
    reload::{Building, Reload},
    search::parts,
};
use earkeep_framework::{
    prelude::*,
    shell::{restart::restart, titlebar::System},
    stories::{self, Entry, Titled},
    style::AnyToken,
};
use serde::{Deserialize, Serialize};

/// The app's two looks.
pub struct Themes {
    pub light: fn() -> Theme,
    pub dark: fn() -> Theme,
    /// Whether the system is dark now.
    pub system_is_dark: Value<bool>,
    pub look: Value<Look>,
    /// Those one can switch between, if there are any. They come before `light` and `dark`.
    pub kits: &'static [Kit],
    pub kit: Value<usize>,
    /// The kit to start with where none was chosen before. The first one if there is none of this name.
    pub first: &'static str,
    /// Told the name of the kit, at the start and on each change, for components that pick their looks while the app
    /// runs.
    pub chosen: fn(&str),
    /// Which canvases there are to see, by title. For an app that shows some stories itself. All of them by default.
    pub shows: fn(&str) -> bool,
}

/// A set of components that has the same stories as others, with its own looks. Its canvases are
/// those in the group of its name, such as `Apple/Buttons`.
#[derive(Clone, Copy)]
pub struct Kit {
    pub name: &'static str,
    pub light: fn() -> Theme,
    pub dark: fn() -> Theme,
    pub find: fn(&str) -> Option<AnyToken>,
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
        Self {
            light,
            dark,
            system_is_dark: Value::default(),
            look: Value::default(),
            kits: &[],
            kit: Value::default(),
            first: "",
            chosen: |_| {},
            shows: |_| true,
        }
    }
    pub fn is_dark(&self) -> bool {
        match self.look.get() {
            Look::System => self.system_is_dark.get(),
            look => look == Look::Dark,
        }
    }
    fn theme(&self) -> Theme {
        let (light, dark) = self.kits.get(self.kit.get()).map_or((self.light, self.dark), |k| (k.light, k.dark));
        if self.is_dark() { dark() } else { light() }
    }
    /// Whether a canvas is left out, or that of a kit which is not the chosen one.
    fn hides(&self, title: &str) -> bool {
        let group = parts(title).0;
        !(self.shows)(title) || self.kits.iter().position(|k| k.name == group).is_some_and(|i| i != self.kit.get())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Look {
    #[default]
    System,
    Light,
    Dark,
}

/// Whose buttons the stories of whole windows have.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Platform {
    MacOs,
    Windows,
}
impl Default for Platform {
    /// The one it runs on. On Linux the buttons are those of Windows.
    fn default() -> Self {
        if cfg!(any(target_os = "macos", target_os = "ios", target_os = "android")) {
            Self::MacOs
        } else {
            Self::Windows
        }
    }
}
impl Platform {
    pub const ALL: [Self; 2] = [Self::MacOs, Self::Windows];
    pub fn name(self) -> &'static str {
        match self {
            Self::MacOs => "macOS",
            Self::Windows => "Windows",
        }
    }
    pub(crate) fn system(self) -> System {
        match self {
            Self::MacOs => System::MacOs,
            Self::Windows => System::Windows,
        }
    }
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

/// The source is built for longer than this.
const FOLLOW_EVERY: Duration = Duration::from_millis(200);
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
    /// Where the app runs, if it is not on a phone.
    fn platform(&self) -> &Value<Platform>;
    /// What the stories are drawn with.
    fn theme(&self) -> Theme;
    /// The names of the kits to switch between.
    fn kits(&self) -> Vec<&'static str>;
    fn kit(&self) -> usize;
    /// To the same canvas of another kit.
    fn set_kit(&self, kit: usize);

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

    /// How the new build goes, after the source has changed.
    fn building(&self) -> Building;
}

pub struct GalleryVm {
    all: &'static [Titled],
    chosen: Value<Option<usize>>,
    narrow: Value<bool>,
    platform: Value<Platform>,
    themes: Rc<Themes>,
    memory: Rc<dyn Memory>,
    reload: Rc<Reload>,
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
    pub fn new(themes: Rc<Themes>, store: Rc<dyn CommentStore>, memory: Rc<dyn Memory>, reload: Rc<Reload>) -> Self {
        let mut all = stories::all();
        // As one reads an app: its screens, the dialogs over them, then what they are made of.
        let order = ["Screens", "Dialogs", "Components"];
        all.sort_by_key(|t| {
            let group = parts(&t.title).0.to_owned();
            (order.iter().position(|o| *o == group).unwrap_or(order.len()), group)
        });
        let picks = memory.read();
        themes.look.set(picks.look);
        let named = |name: &str| themes.kits.iter().position(|k| k.name == name);
        themes.kit.set(picks.kit.as_deref().and_then(named).or_else(|| named(themes.first)).unwrap_or(0));
        if let Some(kit) = themes.kits.get(themes.kit.get()) {
            (themes.chosen)(kit.name);
        }
        Self {
            chosen: Value::new(
                picks.canvas.and_then(|c| all.iter().position(|t| t.title == c && !themes.hides(&t.title))),
            ),
            // What is linked into the program does not change while it runs.
            all: Vec::leak(all),
            narrow: Value::new(picks.narrow),
            platform: Value::new(picks.platform),
            themes,
            memory,
            store,
            reload,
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
            let kit = this.themes.kits.get(this.kit()).map(|k| k.name.to_owned());
            let platform = this.platform.get();
            remember(&*this.memory, |p| {
                (p.canvas, p.look, p.narrow, p.kit, p.platform) = (canvas, look, narrow, kit, platform);
            });
        });
        if self.reload.is_on() {
            let this = self.clone();
            life.every(FOLLOW_EVERY, move || {
                this.reload.follow();
                // What is being written would be lost.
                if let (Building::Ready(program), None) = (this.reload.state.get(), this.card.get()) {
                    restart(program);
                }
            });
        }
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
        self.all.iter().filter(|t| !self.themes.hides(&t.title)).map(row).collect()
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
        let shown: Vec<_> = self.all.iter().filter(|t| !self.themes.hides(&t.title)).map(|t| &t.title).collect();
        if !shown.is_empty() {
            let here = self.title();
            // From the index, forwards to the first and backwards to the last.
            let at = shown.iter().position(|t| **t == here).map_or(if by > 0 { -1 } else { 0 }, |i| i as isize);
            self.go(Some(shown[(at + by).rem_euclid(shown.len() as isize) as usize].clone()));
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
    fn platform(&self) -> &Value<Platform> {
        &self.platform
    }
    fn theme(&self) -> Theme {
        self.themes.theme()
    }
    fn kits(&self) -> Vec<&'static str> {
        self.themes.kits.iter().map(|k| k.name).collect()
    }
    fn kit(&self) -> usize {
        self.themes.kit.get()
    }
    fn set_kit(&self, kit: usize) {
        let Some(to) = self.themes.kits.get(kit).filter(|_| kit != self.kit()) else { return };
        let title = self.title();
        let of_kit = self.themes.kits.iter().any(|k| k.name == parts(&title).0);
        self.show(None);
        (self.themes.chosen)(to.name);
        self.themes.kit.set(kit);
        if of_kit {
            self.go(Some(format!("{}/{}", to.name, parts(&title).1)));
        }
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
        let shown = shown.into_iter().filter(|(on, _)| *on).map(|(_, name)| name.to_owned());
        let shown_as = shown.chain(comment.shown_as).collect();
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
    fn building(&self) -> Building {
        self.reload.state.get()
    }
}
