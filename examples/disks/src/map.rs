use earkeep_framework::{
    prelude::*,
    scene::{Fill, Point, Rect, Shape},
    style::Color,
    tree::{Draw, Painter},
};

use crate::{
    list::{PartsStub, PartsViewModel, part_of, some_parts},
    theme::token,
    tree::{Id, Kind, Part},
    treemap::layout,
    words,
};

/// Between two tiles.
const GAP: f32 = 2.0;
/// Room for a name above what is in a folder.
const HEAD: f32 = 22.0;
const TIP: (f32, f32) = (220.0, 64.0);

/// The same as the list as areas: twice the area is twice the space on the disk. In each folder one
/// sees how its largest contents share it.
#[derive(Default)]
pub struct Map {
    size: Value<(f32, f32)>,
    pointer: Value<Option<Point>>,
}

#[derive(Clone, PartialEq)]
struct Tile {
    part: Part,
    rect: Rect,
}

fn tiles(mut parts: Vec<Part>, (w, h): (f32, f32)) -> Vec<Tile> {
    parts.retain(|p| p.size > 0);
    // The rest may be more than anything that has a name.
    parts.sort_by_key(|p| std::cmp::Reverse(p.size));
    let sizes: Vec<_> = parts.iter().map(|p| p.size).collect();
    let rects = layout(&sizes, Rect::new(0.0, 0.0, w, h));
    parts.into_iter().zip(rects).map(|(part, r)| Tile { part, rect: r.grow(-GAP / 2.0) }).collect()
}

impl Map {
    fn all(&self, vm: &dyn PartsViewModel) -> Vec<Tile> {
        tiles(vm.parts(), self.size.get())
    }
    fn at(&self, all: &[Tile]) -> Option<Tile> {
        let p = self.pointer.get()?;
        all.iter().find(|t| t.rect.grow(GAP / 2.0).contains(p)).cloned()
    }
}

#[view]
impl View for Map {
    type Vm = dyn PartsViewModel;

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        template! {
            <box
                style={MAP} role="img" label="Map of the folder"
                on:resize={|e| { let r = e.bounds(); self.size.set((r.w - 2.0 * EDGE, r.h - 2.0 * EDGE)) }}
                on:pointermove={|e| {
                    let r = e.bounds();
                    self.pointer.set(Some(Point::new(e.position.x - r.x - EDGE, e.position.y - r.y - EDGE)));
                    vm.point(self.at(&self.all(&*vm)).and_then(|t| t.part.id));
                }}
                on:pointerleave={|_| { self.pointer.set(None); vm.point(None) }}
                on:click={|_| if let Some(id) = self.at(&self.all(&*vm)).and_then(|t| t.part.id) { vm.open(id) }}
            >
                <box style={ROOM}>
                    <canvas style={FULL} draw={{
                        let (all, pointed, selected, is_covered) = (self.all(&*vm), vm.pointed(), vm.selected(), vm.is_covered());
                        let partly = vm.partly();
                        Draw::new(move |p| paint(p, &all, pointed, &|part| {
                            if is_covered || part.id.is_some_and(|id| selected.contains(&id)) {
                                return 1.0;
                            }
                            part_of(&partly, part.id).map_or(0.0, |size| (size as f32 / part.size.max(1) as f32).min(1.0))
                        }))
                    }} />
                    {repeat(named(&self.all(&*vm)), |t| t.part.id, |t| template! {
                        <box style={[LABEL, css! {
                            left: {t.rect.x}px; top: {t.rect.y}px; width: {t.rect.w}px; height: {t.rect.h.min(44.0)}px;
                        }]}>
                            <text style={NAME}>{t.part.name.clone()}</text>
                            {(t.rect.w > 110.0 || t.part.kind != Kind::Folder && t.rect.h > 40.0)
                                .then(|| template! { <text style={SIZE}>{words::size(t.part.size)}</text> })}
                        </box>
                    })}
                    {self.at(&self.all(&*vm)).map(|t| template! { {tip(&t.part, self.pointer.get().unwrap_or_default(), self.size.get())} })}
                </box>
            </box>
        }
    }
}

/// Those with room for a name.
fn named(all: &[Tile]) -> Vec<Tile> {
    all.iter().filter(|t| t.rect.w > 44.0 && t.rect.h > HEAD).cloned().collect()
}

