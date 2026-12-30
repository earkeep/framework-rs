use earkeep_framework::{
    prelude::*,
    scene::{Point, Rect, Shape},
    tree::{Button, Draw, Painter},
};

use crate::{
    GalleryContainer,
    camera::{Camera, Sight},
    finder::{Finder, Finds, Found, Select},
    frame::StoryFrame,
    icons,
    reload::Building,
    search::parts,
    stage::{Choice, MARGIN, ROW_LABEL, SET_PADDING, StageViewModel},
    theme::token,
    vm::{CanvasRow, GalleryViewModel, Look, Platform, StoryRef, Target, TextSize},
};

const SHORTCUTS: [(&[&str], &str); 17] = [
    (&["v"], "Move: pan, zoom and use the stories"),
    (&["c"], "Comment on an element, for the agent"),
    (&["Drag"], "Pan"),
    (&["Wheel"], "Pan"),
    (&["⌘", "Wheel"], "Zoom at the pointer (ctrl and pinch too)"),
    (&["+", "−"], "Zoom in, out"),
    (&["0"], "Zoom to 100%"),
    (&["1"], "Fit the canvas"),
    (&["2"], "Zoom to the selected story (100% at its top, if it does not fit)"),
    (&["[", "]"], "Previous, next canvas"),
    (&["/"], "Search every story"),
    (&["Click"], "Select a story"),
    (&["Double-click"], "Enter a story to use it"),
    (&["Esc"], "Close a comment, leave comment mode or the story, clear the selection"),
    (&["d"], "Flip light and dark"),
    (&["k"], "The next UI kit, if there are several"),
    (&["?"], "Show or hide this help"),
];

/// Every story of the program on canvases without an end, one for each title.
#[derive(Default)]
pub struct Gallery {
    help: Value<bool>,
    searching: Value<bool>,
    tools: ElementRef,
    bar: ElementRef,
    view: ElementRef,
    pan: Value<Option<Pan>>,
}

/// A press on the canvas, which is a click until it has moved.
#[derive(Clone, Copy, PartialEq)]
struct Pan {
    button: Button,
    from: Point,
    camera: Point,
    moved: bool,
    on: Option<StoryRef>,
}
const PAN_AFTER: f32 = 4.0;

const PINCH_ZOOM: f32 = 0.01;
/// A notch of a mouse's wheel is 40 pixels, and so a tenth.
const SCROLL_ZOOM: f32 = 0.0025;
/// A wheel that is turned fast sends many notches in one event.
const MOST_AT_ONCE: f32 = 0.15;

type Vm = Rc<dyn GalleryViewModel>;
type Stage = Rc<dyn StageViewModel>;

impl Gallery {
    fn look_at(&self, stage: &dyn StageViewModel) {
        let Some(view) = self.view.bounds() else { return };
        let top = self.bar.bounds().map_or(0.0, |b| b.bottom());
        stage.seen(Sight { width: view.w, height: view.h, top });
    }

    /// Leaves what is innermost, if there is something to leave.
    fn escape(&self, vm: &dyn GalleryViewModel, stage: &dyn StageViewModel) -> bool {
        if vm.escape() {
            return true;
        }
        if stage.entered().is_some() {
            stage.leave();
        } else if self.help.get() {
            self.help.set(false);
        } else if stage.selected().is_some() {
            stage.select(None);
        } else {
            return false;
        }
        true
    }

    /// Returns whether the key did something.
    fn key(&self, e: &Event, vm: &dyn GalleryViewModel, stage: &dyn StageViewModel) -> bool {
        let m = e.modifiers;
        match &*e.key.key {
            "Escape" => return self.escape(vm, stage),
            "BrowserBack" => {
                let is_inside = vm.canvas().is_some();
                let has_left = self.escape(vm, stage);
                if !has_left {
                    vm.go(None);
                }
                return has_left || is_inside;
            }
            _ => {}
        }
        if stage.entered().is_some() || m.ctrl || m.alt || m.meta || e.is_typing() {
            return false;
        }
        match &*e.key.key {
            "/" => self.searching.set(true),
            "?" => self.help.toggle(),
            "d" => vm.flip(),
            "k" if !vm.kits().is_empty() => vm.set_kit((vm.kit() + 1) % vm.kits().len()),
            "[" => vm.step(-1),
            "]" => vm.step(1),
            // The index has no camera.
            _ if vm.canvas().is_none() => return false,
            "+" | "=" => stage.zoom(1.25),
            "-" => stage.zoom(0.8),
            "0" => stage.zoom_to_100(),
            "1" => stage.fit(),
            "2" => stage.fly_to_selected(),
            "v" => vm.set_commenting(false),
            "c" => vm.set_commenting(true),
            _ => return false,
        }
        true
    }

