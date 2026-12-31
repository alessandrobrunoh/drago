// The ground: painted layers that meet along ragged borders, cliffs, and over
// them the areas of the spells. See `render/scene/ground.rs`. It covers all the
// screen: what is written here costs more than anything else in the scene.

import bevy_pbr::render::forward_io::VertexOutput;
import package::shaders::painted::{Matter, painted, threshold};

struct Signal {
    // Origin, then direction.
    place: vec4<f32>,
    // Kind of shape, its two measures, and the part already filled.
    shape: vec4<f32>,
    // Colour of the border and its opacity.
    border: vec4<f32>,
    // Colour of the inside and its opacity.
    inside: vec4<f32>,
}

struct Signals {
    list: array<Signal, 128>,
    // One bit for each signal that touches a square of the ground.
    squares: array<vec4<u32>, 1024>,
    // Middle of a body that the ground hides, and how large its hole is.
    holes: array<vec4<f32>, 16>,
    // Where the camera is.
    eye: vec4<f32>,
    // Corner of the first square.
    corner: vec2<f32>,
    hole_count: f32,
    // Metres of a pixel, and seconds.
    pixel: f32,
    time: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> signals: Signals;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var kinds: texture_2d<u32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var colors: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var paint: sampler;

// Metres covered by a picture.
const SIZE: f32 = 4.0;
const NOWHERE: u32 = 255u;
// Pictures of the masquerade.
const MARBLE: u32 = 15u;
const CARPET: u32 = 16u;
const CIRCLE: f32 = 0.0;
const CONE: f32 = 1.0;
const LINE: f32 = 2.0;
// Squares for each side, and metres of a square.
const SQUARES: f32 = 32.0;
const SQUARE: f32 = 2.0;

fn hash(at: vec2<f32>) -> f32 {
    let p = fract(at * vec2(0.1031, 0.1030));
    let q = p + dot(p, p.yx + 33.33);
    return fract((q.x + q.y) * q.x * 7.13);
}

fn noise(at: vec2<f32>) -> f32 {
    let cell = floor(at);
    let part = fract(at);
    let t = part * part * (3.0 - 2.0 * part);
    let low = mix(hash(cell), hash(cell + vec2(1.0, 0.0)), t.x);
    let high = mix(hash(cell + vec2(0.0, 1.0)), hash(cell + vec2(1.0, 1.0)), t.x);
    return mix(low, high, t.y);
}

// Colour, and height in the last part.
fn look(layer: u32, uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec4<f32> {
    return textureSampleGrad(colors, paint, uv, layer, dx, dy);
}

// The same picture turned and shifted by patches, or from far away everybody
// would see where it starts again. Not for what somebody has built.
fn wild_look(layer: u32, uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec4<f32> {
    let is_wild = layer < 8u || layer == 9u;
    let n = select(0.0, noise(uv * 1.7 + 31.0), is_wild);
    if n < 0.38 {
        return look(layer, uv, dx, dy);
    }
    let scale = 0.83;
    let turned = look(layer, vec2(-uv.y, uv.x) * scale + 0.37, vec2(-dx.y, dx.x) * scale, vec2(-dy.y, dy.x) * scale);
    if n > 0.62 {
        return turned;
    }
    // Between the two the higher one comes out, so that no stone is cut.
    let straight = look(layer, uv, dx, dy);
    return mix(straight, turned, smoothstep(-0.05, 0.05, (n - 0.5) * 2.0 + (turned.a - straight.a) * 0.6));
}

// How much a tile and its neighbours count along one side.
fn parts(at: f32) -> vec3<f32> {
    let left = (1.0 - at) * (1.0 - at) * 0.5;
    let right = at * at * 0.5;
    return vec3(left, 1.0 - left - right, right);
}

struct Around {
    names: vec4<u32>,
    weights: vec4<f32>,
    light: f32,
}

// What lies on the tiles around a point, and how much each ground counts.
fn around(at: vec2<f32>) -> Around {
    let tile = floor(at);
    let across = parts(at.x - tile.x);
    let down = parts(at.y - tile.y);
    var out = Around(vec4(NOWHERE), vec4(0.0), 0.0);
    var total = 0.0;
    for (var y = 0; y < 3; y++) {
        for (var x = 0; x < 3; x++) {
            let found = textureLoad(kinds, vec2<i32>(tile) + vec2(x - 1, y - 1), 0).rg;
            if found.r == NOWHERE {
                continue;
            }
            let weight = across[x] * down[y];
            out.light += f32(found.g) * weight;
            total += weight;
            for (var slot = 0; slot < 4; slot++) {
                if out.names[slot] == found.r || out.names[slot] == NOWHERE {
                    out.names[slot] = found.r;
                    out.weights[slot] += weight;
                    break;
                }
            }
        }
    }
    out.light /= max(total, 0.001) * 160.0;
    return out;
}

// What lies on the land at a point: the two grounds that count most there. `slide`
// moves only their picture, in metres.
fn land(at: vec2<f32>, slide: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec3<f32> {
    var near = around(at);
    let uv = (at + slide) / SIZE;
    var seen: vec4<f32>;
    let light = near.light;
    if near.names.y == NOWHERE {
        // Nearly everywhere there is only one.
        seen = wild_look(select(near.names.x, 0u, near.names.x == NOWHERE), uv, dx, dy);
    } else {
        // Borders are ragged, never as straight as the tiles. Only what somebody
        // has laid indoors is straight: marble and carpet.
        let own = textureLoad(kinds, vec2<i32>(floor(at)), 0).r;
        if own != MARBLE && own != CARPET {
            let wave = vec2(noise(at * 1.9), noise(at * 1.9 + 57.0)) - 0.5;
            near = around(at + wave * 0.7);
        }
        var first = 0;
        for (var slot = 1; slot < 4; slot++) {
            if near.weights[slot] > near.weights[first] {
                first = slot;
            }
        }
        var second = select(0, 1, first == 0);
        for (var slot = 0; slot < 4; slot++) {
            if slot != first && near.weights[slot] > near.weights[second] {
                second = slot;
            }
        }
        seen = wild_look(select(near.names[first], 0u, near.names[first] == NOWHERE), uv, dx, dy);
        if near.weights[second] > 0.1 {
            // The higher one comes out first: grass between the stones.
            let other = wild_look(near.names[second], uv, dx, dy);
            let ahead = near.weights[first] - near.weights[second] + (seen.a - other.a) * 0.4;
            seen = mix(other, seen, smoothstep(-0.03, 0.03, ahead));
        }
    }
    // Two tones as large as a clearing.
    let patches = noise(at * 0.13 + 7.0) * 0.6 + noise(at * 0.41) * 0.4;
    var tone = mix(vec3(0.88, 0.95, 1.0), vec3(1.06, 1.03, 0.93), smoothstep(0.36, 0.62, patches));
    // Not on what somebody has laid: there it would look like dirt.
    let own = textureLoad(kinds, vec2<i32>(floor(at)), 0).r;
    if own == 8u || own >= 10u {
        tone = vec3(1.0);
    }
    return seen.rgb * light * tone;
}

// A picture on something upright, from the side it is seen.
fn rock(layer: u32, at: vec3<f32>, normal: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>) -> vec3<f32> {
    // A tread, seen from above.
    if normal.y > 0.9 {
        // Larger than on a wall: a tread is two or three slabs, not many bricks.
        let large = SIZE * 2.6;
        return look(layer, at.xz / large, dx.xz / large, dy.xz / large).rgb;
    }
    // Along x or along z. The picture never stands on its head.
    if abs(normal.x) > abs(normal.z) {
        let turn = select(1.0, -1.0, normal.x > 0.0);
        return look(layer, vec2(at.z * turn, -at.y) / SIZE, vec2(dx.z * turn, -dx.y) / SIZE, vec2(dy.z * turn, -dy.y) / SIZE).rgb;
    }
    let turn = select(-1.0, 1.0, normal.z > 0.0);
    return look(layer, vec2(at.x * turn, -at.y) / SIZE, vec2(dx.x * turn, -dx.y) / SIZE, vec2(dy.x * turn, -dy.y) / SIZE).rgb;
}

// Metres out of a shape, less than zero inside.
fn outside(kind: f32, size: vec2<f32>, local: vec2<f32>) -> f32 {
    if kind == CIRCLE {
        return length(local) - size.x;
    }
    if kind == CONE {
        let half = size.y;
        let side = abs(local.y) * cos(half) - local.x * sin(half);
        return max(length(local) - size.x, side);
    }
    // A line starts at its origin, a wall has it in the middle.
    let middle = select(0.0, size.x * 0.5, kind == LINE);
    let away = abs(local - vec2(middle, 0.0)) - size * 0.5;
    return length(max(away, vec2(0.0))) + min(max(away.x, away.y), 0.0);
}

// The shape when only a part of it is filled.
fn filled(kind: f32, size: vec2<f32>, part: f32) -> vec2<f32> {
    // A wall grows along its length, that is across.
    return select(vec2(size.x * part, size.y), vec2(size.x, size.y * part), kind > LINE);
}

// Flat areas with a clear border, as if they were drawn on the ground.
fn draw_signals(ground: vec3<f32>, at: vec2<f32>) -> vec3<f32> {
    let square = floor((at - signals.corner) / SQUARE);
    if any(square < vec2(0.0)) || any(square >= vec2(SQUARES)) {
        return ground;
    }
    var color = ground;
    let touching = signals.squares[u32(square.y * SQUARES + square.x)];
    for (var word = 0u; word < 4u; word++) {
        // From the lowest to the one that lies over all the others.
        for (var bits = touching[word]; bits != 0u; bits &= bits - 1u) {
            color = draw_signal(color, at, signals.list[word * 32u + firstTrailingBit(bits)]);
        }
    }
    return color;
}

fn draw_signal(ground: vec3<f32>, at: vec2<f32>, signal: Signal) -> vec3<f32> {
    let soft = signals.pixel;
    let shape = signal.shape;
    let offset = at - signal.place.xy;
    let way = signal.place.zw;
    let local = vec2(dot(offset, way), way.x * offset.y - way.y * offset.x);
    let far = outside(shape.x, shape.yz, local);
    if far > soft {
        return ground;
    }
    let is_in = 1.0 - smoothstep(-soft, soft, far);
    var fill = signal.inside.a;
    if shape.w > 0.02 {
        let grown = outside(shape.x, filled(shape.x, shape.yz, shape.w), local);
        fill += 0.35 * (1.0 - smoothstep(-soft, soft, grown));
    }
    let color = mix(ground, signal.inside.rgb, clamp(fill, 0.0, 0.85) * is_in);
    // Never thinner than a pixel and a half.
    let thick = max(0.07, soft * 1.5);
    let line = smoothstep(-thick - soft, -thick + soft, far) * is_in;
    return mix(color, signal.border.rgb, clamp(signal.border.a, 0.0, 1.0) * line);
}

// How much is seen through the ground at a point.
fn opening(at: vec3<f32>) -> f32 {
    var open = 0.0;
    let way = normalize(at - signals.eye.xyz);
    for (var index = 0; index < i32(signals.hole_count); index++) {
        let hole = signals.holes[index];
        let away = at - hole.xyz;
        let near = -dot(away, way);
        if near > 0.3 {
            let beside = length(away + way * near) / hole.w;
            open = max(open, 0.8 * (1.0 - smoothstep(0.55, 1.0, beside)));
        }
    }
    return open;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let at = in.world_position.xyz;
    let dx = dpdx(at);
    let dy = dpdy(at);
    if opening(at) > threshold(in.position.xy) {
        discard;
    }
    let normal = normalize(in.world_normal);
    let layer = in.uv.x;
    let along = in.uv.y;

    var color: vec3<f32>;
    if layer < -0.5 {
        // The foot of a cliff never sees much of the sky.
        color = land(at.xz, vec2(0.0), dx.xz / SIZE, dy.xz / SIZE) * (1.0 - 0.3 * step(0.7, along));
    } else {
        // Grass hangs over the edge, in large teeth.
        let teeth = 0.12 + 0.2 * noise(vec2(at.x + at.z, at.x - at.z) * 3.0);
        if along < teeth && layer < 18.5 {
            // It goes on down the wall as if this were flat, or it would be only stripes.
            let down = normalize(normal.xz + vec2(1e-5, 0.0));
            let dx_flat = (dx.xz - down * dx.y) / SIZE;
            let dy_flat = (dy.xz - down * dy.y) / SIZE;
            color = land(at.xz - down * 0.2, -down * at.y, dx_flat, dy_flat) * 0.96;
        } else {
            color = rock(u32(layer + 0.5), at, normal, dx, dy);
            if normal.y > 0.9 {
                // Worn light at the front of a tread, the shadow of the next at the back.
                color *= 0.8 + 0.2 * step(0.22, along) + 0.2 * step(0.84, along);
            } else {
                // Lighter at the top, in two steps, and darker under the grass.
                color *= 1.0 - 0.14 * step(0.45, along) - 0.14 * step(0.78, along) - 0.25 * step(along, teeth + 0.08);
            }
        }
    }
    // The pictures have their own strokes: here only the border of the shadows and
    // of the light has to be ragged.
    let tooth = noise(vec2(at.x + at.y * 0.4, at.z * 0.45 - at.y) * 4.0) - 0.5;
    color = painted(color, in.world_position, in.position.xy, normal, Matter(0.0, 0.0, 0.0, 0.22), tooth);
    return vec4(draw_signals(color, at.xz), 1.0);
}
