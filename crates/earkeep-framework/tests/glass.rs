//! `backdrop-filter`, `glass` and `inset` shadows: what is written in the scene, and pixel by
//! pixel what comes of it.

use earkeep_framework::{prelude::*, scene::Point, testing::mount_plain, tree::Modifiers};

macro_rules! page {
    ($name:ident, $($view:tt)*) => {
        #[derive(Default)]
        struct $name;
        #[component]
        impl View for $name {
            fn render(&self) -> Template { view! { $($view)* } }
        }
    };
}
/// The pixel at a point of the page, which is drawn with two for each.
fn at(image: &Image, x: f32, y: f32) -> [u8; 4] {
    image.pixel((x * 2.0) as u32, (y * 2.0) as u32)
}
fn red(image: &Image, x: f32, y: f32) -> u8 {
    at(image, x, y)[0]
}
fn save(name: &str, image: &Image) {
    if let Some(folder) = std::env::var_os("SCREENSHOTS") {
        std::fs::write(std::path::Path::new(&folder).join(name), image.to_png()).unwrap();
    }
}
fn shot<V: View<Vm = ()>>(name: &str) -> Image
where
    V::Props: Default + earkeep_framework::container::PropSet,
{
    let ui = mount_plain::<V>(Default::default());
    ui.resize(200.0, 100.0);
    let image = ui.screenshot();
    save(name, &image);
    image
}