    fn press(&self, e: &Event, stage: &dyn StageViewModel) {
        let on = stage.story_at(e.position);
        if e.button == Button::Right || (on.is_some() && on == stage.entered()) {
            return;
        }
        stage.leave();
        let camera = stage.camera();
        // Where it is now, so that a flight ends there.
        stage.move_to(camera.x, camera.y);
        self.pan.set(Some(Pan {
            button: e.button,
            from: e.position,
            camera: Point::new(camera.x, camera.y),
            moved: false,
            on,
        }));
    }
    fn drag(&self, e: &Event, stage: &dyn StageViewModel) {
        let Some(pan) = self.pan.get() else { return };
        if !pan.moved && e.position.distance(pan.from) < PAN_AFTER {
            return;
        }
        if !pan.moved {
            // Goes on outside of the window.
            e.capture_pointer();
            self.pan.set(Some(Pan { moved: true, ..pan }));
        }
        let by = e.position - pan.from;
        stage.move_to(pan.camera.x + by.x, pan.camera.y + by.y);
    }
    fn release(&self, e: &Event, stage: &dyn StageViewModel) {
        if let Some(pan) = self.pan.take().filter(|p| !e.is_cancelled && !p.moved && p.button == Button::Left) {
            stage.select(pan.on);
        }
    }
    fn wheel(&self, e: &Event, stage: &dyn StageViewModel) {
        if e.modifiers.ctrl || e.modifiers.meta {
            // A pinch comes with Ctrl, and what is between the fingers has to follow them. Scrolling
            // goes much further than fingers do, so with Cmd each pixel counts for less.
            let rate = if e.modifiers.meta { SCROLL_ZOOM } else { PINCH_ZOOM };
            let by = (-e.delta.y * rate).clamp(-MOST_AT_ONCE, MOST_AT_ONCE);
            stage.zoom_at(e.position, by.exp());
        } else if stage.entered().is_none_or(|s| stage.story_at(e.position) != Some(s)) {
            let turned = e.modifiers.shift && e.delta.x == 0.0;
            let by = if turned { Point::new(e.delta.y, 0.0) } else { e.delta };
            stage.pan(Point::new(-by.x, -by.y));
        }
        e.prevent_default();
    }

    fn canvas(self: &Rc<Self>, vm: &Vm, stage: &Stage) -> Template {
        let (this, vm, stage) = (self.clone(), vm.clone(), stage.clone());
        let title = vm.title();
        let (group, name) = (parts(&title).0.to_uppercase(), parts(&title).1.to_owned());
        template! {
            <box
                style={[VIEWPORT, if vm.commenting() { CROSS } else if this.pan.get().is_some_and(|p| p.moved) { HELD } else { Style::NONE }]}
                role="main" label={title.clone()} ref={this.view}
                on:resize={|_| this.look_at(&*stage)}
                on:pointerdown={|e| this.press(e, &*stage)}
                on:pointermove={|e| this.drag(e, &*stage)}
                on:pointerup={|e| this.release(e, &*stage)}
                on:wheel={|e| this.wheel(e, &*stage)}
                on:dblclick={|e| if let Some(story) = stage.story_at(e.position).filter(|_| !vm.commenting()) { stage.enter(story) }}
            >
                <canvas style={GRID} draw={{ let camera = stage.camera(); Draw::new(move |p| dots(p, camera)) }} />
                <box style={[WORLD, seen_from(stage.camera()), if stage.zooming() { ZOOMING } else { Style::NONE }]}>
                    {repeat(stage.sets(), |s| s.0.clone(), |s| template! { {set(&s.0, s.1, stage.unscaled())} })}
                    <box style={[ANCHOR, css! { left: {MARGIN}px; top: {MARGIN}px; transform: scale({stage.grown()}); }]}>
                        <box style={HEADING}>
                            <text style={GROUP}>{group.clone()}</text>
                            <text style={TITLE} role="heading">{name.clone()}</text>
                        </box>
                    </box>
                    {repeat(stage.rows(), |r| r.0.clone(), |r| template! {
                        <box style={[ANCHOR, css! { left: {r.1.x}px; top: {r.1.y}px; transform: scale({stage.grown()}); }]}>
                            <text style={[ROW, css! { width: {ROW_LABEL}px; }]}>{r.0.clone()}</text>
                        </box>
                    })}
                    {repeat(stage.frames(), |f| (f.story.0.module, f.story.0.name), |f| template! {
                        <StoryFrame story={f.story} place={f.rect} />
                    })}
                </box>
                <box style={STRIP} />
            </box>
        }
    }

