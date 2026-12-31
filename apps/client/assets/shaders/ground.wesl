// The ground: painted layers that meet along ragged borders, cliffs, and over
// them the areas of the spells. See `render/scene/ground.rs`.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::main_pass_post_lighting_processing,
};
import package::shaders::toon::{Lit, threshold, toon};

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
    list: array<Signal, 160>,
    // Middle of a body that the ground hides, and how large its hole is.
    holes: array<vec4<f32>, 16>,
    // From the camera into the scene.
    way: vec4<f32>,
    // How many signals and holes there are.
    count: f32,
    hole_count: f32,
    // Metres of a pixel of the screen, and seconds.
    pixel: f32,
    time: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> signals: Signals;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var kinds: texture_2d<u32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var colors: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var paint: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var reliefs: texture_2d_array<f32>;

// Metres covered by a picture.
const SIZE: f32 = 4.0;
const CARVED: f32 = 0.35;
const NOWHERE: u32 = 255u;
// Pictures of the masquerade.
const MARBLE: u32 = 15u;
const CARPET: u32 = 16u;
const CIRCLE: f32 = 0.0;
const CONE: f32 = 1.0;
const LINE: f32 = 2.0;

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

struct Look {
    color: vec3<f32>,
    height: f32,
    // Slope along the two directions of the picture.
    tilt: vec2<f32>,
    rough: f32,
    open: f32,
}

