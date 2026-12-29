// `paper` is what is behind glass where there is a hole.
struct Globals { size: vec2f, scale: f32, paper: u32 }
@group(0) @binding(0) var<uniform> globals: Globals;
@group(0) @binding(1) var masks: texture_2d<f32>;
@group(0) @binding(2) var images: texture_2d<f32>;
@group(0) @binding(3) var smooth_sampler: sampler;

struct Instance {
    @location(0) rect: vec4f,
    @location(1) radii: vec4f,
    @location(2) border: vec4f,
    @location(3) colors: vec4u,
    @location(4) stops: vec4f,
    @location(5) border_colors: vec4u,
    @location(6) matrix: vec4f,
    @location(7) place: vec4f,
    @location(8) clip: vec4f,
    @location(9) clip_radii: vec4f,
    @location(10) source: vec4f,
    @location(11) more: vec4f,
}

// The same instances again, for the fragments to look up: handing all of it from each corner to
// each pixel costs a GPU that works in tiles more than drawing does.
struct Item {
    rect: vec4f,
    radii: vec4f,
    border: vec4f,
    colors: vec4u,
    stops: vec4f,
    border_colors: vec4u,
    matrix: vec4f,
    place: vec4f,
    clip: vec4f,
    clip_radii: vec4f,
    source: vec4f,
    more: vec4f,
}
@group(0) @binding(4) var<storage, read> items: array<Item>;
// What is behind the backdrops, blurred.
@group(0) @binding(5) var behind: texture_2d<f32>;
// A group that fades, as it looks before it does.
@group(1) @binding(0) var picture: texture_2d<f32>;

struct Pixel {
    @builtin(position) position: vec4f,
    @location(0) local: vec2f,
    @location(1) world: vec2f,
    @location(2) @interpolate(flat) item: u32,
}

@vertex
fn vertex(@builtin(vertex_index) index: u32, @builtin(instance_index) item: u32, it: Instance) -> Pixel {
    let corner = vec2f(f32(index & 1u), f32(index >> 1u));
    let kind = it.place.w;
    // Room around it for soft edges and for the blur.
    var around = 0.0;
    if kind < 0.5 || (kind > 2.5 && kind < 3.5) || kind > 5.5 { around = 1.0; }
    if (kind > 0.5 && kind < 1.5) || (kind > 4.5 && kind < 5.5) { around = it.more.z * 3.0 + 1.0; }
    let local = it.rect.xy - around + corner * (it.rect.zw + 2.0 * around);
    let m = it.matrix;
    let world = vec2f(m.x * local.x + m.z * local.y, m.y * local.x + m.w * local.y) + it.place.xy;
    var out: Pixel;
    let ndc = world / globals.size * 2.0 - 1.0;
    out.position = vec4f(ndc.x, -ndc.y, 0.0, 1.0);
    out.local = local;
    out.world = world;
    out.item = item;
    return out;
}

fn color(bits: u32) -> vec4f {
    let c = unpack4x8unorm(bits);
    return vec4f(c.rgb * c.a, c.a);
}

// The distance to a rectangle with round corners, negative inside. Radii: top left, top right,
// bottom right, bottom left.
fn rounded(p: vec2f, rect: vec4f, radii: vec4f) -> f32 {
    let half = rect.zw * 0.5;
    let q = p - rect.xy - half;
    let side = select(radii.xw, radii.yz, q.x > 0.0);
    let r = select(side.x, side.y, q.y > 0.0);
    let d = abs(q) - half + r;
    return min(max(d.x, d.y), 0.0) + length(max(d, vec2f(0.0))) - r;
}

fn erf(x: vec2f) -> vec2f {
    let s = sign(x);
    let a = abs(x);
    var r = 1.0 + (0.278393 + (0.230389 + 0.078108 * (a * a)) * a) * a;
    r = r * r;
    return s - s / (r * r);
}

// A rounded rectangle blurred by a Gaussian: exact across, summed up along.
fn shadow(p: vec2f, rect: vec4f, radii: vec4f, sigma: f32) -> f32 {
    let half = rect.zw * 0.5;
    let q = p - rect.xy - half;
    let low = q.y - half.y;
    let high = q.y + half.y;
    let start = clamp(-3.0 * sigma, low, high);
    let end = clamp(3.0 * sigma, low, high);
    let step = (end - start) / 8.0;
    var y = start + step * 0.5;
    var value = 0.0;
    for (var i = 0; i < 8; i++) {
        let line = q.y - y;
        let side = select(radii.xw, radii.yz, q.x > 0.0);
        let r = select(side.x, side.y, line > 0.0);
        let delta = min(half.y - r - abs(line), 0.0);
        let curved = half.x - r + sqrt(max(0.0, r * r - delta * delta));
        let integral = 0.5 + 0.5 * erf((q.x + vec2f(-curved, curved)) * (sqrt(0.5) / sigma));
        value += (integral.y - integral.x) * exp(-y * y / (2.0 * sigma * sigma)) / (2.5066283 * sigma) * step;
        y += step;
    }
    return value;
}