    fn bar(self: &Rc<Self>, vm: &Vm, stage: &Stage) -> Template {
        let (this, vm, stage) = (self.clone(), vm.clone(), stage.clone());
        let all = Choice { value: String::new(), label: "All canvases".into() };
        let canvas = |c: CanvasRow| {
            let (group, name) = parts(&c.title);
            Choice { label: format!("{group} · {name}"), value: c.title.clone() }
        };
        let canvases: Vec<_> = std::iter::once(all).chain(vm.canvases().into_iter().map(canvas)).collect();
        template! {
            <box style={BAR_AT}><box style={BAR} ref={this.bar} role="group" label="Gallery" on:resize={|_| this.look_at(&*stage)}>
                <button style={LOGO} label="All canvases" on:click={|_| vm.go(None)}><icon src={icons::mark()} style={MARK} /></button>
                <box style={KEPT}><Select
                    label="Canvas" choices={canvases.clone()} value={vm.title()} width={178.0_f32}
                    on:pick={|title: String| vm.go(Some(title.clone()).filter(|t| !t.is_empty()))}
                /></box>
                {vm.canvas().map(|_| template! {
                    <box style={KEPT}><Select
                        label="Story" choices={stage.choices()} width={146.0_f32}
                        value={stage.selected().map(|s| s.0.name.to_owned()).unwrap_or_default()}
                        on:pick={|name: String| stage.pick(&name)}
                    /></box>
                })}
                {(!vm.kits().is_empty()).then(|| template! {
                    <box style={PILLS} role="group" label="UI kit">
                        {vm.kits().into_iter().enumerate().map(|(i, name)| template! {
                            <button
                                style={[PILL, if vm.kit() == i { CHOSEN } else { Style::NONE }]}
                                checked={vm.kit() == i} on:click={|_| vm.set_kit(i)}
                            >{name}</button>
                        }).collect::<Vec<_>>()}
                    </box>
                })}
                <box style={PILLS} role="group" label="Appearance">
                    {[(Look::System, "System", icons::system()), (Look::Light, "Light", icons::sun()), (Look::Dark, "Dark", icons::moon())]
                        .into_iter().map(|(look, name, icon)| template! {
                            <button
                                style={[PILL, if vm.look().get() == look { CHOSEN } else { Style::NONE }]}
                                label={name} checked={vm.look().get() == look} on:click={|_| vm.look().set(look)}
                            ><icon src={icon.clone()} style={[SMALL, if vm.look().get() == look { INK } else { Style::NONE }]} /></button>
                        }).collect::<Vec<_>>()}
                </box>
                {(vm.targets().len() > 1).then(|| template! {
                    <box style={PILLS} role="group" label="Target">
                        {vm.targets().iter().map(|&target| template! {
                            <button
                                style={[PILL, if vm.target() == target { CHOSEN } else { Style::NONE }]}
                                checked={vm.target() == target} on:click={|_| vm.set_target(target)}
                            >{target.name()}</button>
                        }).collect::<Vec<_>>()}
                    </box>
                })}
                <box style={PILLS} role="group" label="Platform">
                    {vm.target().platforms().into_iter().map(Some).chain([None]).map(|platform| template! {
                        <button
                            style={[PILL, if vm.platform() == platform { CHOSEN } else { Style::NONE }]}
                            label={controls_of(vm.target(), platform)}
                            checked={vm.platform() == platform} on:click={|_| vm.set_platform(platform)}
                        >{platform.map_or("None", Platform::name)}</button>
                    }).collect::<Vec<_>>()}
                </box>
                {(vm.target() == Target::Phone).then(|| template! {
                    <box style={PILLS} role="group" label="Text size">
                        {TextSize::ALL.into_iter().zip([12.0_f32, 15.0, 18.0]).map(|(size, px)| template! {
                            <button
                                style={[PILL, css! { font-size: {px}px; }, if vm.text_size() == size { CHOSEN } else { Style::NONE }]}
                                label={size.name()} checked={vm.text_size() == size} on:click={|_| vm.set_text_size(size)}
                            >"A"</button>
                        }).collect::<Vec<_>>()}
                    </box>
                })}
            </box></box>
        }
    }

