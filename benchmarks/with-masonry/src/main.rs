//! Masonry is what Xilem is made of. It hands out a recording of what to draw; its own window
//! code draws that with Vello, and so does this. The list is a `Portal` with all of the rows.

mod target {
    pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
    const USAGE: wgpu::TextureUsages = wgpu::TextureUsages::STORAGE_BINDING;
    include!("../../common/src/target.rs");
    fn mapped(buffer: &wgpu::Buffer) -> wgpu::BufferView {
        buffer.get_mapped_range(..).expect("it is mapped")
    }
}

use common::{COLUMNS, Data, GAP, LINES, SCALE, SIZE, Scene, Subject};
use imaging_vello::VelloRenderer;
use masonry::{
    app::{RenderRoot, RenderRootOptions, VisualLayerKind, WindowSizePolicy},
    core::{NewWidget, PropertySet, StyleProperty, WidgetTag, WindowEvent},
    dpi::PhysicalSize,
    imaging::{
        Painter,
        record::{Scene as Recording, replay_transformed},
    },
    kurbo::{Affine, Point, Rect},
    layout::{AsUnit, Length},
    parley::FontFamily,
    peniko::Color,
    properties::types::CrossAxisAlignment,
    properties::{Background, BorderColor, BorderWidth, ContentColor, CornerRadius, Dimensions, Gap, Padding},
    theme::default_property_set,
    widgets::{Align, Flex, Label, Portal, SizedBox},
};
use target::Target;

struct Masonry {
    root: RenderRoot,
    renderer: VelloRenderer,
    target: Target,
    labels: Vec<WidgetTag<Label>>,
    list: WidgetTag<Portal<Flex>>,
}

fn color(hex: u32) -> Color {
    let [r, g, b] = common::rgb(hex);
    Color::from_rgb8(r, g, b)
}
fn px(v: f32) -> Length {
    Length::px(v as f64)
}
fn label(text: &str, size: f32) -> Label {
    Label::new(text)
        .with_style(StyleProperty::FontSize(size))
        .with_style(StyleProperty::FontFamily(FontFamily::named(common::FONT)))
}
fn ink(hex: u32) -> PropertySet {
    PropertySet::new().with(ContentColor::new(color(hex)))
}

fn grid(data: &Data, tags: &[WidgetTag<Label>]) -> NewWidget<Flex> {
    let gap = PropertySet::new().with(Gap::new(px(GAP)));
    let mut lines = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch);
    for line in 0..LINES {
        let mut cells = Flex::row();
        for i in line * COLUMNS..(line + 1) * COLUMNS {
            let text = NewWidget::new(label(&data.labels[i], common::CELL_TEXT)).with_tag(tags[i]);
            let text = text.with_props(ink(common::INK));
            let look = PropertySet::new()
                .with(Background::Color(color(common::cell_color(i))))
                .with(BorderColor::new(color(common::LINE)))
                .with(BorderWidth::all(1.px()))
                .with(CornerRadius::all(px(common::CELL_RADIUS)))
                .with(Dimensions::height(px(common::CELL_HEIGHT)));
            cells = cells.with(NewWidget::new(Align::centered(text)).with_props(look), 1.0);
        }
        lines = lines.with_fixed(NewWidget::new(cells).with_props(gap.clone()));
    }
    NewWidget::new(lines).with_props(gap.with(Padding::all(px(GAP))))
}

fn list(data: &Data) -> NewWidget<Flex> {
    let mut rows = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch);
    for (i, row) in data.rows.iter().enumerate() {
        let mark = SizedBox::empty().size(px(common::MARK), px(common::MARK));
        let mark = NewWidget::new(mark).with_props(
            PropertySet::new()
                .with(Background::Color(color(common::mark_color(i))))
                .with(CornerRadius::all(px(common::MARK / 2.0))),
        );
        let text = |text: &str, hex| NewWidget::new(label(text, common::ROW_TEXT)).with_props(ink(hex));
        let name = SizedBox::new(text(&row.name, common::INK)).width(px(common::NAME_WIDTH));
        let figure = Align::right(text(&row.figure, common::FAINT));
        let figure = SizedBox::new(NewWidget::new(figure)).width(px(common::FIGURE_WIDTH));
        let content = Flex::row()
            .with_fixed(mark)
            .with_fixed(NewWidget::new(name))
            .with(text(&row.subject, common::FAINT), 1.0)
            .with_fixed(NewWidget::new(figure));
        let content = NewWidget::new(content).with_props(
            PropertySet::new()
                .with(Gap::new(px(12.0)))
                .with(Padding::from_vh(px(0.0), px(12.0)))
                .with(Dimensions::height(px(common::ROW_HEIGHT - 1.0))),
        );
        let line = NewWidget::new(SizedBox::empty().height(1.px()))
            .with_props(PropertySet::new().with(Background::Color(color(common::LINE))));
        rows = rows.with_fixed(content).with_fixed(line);
    }
    NewWidget::new(rows).with_props(PropertySet::new().with(Gap::new(px(0.0))))
}

