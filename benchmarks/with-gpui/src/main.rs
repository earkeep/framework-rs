//! gpui draws with Metal itself, through its own renderer without a window. Handing it the
//! finished scene is what gpui does to present a frame. The list is a `uniform_list`, which makes
//! only the rows in sight.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use common::{COLUMNS, Data, GAP, LINES, SCALE, SIZE, Scene, Subject};
use gpui::{
    AppContext as _, Context, DevicePixels, Entity, HeadlessAppContext, IntoElement, ParentElement as _, PlatformAtlas,
    PlatformHeadlessRenderer, Render, SharedString, Size, Styled as _, UniformListScrollHandle, Window, WindowHandle,
    div, point, px, rgb, size, uniform_list,
};

type Renderer = Rc<RefCell<Box<dyn PlatformHeadlessRenderer>>>;

/// The window needs a renderer for its glyphs. This one is shared with the benchmark.
struct Shared(Renderer);
impl PlatformHeadlessRenderer for Shared {
    fn render_scene_to_image(
        &mut self,
        scene: &gpui::Scene,
        size: Size<DevicePixels>,
    ) -> anyhow::Result<image::RgbaImage> {
        self.0.borrow_mut().render_scene_to_image(scene, size)
    }
    fn render_scene(&mut self, scene: &gpui::Scene, size: Size<DevicePixels>) -> anyhow::Result<()> {
        self.0.borrow_mut().render_scene(scene, size)
    }
    fn sprite_atlas(&self) -> Arc<dyn PlatformAtlas> {
        self.0.borrow().sprite_atlas()
    }
}

struct Row {
    name: SharedString,
    subject: SharedString,
    figure: SharedString,
}
struct Page {
    scene: Scene,
    size: (u32, u32),
    labels: Vec<SharedString>,
    rows: Rc<Vec<Row>>,
    scroll: UniformListScrollHandle,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let page =
            div().bg(rgb(common::PAPER)).w(px(self.size.0 as f32)).h(px(self.size.1 as f32)).font_family(common::FONT);
        match self.scene {
            Scene::Grid => page.flex().flex_col().gap(px(GAP)).p(px(GAP)).children((0..LINES).map(|line| {
                div().flex().gap(px(GAP)).h(px(common::CELL_HEIGHT)).children(
                    (line * COLUMNS..(line + 1) * COLUMNS).map(|i| {
                        div()
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .items_center()
                            .justify_center()
                            .bg(rgb(common::cell_color(i)))
                            .border_1()
                            .border_color(rgb(common::LINE))
                            .rounded(px(common::CELL_RADIUS))
                            .text_size(px(common::CELL_TEXT))
                            .text_color(rgb(common::INK))
                            .child(self.labels[i].clone())
                    }),
                )
            })),
            Scene::List => {
                let rows = self.rows.clone();
                page.child(
                    uniform_list("rows", rows.len(), move |range, _, _| range.map(|i| row(i, &rows[i])).collect())
                        .track_scroll(&self.scroll)
                        .size_full(),
                )
            }
        }
    }
}
fn row(i: usize, row: &Row) -> impl IntoElement + use<> {
    div()
        .flex()
        .w_full()
        .items_center()
        .gap(px(12.0))
        .px(px(12.0))
        .h(px(common::ROW_HEIGHT))
        .border_b_1()
        .border_color(rgb(common::LINE))
        .text_size(px(common::ROW_TEXT))
        .text_color(rgb(common::FAINT))
        .child(div().size(px(common::MARK)).flex_none().rounded(px(common::MARK / 2.0)).bg(rgb(common::mark_color(i))))
        .child(div().w(px(common::NAME_WIDTH)).flex_none().text_color(rgb(common::INK)).child(row.name.clone()))
        .child(div().flex_1().min_w_0().child(row.subject.clone()))
        .child(div().w(px(common::FIGURE_WIDTH)).flex_none().text_right().child(row.figure.clone()))
}

struct Gpui {
    context: HeadlessAppContext,
    window: WindowHandle<Page>,
    page: Entity<Page>,
    renderer: Renderer,
    size: (u32, u32),
}
impl Gpui {
    fn edit(&mut self, change: impl FnOnce(&mut Page)) {
        let page = self.page.clone();
        self.context.update(|cx| {
            page.update(cx, |page, cx| {
                change(page);
                cx.notify();
            })
        });
    }
    fn device_size(&self) -> Size<DevicePixels> {
        size(DevicePixels((self.size.0 * SCALE as u32) as i32), DevicePixels((self.size.1 * SCALE as u32) as i32))
    }
}

impl Subject for Gpui {
    const NAME: &'static str = "gpui";
    type Gpu = ();
    fn open() {}
    fn new(_: &(), scene: Scene, data: &Data) -> Self {
        let renderer =
            gpui_platform::current_headless_renderer().expect("a GPU").expect("gpui has one for this system");
        let renderer: Renderer = Rc::new(RefCell::new(renderer));
        let shared = renderer.clone();
        let text = gpui_platform::current_platform(true).text_system();
        let mut context =
            HeadlessAppContext::with_platform(text, Arc::new(()), move || Ok(Some(Box::new(Shared(shared.clone())))));
        let rows = data.rows.iter().map(|row| Row {
            name: row.name.clone().into(),
            subject: row.subject.clone().into(),
            figure: row.figure.clone().into(),
        });
        let page = Page {
            scene,
            size: SIZE,
            labels: data.labels.iter().map(|l| l.clone().into()).collect(),
            rows: Rc::new(rows.collect()),
            scroll: UniformListScrollHandle::new(),
        };
        let whole = size(px(SIZE.0 as f32), px(SIZE.1 as f32));
        let window = context.open_window(whole, |_, cx| cx.new(|_| page)).expect("a window opens");
        context.simulate_window_scale_factor_change(window.into(), SCALE);
        let page = context.update(|cx| window.entity(cx)).expect("the window is open");
        Self { context, window, page, renderer, size: SIZE }
    }
    fn change(&mut self, changed: &[usize], data: &Data) {
        self.edit(|page| {
            for i in changed {
                page.labels[*i] = data.labels[*i].clone().into();
            }
        });
    }
    fn scroll(&mut self, y: f32) {
        self.edit(|page| page.scroll.0.borrow().base_handle.set_offset(point(px(0.0), px(-y))));
    }
    /// The page gets smaller in a window that stays: a window without a screen cannot be dragged.
    fn resize(&mut self, size: (u32, u32)) {
        self.size = size;
        self.edit(|page| page.size = size);
    }
    fn draw(&mut self, _: &Data) {
        // The page was built and laid out when it changed. This is what is left to do.
        let (size, renderer) = (self.device_size(), self.renderer.clone());
        let done = self.context.update_window(self.window.into(), |_, window, _| {
            renderer.borrow_mut().render_scene(window.rendered_scene(), size)
        });
        done.expect("the window is open").expect("the GPU answers");
    }
    fn wait(&mut self) {
        self.renderer.borrow_mut().take_gpu_stats().expect("the GPU answers");
    }
    fn pixels(&mut self) -> (u32, u32, Vec<u8>) {
        let (size, renderer) = (self.device_size(), self.renderer.clone());
        let image = self.context.update_window(self.window.into(), |_, window, _| {
            renderer.borrow_mut().render_scene_to_image(window.rendered_scene(), size)
        });
        let image = image.expect("the window is open").expect("the GPU answers");
        (image.width(), image.height(), image.into_raw())
    }
}

fn main() {
    common::main::<Gpui>(include_str!("../Cargo.lock"), "gpui");
}
