//! `<webview>`: what an app sees of a page of the web, and the hole that it is seen through. The system's part is not
//! there in tests.

use earkeep_framework::{
    prelude::*,
    render::{Gpu, Offscreen},
    scene::{Image, Point, Shape},
    testing::mount_plain,
    tree::{Button, Content, Heard, Modifiers, Order},
};

#[derive(Props)]
struct PageProps {
    page: WebPage,
}
#[derive(Default)]
struct Page {
    is_open: Value<bool>,
}
#[view]
impl View for Page {
    fn render(self: Rc<Self>, props: Props<PageProps>) -> Template {
        template! {
            <box style={css! { position: relative; width: 100%; height: 100%; background: #ff0000; }}>
                <webview label="Help" page={props.page()} style={WEB} />
                <button label="Open" style={OPEN} on:click={|_| self.is_open.set(true)} />
                {self.is_open.get().then(|| template! {
                    <layer on:dismiss={|_| self.is_open.set(false)}><box style={MENU} role="menu" label="Menu" /></layer>
                })}
            </box>
        }
    }
}
const WEB: Style = css! { position: absolute; left: 20px; top: 20px; width: 160px; height: 60px; border-radius: 20px; };
const OPEN: Style = css! { position: absolute; left: 0; top: 0; width: 10px; height: 10px; };
const MENU: Style = css! { position: absolute; left: 80px; top: 30px; width: 40px; height: 20px; background: #0000ff; };

fn open(page: &WebPage) -> Ui {
    let ui = mount_plain::<Page>(PageProps { page: page.clone() });
    ui.resize(200.0, 100.0);
    ui
}

#[test]
fn a_page_says_where_it_is_and_what_it_is_asked() {
    let page = WebPage::url("https://example.com");
    assert_eq!((page.address().as_str(), page.content()), ("https://example.com", Content::Url(page.address())));
    page.back();
    page.run("a()");
    assert_eq!(page.orders(), [Order::Back, Order::Run("a()".into())]);
    assert_eq!(page.orders(), [], "each is done once");
    page.heard(Heard::Failed("offline".into()));
    assert_eq!(page.error().as_deref(), Some("offline"));
    page.show("<p>Hi");
    assert_eq!((page.address(), page.error()), (String::new(), None));
    let title = Value::<String>::default();
    let heard = title.clone();
    let page = page.on_message(move |text| heard.set(text.into())).allow(|url| url.starts_with("https://example.com/"));
    page.heard(Heard::Message("hello".into()));
    assert_eq!(title.get(), "hello");
    assert!(page.allows("https://example.com/a") && !page.allows("https://example.org/"));
    let id = page.id();
    assert_eq!(WebPage::find(id), Some(page.clone()));
    drop(page);
    assert_eq!(WebPage::find(id), None, "nothing keeps it");
}

#[test]
fn what_lies_over_a_page_gets_the_pointer() {
    let page = WebPage::html("");
    let ui = open(&page);
    assert!(ui.has_role(Role::Document, "Help"));
    let at = |x, y| ui.tree().web_at(Point::new(x, y));
    assert_eq!((at(100.0, 50.0), at(5.0, 50.0)), (Some(page.id()), None));
    ui.by_role(Role::Button, "Open").click();
    assert_eq!((at(100.0, 40.0), at(30.0, 50.0)), (None, None), "a click beside the menu closes it");
    let beside = Point::new(30.0, 50.0);
    ui.tree().pointer_pressed(beside, Button::Left, Modifiers::NONE);
    ui.tree().pointer_released(beside, Button::Left, Modifiers::NONE);
    ui.by_role(Role::Document, "Help").click();
    assert_eq!((at(100.0, 40.0), ui.tree().focused_web()), (Some(page.id()), Some(page.id())));
}

#[test]
fn asking_a_page_for_something_asks_for_a_frame() {
    let page = WebPage::html("");
    let ui = open(&page);
    ui.scene();
    assert!(!ui.tree().needs_frame());
    page.reload();
    assert!(ui.tree().needs_frame());
}

#[test]
fn a_page_is_seen_through_a_round_hole_under_what_is_over_it() {
    let page = WebPage::html("");
    let ui = open(&page);
    ui.by_role(Role::Button, "Open").click();
    let scene = ui.scene();
    assert!(scene.to_text().contains("web page 20,20 160x60 radius [20.0, 20.0, 20.0, 20.0]\n"), "{}", scene.to_text());
    let gpu = match Gpu::headless() {
        Ok(gpu) => gpu,
        Err(error) => return eprintln!("skipped: {error}"),
    };
    let pixels = |v: f32| (v * scene.scale) as u32;
    let mut target = Offscreen::new(&gpu, (pixels(200.0), pixels(100.0))).with_holes();
    let mut look = |scene: &_, x: f32, y: f32| {
        target.draw(&gpu, scene);
        target.read(&gpu).unwrap().pixel(pixels(x), pixels(y))
    };
    assert_eq!(look(&scene, 50.0, 50.0), [0, 0, 0, 0], "the page of the web");
    assert_eq!(look(&scene, 100.0, 40.0), [0, 0, 255, 255], "the menu over it");
    assert_eq!(look(&scene, 21.0, 21.0), [255, 0, 0, 255], "its corner is round");
    // One that fades is half there.
    let mut faint = scene.clone();
    faint.prims.iter_mut().filter(|p| matches!(p.shape, Shape::Web { .. })).for_each(|p| p.opacity = 0.5);
    let [.., alpha] = look(&faint, 50.0, 50.0);
    assert!((126..=129).contains(&alpha), "{alpha}");
    // Without the system's page there is something in its place.
    let plain = ui.screenshot();
    assert_eq!(plain.pixel(pixels(50.0), pixels(50.0))[3], 255);
}

#[test]
fn a_page_that_is_a_picture_is_cut_and_covered_as_anything_else() {
    const GREEN: [u8; 4] = [0, 255, 0, 255];
    let page = WebPage::html("");
    let ui = open(&page);
    ui.by_role(Role::Button, "Open").click();
    let mut scene = ui.scene();
    // Green on the left and white on the right.
    let row = [GREEN.repeat(80), [255; 4].repeat(80)].concat();
    let picture_of_page = Image::from_rgba(160, 60, row.repeat(60)).unwrap();
    for prim in &mut scene.prims {
        if let Shape::Web { picture, .. } = &mut prim.shape {
            *picture = Some(picture_of_page.clone());
        }
    }
    let look = |scene: &_, x: f32, y: f32| {
        let image = earkeep_framework::render::screenshot(scene).unwrap();
        image.pixel(x as u32, y as u32)
    };
    assert_eq!(scene.scale, 1.0);
    assert_eq!((look(&scene, 50.0, 50.0), look(&scene, 170.0, 50.0)), (GREEN, [255; 4]));
    assert_eq!(look(&scene, 100.0, 40.0), [0, 0, 255, 255], "the menu over it");
    assert_eq!(look(&scene, 21.0, 21.0), [255, 0, 0, 255], "its corner is round");
    // The next picture takes the place of the last.
    let next = Image::from_rgba(1, 1, vec![0, 0, 0, 255]).unwrap();
    for prim in &mut scene.prims {
        if let Shape::Web { picture, .. } = &mut prim.shape {
            *picture = Some(next.clone());
        }
        prim.opacity *= if matches!(prim.shape, Shape::Web { .. }) { 0.5 } else { 1.0 };
    }
    // Under it is the box with the globe, which is white or nearly so.
    let [red, ..] = look(&scene, 50.0, 50.0);
    assert!((110..=130).contains(&red), "half of what is under it: {red}");
}