/// What is to be removed has another colour, whatever its size. `goes` tells how much of a part that is, from 0 to 1: with
/// only some of it, the part has a frame, and its colour from below as high as its share.
fn paint(p: &mut Painter, all: &[Tile], pointed: Option<Id>, goes: &dyn Fn(&Part) -> f32) {
    let (going, frame) = (p.color(&token::full_track), p.color(&token::full));
    let (low, high) = (p.color(&token::tile_low), p.color(&token::tile_high));
    let (inside, rest, ring) = (p.color(&token::tile_in), p.color(&token::tile_rest), p.color(&token::ink));
    for Tile { part, rect } in all.iter().filter(|t| t.rect.w > 0.5 && t.rect.h > 0.5) {
        let round = 4f32.min(rect.w.min(rect.h) / 4.0);
        // The root of the share, or all but the largest would look the same.
        let fill = match part.kind {
            _ if goes(part) == 1.0 => going,
            Kind::Rest => rest,
            _ => low.mix(high, part.share.sqrt()),
        };
        p.rect(*rect, fill, round);
        let goes = goes(part);
        if goes > 0.0 && goes < 1.0 {
            let height = (rect.h * goes).max(2.0 * round).min(rect.h);
            p.rect(Rect::new(rect.x, rect.bottom() - height, rect.w, height), going, round);
        }
        let room = Rect::new(rect.x + 4.0, rect.y + HEAD, rect.w - 8.0, rect.h - HEAD - 4.0);
        if room.w > 24.0 && room.h > 16.0 {
            for r in layout(&part.inside, room) {
                let r = r.grow(-GAP / 2.0);
                if r.w > 1.0 && r.h > 1.0 {
                    p.rect(r, inside, 2.0);
                }
            }
        }
        let mut outline = |color| {
            p.draw(Shape::Quad {
                rect: *rect,
                radii: [round; 4],
                fill: Fill::Solid(Color::TRANSPARENT),
                border: [2.0; 4],
                border_colors: [color; 4],
            });
        };
        if pointed.is_some() && part.id == pointed {
            outline(ring);
        } else if goes > 0.0 && goes < 1.0 {
            outline(frame);
        }
    }
}

/// Beside the pointer, on the side where there is room.
fn tip(part: &Part, at: Point, (w, h): (f32, f32)) -> Template {
    let x = if at.x + 14.0 + TIP.0 > w { (at.x - 14.0 - TIP.0).max(0.0) } else { at.x + 14.0 };
    let y = if at.y + 14.0 + TIP.1 > h { (at.y - 14.0 - TIP.1).max(0.0) } else { at.y + 14.0 };
    let about = format!("{} of this folder, {}", words::share(part.share), words::files(part.files));
    let (name, size) = (part.name.clone(), words::size(part.size));
    template! {
        <box style={[TIP_BOX, css! { left: {x}px; top: {y}px; width: {TIP.0}px; }]}>
            <box style={TIP_HEAD}><text style={TIP_NAME}>{name.clone()}</text><text style={TIP_SIZE}>{size.clone()}</text></box>
            <text style={TIP_ABOUT}>{about.clone()}</text>
        </box>
    }
}

/// Around the map.
const EDGE: f32 = 12.0;
const MAP: Style = css! { position: relative; height: 100%; min-width: 0; min-height: 0; overflow: clip; };
const ROOM: Style = css! { position: absolute; inset: 12px; pointer-events: none; };
const FULL: Style = css! { position: absolute; inset: 0; };
const LABEL: Style = css! {
    position: absolute; display: flex; flex-wrap: wrap; align-content: flex-start; column-gap: 8px; padding: 3px 7px;
    overflow: hidden;
};
const NAME: Style = css! {
    max-width: 100%; font-family: $sans; font-size: $text-small; font-weight: 600; white-space: nowrap; overflow: hidden;
    text-overflow: ellipsis;
};
const SIZE: Style = css! { font-family: $sans; font-size: $text-small; white-space: nowrap; };
const TIP_BOX: Style = css! {
    position: absolute; z-index: 2; display: flex; flex-direction: column; gap: 3px; padding: 10px 12px; background: $card;
    border: 1px solid $border; border-radius: $radius; box-shadow: 0 6px 20px $shadow;
};
const TIP_HEAD: Style = css! { display: flex; align-items: baseline; gap: 10px; };
const TIP_NAME: Style = css! {
    flex: 1; min-width: 0; font-family: $sans; font-size: $text-size; font-weight: 600; white-space: nowrap;
    overflow: hidden; text-overflow: ellipsis;
};
const TIP_SIZE: Style = css! { font-family: $sans; font-size: $text-size; font-weight: 600; white-space: nowrap; };
const TIP_ABOUT: Style = css! { font-family: $sans; font-size: $text-small; color: $text-2; };

stories! { title: "Components/All", rows: { "Map": [of_a_home, some_of_it_goes, small, of_nothing] } }

fn story(parts: Vec<Part>) -> Story<Map> {
    let pointed = parts.get(1).and_then(|p| p.id);
    let selected: Vec<_> = parts.get(2).and_then(|p| p.id).into_iter().collect();
    Story::of(PartsStub {
        parts: parts.into(),
        pointed: pointed.into(),
        selected: selected.into(),
        ..Default::default()
    })
}
#[story]
fn of_a_home() -> Story<Map> {
    story(some_parts()).size(620.0, 400.0)
}
#[story]
fn some_of_it_goes() -> Story<Map> {
    let parts = some_parts();
    let partly: Vec<_> = parts[..2].iter().filter_map(|p| p.id).zip([24_000_000_000, 4_000_000_000]).collect();
    Story::of(PartsStub { parts: parts.into(), partly: partly.into(), ..Default::default() }).size(620.0, 400.0)
}
#[story]
fn small() -> Story<Map> {
    story(some_parts()).size(260.0, 200.0)
}
#[story]
fn of_nothing() -> Story<Map> {
    story(vec![]).size(260.0, 200.0)
}
