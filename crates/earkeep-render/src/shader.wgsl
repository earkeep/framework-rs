struct Globals { size: vec2f, scale: f32, unused: f32 }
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

struct Pixel {
    @builtin(position) position: vec4f,
    @location(0) local: vec2f,
    @location(1) world: vec2f,
    @location(2) @interpolate(flat) rect: vec4f,
    @location(3) @interpolate(flat) radii: vec4f,
    @location(4) @interpolate(flat) border: vec4f,
    @location(5) @interpolate(flat) colors: vec4u,
    @location(6) @interpolate(flat) stops: vec4f,
    @location(7) @interpolate(flat) border_colors: vec4u,
    @location(8) @interpolate(flat) clip: vec4f,
    @location(9) @interpolate(flat) clip_radii: vec4f,
    @location(10) @interpolate(flat) source: vec4f,
    @location(11) @interpolate(flat) more: vec4f,
    @location(12) @interpolate(flat) look: vec2f,
}

@vertex
fn vertex(@builtin(vertex_index) index: u32, it: Instance) -> Pixel {
    let corner = vec2f(f32(index & 1u), f32(index >> 1u));
    let kind = it.place.w;
    // Room around it for soft edges and for the blur.
    var around = 0.0;
    if kind < 0.5 || kind > 2.5 { around = 1.0; }
    if kind > 0.5 && kind < 1.5 { around = it.more.z * 3.0 + 1.0; }
    let local = it.rect.xy - around + corner * (it.rect.zw + 2.0 * around);
    let m = it.matrix;
    let world = vec2f(m.x * local.x + m.z * local.y, m.y * local.x + m.w * local.y) + it.place.xy;
    var out: Pixel;
    let ndc = world / globals.size * 2.0 - 1.0;
    out.position = vec4f(ndc.x, -ndc.y, 0.0, 1.0);
    out.local = local;
    out.world = world;
    out.rect = it.rect;
    out.radii = it.radii;
    out.border = it.border;
    out.colors = it.colors;
    out.stops = it.stops;
    out.border_colors = it.border_colors;
    out.clip = it.clip;
    out.clip_radii = it.clip_radii;
    out.source = it.source;
    out.more = it.more;
    out.look = it.place.zw;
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

fn gradient(in: Pixel) -> vec4f {
    let count = i32(in.more.y);
    let direction = vec2f(in.more.x, in.more.w);
    // As long as CSS makes it: the corners get the colours at the ends.
    let length = abs(in.rect.z * direction.x) + abs(in.rect.w * direction.y);
    let t = dot(in.local - in.rect.xy - in.rect.zw * 0.5, direction) / max(length, 0.001) + 0.5;
    var mixed = color(in.colors[0]);
    for (var i = 1; i < count; i++) {
        let begin = in.stops[i - 1];
        let part = clamp((t - begin) / max(in.stops[i] - begin, 0.0001), 0.0, 1.0);
        mixed = mix(mixed, color(in.colors[i]), part);
    }
    return mixed;
}

fn fill_and_border(in: Pixel, pixel: f32) -> vec4f {
    let outside = rounded(in.local, in.rect, in.radii);
    let cover = clamp(0.5 - outside / pixel, 0.0, 1.0);
    var paint = vec4f(0.0);
    if in.more.y > 1.5 { paint = gradient(in); } else if in.more.y > 0.5 { paint = color(in.colors.x); }
    let b = in.border;
    if max(max(b.x, b.y), max(b.z, b.w)) > 0.0 {
        let inner = vec4f(in.rect.xy + b.wx, in.rect.zw - b.wx - b.yz);
        let r = max(in.radii - vec4f(max(b.x, b.w), max(b.x, b.y), max(b.z, b.y), max(b.z, b.w)), vec4f(0.0));
        let inside = clamp(0.5 - rounded(in.local, inner, r) / pixel, 0.0, 1.0);
        // The side whose share of the border this point is in: top, right, bottom, left.
        let near = in.local - in.rect.xy;
        let to = in.rect.xy + in.rect.zw - in.local;
        let far = vec4f(1e6);
        let share = select(far, vec4f(near.y, to.x, to.y, near.x) / max(b, vec4f(0.0001)), b > vec4f(0.0));
        var side = 0;
        if share.y < share[side] { side = 1; }
        if share.z < share[side] { side = 2; }
        if share.w < share[side] { side = 3; }
        let line = color(in.border_colors[side]);
        // The fill goes on under the border, as in CSS.
        paint = mix(line + paint * (1.0 - line.a), paint, inside);
    }
    return paint * cover;
}

@fragment
fn fragment(in: Pixel) -> @location(0) vec4f {
    // How much of the shape's own space one pixel takes.
    let pixel = max(length(vec2f(dpdx(in.local.x), dpdy(in.local.x))), 0.0001);
    let kind = in.look.y;
    let uv = in.source.xy + (in.local - in.rect.xy) / max(in.rect.zw, vec2f(0.0001)) * in.source.zw;
    // Not over the edge into the bitmap next to it.
    let held = clamp(uv, in.source.xy + 0.5, in.source.xy + max(in.source.zw - 0.5, vec2f(0.5)));
    let mask = textureSampleLevel(masks, smooth_sampler, held / vec2f(textureDimensions(masks)), 0.0).r;
    let image = textureSampleLevel(images, smooth_sampler, held / vec2f(textureDimensions(images)), 0.0);
    var out: vec4f;
    if kind < 0.5 {
        out = fill_and_border(in, pixel);
    } else if kind < 1.5 {
        if in.more.z < 0.25 {
            out = color(in.colors.x) * clamp(0.5 - rounded(in.local, in.rect, in.radii) / pixel, 0.0, 1.0);
        } else {
            out = color(in.colors.x) * shadow(in.local, in.rect, in.radii, in.more.z);
        }
    } else if kind < 2.5 {
        out = color(in.colors.x) * mask;
    } else {
        out = image * clamp(0.5 - rounded(in.local, in.rect, in.radii) / pixel, 0.0, 1.0);
    }
    let clip = clamp(0.5 - rounded(in.world, in.clip, in.clip_radii) * globals.scale, 0.0, 1.0);
    return out * clip * in.look.x;
}