    fn tools(self: &Rc<Self>, vm: &Vm) -> Template {
        let (this, vm) = (self.clone(), vm.clone());
        template! {
            <box
                style={TOOLS} ref={this.tools}
                on:pointerdown$window={|e| if this.help.get() && !e.bounds().contains(e.position) { this.help.set(false) }}
            >
                <box style={TOOLS_ROW}>
                    {vm.canvas().map(|_| template! {
                        <box style={MODES} role="group" label="Mode">
                            <button
                                style={[MODE, if vm.commenting() { Style::NONE } else { ON }]} label="Move (v)"
                                checked={!vm.commenting()} on:click={|_| vm.set_commenting(false)}
                            ><icon src={icons::pointer()} style={if vm.commenting() { OFF_ICON } else { ON_ICON }} /></button>
                            <button
                                style={[MODE, if vm.commenting() { ON } else { Style::NONE }]} label="Comment (c)"
                                checked={vm.commenting()} on:click={|_| vm.set_commenting(true)}
                            >
                                <icon src={icons::comment()} style={if vm.commenting() { ON_ICON } else { OFF_ICON }} />
                                {(!vm.comments().is_empty()).then(|| template! { <text style={COUNT}>{vm.comments().len()}</text> })}
                            </button>
                        </box>
                    })}
                    <button
                        style={[HELP, if this.help.get() { HELP_ON } else { Style::NONE }]} label="Shortcuts (?)"
                        on:click={|_| this.help.toggle()}
                    >"?"</button>
                </box>
                {this.help.get().then(|| template! {
                    <box style={PANEL} role="dialog" label="Shortcuts">
                        <text style={PANEL_TITLE}>"Shortcuts"</text>
                        {SHORTCUTS.into_iter().map(|(keys, what)| template! {
                            <box style={SHORTCUT}>
                                <box style={KEYS}>{keys.iter().map(|k| template! { <text style={KEY}>{*k}</text> }).collect::<Vec<_>>()}</box>
                                <text style={WHAT}>{what}</text>
                            </box>
                        }).collect::<Vec<_>>()}
                    </box>
                })}
            </box>
        }
    }

    fn search(self: &Rc<Self>, stage: &Stage) -> Template {
        let (this, stage) = (self.clone(), stage.clone());
        let top = this.bar.bounds().map_or(64.0, |b| b.bottom()) + 8.0;
        let of = stage.clone();
        // No title has a line break.
        let finds = Finds::new(move |query| {
            let row = |e: crate::search::Entry| Found {
                value: format!("{}\n{}", e.title, e.name),
                place: e.place(),
                name: e.label,
                chosen: false,
            };
            of.found(query).into_iter().map(row).collect()
        });
        template! {
            <box style={[SEARCH_AT, css! { top: {top}px; }]}>
                <box
                    style={SEARCH} role="dialog" label="Search stories"
                    on:pointerdown$window={|e| if !e.bounds().contains(e.position) { this.searching.set(false) }}
                >
                    <Finder
                        label="Search stories" placeholder="Search every story: canvas, row or name" nothing="No story matches"
                        finds={finds.clone()} on:close={|_| this.searching.set(false)}
                        on:pick={|value: String| {
                            this.searching.set(false);
                            if let Some((title, name)) = value.split_once('\n') {
                                stage.show(title.to_owned(), name);
                            }
                        }}
                    />
                </box>
            </box>
        }
    }
}

