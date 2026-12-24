//! What fades as one picture: `opacity` on something with more than one shape.
//!
//! Were each of its shapes only made more transparent, one would show through the other. So they are
//! drawn into a picture of their own, and that is laid down once. Groups that do not touch share
//! a picture. A group in another one is drawn before it, and one with glass has to wait until what
//! is behind the glass is drawn.

use std::ops::Range;

use earkeep_framework_scene::{Group, Rect};

use crate::{
    Gpu,
    glass::Plan,
    instance::{Backdrop, Instance},
};

/// Of a group with more shapes than this it is not worked out whether they touch.
const FEW: usize = 64;

/// A group that is drawn into a picture.
pub struct Fade {
    /// Its instances. The one right behind them lays the picture down.
    pub content: Range<usize>,
    bounds: Rect,
    /// How many groups are inside each other in it.
    level: usize,
    /// The last backdrop in it, which decides when it can be drawn.
    backdrop: Option<usize>,
    pub picture: usize,
}

/// Everything that is drawn into one picture.
pub struct Sheet {
    /// The batch of backdrops that has to be filled before. Without one it is drawn first of all.
    pub after: Option<usize>,
    level: usize,
    pub fades: Vec<usize>,
}

fn touch(list: &[Instance]) -> bool {
    if list.len() > FEW {
        return true;
    }
    // The letters of a text are side by side.
    let meets =
        |a: &Instance, b: &Instance| !(a.is_mask() && b.is_mask()) && !a.reach().intersect(b.reach()).is_empty();
    list.iter().enumerate().any(|(i, a)| list[..i].iter().any(|b| meets(a, b)))
}

/// Glass shows what is behind the group. If something of the group is there too, it would be missing.
fn has_glass_over_itself(list: &[Instance], content: &Range<usize>, backdrops: &[Backdrop]) -> bool {
    backdrops.iter().filter(|b| content.contains(&b.instance)).any(|b| {
        let own = list[b.instance].bounds();
        list[content.start..b.instance].iter().any(|it| !it.is_shadow() && !it.bounds().intersect(own).is_empty())
    })
}

/// Picks the groups that need a picture and puts what lays it down behind each. `groups` come with
/// the inner ones first, and `marks` say at which instance each primitive starts.
pub fn gather(
    list: &mut Vec<Instance>,
    backdrops: &mut [Backdrop],
    groups: &[Group],
    marks: &[usize],
    scale: f32,
) -> Vec<Fade> {
    let mut fades: Vec<Fade> = Vec::new();
    let mut opacities = Vec::new();
    for group in groups {
        let content = marks[group.prims.start]..marks[group.prims.end];
        let shapes = &list[content.clone()];
        if shapes.len() < 2 || !touch(shapes) || has_glass_over_itself(list, &content, backdrops) {
            continue;
        }
        let bounds = shapes.iter().map(Instance::reach).filter(|r| !r.is_empty()).reduce(|a, b| {
            let (x, y) = (a.x.min(b.x), a.y.min(b.y));
            Rect::new(x, y, a.right().max(b.right()) - x, a.bottom().max(b.bottom()) - y)
        });
        let Some(bounds) = bounds else { continue };
        // On whole pixels: the picture is laid down pixel by pixel.
        let (x, y) = ((bounds.x * scale).floor() / scale, (bounds.y * scale).floor() / scale);
        let (right, bottom) = ((bounds.right() * scale).ceil() / scale, (bounds.bottom() * scale).ceil() / scale);
        let bounds = Rect::new(x, y, right - x, bottom - y);
        list[content.clone()].iter_mut().for_each(|it| it.unfade(group.opacity));
        let inside = fades.iter().filter(|f| content.start <= f.content.start && f.content.end <= content.end);
        let level = inside.map(|f| f.level + 1).max().unwrap_or(0);
        fades.push(Fade { content, bounds, level, backdrop: None, picture: 0 });
        opacities.push(group.opacity);
    }
    if fades.is_empty() {
        return fades;
    }
    // Inner ones come first, and so do those that end first.
    let old = std::mem::take(list);
    let ends: Vec<usize> = fades.iter().map(|f| f.content.end).collect();
    let mut next = 0;
    for i in 0..=old.len() {
        while next < ends.len() && ends[next] == i {
            list.push(Instance::picture(fades[next].bounds, opacities[next]));
            next += 1;
        }
        if let Some(it) = old.get(i) {
            list.push(*it);
        }
    }
    let moved = |i: usize| i + ends.iter().filter(|end| **end <= i).count();
    for (k, fade) in fades.iter_mut().enumerate() {
        fade.content = moved(fade.content.start)..ends[k] + k;
    }
    for (k, backdrop) in backdrops.iter_mut().enumerate() {
        backdrop.instance = moved(backdrop.instance);
        backdrop.from = backdrop.instance;
        for fade in fades.iter_mut().filter(|f| f.content.contains(&backdrop.instance)) {
            backdrop.from = backdrop.from.min(fade.content.start);
            fade.backdrop = Some(k);
        }
    }
    fades
}