fn gradient(it: Item, local: vec2f) -> vec4f {
    let count = i32(it.more.y);
    let direction = vec2f(it.more.x, it.more.w);
    // As long as CSS makes it: the corners get the colours at the ends.
    let length = abs(it.rect.z * direction.x) + abs(it.rect.w * direction.y);
    let t = dot(local - it.rect.xy - it.rect.zw * 0.5, direction) / max(length, 0.001) + 0.5;
    var mixed = color(it.colors[0]);
    for (var i = 1; i < count; i++) {
        let begin = it.stops[i - 1];
        let part = clamp((t - begin) / max(it.stops[i] - begin, 0.0001), 0.0, 1.0);
        mixed = mix(mixed, color(it.colors[i]), part);
    }
    return mixed;
}

fn fill_and_border(it: Item, local: vec2f, pixel: f32) -> vec4f {
    let outside = rounded(local, it.rect, it.radii);
    let cover = clamp(0.5 - outside / pixel, 0.0, 1.0);
    var paint = vec4f(0.0);
    if it.more.y > 1.5 { paint = gradient(it, local); } else if it.more.y > 0.5 { paint = color(it.colors.x); }
    let b = it.border;
    if max(max(b.x, b.y), max(b.z, b.w)) > 0.0 {
        // Where a side has no border, the inside goes on past the edge: an edge between two pixels would else show a
        // faint line of it.
        let d = select(vec4f(-pixel), b, b > vec4f(0.0));
        let inner = vec4f(it.rect.xy + d.wx, it.rect.zw - d.wx - d.yz);
        let r = max(it.radii - vec4f(max(b.x, b.w), max(b.x, b.y), max(b.z, b.y), max(b.z, b.w)), vec4f(0.0));
        let inside = clamp(0.5 - rounded(local, inner, r) / pixel, 0.0, 1.0);
        // The side whose share of the border this point is in: top, right, bottom, left.
        let near = local - it.rect.xy;
        let to = it.rect.xy + it.rect.zw - local;
        let far = vec4f(1e6);
        let share = select(far, vec4f(near.y, to.x, to.y, near.x) / max(b, vec4f(0.0001)), b > vec4f(0.0));
        var side = 0;
        if share.y < share[side] { side = 1; }
        if share.z < share[side] { side = 2; }
        if share.w < share[side] { side = 3; }
        let line = color(it.border_colors[side]);
        // The fill goes on under the border, as in CSS.
        paint = mix(line + paint * (1.0 - line.a), paint, inside);
    }
    return paint * cover;
}

// Soft also without a blur, where it is exact.
fn any_shadow(p: vec2f, rect: vec4f, radii: vec4f, sigma: f32, pixel: f32) -> f32 {
    if sigma < 0.25 {
        return clamp(0.5 - rounded(p, rect, radii) / pixel, 0.0, 1.0);
    }
    return shadow(p, rect, radii, sigma);
}

// Which way the nearest edge is, as if no corner were sharper than `least`, so that it turns
// smoothly.
fn outward(p: vec2f, rect: vec4f, radii: vec4f, least: f32) -> vec2f {
    let half = rect.zw * 0.5;
    let q = p - rect.xy - half;
    let side = select(radii.xw, radii.yz, q.x > 0.0);
    let r = min(max(select(side.x, side.y, q.y > 0.0), least), min(half.x, half.y));
    let d = abs(q) - half + r;
    var n = max(d, vec2f(0.0));
    if max(d.x, d.y) <= 0.0 {
        n = select(vec2f(0.0, 1.0), vec2f(1.0, 0.0), d.x > d.y);
    }
    return normalize(n) * sign(q + 0.0001);
}

// What is behind, saturated and brightened. Near the edge of a lens it comes from further out, so
// that the surroundings are drawn together into the edge.
fn backdrop(it: Item, in: Pixel, pixel: f32) -> vec4f {
    let outside = rounded(in.local, it.rect, it.radii);
    var world = in.world;
    let bend = it.more.x;
    if bend > 0.0 {
        let near = clamp(1.0 + outside / bend, 0.0, 1.0);
        let off = outward(in.local, it.rect, it.radii, bend) * bend * near * near;
        let m = it.matrix;
        world += vec2f(m.x * off.x + m.z * off.y, m.y * off.x + m.w * off.y);
    }
    // `stops` is the part of the window that `source` of the texture shows.
    let at = it.source.xy + (world - it.stops.xy) / it.stops.zw * it.source.zw;
    let uv = clamp(at, it.source.xy + 0.5, it.source.xy + it.source.zw - 0.5) / vec2f(textureDimensions(behind));
    let seen = textureSampleLevel(behind, smooth_sampler, uv, 0.0);
    var rgb = seen.rgb + color(globals.paper).rgb * (1.0 - seen.a);
    // As `saturate()` of CSS mixes them.
    rgb = mix(vec3f(dot(rgb, vec3f(0.213, 0.715, 0.072))), rgb, it.more.y);
    rgb = clamp(rgb * it.more.z, vec3f(0.0), vec3f(1.0));
    return vec4f(rgb, 1.0) * clamp(0.5 - outside / pixel, 0.0, 1.0);
}