#[view(container = GalleryContainer)]
impl View for Gallery {
    type Vm = dyn StageViewModel;

    fn render(self: Rc<Self>, stage: Rc<Self::Vm>) -> Template {
        let vm = stage.gallery();
        template! {
            <box style={PAGE} on:keydown$window={|e| if self.key(e, &*vm, &*stage) { e.prevent_default() }}>
                {if vm.canvas().is_some() { self.canvas(&vm, &stage) } else { index(&vm) }}
                {self.bar(&vm, &stage)}
                {self.tools(&vm)}
                {vm.canvas().map(|_| zoom(&stage))}
                {self.searching.get().then(|| self.search(&stage))}
                {building(&vm)}
            </box>
        }
    }
}

/// What there is to know of the new build. A quick one comes and goes without a word.
fn building(vm: &Vm) -> Template {
    let vm = vm.clone();
    template! {
        {match vm.building() {
            Building::No => template! {},
            Building::Yes => template! { <box style={NEWS} role="status" label="Build"><text style={NEWS_TEXT}>"Building…"</text></box> },
            Building::Ready(_) => template! {
                <box style={NEWS} role="status" label="Build">
                    <text style={NEWS_TEXT}>{if vm.card().is_some() { "The new build opens when the comment is closed" } else { "Opening the new build…" }}</text>
                </box>
            },
            Building::Failed(error) => template! {
                <box style={[NEWS, BROKEN]} role="alert" label="Build">
                    <text style={BROKEN_TITLE}>"It does not compile. This is still the build before."</text>
                    <text style={BROKEN_TEXT}>{error.clone()}</text>
                </box>
            },
        }}
    }
}

fn controls_of(target: Target, platform: Option<Platform>) -> String {
    match (target, platform) {
        (_, None) => "None: only the app".into(),
        (Target::Desktop, Some(platform)) => format!("Window of {}", platform.name()),
        (Target::Phone, Some(platform)) => format!("Phone with {}", platform.name()),
    }
}

fn seen_from(camera: Camera) -> Style {
    css! { transform: translate({camera.x}px, {camera.y}px) scale({camera.scale}); }
}

fn set(name: &str, r: Rect, unscaled: f32) -> Template {
    let name = format!("{name} · versions").to_uppercase();
    // Above the names of the stories, which keep their size when the room around them shrinks.
    let above = (24.0 - SET_PADDING / unscaled).max(4.0);
    template! {
        <box style={[SET, css! { left: {r.x}px; top: {r.y}px; width: {r.w}px; height: {r.h}px; }]}>
            <box style={[ANCHOR, css! { left: 0; top: 0; transform: scale({unscaled}); }]}><text style={[SET_NAME, css! { padding-bottom: {above}px; }]}>{name.clone()}</text></box>
        </box>
    }
}

/// The dots lie in the world. Each level of them is four times as wide as the next one, and has
/// larger dots; zooming in brings finer ones up between them.
fn dots(p: &mut Painter, camera: Camera) {
    const FINEST: f32 = 8.0;
    const RATIO: f32 = 4.0;
    /// A level starts to show when its dots are so far from each other, and is all there at so far.
    const APPEARS: (f32, f32) = (6.0, 16.0);
    let ((w, h), color) = (p.size(), p.color(&token::dot));
    let mut step = FINEST * camera.scale;
    if !camera.is_sound() {
        return;
    }
    while step < APPEARS.0 {
        step *= RATIO;
    }
    while step <= w.max(h) {
        let part = ((step - APPEARS.0) / (APPEARS.1 - APPEARS.0)).clamp(0.0, 1.0);
        p.draw(Shape::Dots {
            rect: Rect::new(0.0, 0.0, w, h),
            at: Point::new(camera.x.rem_euclid(step), camera.y.rem_euclid(step)),
            step,
            radius: (0.4 + step / 64.0).min(1.25),
            color: color.fade(part * part * (3.0 - 2.0 * part)),
        });
        step *= RATIO;
    }
}