const PAGE: Style = css! { position: relative; width: 200px; height: 100px; background: #ffffff; };
/// The left half of the page, black.
const HALF: Style = css! { position: absolute; left: 0; top: 0; width: 100px; height: 100px; background: #000000; };
/// Across the edge between black and white.
const PANE: Style = css! { position: absolute; left: 60px; top: 20px; width: 80px; height: 60px; border-radius: 20px; };
const BLUR: Style = css! { backdrop-filter: blur(8px); };

page! { Blurred,
    <box style={PAGE}><box style={HALF} /><box style={[PANE, BLUR]} /></box>
}

#[test]
fn what_is_behind_is_blurred_inside_the_round_box() {
    let image = shot::<Blurred>("blur.png");
    let middle = red(&image, 100.0, 50.0);
    assert!((100..=155).contains(&middle), "half black, half white: {middle}");
    assert!(red(&image, 92.0, 50.0) < middle && middle < red(&image, 108.0, 50.0));
    // Sharp above and below the pane, and in the corner that its radius cuts off.
    for y in [10.0, 90.0, 21.0] {
        let x = if y == 21.0 { 61.0 } else { 99.0 };
        assert_eq!(red(&image, x, y), 0);
        assert_eq!(red(&image, if y == 21.0 { 139.0 } else { 101.0 }, y), 255);
    }
    let text = {
        let ui = mount_plain::<Blurred>(());
        ui.resize(200.0, 100.0);
        ui.scene().to_text()
    };
    assert!(text.contains("backdrop 60,20 80x60 radius [20.0, 20.0, 20.0, 20.0] blur 8\n"), "{text}");
}

// Wider than the pane, so that there is nothing but white next to it on the right.
page! { Mirrored,
    <box style={PAGE}>
        <box style={css! { position: absolute; left: 0; top: 0; width: 60px; height: 100px; background: #000000; }} />
        <box style={css! {
            position: absolute; left: 60px; top: 20px; width: 80px; height: 60px; backdrop-filter: blur(20px);
        }} />
    </box>
}

#[test]
fn what_is_next_to_the_box_does_not_bleed_into_it() {
    let image = shot::<Mirrored>("mirrored.png");
    assert_eq!(at(&image, 61.0, 50.0), [255; 4]);
    assert_eq!(at(&image, 139.0, 50.0), [255; 4]);
}

page! { Coloured,
    <box style={PAGE}>
        <box style={css! { position: absolute; left: 0; top: 0; width: 200px; height: 100px; background: #ff0000; }} />
        <box style={css! {
            position: absolute; left: 0; top: 0; width: 50px; height: 100px; backdrop-filter: saturate(0);
        }} />
        <box style={css! {
            position: absolute; left: 50px; top: 0; width: 50px; height: 100px; backdrop-filter: brightness(50%);
        }} />
        <box style={css! {
            position: absolute; left: 100px; top: 0; width: 50px; height: 100px; opacity: 0.5;
            backdrop-filter: brightness(0);
        }} />
        <box style={css! {
            position: absolute; left: 150px; top: 0; width: 20px; height: 20px; transform: translate(10px, 40px) scale(2);
            backdrop-filter: brightness(0);
        }} />
    </box>
}

#[test]
fn colours_opacity_and_transforms() {
    let image = shot::<Coloured>("coloured.png");
    assert_eq!(at(&image, 25.0, 50.0), [54, 54, 54, 255], "the luminance of red");
    assert!((127..=128).contains(&red(&image, 75.0, 50.0)));
    assert!((127..=128).contains(&red(&image, 125.0, 50.0)), "half of black over red");
    assert_eq!((red(&image, 189.0, 69.0), red(&image, 151.0, 31.0)), (0, 0), "moved and twice as large");
    assert_eq!(red(&image, 195.0, 50.0), 255);
    assert_eq!(red(&image, 160.0, 10.0), 255, "not where it was laid out");
}

const SMALL: Style = css! { position: absolute; top: 20px; height: 60px; backdrop-filter: blur(6px); };

page! { OneAlone,
    <box style={PAGE}><box style={HALF} /><box style={[SMALL, css! { left: 70px; width: 40px; }]} /></box>
}
page! { TwoApart,
    <box style={PAGE}>
        <box style={HALF} />
        <box style={[SMALL, css! { left: 30px; width: 40px; }]} />
        <box style={[SMALL, css! { left: 70px; width: 40px; }]} />
    </box>
}
page! { Stacked,
    <box style={PAGE}>
        <box style={HALF} />
        <box style={[SMALL, css! { left: 100px; width: 60px; background: #ff0000; }]} />
        <box style={[SMALL, css! { left: 120px; width: 60px; }]} />
    </box>
}

#[test]
fn panes_next_to_each_other_and_over_each_other() {
    let (alone, apart) = (shot::<OneAlone>("alone.png"), shot::<TwoApart>("apart.png"));
    for x in [71.0, 90.0, 99.0, 101.0, 109.0] {
        assert_eq!(at(&alone, x, 50.0), at(&apart, x, 50.0), "a neighbour changes nothing, at {x}");
    }
    let stacked = shot::<Stacked>("stacked.png");
    // The second sees the first: its blur carries red beyond the first one's right edge.
    let [r, g, ..] = at(&stacked, 162.0, 50.0);
    assert!(r == 255 && g < 200, "{r} {g}");
    assert_eq!(at(&stacked, 178.0, 50.0), [255; 4]);
}

#[derive(Default)]
struct Scrolled;
#[component]
impl View for Scrolled {
    fn render(&self) -> Template {
        view! {
            <box style={PAGE}>
                <box label="List" style={css! { height: 100px; overflow: auto; }}>
                    <box style={css! { height: 100px; flex-shrink: 0; background: #000000; }} />
                    <box style={css! { height: 100px; flex-shrink: 0; }} />
                </box>
                <box style={css! {
                    position: absolute; left: 0; top: 0; width: 200px; height: 40px; backdrop-filter: blur(4px);
                }} />
            </box>
        }
    }
}

#[test]
fn what_scrolls_under_it_shows() {
    let ui = mount_plain::<Scrolled>(());
    ui.resize(200.0, 100.0);
    assert_eq!(red(&ui.screenshot(), 100.0, 20.0), 0);
    ui.tree().wheel(Point::new(100.0, 70.0), Point::new(0.0, 80.0), Modifiers::NONE);
    ui.settle();
    let image = ui.screenshot();
    save("scrolled.png", &image);
    let under = red(&image, 100.0, 20.0);
    assert!((100..=160).contains(&under), "the edge is now in the middle of the bar: {under}");
}

/// The window's scale factor makes the blur as much wider as everything else.
#[test]
fn scale_factors() {
    let ui = mount_plain::<Blurred>(());
    let drawn = |scale: f32| {
        ui.tree().resize((200.0, 100.0), scale);
        ui.settle();
        earkeep_framework::render::screenshot(&ui.scene()).unwrap()
    };
    let at = |image: &Image, scale: f32, x: f32| image.pixel((x * scale) as u32, (50.0 * scale) as u32)[0] as i32;
    let twice = drawn(2.0);
    for scale in [1.0, 1.5, 3.0] {
        let other = drawn(scale);
        for x in [80.0, 92.0, 100.0, 108.0, 120.0] {
            let (a, b) = (at(&other, scale, x), at(&twice, 2.0, x));
            assert!((a - b).abs() <= 12, "at {x} with {scale} pixels for each: {a}, not {b}");
        }
    }
}

page! { Lens,
    <box style={PAGE}>
        <box style={css! { position: absolute; left: 0; top: 0; width: 56px; height: 100px; background: #000000; }} />
        <box style={css! { position: absolute; left: 60px; top: 20px; width: 80px; height: 60px; glass: refraction(16px); }} />
    </box>
}
page! { Rimmed,
    <box style={PAGE}>
        <box style={HALF} />
        <box style={[PANE, css! { left: 10px; glass: rim(1); }]} />
    </box>
}

#[test]
fn glass_bends_at_its_edge_and_shines() {
    let image = shot::<Lens>("lens.png");
    assert_eq!(red(&image, 61.0, 50.0), 0, "the edge shows what is next to the pane");
    assert_eq!(red(&image, 61.0, 10.0), 255, "which is white where there is no glass");
    assert_eq!(red(&image, 100.0, 50.0), 255, "the middle is as it was");
    let image = shot::<Rimmed>("rim.png");
    assert!(red(&image, 30.0, 20.4) > 80, "a light on the top edge: {}", red(&image, 30.0, 20.4));
    assert_eq!(red(&image, 30.0, 50.0), 0);
}

page! { Frosted,
    <box style={PAGE}>
        <box style={HALF} />
        <box style={css! {
            position: absolute; left: 60px; top: 20px; width: 80px; height: 60px; backdrop-filter: blur(8px);
            glass: refraction(10px) rim(0.5); background: rgba(255, 0, 0, 0.5);
        }} />
    </box>
}
page! { Asked,
    <box style={PAGE}>
        <box style={css! {
            width: 50px; height: 50px; backdrop-filter: blur(8px);
            @media (prefers-reduced-transparency: reduce) { backdrop-filter: none; background: #00ff00; }
        }} />
    </box>
}

#[test]
fn reduced_transparency_makes_glass_a_surface() {
    let ui = mount_plain::<Frosted>(());
    ui.resize(200.0, 100.0);
    assert!(ui.scene().to_text().contains("backdrop"));
    let check = |ui: &Ui| {
        let text = ui.scene().to_text();
        assert!(!text.contains("backdrop") && !text.contains("rim"), "{text}");
        let image = ui.screenshot();
        assert_eq!(at(&image, 62.0, 50.0), at(&image, 138.0, 50.0), "nothing shows through");
    };
    ui.set_theme(Theme::light().with_reduced_transparency());
    check(&ui);
    ui.set_theme(Theme::light());
    assert!(ui.scene().to_text().contains("backdrop"));
    ui.tree().set_reduced_transparency(true);
    ui.settle();
    check(&ui);

    let asked = mount_plain::<Asked>(());
    asked.tree().set_reduced_transparency(true);
    asked.settle();
    let text = asked.scene().to_text();
    assert!(text.contains("fill #00ff00") && !text.contains("backdrop"), "{text}");
}

page! { Sunken,
    <box style={PAGE}>
        <box style={css! {
            position: absolute; left: 20px; top: 20px; width: 60px; height: 60px; border-radius: 10px;
            border: 2px solid #0000ff; background: #ffffff; box-shadow: inset 0 8px 0 0 #000000;
        }} />
        <box style={css! {
            position: absolute; left: 110px; top: 20px; width: 60px; height: 60px; box-shadow: inset 0 0 8px 4px #000000;
        }} />
    </box>
}

#[test]
fn inset_shadows_are_inside_the_border() {
    let image = shot::<Sunken>("inset.png");
    assert_eq!(at(&image, 50.0, 25.0), [0, 0, 0, 255], "moved down, so dark at the top");
    assert_eq!(at(&image, 50.0, 50.0), [255; 4]);
    assert_eq!(at(&image, 50.0, 76.0), [255; 4]);
    assert_eq!(at(&image, 50.0, 21.0), [0, 0, 255, 255], "not over the border");
    assert_eq!(at(&image, 50.0, 18.0), [255; 4], "nor outside");
    assert!(red(&image, 111.0, 50.0) < 90 && red(&image, 140.0, 50.0) > 240);
    assert!((60..=200).contains(&red(&image, 114.0, 50.0)));
}

const FADED: Style = css! { position: absolute; left: 20px; top: 20px; width: 80px; height: 60px; opacity: 0.5; };
const OVER_IT: Style = css! { position: absolute; left: 0; top: 0; width: 40px; height: 60px; };

page! { Together,
    <box style={PAGE}>
        <box style={[FADED, css! { background: #000000; }]}><box style={[OVER_IT, css! { background: #ffffff; }]} /></box>
    </box>
}
page! { Nested,
    <box style={PAGE}>
        <box style={[FADED, css! { background: #000000; }]}>
            <box style={[OVER_IT, css! { background: #000000; opacity: 0.5; }]}>
                <box style={[OVER_IT, css! { background: #ffffff; }]} />
            </box>
        </box>
    </box>
}
page! { FadedGlass,
    <box style={PAGE}>
        <box style={HALF} />
        <box style={[css! { position: absolute; left: 60px; top: 20px; width: 80px; height: 60px; opacity: 0.5; }, BLUR]}>
            <box style={[OVER_IT, css! { width: 10px; background: #ffffff; }]} />
        </box>
    </box>
}
page! { NoGround,
    <box style={PAGE}><box style={[PANE, css! { box-shadow: 0 0 10px #000000; }]} /></box>
}

#[test]
fn what_fades_does_so_as_one_picture() {
    let image = shot::<Together>("together.png");
    // White over black is white, and half of it over white too. Nothing of the black shows through.
    assert_eq!(red(&image, 40.0, 50.0), 255);
    assert!((126..=129).contains(&red(&image, 80.0, 50.0)));
    assert_eq!(red(&image, 110.0, 50.0), 255);
    let image = shot::<Nested>("nested.png");
    // Inside, half white over black. Outside, half of that over white.
    assert!((190..=193).contains(&red(&image, 40.0, 50.0)), "{}", red(&image, 40.0, 50.0));
    assert!((126..=129).contains(&red(&image, 80.0, 50.0)));
}

#[test]
fn glass_that_fades_still_shows_what_is_behind_it() {
    let image = shot::<FadedGlass>("faded_glass.png");
    // Half of the white box over black.
    assert!((126..=129).contains(&red(&image, 65.0, 50.0)), "{}", red(&image, 65.0, 50.0));
    // Half sharp and half blurred, on both sides of the edge.
    let (dark, light) = (red(&image, 98.0, 50.0), red(&image, 102.0, 50.0));
    assert!((30..=65).contains(&dark), "{dark}");
    assert!((190..=225).contains(&light), "{light}");
    assert_eq!((red(&image, 50.0, 50.0), red(&image, 150.0, 50.0)), (0, 255));
}

#[test]
fn a_shadow_is_not_seen_under_its_box() {
    let image = shot::<NoGround>("no_ground.png");
    assert_eq!(red(&image, 100.0, 50.0), 255);
    assert_eq!(red(&image, 64.0, 50.0), 255);
    assert!(red(&image, 58.0, 50.0) < 200);
}
