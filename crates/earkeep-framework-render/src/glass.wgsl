@group(0) @binding(0) var input: texture_2d<f32>;
@group(0) @binding(1) var smooth_sampler: sampler;

struct Pixel {
    @builtin(position) position: vec4f,
    @location(0) @interpolate(flat) to: vec4f,
    @location(1) @interpolate(flat) shown: vec4f,
    @location(2) @interpolate(flat) factor: f32,
    @location(3) @interpolate(flat) sigma: f32,
}

@vertex
fn slot(
    @builtin(vertex_index) index: u32,
    @location(0) to: vec4f,
    @location(1) shown: vec4f,
    // The size of the target, the factor and the sigma.
    @location(2) more: vec4f,
) -> Pixel {
    let corner = vec2f(f32(index & 1u), f32(index >> 1u));
    let ndc = (to.xy + corner * to.zw) / more.xy * 2.0 - 1.0;
    return Pixel(vec4f(ndc.x, -ndc.y, 0.0, 1.0), to, shown, more.z, more.w);
}

@vertex
fn whole(@builtin(vertex_index) index: u32) -> @builtin(position) vec4f {
    let corner = vec2f(f32(index & 1u), f32(index >> 1u));
    return vec4f(corner * 2.0 - 1.0, 0.0, 1.0);
}

// Each pixel is the average of a square of `factor` pixels of the frame. Taps between four
// pixels read all four at once. Beyond the edge of the box is its edge.
@fragment
fn shrink(in: Pixel) -> @location(0) vec4f {
    let cell = in.shown.xy + floor(in.position.xy - in.to.xy) * in.factor;
    let taps = max(i32(in.factor) / 2, 1);
    let step = in.factor / f32(taps);
    let size = vec2f(textureDimensions(input));
    let last = in.shown.xy + in.shown.zw - 0.5;
    var sum = vec4f(0.0);
    for (var y = 0; y < taps; y++) {
        for (var x = 0; x < taps; x++) {
            let at = clamp(cell + (vec2f(f32(x), f32(y)) + 0.5) * step, in.shown.xy + 0.5, last);
            sum += textureSampleLevel(input, smooth_sampler, at / size, 0.0);
        }
    }
    return sum / f32(taps * taps);
}

// A Gaussian along `axis`. Beyond an edge the picture is mirrored, so that what is next to the
// box does not bleed into it.
fn blur(in: Pixel, axis: vec2i) -> vec4f {
    let at = vec2i(floor(in.position.xy - in.to.xy));
    let origin = vec2i(in.to.xy);
    let count = vec2i(in.to.zw);
    let reach = i32(ceil(in.sigma * 3.0));
    var sum = textureLoad(input, origin + at, 0);
    var weights = 1.0;
    for (var i = 1; i <= reach; i++) {
        let weight = exp(-f32(i * i) / (2.0 * in.sigma * in.sigma));
        for (var side = -1; side <= 1; side += 2) {
            var p = at + axis * (i * side);
            p = select(p, -p - 1, p < vec2i(0));
            p = select(p, count * 2 - p - 1, p >= count);
            sum += textureLoad(input, origin + clamp(p, vec2i(0), count - 1), 0) * weight;
        }
        weights += weight * 2.0;
    }
    return sum / weights;
}

@fragment
fn across(in: Pixel) -> @location(0) vec4f {
    return blur(in, vec2i(1, 0));
}

@fragment
fn down(in: Pixel) -> @location(0) vec4f {
    return blur(in, vec2i(0, 1));
}

@fragment
fn copy(@builtin(position) position: vec4f) -> @location(0) vec4f {
    return textureLoad(input, vec2i(position.xy), 0);
}