fn index(vm: &Vm) -> Template {
    let vm = vm.clone();
    let groups = {
        let vm = vm.clone();
        move || {
            let mut groups: Vec<(String, Vec<CanvasRow>)> = Vec::new();
            for canvas in vm.canvases() {
                let group = parts(&canvas.title).0.to_owned();
                match groups.last_mut().filter(|(g, _)| *g == group) {
                    Some((_, all)) => all.push(canvas),
                    None => groups.push((group, vec![canvas])),
                }
            }
            groups
        }
    };
    template! {
        <box style={INDEX} role="main" label="All canvases">
            <box style={UNDER_BAR} />
            {repeat(groups(), |g| g.0.clone(), |g| template! {
                <box>
                    <text style={INDEX_GROUP} role="heading">{g.0.to_uppercase()}</text>
                    <box style={INDEX_GRID}>
                        {repeat(g.1.clone(), |c| c.title.clone(), |c| {
                            let (title, name) = (c.title.clone(), parts(&c.title).1.to_owned());
                            let many = if c.count == 1 { "story" } else { "stories" };
                            let said = if c.comments == 1 { "comment" } else { "comments" };
                            template! {
                                <button style={CARD} label={name.clone()} on:click={|_| vm.go(Some(title.clone()))}>
                                    <text style={CARD_NAME}>{name.clone()}</text>
                                    <text style={CARD_META}>{c.count} " " {many}</text>
                                    {(!c.rows.is_empty()).then(|| template! { <text style={CARD_ROWS}>{c.rows.join(" · ")}</text> })}
                                    {(c.comments > 0).then(|| template! { <text style={CARD_COMMENTS}>{c.comments} " " {said}</text> })}
                                </button>
                            }
                        })}
                    </box>
                </box>
            })}
        </box>
    }
}

fn zoom(stage: &Stage) -> Template {
    let stage = stage.clone();
    template! {
        <box style={HUD} role="group" label="Zoom">
            <button style={HUD_BUTTON} label="Zoom out (-)" on:click={|_| stage.zoom(0.8)}>"−"</button>
            <text style={ZOOM}>{(stage.scale() * 100.0).round()} "%"</text>
            <button style={HUD_BUTTON} label="Zoom in (+)" on:click={|_| stage.zoom(1.25)}>"+"</button>
            <button style={HUD_BUTTON} label="Zoom to 100% (0)" on:click={stage.zoom_to_100}>"1:1"</button>
            <button style={HUD_BUTTON} label="Fit the canvas (1)" on:click={stage.fit}>"Fit"</button>
        </box>
    }
}

const PAGE: Style = css! { position: relative; height: 100%; background: $ground; overflow: clip; };
const VIEWPORT: Style = css! { position: absolute; inset: 0; overflow: clip; cursor: grab; };
/// Beside and behind the bar. The canvas still hears the wheel here.
const NEWS: Style = css! {
    position: absolute; left: 16px; bottom: max(16px, env(safe-area-inset-bottom)); z-index: 20; display: flex; flex-direction: column; gap: 8px; padding: 10px 14px;
    background: $paper; border: 1px solid $border; border-radius: 12px; box-shadow: 0 6px 20px $shadow;
};
const NEWS_TEXT: Style = css! { font-size: 13px; color: $text-2; };
const BROKEN: Style = css! { max-width: 80vw; max-height: 50vh; border-color: $danger; overflow: auto; };
const BROKEN_TITLE: Style = css! { flex-shrink: 0; font-size: 13px; font-weight: 600; color: $ink; };
const BROKEN_TEXT: Style =
    css! { flex-shrink: 0; font-family: $mono; font-size: 12px; color: $ink; white-space: pre-wrap; };