/// Decides which groups share a picture, and in which order the pictures are drawn.
pub fn sheets(fades: &mut [Fade], plan: &Plan) -> Vec<Sheet> {
    let mut sheets: Vec<Sheet> = Vec::new();
    let after: Vec<Option<usize>> = fades.iter().map(|f| f.backdrop.map(|b| plan.batch_of(b))).collect();
    for i in 0..fades.len() {
        let (level, room) = (fades[i].level, fades[i].bounds.grow(2.0));
        let free = |sheet: &Sheet| {
            sheet.after == after[i]
                && sheet.level == level
                && sheet.fades.iter().all(|other| fades[*other].bounds.intersect(room).is_empty())
        };
        let picture = sheets.iter().position(free).unwrap_or_else(|| {
            sheets.push(Sheet { after: after[i], level, fades: vec![] });
            sheets.len() - 1
        });
        sheets[picture].fades.push(i);
        fades[i].picture = picture;
    }
    sheets
}

/// The sheets to draw after a batch, or before everything, with the inner ones first.
pub fn due(sheets: &[Sheet], after: Option<usize>) -> Vec<usize> {
    let mut due: Vec<usize> = (0..sheets.len()).filter(|i| sheets[*i].after == after).collect();
    due.sort_by_key(|i| sheets[*i].level);
    due
}

/// The runs of instances that draw `range`, each with the picture that it reads. Of the groups
/// in it, only what lays them down is drawn.
pub fn runs(range: Range<usize>, fades: &[Fade]) -> Vec<(Range<u32>, Option<usize>)> {
    let mut inside: Vec<&Fade> =
        fades.iter().filter(|f| range.start <= f.content.start && f.content.end < range.end).collect();
    // Of those that start at the same place, the outer one first.
    inside.sort_by_key(|f| (f.content.start, std::cmp::Reverse(f.content.end)));
    let mut runs = Vec::new();
    let mut from = range.start;
    for fade in inside {
        if fade.content.start < from {
            continue;
        }
        if fade.content.start > from {
            runs.push((from as u32..fade.content.start as u32, None));
        }
        let end = fade.content.end as u32;
        runs.push((end..end + 1, Some(fade.picture)));
        from = fade.content.end + 1;
    }
    if range.end > from {
        runs.push((from as u32..range.end as u32, None));
    }
    runs
}

/// The pictures, kept from frame to frame while something fades.
#[derive(Default)]
pub struct Pictures {
    size: (u32, u32),
    pub all: Vec<(wgpu::TextureView, wgpu::BindGroup)>,
}

impl Pictures {
    pub fn prepare(
        &mut self,
        gpu: &Gpu,
        layout: &wgpu::BindGroupLayout,
        format: wgpu::TextureFormat,
        size: (u32, u32),
        count: usize,
    ) {
        if self.size != size {
            (self.size, self.all) = (size, vec![]);
        }
        self.all.truncate(count);
        while self.all.len() < count {
            let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("earkeep fade"),
                size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            let view = texture.create_view(&Default::default());
            let group = bind(gpu, layout, &view);
            self.all.push((view, group));
        }
    }
}

pub fn bind(gpu: &Gpu, layout: &wgpu::BindGroupLayout, view: &wgpu::TextureView) -> wgpu::BindGroup {
    gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("earkeep fade"),
        layout,
        entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(view) }],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fade(content: Range<usize>, picture: usize) -> Fade {
        Fade { content, bounds: Rect::default(), level: 0, backdrop: None, picture }
    }

    #[test]
    fn a_group_is_drawn_once_and_from_its_picture() {
        // One in another that starts at the same place, and one more behind them.
        let fades = [fade(2..4, 0), fade(2..7, 1), fade(9..11, 0)];
        assert_eq!(
            runs(0..13, &fades),
            [(0..2, None), (7..8, Some(1)), (8..9, None), (11..12, Some(0)), (12..13, None)]
        );
        assert_eq!(runs(2..7, &fades), [(4..5, Some(0)), (5..7, None)]);
        assert_eq!(runs(2..4, &fades), [(2..4, None)]);
    }
}
