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
}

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
}

pub struct GalleryVm {
    all: &'static [Titled],
    chosen: Value<usize>,
    search: Value<String>,
    dark: Value<bool>,
    narrow: Value<bool>,
    themes: Rc<Themes>,
}

#[service]
impl GalleryVm {
    pub fn new(themes: Rc<Themes>) -> Self {
        Self {
            // What is linked into the program does not change while it runs.
            all: Vec::leak(stories::all()),
            chosen: Value::new(0),
            search: Value::default(),
            dark: Value::default(),
            narrow: Value::default(),
            themes,
        }
    }
}

impl GalleryViewModel for GalleryVm {
    #[computed]
    fn groups(&self) -> Vec<GroupRow> {
        let (search, chosen) = (self.search.get().to_lowercase(), self.chosen.get());
        let fits = |group: &Titled| {
            group.title.to_lowercase().contains(&search)
                || group.stories.iter().any(|s| s.label.to_lowercase().contains(&search))
        };
        let row = |(index, group): (usize, &'static Titled)| GroupRow {
            index,
            title: &group.title,
            count: group.stories.len(),
            chosen: index == chosen,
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
    }
}