fn look(layer: u32, uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> Look {
    let color = textureSampleGrad(colors, paint, uv, layer, dx, dy);
    let relief = textureSampleGrad(reliefs, paint, uv, layer, dx, dy);
    return Look(color.rgb, color.a, relief.rg * 2.0 - 1.0, relief.b, relief.a);
}

fn mixed(a: Look, b: Look, part: f32) -> Look {
    return Look(
        mix(a.color, b.color, part),
        mix(a.height, b.height, part),
        mix(a.tilt, b.tilt, part),
        mix(a.rough, b.rough, part),
        mix(a.open, b.open, part),
    );
}

// The same picture turned and shifted by patches, or from far away everybody
// would see where it starts again. Not for what somebody has built.
fn wild_look(layer: u32, uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> Look {
    let is_wild = layer < 8u || layer == 9u;
    let part = select(0.0, smoothstep(0.36, 0.64, noise(uv * 1.7 + 31.0)), is_wild);
    if part < 0.01 {
        return look(layer, uv, dx, dy);
    }
    let scale = 0.83;
    var turned = look(layer, vec2(-uv.y, uv.x) * scale + 0.37, vec2(-dx.y, dx.x) * scale, vec2(-dy.y, dy.x) * scale);
    turned.tilt = vec2(turned.tilt.y, -turned.tilt.x);
    if part > 0.99 {
        return turned;
    }
    return mixed(look(layer, uv, dx, dy), turned, part);
}

// How much a tile and its neighbours count along one side.
fn parts(at: f32) -> vec3<f32> {
    let left = (1.0 - at) * (1.0 - at) * 0.5;
    let right = at * at * 0.5;
    return vec3(left, 1.0 - left - right, right);
}

// What lies on the land at a point: the two grounds that count most there.
fn land(at: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> Look {
    // Borders are ragged, never as straight as the tiles.
    let wave = vec2(noise(at * 1.9), noise(at * 1.9 + 57.0)) - 0.5;
    let small = vec2(noise(at * 6.7 + 11.0), noise(at * 6.7 + 91.0)) - 0.5;
    // Only what somebody has laid indoors is straight: marble and carpet.
    let own = textureLoad(kinds, vec2<i32>(floor(at)), 0).r;
    let ragged = select(1.0, 0.0, own == MARBLE || own == CARPET);
    let near = at + (wave * 0.55 + small * 0.2) * ragged;
    let tile = floor(near);
    let across = parts(near.x - tile.x);
    let down = parts(near.y - tile.y);
    var names = vec4<u32>(NOWHERE, NOWHERE, NOWHERE, NOWHERE);
    var weights = vec4<f32>(0.0);
    var light = 0.0;
    var total = 0.0;
    for (var y = 0; y < 3; y++) {
        for (var x = 0; x < 3; x++) {
            let found = textureLoad(kinds, vec2<i32>(tile) + vec2(x - 1, y - 1), 0).rg;
            if found.r == NOWHERE {
                continue;
            }
            let weight = across[x] * down[y];
            light += f32(found.g) * weight;
            total += weight;
            for (var slot = 0; slot < 4; slot++) {
                if names[slot] == found.r || names[slot] == NOWHERE {
                    names[slot] = found.r;
                    weights[slot] += weight;
                    break;
                }
            }
        }
    }
    var first = 0;
    for (var slot = 1; slot < 4; slot++) {
        if weights[slot] > weights[first] {
            first = slot;
        }
    }
    var second = select(0, 1, first == 0);
    for (var slot = 0; slot < 4; slot++) {
        if slot != first && weights[slot] > weights[second] {
            second = slot;
        }
    }
    let uv = at / SIZE;
    var seen = wild_look(select(names[first], 0u, names[first] == NOWHERE), uv, dx, dy);
    // Wide patches of deeper and drier colour.
    let patches = noise(at * 0.13 + 7.0) * 0.6 + noise(at * 0.41) * 0.4;
    if weights[second] > 0.02 {
        let other = wild_look(names[second], uv, dx, dy);
        // The higher one comes out first: grass between the stones.
        let a = weights[first] + seen.height * 0.35;
        let b = weights[second] + other.height * 0.35;
        let line = max(a, b) - 0.09;
        let left = max(a - line, 0.0);
        let right = max(b - line, 0.0);
        seen = mixed(seen, other, right / (left + right));
    }
    seen.color *= light / max(total, 0.001) / 160.0;
    // Three tones with soft borders, as large as a bush.
    let tone = 0.5 * smoothstep(0.36, 0.44, patches) + 0.5 * smoothstep(0.54, 0.62, patches);
    seen.color *= mix(vec3(0.8, 0.92, 1.0), vec3(1.16, 1.08, 0.86), tone);
    return seen;
}

struct Rock {
    look: Look,
    normal: vec3<f32>,
}

// A picture on something upright, from the two sides it can be seen.
fn rock(layer: u32, at: vec3<f32>, normal: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>) -> Rock {
    // A tread, seen from above.
    if normal.y > 0.9 {
        // Larger than on a wall: a tread is two or three slabs, not many bricks.
        let large = SIZE * 2.6;
        let tread = look(layer, at.xz / large, dx.xz / large, dy.xz / large);
        return Rock(tread, normalize(vec3(tread.tilt.x, 1.0, -tread.tilt.y)));
    }
    let sides = pow(abs(normal.xz), vec2(4.0));
    let part = sides.x / (sides.x + sides.y);
    // Seen along x, then along z. The picture never stands on its head.
    let turn = vec2(select(1.0, -1.0, normal.x > 0.0), select(-1.0, 1.0, normal.z > 0.0));
    let a = look(layer, vec2(at.z * turn.x, -at.y) / SIZE, vec2(dx.z * turn.x, -dx.y) / SIZE, vec2(dy.z * turn.x, -dy.y) / SIZE);
    let b = look(layer, vec2(at.x * turn.y, -at.y) / SIZE, vec2(dx.x * turn.y, -dx.y) / SIZE, vec2(dy.x * turn.y, -dy.y) / SIZE);
    let seen = mixed(b, a, part);
    let along = vec3(b.tilt.x * turn.y * (1.0 - part), 0.0, a.tilt.x * turn.x * part);
    return Rock(seen, normalize(normal + along + vec3(0.0, seen.tilt.y, 0.0)));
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

fn draw_signals(ground: vec3<f32>, at: vec2<f32>) -> vec3<f32> {
    var color = ground;
    let soft = signals.pixel;
    for (var index = 0; index < i32(signals.count); index++) {
        let signal = signals.list[index];
        let offset = at - signal.place.xy;
        let way = signal.place.zw;
        let local = vec2(dot(offset, way), way.x * offset.y - way.y * offset.x);
        let far = outside(signal.shape.x, signal.shape.yz, local);
        if far > 0.25 {
            continue;
        }
        let is_in = 1.0 - smoothstep(-soft, soft, far);
        // Darker ground under the light, or it would not be seen on the snow.
        let near_border = exp(far * 3.2) * is_in;
        var fill = signal.inside.a * (0.75 + 0.9 * near_border);
        if signal.shape.w > 0.02 {
            let grown = outside(signal.shape.x, filled(signal.shape.x, signal.shape.yz, signal.shape.w), local);
            let front = 1.0 - smoothstep(-soft, soft, grown);
            fill += front * (0.2 + 0.35 * exp(grown * 6.0));
        }
        color = mix(color, signal.inside.rgb * 0.9 + color * 0.15, clamp(fill, 0.0, 0.85) * is_in);
        let line = 1.0 - smoothstep(0.035, 0.035 + soft * 1.5, abs(far + 0.04));
        let halo = exp(-abs(far + 0.04) * 11.0) * 0.4;
        let edge = signal.border.a * max(line, halo);
        color = mix(color, signal.border.rgb * 1.5 + 0.02, clamp(edge, 0.0, 1.0));
    }
    return color;
}

// How much is seen through the ground at a point.
fn opening(at: vec3<f32>) -> f32 {
    var open = 0.0;
    for (var index = 0; index < i32(signals.hole_count); index++) {
        let hole = signals.holes[index];
        let away = at - hole.xyz;
        let near = -dot(away, signals.way.xyz);
        if near > 0.3 {
            let beside = length(away + signals.way.xyz * near) / hole.w;
            open = max(open, 0.8 * (1.0 - smoothstep(0.55, 1.0, beside)));
        }
    }
    return open;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    let at = in.world_position.xyz;
    let dx = dpdx(at);
    let dy = dpdy(at);
    if opening(at) > threshold(in.position.xy) {
        discard;
    }
    var pbr = pbr_input_from_standard_material(in, is_front);
    let normal = normalize(in.world_normal);
    let layer = in.uv.x;
    let along = in.uv.y;

    var seen: Look;
    var facing = normal;
    if layer < -0.5 {
        seen = land(at.xz, dx.xz / SIZE, dy.xz / SIZE);
        facing = normalize(vec3(seen.tilt.x, 1.0, -seen.tilt.y));
        // The foot of a cliff never sees much of the sky.
        let shut = smoothstep(0.35, 1.0, along);
        seen.color *= 1.0 - 0.45 * shut;
        seen.open *= 1.0 - 0.6 * shut;
    } else {
        let stone = rock(u32(layer + 0.5), at, normal, dx, dy);
        seen = stone.look;
        facing = stone.normal;
        // Grass hangs over the edge, and it gets dark towards the foot.
        let hem = 0.1 + 0.16 * noise(vec2(at.x + at.z, at.x - at.z) * 5.0);
        if along < hem && layer < 18.5 {
            let grass = land(at.xz - normal.xz * 0.2, dx.xz / SIZE, dy.xz / SIZE);
            seen = grass;
            seen.color *= 0.95 - 1.6 * along;
            facing = normalize(normal + vec3(0.0, 0.8, 0.0));
        }
        if normal.y > 0.9 {
            // Worn light at the front of a tread, the shadow of the next at the back.
            seen.color *= 0.86 + 0.24 * step(0.22, along) + 0.34 * step(0.84, along);
        } else {
            seen.color *= 1.0 - 0.45 * along;
        }
    }

    // Carved only a little: the colours already draw the shapes.
    facing = normalize(mix(normal, facing, CARVED));
    let lit = Lit(in.world_position, in.position.xy, normal, facing, seen.open);
    let color = draw_signals(toon(seen.color, lit), at.xz);

    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, vec4(color, 1.0));
    return out;
}