const STRIP: Style = css! { position: absolute; top: 0; left: 0; right: 0; height: env(titlebar-height); app-region: drag; cursor: default; };
const HELD: Style = css! { cursor: grabbing; };
const CROSS: Style = css! { cursor: crosshair; };
const GRID: Style = css! { position: absolute; inset: 0; pointer-events: none; };
/* Without a size, so that it is scaled around its corner. */
const WORLD: Style = css! { position: absolute; left: 0; top: 0; width: 0; height: 0; };
const ZOOMING: Style = css! { will-change: transform; };
/// A point in the world, for what has a scale of its own.
pub const ANCHOR: Style = css! { position: absolute; width: 0; height: 0; };
const HEADING: Style = css! {
    position: absolute; left: 0; top: 0; display: flex; flex-direction: column; white-space: nowrap;
};
const TITLE: Style = css! {
    font-size: 48px; font-weight: 700; letter-spacing: -1px; color: $text-2; white-space: nowrap; line-height: 1.2;
};
const GROUP: Style = css! {
    font-size: 20px; font-weight: 700; letter-spacing: 1.2px; color: $text-4; white-space: nowrap;
};
const ROW: Style = css! {
    position: absolute; left: 0; top: 0; font-size: 28px; font-weight: 600; line-height: 1.2; color: $text-2;
};
const SET: Style = css! {
    position: absolute; background: $soft; border: 1px solid $border; border-radius: 16px; pointer-events: none;
};
const SET_NAME: Style = css! {
    position: absolute; left: 0; bottom: 0; font-size: 12px; font-weight: 600; letter-spacing: 0.7px;
    color: $text-4; white-space: nowrap;
};

/* The tools are on its right. */
const BAR_AT: Style = css! {
    position: absolute; top: 8px; left: max(16px, env(titlebar-inset-left)); right: 144px; z-index: 10; display: flex;
    padding-right: env(titlebar-inset-right); padding-top: env(safe-area-inset-top); pointer-events: none;
    // On a phone it is one line, all across, and the tools are below.
    @media (max-width: 560px) { right: 16px; }
};
const BAR: Style = css! {
    display: flex; flex-wrap: wrap; align-items: center; gap: 8px; padding: 4px; background: $paper; border: 1px solid $border; border-radius: 12px;
    app-region: drag;
    @media (max-width: 560px) { flex-wrap: nowrap; min-width: 0; overflow-x: auto; }
};
/// Wide enough to be read, also in a line that scrolls.
const KEPT: Style = css! { flex-shrink: 0; };
const LOGO: Style = css! { flex-shrink: 0; padding: 0 4px; border-radius: 8px; };
const MARK: Style = css! { width: 32px; height: 32px; };
const PILLS: Style = css! {
    flex-shrink: 0;
    display: flex; height: 32px; gap: 2px; padding: 2px; border: 1px solid $border-input; border-radius: 8px;
    background: $card-alt;
};
const PILL: Style = css! {
    gap: 4px; padding: 0 8px; font-size: 12px; font-weight: 600; white-space: nowrap; color: $text-2;
    border: 1px solid transparent; border-radius: 4px;
    &:hover { color: $ink; }
};
const CHOSEN: Style = css! { color: $ink; background: $card; border-color: $border; };
const SMALL: Style = css! { width: 14px; height: 14px; color: $text-2; };
const INK: Style = css! { color: $ink; };

