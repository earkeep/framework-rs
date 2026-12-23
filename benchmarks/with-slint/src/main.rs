//! Slint compiles its own language into Rust. It is drawn with FemtoVG on `wgpu`, the renderer it
//! has for a GPU without Skia. The list is a `ListView`, which makes only the rows in sight.

mod target {
    pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
    const USAGE: wgpu::TextureUsages = wgpu::TextureUsages::RENDER_ATTACHMENT;
    include!("../../common/src/target.rs");
    fn mapped(buffer: &wgpu::Buffer) -> wgpu::BufferView {
        buffer.get_mapped_range(..).expect("it is mapped")
    }
}

use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

use common::{COLUMNS, Data, LINES, SCALE, SIZE, Scene, Subject};
use slint::{
    Color, ComponentHandle, Model, ModelRc, PhysicalSize, PlatformError, VecModel, Window,
    platform::{Platform, Renderer, WindowAdapter, WindowEvent, femtovg_renderer::FemtoVGWGPURenderer},
};
use target::Target;

slint::slint! {
    import { ListView } from "std-widgets.slint";

    export struct Box { text: string, back: color }
    export struct Item { mark: color, name: string, subject: string, figure: string }

    export component Page inherits Window {
        in property <bool> is-list;
        in property <[[Box]]> lines;
        in property <[Item]> items;
        in property <length> scrolled;
        background: #ffffff;
        default-font-family: "Arial";

        if !root.is-list: VerticalLayout {
            padding: 6px;
            spacing: 6px;
            alignment: start;
            for line in root.lines: HorizontalLayout {
                height: 33px;
                spacing: 6px;
                for cell in line: Rectangle {
                    horizontal-stretch: 1;
                    min-width: 0;
                    preferred-width: 0;
                    background: cell.back;
                    border-width: 1px;
                    border-color: #d5d9e0;
                    border-radius: 6px;
                    Text { text: cell.text; font-size: 12px; color: #1f2430; }
                }
            }
        }
        if root.is-list: ListView {
            viewport-y: -root.scrolled;
            for item in root.items: Rectangle {
                height: 36px;
                HorizontalLayout {
                    padding-left: 12px;
                    padding-right: 12px;
                    spacing: 12px;
                    VerticalLayout {
                        alignment: center;
                        Rectangle { width: 20px; height: 20px; border-radius: 10px; background: item.mark; }
                    }
                    Text { width: 200px; text: item.name; font-size: 14px; color: #1f2430; vertical-alignment: center; }
                    Text { horizontal-stretch: 1; text: item.subject; font-size: 14px; color: #6b7280; vertical-alignment: center; }
                    Text { width: 80px; text: item.figure; font-size: 14px; color: #6b7280; vertical-alignment: center; horizontal-alignment: right; }
                }
                Rectangle { y: 35px; height: 1px; background: #d5d9e0; }
            }
        }
    }
}

/// A window that is only a texture.
struct Adapter {
    window: Window,
    renderer: FemtoVGWGPURenderer,
    size: Cell<PhysicalSize>,
}
impl WindowAdapter for Adapter {
    fn window(&self) -> &Window {
        &self.window
    }
    fn size(&self) -> PhysicalSize {
        self.size.get()
    }
    fn renderer(&self) -> &dyn Renderer {
        &self.renderer
    }
}

thread_local! {
    static LAST: RefCell<Option<Rc<Adapter>>> = const { RefCell::new(None) };
}
struct Offscreen(Gpu);
impl Platform for Offscreen {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        let Gpu { instance, device, queue } = self.0.clone();
        let renderer = FemtoVGWGPURenderer::new(instance, device, queue)?;
        let adapter = Rc::new_cyclic(|this: &Weak<Adapter>| Adapter {
            window: Window::new(this.clone()),
            renderer,
            size: Cell::new(physical(SIZE)),
        });
        LAST.set(Some(adapter.clone()));
        Ok(adapter)
    }
}

#[derive(Clone)]
struct Gpu {
    instance: wgpu::Instance,
    device: wgpu::Device,
    queue: wgpu::Queue,
}

struct Slint {
    page: Page,
    adapter: Rc<Adapter>,
    lines: Vec<Rc<VecModel<Box>>>,
    target: Target,
}

fn physical((width, height): (u32, u32)) -> PhysicalSize {
    PhysicalSize::new(width * SCALE as u32, height * SCALE as u32)
}
fn color(hex: u32) -> Color {
    let [r, g, b] = common::rgb(hex);
    Color::from_rgb_u8(r, g, b)
}
fn cell(i: usize, data: &Data) -> Box {
    Box { text: data.labels[i].as_str().into(), back: color(common::cell_color(i)) }
}

impl Subject for Slint {
    const NAME: &'static str = "slint";
    type Gpu = Gpu;
    fn open() -> Gpu {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = pollster::block_on(instance.request_adapter(&Default::default())).expect("a GPU");
        let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).expect("a GPU");
        let gpu = Gpu { instance, device, queue };
        slint::platform::set_platform(std::boxed::Box::new(Offscreen(gpu.clone()))).expect("it is the first platform");
        gpu
    }
    fn new(gpu: &Gpu, scene: Scene, data: &Data) -> Self {
        let page = Page::new().expect("the page can be made");
        let adapter = LAST.take().expect("the page has a window");
        let mut lines = Vec::new();
        match scene {
            Scene::Grid => {
                lines.extend((0..LINES).map(|line| {
                    let cells = (line * COLUMNS..(line + 1) * COLUMNS).map(|i| cell(i, data));
                    Rc::new(VecModel::from_iter(cells))
                }));
                let models: Vec<ModelRc<Box>> = lines.iter().map(|line| line.clone().into()).collect();
                page.set_lines(ModelRc::new(VecModel::from(models)));
            }
            Scene::List => {
                let items = data.rows.iter().enumerate().map(|(i, row)| Item {
                    mark: color(common::mark_color(i)),
                    name: row.name.as_str().into(),
                    subject: row.subject.as_str().into(),
                    figure: row.figure.as_str().into(),
                });
                page.set_items(ModelRc::new(VecModel::from_iter(items)));
                page.set_is_list(true);
            }
        }
        page.window().dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor: SCALE });
        page.show().expect("the page can be shown");
        let mut slint = Self { page, adapter, lines, target: Target::new(&gpu.device, &gpu.queue, SIZE) };
        slint.tell_size(SIZE);
        slint
    }
    fn change(&mut self, changed: &[usize], data: &Data) {
        for i in changed {
            self.lines[i / COLUMNS].set_row_data(i % COLUMNS, cell(*i, data));
        }
    }
    fn scroll(&mut self, y: f32) {
        self.page.set_scrolled(y);
    }
    fn resize(&mut self, size: (u32, u32)) {
        self.tell_size(size);
        self.target.resize(size);
    }
    fn draw(&mut self, _: &Data) {
        slint::platform::update_timers_and_animations();
        self.adapter.renderer.render_to_texture(&self.target.texture).expect("it can be drawn");
    }
    fn wait(&mut self) {
        self.target.wait();
    }
    fn pixels(&mut self) -> (u32, u32, Vec<u8>) {
        self.target.pixels()
    }
}
impl Slint {
    fn tell_size(&mut self, (width, height): (u32, u32)) {
        self.adapter.size.set(physical((width, height)));
        let size = slint::LogicalSize::new(width as f32, height as f32);
        self.page.window().dispatch_event(WindowEvent::Resized { size });
    }
}

fn main() {
    common::main::<Slint>(include_str!("../Cargo.lock"), "slint");
}
