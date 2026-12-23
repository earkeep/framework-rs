//! egui builds everything anew for each frame: that is its design, not a handicap of this test.
//! The list uses `show_rows`, which makes only the rows in sight.

mod target {
    pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
    const USAGE: wgpu::TextureUsages = wgpu::TextureUsages::RENDER_ATTACHMENT;
    include!("../../common/src/target.rs");
    fn mapped(buffer: &wgpu::Buffer) -> wgpu::BufferView {
        buffer.get_mapped_range(..).expect("it is mapped")
    }
}

use common::{COLUMNS, Data, GAP, LINES, SCALE, SIZE, Scene, Subject};
use egui::{Align, Align2, Color32, FontFamily, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2, pos2, vec2};
use egui_wgpu::{Renderer, RendererOptions, ScreenDescriptor};
use target::Target;

struct Egui {
    context: egui::Context,
    renderer: Renderer,
    target: Target,
    scene: Scene,
    size: (u32, u32),
    scroll: f32,
}

fn color(hex: u32) -> Color32 {
    let [r, g, b] = common::rgb(hex);
    Color32::from_rgb(r, g, b)
}
fn font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

fn grid(ui: &mut egui::Ui, data: &Data) {
    let width = (ui.available_width() - GAP * (COLUMNS + 1) as f32) / COLUMNS as f32;
    ui.spacing_mut().item_spacing = Vec2::splat(GAP);
    ui.add_space(GAP);
    for line in 0..LINES {
        ui.horizontal(|ui| {
            ui.add_space(GAP);
            for i in line * COLUMNS..(line + 1) * COLUMNS {
                let (rect, _) = ui.allocate_exact_size(vec2(width, common::CELL_HEIGHT), Sense::hover());
                let stroke = Stroke::new(1.0, color(common::LINE));
                let painter = ui.painter();
                painter.rect(rect, common::CELL_RADIUS, color(common::cell_color(i)), stroke, StrokeKind::Inside);
                painter.text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    &data.labels[i],
                    font(common::CELL_TEXT),
                    color(common::INK),
                );
            }
        });
    }
}

fn list(ui: &mut egui::Ui, data: &Data, scroll: f32) {
    ui.spacing_mut().item_spacing = Vec2::ZERO;
    let area = egui::ScrollArea::vertical().auto_shrink(false).vertical_scroll_offset(scroll);
    area.show_rows(ui, common::ROW_HEIGHT, data.rows.len(), |ui, rows| {
        for i in rows {
            let row = &data.rows[i];
            let size = vec2(ui.available_width(), common::ROW_HEIGHT);
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            let painter = ui.painter();
            let middle = rect.center().y;
            let mut x = rect.left() + 12.0;
            painter.circle_filled(
                pos2(x + common::MARK / 2.0, middle),
                common::MARK / 2.0,
                color(common::mark_color(i)),
            );
            x += common::MARK + 12.0;
            let text = |x: f32, align: Align, text: &str, ink: u32| {
                let anchor = Align2([align, Align::Center]);
                painter.text(pos2(x, middle), anchor, text, font(common::ROW_TEXT), color(ink));
            };
            text(x, Align::Min, &row.name, common::INK);
            text(x + common::NAME_WIDTH + 12.0, Align::Min, &row.subject, common::FAINT);
            text(rect.right() - 12.0, Align::Max, &row.figure, common::FAINT);
            painter.hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, color(common::LINE)));
        }
    });
}

impl Subject for Egui {
    const NAME: &'static str = "egui";
    type Gpu = (wgpu::Device, wgpu::Queue);
    fn open() -> Self::Gpu {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = pollster::block_on(instance.request_adapter(&Default::default())).expect("a GPU");
        pollster::block_on(adapter.request_device(&Default::default())).expect("a GPU")
    }
    fn new((device, queue): &Self::Gpu, scene: Scene, _: &Data) -> Self {
        let context = egui::Context::default();
        let mut fonts = egui::FontDefinitions::empty();
        let arial = std::fs::read(common::FONT_FILE).expect("Arial is installed");
        fonts.font_data.insert("Arial".into(), std::sync::Arc::new(egui::FontData::from_owned(arial)));
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            fonts.families.insert(family, vec!["Arial".into()]);
        }
        context.set_fonts(fonts);
        context.set_visuals(egui::Visuals::light());
        let options = RendererOptions { dithering: false, ..Default::default() };
        let renderer = Renderer::new(device, target::FORMAT, options);
        Self { context, renderer, target: Target::new(device, queue, SIZE), scene, size: SIZE, scroll: 0.0 }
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
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(self.size.0 as f32, self.size.1 as f32));
        let mut input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
        input.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(SCALE);
        let (scene, scroll) = (self.scene, self.scroll);
        let output = self.context.run_ui(input, |ui| {
            egui::CentralPanel::default().frame(egui::Frame::new().fill(color(common::PAPER))).show(
                ui,
                |ui| match scene {
                    Scene::Grid => grid(ui, data),
                    Scene::List => list(ui, data, scroll),
                },
            );
        });
        let jobs = self.context.tessellate(output.shapes, output.pixels_per_point);
        let (device, queue) = (&self.target.device, &self.target.queue);
        for (id, delta) in &output.textures_delta.set {
            for delta in delta {
                self.renderer.update_texture(device, queue, *id, delta);
            }
        }
        let screen = ScreenDescriptor {
            size_in_pixels: [self.target.texture.width(), self.target.texture.height()],
            pixels_per_point: output.pixels_per_point,
        };
        let mut encoder = device.create_command_encoder(&Default::default());
        self.renderer.update_buffers(device, queue, &mut encoder, &jobs, &screen);
        let view = self.target.view();
        let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::WHITE), store: wgpu::StoreOp::Store },
            })],
            ..Default::default()
        });
        self.renderer.render(&mut pass.forget_lifetime(), &jobs, &screen);
        queue.submit([encoder.finish()]);
        for id in &output.textures_delta.free {
            self.renderer.free_texture(id);
        }
    }
    fn wait(&mut self) {
        self.target.wait();
    }
    fn pixels(&mut self) -> (u32, u32, Vec<u8>) {
        self.target.pixels()
    }
}

fn main() {
    common::main::<Egui>(include_str!("../Cargo.lock"), "egui");
}
