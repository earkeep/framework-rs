//! What is drawn, pixel by pixel: SVG, zoomed content and canvases.

use earkeep_framework::{
    prelude::*,
    scene::{Point, Rect, Shape},
    testing::mount_plain,
    tree::{Draw, Tree},
    view::Root,
};

const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];

macro_rules! page {
    ($name:ident, $($view:tt)*) => {
        #[derive(Default)]
        struct $name;
        #[view]
        impl View for $name {
            fn render(&self) -> Template { template! { $($view)* } }
        }
    };
}
/// The pixel at a point of the page, which is drawn with two for each.
fn at(image: &Image, x: f32, y: f32) -> [u8; 4] {
    image.pixel((x * 2.0) as u32, (y * 2.0) as u32)
}
fn save(name: &str, image: &Image) {
    if let Some(folder) = std::env::var_os("SCREENSHOTS") {
        std::fs::write(std::path::Path::new(&folder).join(name), image.to_png()).unwrap();
    }
}

/// A square in the colour around it, with a red one in its middle.
fn target() -> Svg {
    svg!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 30 30'>
            <rect width='30' height='30' fill='currentColor'/><rect x='10' y='10' width='10' height='10' fill='red'/>
        </svg>"
    )
}
fn wide() -> Svg {
    svg!(
        "<svg xmlns='http://www.w3.org/2000/svg' width='80' height='20'>
            <defs><linearGradient id='g'><stop stop-color='red'/><stop offset='1' stop-color='blue'/></linearGradient></defs>
            <path fill='url(#g)' d='M0 0h80v20H0z'/>
        </svg>"
    )
}
page! { Pictures,
    <box style={css! { position: relative; width: 200px; height: 200px; background: #ffffff; }}>
        <icon src={target()} style={css! { position: absolute; left: 10px; top: 10px; width: 30px; height: 30px; color: #0000ff; }} />
        <box style={css! { position: absolute; left: 60px; top: 10px; display: flex; align-items: flex-start; }}>
            <image src={wide()} label="Wide" />
        </box>
        <image src={wide()} decorative style={css! {
            position: absolute; left: 60px; top: 50px; width: 40px; height: 40px; object-fit: contain;
        }} />
        <image src={target()} decorative style={css! {
            position: absolute; left: 110px; top: 50px; width: 40px; height: 40px; border-radius: 20px; color: #0000ff;
        }} />
    </box>
}

#[test]
fn svg_is_drawn_in_icons_and_images() {
    let ui = mount_plain::<Pictures>(());
    ui.resize(200.0, 200.0);
    assert_eq!(ui.by_role(Role::Image, "Wide").semantics().bounds, Rect::new(60.0, 10.0, 80.0, 20.0));
    let image = ui.screenshot();
    save("svg.png", &image);
    assert_eq!((at(&image, 12.0, 12.0), at(&image, 25.0, 25.0)), (BLUE, RED), "currentColor is the icon's");
    let (left, right) = (at(&image, 61.0, 20.0), at(&image, 138.0, 20.0));
    assert!(left[0] > 240 && left[2] < 15 && right[2] > 240 && right[0] < 15, "{left:?} {right:?}");
    assert_eq!(at(&image, 80.0, 55.0), [255; 4], "contained, so there is room above");
    assert_ne!(at(&image, 80.0, 70.0), [255; 4]);
    assert_eq!(at(&image, 111.0, 51.0), [255; 4], "round corners cut it");
    assert_eq!(at(&image, 130.0, 70.0), RED);
}

page! { Zoomed,
    <box style={css! { position: relative; width: 300px; height: 200px; background: #ffffff; }}>
        <box style={css! { position: absolute; left: 0; top: 0; transform: scale(5); }}>
            <box style={css! { position: absolute; left: 0; top: 0; width: 60px; height: 40px; }}>
                <icon src={target()} style={css! { position: absolute; left: 2px; top: 2px; width: 30px; height: 30px; color: #0000ff; }} />
                <text style={css! { position: absolute; left: 36px; top: 0; font-size: 14px; }}>"Hi"</text>
            </box>
        </box>
    </box>
}

/// Bitmaps for the smaller size, made larger, would have soft edges.
#[test]
fn what_is_zoomed_is_sharp() {
    let ui = mount_plain::<Zoomed>(());
    ui.resize(300.0, 200.0);
    let image = ui.screenshot();
    save("zoomed.png", &image);
    // The red square's edge, from one pixel to the next.
    assert_eq!((image.pixel(119, 200), image.pixel(121, 200)), (BLUE, RED));
    // Letters have dark pixels right beside light ones.
    let row: Vec<_> = (360..600).map(|x| image.pixel(x, 90)[0] as i32).collect();
    let steepest = row.windows(3).map(|w| (w[0] - w[2]).abs()).max().unwrap();
    assert!(steepest > 200, "{steepest}");
}

page! { Dotted,
    <canvas style={css! { width: 100px; height: 100px; background: #ffffff; }} label="Dots" draw={Draw::new(|p| {
        let (w, h) = p.size();
        p.draw(Shape::Dots {
            rect: Rect::new(0.0, 0.0, w, h), at: Point::new(10.0, 10.0), step: 20.0, radius: 3.0,
            color: earkeep_framework::style::Color::hex(0xff0000ff),
        });
    })} />
}

#[test]
fn a_canvas_draws_itself() {
    let ui = mount_plain::<Dotted>(());
    ui.resize(100.0, 100.0);
    let image = ui.screenshot();
    save("dots.png", &image);
    for (x, y) in [(10.0, 10.0), (50.0, 30.0), (90.0, 90.0)] {
        assert_eq!(at(&image, x, y), RED);
        assert_eq!(at(&image, x - 5.0, y), [255; 4]);
    }
    assert!(ui.scene().to_text().contains("dots 0,0 100x100 every 20"));
}

#[test]
fn an_embedded_tree_is_drawn_again_only_when_it_changes() {
    use earkeep_framework::{
        container::Store,
        tree::{Attr, Tag},
    };
    let outer = Tree::new((200.0, 200.0), 1.0);
    let inner = Tree::default();
    let text = Value::new("one".to_owned());
    let said = text.clone();
    let _root = Root::new(&inner, &Store::root("inner", |_| ()), template! { <text>{said.get()}</text> });
    let embed = outer.create(Tag::Embed);
    outer.set(embed, Attr::Styles(vec![css! { width: 100px; height: 50px; }]));
    outer.set(embed, Attr::Tree(Some(inner.clone())));
    outer.set_children(outer.root(), vec![embed]);
    assert!(outer.frame().scene.to_text().contains("\"one\""));
    assert!(!inner.needs_frame());
    assert!(outer.frame().scene.to_text().contains("\"one\""));
    text.set("two".to_owned());
    earkeep_framework::reactive::flush();
    assert!(outer.needs_frame());
    assert!(outer.frame().scene.to_text().contains("\"two\""));
}

page! { Paths,
    <box style={css! { position: relative; width: 100px; height: 100px; background: #ffffff; }}>
        <icon
            path="M6 12h12v6H6z"
            style={css! { position: absolute; left: 20px; top: 20px; width: 48px; height: 48px; color: #ff0000; }}
        />
    </box>
}

#[test]
fn an_icon_is_where_its_path_says() {
    let ui = mount_plain::<Paths>(());
    ui.resize(100.0, 100.0);
    let image = ui.screenshot();
    save("path.png", &image);
    for (x, y, color) in [(44.0, 46.0, RED), (44.0, 54.0, RED), (44.0, 42.0, [255; 4]), (44.0, 58.0, [255; 4])] {
        assert_eq!(at(&image, x, y), color, "{x}, {y}");
    }
}

#[test]
fn the_corners_around_an_embedded_tree_cut_it() {
    use earkeep_framework::{
        container::Store,
        tree::{Attr, Tag},
    };
    let outer = Tree::new((200.0, 200.0), 1.0);
    let inner = Tree::default();
    let _root = Root::new(
        &inner,
        &Store::root("inner", |_| ()),
        template! {
            <box style={css! { height: 50px; background: #ff0000; }} />
        },
    );
    let embed = outer.create(Tag::Embed);
    outer.set(
        embed,
        Attr::Styles(vec![css! {
            width: 100px; height: 50px; border: 1px solid #0000ff; border-radius: 12px; overflow: hidden;
        }]),
    );
    outer.set(embed, Attr::Tree(Some(inner)));
    outer.set_children(outer.root(), vec![embed]);
    let scene = outer.frame().scene;
    let red = scene.prims.iter().rev().find(|p| p.clip.radii != [0.0; 4]);
    assert_eq!(red.map(|p| p.clip.radii), Some([11.0; 4]), "{}", scene.to_text());
}

#[test]
fn what_fades_in_an_embedded_tree_stays_together() {
    use earkeep_framework::{
        container::Store,
        tree::{Attr, Tag},
    };
    let outer = Tree::new((200.0, 200.0), 1.0);
    let inner = Tree::default();
    let _root = Root::new(
        &inner,
        &Store::root("inner", |_| ()),
        template! {
            <box style={css! { height: 50px; background: #ff0000; }} />
            <box style={css! { height: 50px; background: #ff0000; opacity: 0.5; }}>
                <box style={css! { height: 20px; background: #0000ff; }} />
            </box>
        },
    );
    let embed = outer.create(Tag::Embed);
    outer.set(embed, Attr::Styles(vec![css! { width: 100px; height: 100px; background: #ffffff; }]));
    outer.set(embed, Attr::Tree(Some(inner)));
    outer.set_children(outer.root(), vec![embed]);
    let scene = outer.frame().scene;
    let [group] = &scene.groups[..] else { panic!("{:?}\n{}", scene.groups, scene.to_text()) };
    let boxes: Vec<Rect> = scene.prims[group.prims.clone()]
        .iter()
        .map(|prim| match &prim.shape {
            Shape::Quad { rect, .. } => prim.transform.bounds(*rect),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(boxes, [Rect::new(0.0, 50.0, 100.0, 50.0), Rect::new(0.0, 50.0, 100.0, 20.0)]);
    assert_eq!(group.opacity, 0.5);
}

page! { Bars,
    <box style={css! { position: relative; width: 200px; height: 200px; background: #ffffff; }}>
        <box style={css! {
            position: absolute; left: 20px; top: 20px; width: 100px; height: 50px; border-left: 3px solid #0000ff;
            transform: translate(0px, 0.2px);
        }} />
        <box style={css! {
            position: absolute; left: 20px; top: 100px; width: 100px; height: 50px; border-top: 3px solid #0000ff;
            transform: translate(0.2px, 0px);
        }} />
    </box>
}

#[test]
fn a_side_without_a_border_shows_none_between_two_pixels() {
    let ui = mount_plain::<Bars>(());
    ui.resize(200.0, 200.0);
    let image = ui.screenshot();
    save("bars.png", &image);
    let white = |x: std::ops::Range<u32>, y: std::ops::Range<u32>| {
        for (x, y) in x.flat_map(|x| y.clone().map(move |y| (x, y))) {
            assert_eq!(image.pixel(x, y), [255; 4], "{x}, {y}");
        }
    };
    assert_eq!((at(&image, 21.0, 40.0), at(&image, 60.0, 101.0)), (BLUE, BLUE));
    white(60..260, 30..150);
    white(30..260, 210..310);
}