const TOOLS: Style = css! {
    position: absolute; top: 8px; right: max(16px, env(titlebar-inset-right)); z-index: 10; display: flex; flex-direction: column;
    align-items: flex-end;
    gap: 8px; padding-top: env(safe-area-inset-top);
    @media (max-width: 560px) { top: 58px; }
};
const TOOLS_ROW: Style = css! { display: flex; align-items: center; gap: 8px; };
const MODES: Style = css! {
    display: flex; gap: 4px; padding: 4px; background: $paper; border: 1px solid $border; border-radius: 12px;
};
const MODE: Style = css! {
    position: relative; width: 32px; height: 30px; color: $text-2; border-radius: 8px;
    &:hover { color: $ink; background: $soft; }
};
const ON: Style = css! {
    color: $on-accent; background: $accent; &:hover { color: $on-accent; background: $accent; }
};
const ON_ICON: Style = css! { color: $on-accent; };
const OFF_ICON: Style = css! { color: $text-2; };
const COUNT: Style = css! {
    position: absolute; top: -8px; right: -8px; min-width: 16px; height: 16px; padding: 0 4px; font-size: 11px;
    font-weight: 600; line-height: 14px; text-align: center; color: $on-accent; background: $accent-strong;
    border: 1px solid $paper; border-radius: 8px;
};
const HELP: Style = css! {
    width: 40px; height: 40px; font-size: 15px; font-weight: 600; color: $text-2; background: $paper;
    border: 1px solid $border; border-radius: 12px;
    &:hover { color: $ink; border-color: $accent; }
};
const HELP_ON: Style = css! { color: $ink; border-color: $accent; };
const PANEL: Style = css! {
    display: flex; flex-direction: column; gap: 8px; width: 380px; max-height: 88vh; padding: 16px;
    overflow-y: auto; background: $paper; border: 1px solid $border; border-radius: 12px;
};
const PANEL_TITLE: Style = css! { font-size: 13px; font-weight: 600; };
const SHORTCUT: Style = css! {
    display: grid; grid-template-columns: 96px minmax(0, 1fr); gap: 16px; align-items: baseline; flex-shrink: 0;
};
const KEYS: Style = css! { display: flex; gap: 4px; };
const KEY: Style = css! {
    padding: 0 4px; font-size: 12px; background: $soft; border: 1px solid $border; border-radius: 6px; white-space: nowrap;
};
const WHAT: Style = css! { font-size: 13px; color: $text-2; };

const HUD: Style = css! {
    position: absolute; right: 16px; bottom: max(16px, env(safe-area-inset-bottom)); z-index: 10; display: flex; align-items: center; gap: 4px; padding: 4px;
    background: $paper; border: 1px solid $border; border-radius: 12px;
};
const HUD_BUTTON: Style = css! {
    padding: 4px 8px; font-size: 13px; font-weight: 400; color: $text-2; border-radius: 8px;
    &:hover { background: $soft; color: $ink; }
};
const ZOOM: Style = css! { min-width: 44px; font-size: 12px; color: $text-3; text-align: center; };

const SEARCH_AT: Style = css! {
    position: absolute; left: 0; right: 0; z-index: 30; display: flex; justify-content: center; padding: 0 16px;
    padding-top: env(safe-area-inset-top); pointer-events: none;
};
const SEARCH: Style = css! {
    display: flex; flex-direction: column; width: 640px; min-width: 0; max-height: 560px; padding: 4px;
    overflow: clip; background: $paper; border: 1px solid $border; border-radius: 12px; box-shadow: 0 8px 28px $shadow;
};

const INDEX: Style = css! {
    position: absolute; inset: 0; display: flex; flex-direction: column; gap: 40px; padding: 80px 40px 40px;
    overflow-y: auto; app-region: drag;
    @media (max-width: 560px) { padding: 72px 16px 24px; }
};
/// The room of a phone's bar above the first group, without the gap after it.
const UNDER_BAR: Style = css! { flex-shrink: 0; height: env(safe-area-inset-top); margin-bottom: -40px; };
const INDEX_GROUP: Style = css! {
    margin-bottom: 16px; font-size: 12px; font-weight: 700; letter-spacing: 0.7px; color: $text-3;
};
const INDEX_GRID: Style = css! {
    display: grid; grid-template-columns: repeat(auto-fill, minmax(240px, 1fr)); gap: 16px;
};
const CARD: Style = css! {
    flex-direction: column; align-items: flex-start; justify-content: flex-start; gap: 4px; padding: 16px; font-weight: 400;
    background: $paper; border: 1px solid $border; border-radius: 12px;
    &:hover { border-color: $accent; }
};
const CARD_NAME: Style = css! { font-size: 15px; font-weight: 600; };
const CARD_META: Style = css! { font-size: 12px; color: $text-3; };
const CARD_ROWS: Style = css! { font-size: 12px; color: $text-4; };
const CARD_COMMENTS: Style = css! { font-size: 12px; font-weight: 600; color: $accent; };