// A thin light along the edge, strongest where it faces up and left or down and right.
fn rim(it: Item, local: vec2f, pixel: f32) -> vec4f {
    let outside = rounded(local, it.rect, it.radii);
    let cover = clamp(0.5 - outside / pixel, 0.0, 1.0);
    let band = 1.0 - smoothstep(0.0, 1.5, -outside);
    let facing = dot(outward(local, it.rect, it.radii, 6.0), vec2f(-0.5547, -0.8321));
    return vec4f(it.more.x * cover * band * (0.2 + 0.8 * facing * facing));
}

// Where this point is in the bitmap, and not over the edge into the one next to it.
fn place_in(it: Item, local: vec2f, atlas: vec2u) -> vec2f {
    let uv = it.source.xy + (local - it.rect.xy) / max(it.rect.zw, vec2f(0.0001)) * it.source.zw;
    return clamp(uv, it.source.xy + 0.5, it.source.xy + max(it.source.zw - 0.5, vec2f(0.5))) / vec2f(atlas);
}

@fragment
fn fragment(in: Pixel) -> @location(0) vec4f {
    let it = items[in.item];
    // How much of the shape's own space one pixel takes.
    let pixel = max(length(vec2f(dpdx(in.local.x), dpdy(in.local.x))), 0.0001);
    let kind = it.place.w;
    var out: vec4f;
    if kind < 0.5 {
        out = fill_and_border(it, in.local, pixel);
    } else if kind < 1.5 {
        if it.more.z < 0.25 {
            out = color(it.colors.x) * clamp(0.5 - rounded(in.local, it.rect, it.radii) / pixel, 0.0, 1.0);
        } else {
            out = color(it.colors.x) * shadow(in.local, it.rect, it.radii, it.more.z);
        }
    } else if kind < 2.5 {
        out = color(it.colors.x) * textureSampleLevel(masks, smooth_sampler, place_in(it, in.local, textureDimensions(masks)), 0.0).r;
    } else if kind > 10.5 {
        let page = textureSampleLevel(picture, smooth_sampler, place_in(it, in.local, textureDimensions(picture)), 0.0);
        out = page * clamp(0.5 - rounded(in.local, it.rect, it.radii) / pixel, 0.0, 1.0);
    } else if kind > 9.5 {
        // How much of what is there goes away.
        out = vec4f(clamp(0.5 - rounded(in.local, it.rect, it.radii) / pixel, 0.0, 1.0));
    } else if kind > 8.5 {
        out = textureLoad(picture, vec2i(in.position.xy), 0);
    } else if kind > 7.5 {
        out = rim(it, in.local, pixel);
    } else if kind > 6.5 {
        out = backdrop(it, in, pixel);
    } else if kind > 5.5 {
        let hole = any_shadow(in.local, it.stops, it.source, it.more.z, pixel);
        out = color(it.colors.x) * clamp(0.5 - rounded(in.local, it.rect, it.radii) / pixel, 0.0, 1.0) * (1.0 - hole);
    } else if kind > 4.5 {
        let box_cover = clamp(0.5 - rounded(in.local, it.stops, it.source) / pixel, 0.0, 1.0);
        out = color(it.colors.x) * any_shadow(in.local, it.rect, it.radii, it.more.z, pixel) * (1.0 - box_cover);
    } else if kind > 3.5 {
        // To the nearest of the dots.
        let step = it.more.y;
        let off = (in.local - vec2f(it.more.x, it.more.w)) / step;
        let away = length(off - round(off)) * step;
        out = color(it.colors.x) * clamp(0.5 + (it.more.z - away) / pixel, 0.0, 1.0);
    } else {
        let image = textureSampleLevel(images, smooth_sampler, place_in(it, in.local, textureDimensions(images)), 0.0);
        out = image * clamp(0.5 - rounded(in.local, it.rect, it.radii) / pixel, 0.0, 1.0);
    }
    let clip = clamp(0.5 - rounded(in.world, it.clip, it.clip_radii) * globals.scale, 0.0, 1.0);
    return out * clip * it.place.z;
}
