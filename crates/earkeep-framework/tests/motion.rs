use earkeep_framework::{prelude::*, style::Color, testing::mount_plain};

const FADES: Style = css! {
    transition: opacity 100ms linear, transform 100ms linear;
    @starting { opacity: 0; }
    @leaving { opacity: 0; transform: scale(0.9); }
};
const PULSE: Style = css! {
    width: 10px; height: 10px; animation: pulse-slow 1s ease-in-out infinite alternate;
    @keyframes pulse-slow { from { opacity: 1; } 50% { opacity: 0.5; } to { opacity: 1; } }
};

#[derive(Default)]
struct Toggled {
    open: Value<bool>,
}
#[view]
impl View for Toggled {
    type Props = ();
    fn render(&self, _: Props<()>) -> Template {
        let open = self.open.clone();
        let delay = 40;
        template! {
            <button on:click={|_| open.toggle()}>"Toggle"</button>
            {if self.open.get() {
                template! { <box style={FADES}><text>"Here"</text></box> }
            } else {
                Template::Empty
            }}
            <box style={[PULSE, css! { animation-delay: {delay}ms; @keyframes other { to { height: {delay}px; } } }]} />
        }
    }
}

#[test]
fn a_view_leaves_and_comes_back() {
    let ui = mount_plain::<Toggled>(());
    let empty = ui.tree().len();
    let toggle = || ui.by_role(Role::Button, "Toggle").click();
    toggle();
    assert!(ui.has_text("Here"));
    ui.advance(Duration::from_millis(200));
    let open = ui.tree().len();
    toggle();
    assert!(!ui.has_text("Here"));
    assert_eq!(ui.tree().len(), open);
    toggle();
    assert!(ui.has_text("Here"));
    ui.advance(Duration::from_millis(200));
    assert_eq!(ui.tree().len(), open);
    toggle();
    ui.advance(Duration::from_millis(200));
    assert_eq!(ui.tree().len(), empty);
    // Closing a page leaves nothing behind.
    toggle();
    ui.close();
    assert_eq!(ui.tree().len(), 1);
}

fn ms(ms: u64) -> Duration {
    Duration::from_millis(ms)
}

#[derive(Default)]
struct Pane {
    open: Value<bool>,
    box_: ElementRef,
}
#[view]
impl View for Pane {
    type Props = ();
    fn render(&self, _: Props<()>) -> Template {
        let open = self.open.clone();
        let width = Animated::follow({
            let open = open.clone();
            move || if open.get() { 300.0 } else { 100.0 }
        })
        .by(Motion::ms(100).ease(Timing::LINEAR));
        let at = self.box_.clone();
        template! {
            <button on:click={|_| open.toggle()}>"Toggle"</button>
            <box ref={at} label="Pane" role="group" style={css! { height: 10px; width: {width.get()}px; }} />
        }
    }
}

#[test]
fn a_value_follows_and_a_view_follows_it() {
    let ui = mount_plain::<Pane>(());
    let width = || ui.tree().bounds(ui.by_role(Role::Group, "Pane").id()).unwrap().w;
    assert_eq!(width(), 100.0);
    ui.by_role(Role::Button, "Toggle").click();
    ui.advance(ms(50));
    assert!((width() - 200.0).abs() < 1.0, "{}", width());
    ui.advance(ms(50));
    assert_eq!(width(), 300.0);
}

#[test]
fn a_spring_keeps_its_speed_and_says_when_it_is_there() {
    let ui = mount_plain::<Pane>(());
    let x = Animated::new(0.0).by(Spring::SMOOTH);
    let life = Life::new();
    let said = Value::new(Vec::new());
    let wait = |done: earkeep_framework::lifecycle::Done| {
        let said = said.clone();
        life.spawn(async move {
            let arrived = done.await;
            said.update(|s| s.push(arrived));
        });
    };
    wait(x.to(100.0));
    ui.advance(ms(100));
    let there = x.get();
    assert!(there > 20.0 && there < 90.0, "{there}");
    wait(x.to(0.0));
    // It goes on a little before it turns.
    ui.advance(ms(8));
    assert!(x.get() > there, "{} {there}", x.get());
    ui.advance(ms(2000));
    assert_eq!((x.get(), x.is_moving(), said.get()), (0.0, false, vec![false, true]));

    let most = Value::new(0.0f32);
    let bouncy = Animated::new(0.0).by(Spring::BOUNCY);
    bouncy.to(100.0);
    for _ in 0..200 {
        ui.advance(ms(10));
        most.set(most.get().max(bouncy.get()));
    }
    assert!(most.get() > 105.0 && bouncy.get() == 100.0, "{most:?}");
    // Nobody is left who wants frames.
    drop(bouncy.to(0.0));
    drop(bouncy);
    ui.advance(ms(50));
    assert!(!earkeep_framework::lifecycle::clock::wants_frames());
}

#[test]
fn an_overdamped_spring_arrives_too_and_colours_mix() {
    let ui = mount_plain::<Pane>(());
    let x = Animated::new(0.0).by(Spring::new(300.0, 2.0));
    x.to(10.0);
    let color = Animated::new(Color::hex(0)).by(Motion::ms(100).ease(Timing::LINEAR).after(ms(100)));
    color.to(Color::hex(0xff0000ff));
    ui.advance(ms(100));
    assert!(x.get() > 0.0 && x.get() < 10.0 && color.get() == Color::hex(0));
    ui.advance(ms(50));
    assert_eq!((color.get().r, color.get().a / 2), (255, 64));
    ui.advance(ms(3000));
    assert_eq!((x.get(), color.get()), (10.0, Color::hex(0xff0000ff)));
}