fn physical((width, height): (u32, u32)) -> PhysicalSize<u32> {
    PhysicalSize::new(width * SCALE as u32, height * SCALE as u32)
}

impl Subject for Masonry {
    const NAME: &'static str = "masonry";
    type Gpu = (wgpu::Device, wgpu::Queue);
    fn open() -> Self::Gpu {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = pollster::block_on(instance.request_adapter(&Default::default())).expect("a GPU");
        // Vello computes, and asks for more than the least that every GPU has.
        let wanted = wgpu::DeviceDescriptor { required_limits: adapter.limits(), ..Default::default() };
        pollster::block_on(adapter.request_device(&wanted)).expect("a GPU")
    }
    fn new((device, queue): &Self::Gpu, scene: Scene, data: &Data) -> Self {
        let labels: Vec<_> = data.labels.iter().map(|_| WidgetTag::unique()).collect();
        let list_tag = WidgetTag::unique();
        let content = match scene {
            Scene::Grid => grid(data, &labels).erased(),
            Scene::List => {
                let portal = Portal::new(list(data)).constrain_horizontal(true).content_must_fill(true);
                NewWidget::new(portal).with_tag(list_tag).erased()
            }
        };
        let options = RenderRootOptions {
            default_properties: default_property_set().into(),
            use_system_fonts: true,
            size_policy: WindowSizePolicy::User,
            size: physical(SIZE),
            scale_factor: SCALE as f64,
            test_font: None,
        };
        Self {
            root: RenderRoot::new(content, |_| {}, options),
            renderer: VelloRenderer::new(device.clone(), queue.clone()).expect("Vello works on this GPU"),
            target: Target::new(device, queue, SIZE),
            labels,
            list: list_tag,
        }
    }
    fn change(&mut self, changed: &[usize], data: &Data) {
        for i in changed {
            self.root.edit_widget_with_tag(self.labels[*i], |mut label| {
                Label::set_text(&mut label, data.labels[*i].as_str());
            });
        }
    }
    fn scroll(&mut self, y: f32) {
        self.root.edit_widget_with_tag(self.list, |mut portal| {
            Portal::set_viewport_pos(&mut portal, Point::new(0.0, y as f64));
        });
    }
    fn resize(&mut self, size: (u32, u32)) {
        self.root.handle_window_event(WindowEvent::Resize(physical(size)));
        self.target.resize(size);
    }
    fn draw(&mut self, _: &Data) {
        let (plan, _) = self.root.redraw();
        let (width, height) = (self.target.texture.width(), self.target.texture.height());
        let mut whole = Recording::new();
        Painter::new(&mut whole).fill_rect(Rect::new(0.0, 0.0, width as f64, height as f64), color(common::PAPER));
        for layer in &plan.layers {
            if let VisualLayerKind::Scene(scene) = &layer.kind {
                replay_transformed(scene, &mut whole, Affine::scale(SCALE as f64) * layer.transform);
            }
        }
        let scene = self.renderer.encode_scene(&whole, width, height).expect("Vello can draw this");
        self.renderer.render_to_texture_view(&scene, &self.target.view(), width, height).expect("Vello can draw this");
    }
    fn wait(&mut self) {
        self.target.wait();
    }
    fn pixels(&mut self) -> (u32, u32, Vec<u8>) {
        self.target.pixels()
    }
}

fn main() {
    common::main::<Masonry>(include_str!("../Cargo.lock"), "masonry");
}
