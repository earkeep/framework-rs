//! iced has no list that makes only the rows in sight, so all of them are in a `scrollable`.

mod target {
    pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
    const USAGE: wgpu::TextureUsages = wgpu::TextureUsages::RENDER_ATTACHMENT;
    include!("../../common/src/target.rs");
    fn mapped(buffer: &wgpu::Buffer) -> wgpu::BufferView {
        buffer.get_mapped_range(..)
    }
}

use common::{COLUMNS, Data, GAP, LINES, SCALE, SIZE, Scene, Subject};
use iced_core::{
    Alignment::Center, Background, Border, Color, Element, Event, Font, Length::Fill, Pixels, Point, Size, Theme,
    alignment::Horizontal, clipboard, mouse, renderer::Style,
};
use iced_runtime::user_interface::{Cache, UserInterface};
use iced_wgpu::{
    Engine, Renderer,
    graphics::{Shell, Viewport},
};
use iced_widget::{column, container, row, rule, scrollable, space, text};
use target::Target;

type View<'a> = Element<'a, (), Theme, Renderer>;

const ARIAL: Font = Font::with_name(common::FONT);

struct Iced {
    renderer: Renderer,
    target: Target,
    scene: Scene,
    size: (u32, u32),
    scrolled: f32,
    scroll: f32,
    cache: Option<Cache>,
}

fn color(hex: u32) -> Color {
    let [r, g, b] = common::rgb(hex);
    Color::from_rgb8(r, g, b)
}

fn grid(data: &Data) -> View<'_> {
    let lines = (0..LINES).map(|line| {
        let cells = (line * COLUMNS..(line + 1) * COLUMNS).map(|i| {
            let label = text(data.labels[i].as_str()).size(common::CELL_TEXT).color(color(common::INK));
            let cell = container(label).center_x(Fill).center_y(common::CELL_HEIGHT);
            cell.style(move |_| container::Style {
                background: Some(Background::Color(color(common::cell_color(i)))),
                border: Border { color: color(common::LINE), width: 1.0, radius: common::CELL_RADIUS.into() },
                ..Default::default()
            })
            .into()
        });
        row(cells).spacing(GAP).into()
    });
    column(lines).spacing(GAP).padding(GAP).into()
}

fn list(data: &Data) -> View<'_> {
    let rows = data.rows.iter().enumerate().map(|(i, data)| {
        let mark = container(space()).width(common::MARK).height(common::MARK).style(move |_| container::Style {
            background: Some(Background::Color(color(common::mark_color(i)))),
            border: Border { radius: (common::MARK / 2.0).into(), ..Default::default() },
            ..Default::default()
        });
        let words = |words, ink| text(words).size(common::ROW_TEXT).color(color(ink));
        let content = row![
            mark,
            words(data.name.as_str(), common::INK).width(common::NAME_WIDTH),
            words(data.subject.as_str(), common::FAINT).width(Fill),
            words(data.figure.as_str(), common::FAINT).width(common::FIGURE_WIDTH).align_x(Horizontal::Right),
        ];
        let line = rule::horizontal(1).style(|_| rule::Style {
            color: color(common::LINE),
            radius: 0.0.into(),
            fill_mode: rule::FillMode::Full,
            snap: true,
        });
        let content = content.spacing(12).padding([0, 12]).height(common::ROW_HEIGHT - 1.0).align_y(Center);
        column![content, line].into()
    });
    scrollable(column(rows)).width(Fill).height(Fill).into()
}

impl Subject for Iced {
    const NAME: &'static str = "iced";
    type Gpu = (wgpu::Adapter, wgpu::Device, wgpu::Queue);
    fn open() -> Self::Gpu {
        let instance = wgpu::Instance::default();
        let adapter = pollster::block_on(instance.request_adapter(&Default::default())).expect("a GPU");
        let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).expect("a GPU");
        (adapter, device, queue)
    }
    fn new((adapter, device, queue): &Self::Gpu, scene: Scene, _: &Data) -> Self {
        let engine = Engine::new(adapter, device.clone(), queue.clone(), target::FORMAT, None, Shell::headless());
        let renderer = Renderer::new(engine, ARIAL, Pixels(common::ROW_TEXT));
        let target = Target::new(device, queue, SIZE);
        Self { renderer, target, scene, size: SIZE, scrolled: 0.0, scroll: 0.0, cache: Some(Cache::new()) }
    }
    fn change(&mut self, _: &[usize], _: &Data) {}
    fn scroll(&mut self, y: f32) {
        self.scroll = y;
    }
    fn resize(&mut self, size: (u32, u32)) {
        self.size = size;
        self.target.resize(size);
    }
    fn draw(&mut self, data: &Data) {
        let bounds = Size::new(self.size.0 as f32, self.size.1 as f32);
        let view = match self.scene {
            Scene::Grid => grid(data),
            Scene::List => list(data),
        };
        let cache = self.cache.take().expect("it is put back after each frame");
        let mut ui = UserInterface::build(view, bounds, cache, &mut self.renderer);
        let cursor = mouse::Cursor::Available(Point::new(600.0, 400.0));
        if self.scroll != self.scrolled {
            let by = self.scrolled - self.scroll;
            let wheel =
                Event::Mouse(mouse::Event::WheelScrolled { delta: mouse::ScrollDelta::Pixels { x: 0.0, y: by } });
            let mut messages = Vec::new();
            let _ = ui.update(&[wheel], cursor, &mut self.renderer, &mut clipboard::Null, &mut messages);
            self.scrolled = self.scroll;
        }
        ui.draw(&mut self.renderer, &Theme::Light, &Style { text_color: color(common::INK) }, cursor);
        self.cache = Some(ui.into_cache());
        let size = Size::new(self.target.texture.width(), self.target.texture.height());
        let viewport = Viewport::with_physical_size(size, SCALE);
        self.renderer.present(Some(Color::WHITE), target::FORMAT, &self.target.view(), &viewport);
    }
    fn wait(&mut self) {
        self.target.wait();
    }
    fn pixels(&mut self) -> (u32, u32, Vec<u8>) {
        self.target.pixels()
    }
}

fn main() {
    common::main::<Iced>(include_str!("../Cargo.lock"), "iced_wgpu");
}
