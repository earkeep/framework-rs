//! A story is a view in one state: a frame in the gallery and a test at the same time.

mod stub;

pub use inventory;
pub use stub::{Command, Given, StubOf, given};

use std::{any::Any, marker::PhantomData, rc::Rc};

use earkeep_framework_container::MountIn;
use earkeep_framework_container::{Container, Entries, PropSet, Props, assert_mounts};
use earkeep_framework_view::{Template, View, scoped};

type Fill = Rc<dyn Fn(&mut Entries)>;

/// The view `V` in one state.
pub struct Story<V: View> {
    stub: Option<Rc<dyn Any>>,
    fill: Vec<Fill>,
    props: Option<V::Props>,
    size: Option<(f32, f32)>,
    window: Option<WholeWindow>,
}

/// Says that a story is a whole window without a title bar, in which the system's buttons lie over the page.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WholeWindow {
    /// That of `Window::titlebar_height`, if the app's window has one.
    pub titlebar_height: Option<f32>,
}

impl<V: View> Story<V> {
    fn empty() -> Self {
        Self { stub: None, fill: vec![], props: None, size: None, window: None }
    }

    /// The view over a stub of its ViewModel.
    pub fn of<S: StubOf<V::Vm>>(stub: S) -> Self {
        let stub = Rc::new(stub);
        let vm = stub.clone().into_vm();
        let mut story = Self::empty();
        story.stub = Some(stub);
        story.fill.push(Rc::new(move |entries| entries.value::<V::Vm>(vm.clone())));
        story
    }

    /// The view over real services, such as those of a container with a fake API.
    pub fn real<C: Container>() -> Self
    where
        V: MountIn<C>,
    {
        assert_mounts::<V, C>();
        let mut story = Self::empty();
        story.fill.push(Rc::new(C::entries));
        story
    }

    /// A view without a ViewModel.
    pub fn plain(props: V::Props) -> Self
    where
        V: View<Vm = ()>,
    {
        Self::empty().props(props)
    }

    pub fn props(mut self, props: V::Props) -> Self {
        self.props = Some(props);
        self
    }

    /// Gives each view `W` inside a stub of its own, made from the props it gets.
    pub fn nested<W: View, S: StubOf<W::Vm>>(self, stub: impl Fn(Props<W::Props>) -> S + 'static) -> Self {
        self.nested_as::<W, S>(PhantomData, stub)
    }

    fn nested_as<W: View, S: StubOf<W::Vm>>(
        mut self,
        _: PhantomData<W>,
        stub: impl Fn(Props<W::Props>) -> S + 'static,
    ) -> Self {
        let stub = Rc::new(stub);
        self.fill.push(Rc::new(move |entries| {
            let stub = stub.clone();
            entries.per_view::<W::Vm, W::Props>(move |props| Rc::new(stub(props)).into_vm());
        }));
        self
    }

    /// How large its frame in the gallery and in tests is.
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = Some((width, height));
        self
    }

    /// It is the whole window of an app that opens it with `Window::without_titlebar`. The gallery then shows the
    /// buttons of macOS or Windows, or the bars of a phone, over it, and gives the page their `env(…)`.
    pub fn without_titlebar(mut self) -> Self {
        self.window = Some(WholeWindow::default());
        self
    }
    /// The same for `Window::titlebar_height`.
    pub fn titlebar_height(mut self, height: f32) -> Self {
        self.window = Some(WholeWindow { titlebar_height: Some(height) });
        self
    }

    /// The same state, drawn by another view of the same ViewModel. For comparing proposals.
    pub fn drawn_by<W: View<Vm = V::Vm, Props = V::Props>>(self) -> Story<W> {
        Story { stub: self.stub, fill: self.fill, props: self.props, size: self.size, window: self.window }
    }
}

/// A story of any view.
pub struct AnyStory {
    pub template: Template,
    pub stub: Option<Rc<dyn Any>>,
    pub size: Option<(f32, f32)>,
    /// If it is a whole window, and not a part of one.
    pub window: Option<WholeWindow>,
}

impl<V: View> From<Story<V>> for AnyStory {
    fn from(story: Story<V>) -> Self {
        let Story { stub, fill, props, size, window } = story;
        let props = props.or_else(|| {
            // `()` needs no saying.
            (Box::new(()) as Box<dyn Any>).downcast::<V::Props>().ok().map(|p| *p)
        });
        let props = props.unwrap_or_else(|| {
            panic!(
                "the story of `{}` needs `.props({} {{ … }})`",
                std::any::type_name::<V>(),
                std::any::type_name::<V::Props>()
            )
        });
        let template = scoped::<V>(props, move |entries| fill.iter().for_each(|f| f(entries)));
        Self { template, stub, size, window }
    }
}

const _: fn() = || {
    fn needs<P: PropSet>() {}
    needs::<()>();
};

/// What `#[story]` registers.
pub struct Entry {
    pub module: &'static str,
    pub name: &'static str,
    pub label: &'static str,
    pub variant_of: Option<&'static str>,
    pub file: &'static str,
    pub line: u32,
    pub make: fn() -> AnyStory,
}
inventory::collect!(Entry);

/// What `stories!` registers.
pub struct Group {
    pub module: &'static str,
    pub title: &'static str,
    /// Each with its label and the names of its stories.
    pub rows: &'static [(&'static str, &'static [&'static str])],
}
inventory::collect!(Group);

/// The stories of one title, in the order they are written.
pub struct Titled {
    pub title: String,
    /// How to lay them out, from `rows` in `stories!`: a label and names of stories.
    pub rows: Vec<(&'static str, &'static [&'static str])>,
    pub stories: Vec<&'static Entry>,
}

/// Every story linked into this program.
pub fn all() -> Vec<Titled> {
    let mut entries: Vec<_> = inventory::iter::<Entry>.into_iter().collect();
    entries.sort_by_key(|e| (e.module, e.line));
    let mut titled: Vec<Titled> = Vec::new();
    for of_module in entries.chunk_by(|a, b| a.module == b.module) {
        let module = of_module[0].module;
        let group = inventory::iter::<Group>.into_iter().find(|g| g.module == module);
        let title = group.map_or_else(|| module.replace("::", "/"), |g| g.title.to_owned());
        // Modules may share a title.
        let at = titled.iter().position(|t| t.title == title).unwrap_or_else(|| {
            titled.push(Titled { title, rows: vec![], stories: vec![] });
            titled.len() - 1
        });
        titled[at].rows.extend(group.into_iter().flat_map(|g| g.rows));
        titled[at].stories.extend(of_module);
    }
    titled.sort_by(|a, b| a.title.cmp(&b.title));
    titled
}
