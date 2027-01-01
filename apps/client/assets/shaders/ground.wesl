// The ground: painted layers that meet along ragged borders, cliffs, and over
// them the areas of the spells. See `render/scene/ground.rs`. It covers all the
// screen: what is written here costs more than anything else in the scene.

import bevy_pbr::render::forward_io::VertexOutput;
import package::shaders::painted::{Matter, painted, threshold};

struct Signal {
    // Origin, then direction.
    place: vec4<f32>,
    // Kind of shape, with four times what it is made of, its two measures, and the
    // part already filled.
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
// The noises of the strokes, for what the spells do to the ground: with many areas
// one over the other they cost less than numbers made here.
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var grain: texture_2d<f32>;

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

// The areas that touch a point of the ground, one over the other. On the side of a
// step a line goes on straight down, as it has the same place on the map.
fn draw_signals(ground: vec3<f32>, at: vec2<f32>) -> vec3<f32> {
    let square = floor((at - signals.corner) / SQUARE);
    if any(square < vec2(0.0)) || any(square >= vec2(SQUARES)) {
        return ground;
    }
    var color = ground;
    let touching = signals.squares[u32(square.y * SQUARES + square.x)];
    if all(touching == vec4(0u)) {
        return ground;
    }
    // The same for all the areas: looked at only once.
    let still = grain_of(at * 0.15);
    let moving = grain_of(at * 0.0875 + signals.time * vec2(0.0625, -0.044));
    for (var word = 0u; word < 4u; word++) {
        // From the lowest to the one that lies over all the others.
        for (var bits = touching[word]; bits != 0u; bits &= bits - 1u) {
            color = draw_signal(color, at, signals.list[word * 32u + firstTrailingBit(bits)], still, moving);
        }
    }
    return color;
}

// Noises with 8, 16 and 32 spots for each picture in the first, the second and the
// last part. The third one is a broken ground with 8 pieces: 1 on its cracks.
fn grain_of(at: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(grain, paint, at, 0.0);
}

// Metres of the light outside of a line, and of what goes from it to the inside.
const SHINES: f32 = 0.22;
const FADES: f32 = 0.75;

// The line is exactly where the area ends: a bright heart, worn as if it were drawn
// by hand, with its light on the ground at both sides. What is inside is stronger
// near the line, so that who stands there is seen, and sees where to go out.
fn draw_signal(ground: vec3<f32>, at: vec2<f32>, signal: Signal, still: vec4<f32>, moving: vec4<f32>) -> vec3<f32> {
    let soft = signals.pixel;
    let matter = floor(signal.shape.x * 0.25);
    let kind = signal.shape.x - matter * 4.0;
    let size = signal.shape.yz;
    let offset = at - signal.place.xy;
    let way = signal.place.zw;
    let local = vec2(dot(offset, way), way.x * offset.y - way.y * offset.x);
    let far = outside(kind, size, local);
    if far > SHINES {
        return ground;
    }
    if matter > 0.5 {
        return cover_ground(ground, at, local, far, signal, matter, still, moving);
    }
    let is_in = 1.0 - smoothstep(-soft, soft, far);
    let near = clamp(1.0 + far / FADES, 0.0, 1.0);
    var fill = signal.inside.a * (0.55 + 1.1 * near * near);
    var front = 0.0;
    if signal.shape.w > 0.02 {
        // What has already been filled, with its own front.
        let grown = outside(kind, filled(kind, size, signal.shape.w), local);
        let behind = clamp(1.0 + grown / 1.1, 0.0, 1.0);
        fill += step(grown, 0.0) * (0.13 + 0.24 * behind * behind);
        front = exp(-abs(grown) / 0.05) * 0.4;
    }
    // A light on the ground, that lets see all that is painted there.
    let bright_ground = dot(ground, vec3(0.3, 0.6, 0.1));
    let lit = signal.inside.rgb * (0.16 + 2.4 * bright_ground);
    if kind == CIRCLE && size.x < 0.8 && signal.border.a <= 0.0 {
        // Under the feet of somebody: it has no end.
        let part = clamp(-far / size.x, 0.0, 1.0);
        return ground + lit * signal.inside.a * 2.6 * part * (1.4 - part);
    }
    var color = mix(ground, lit, clamp(fill * 1.25, 0.0, 0.85) * is_in);
    color += signal.inside.rgb * front * is_in;
    // Deep inside there is no line to look for.
    if signal.border.a <= 0.0 || far < -1.0 {
        return color;
    }
    let worn = 0.65 * still.a + 0.35 * still.g;
    // Never thinner than a pixel and a half.
    let thick = max(0.055 + 0.03 * worn, soft * 1.5);
    let line = smoothstep(-thick - soft * 1.5, -thick + soft, far) * is_in;
    let heart = exp(-pow((far + thick * 0.5) / (thick * 0.42), 2.0));
    // Its light is lost faster outside.
    let away = select(-far / 0.16, far / 0.07, far > 0.0);
    let strong = signal.border.a;
    color += signal.border.rgb * exp(-away) * 0.34 * strong * smoothstep(SHINES, SHINES * 0.5, far);
    let bright = signal.border.rgb + (vec3(1.0, 0.93, 0.8) - signal.border.rgb) * heart * 0.55 * worn;
    return mix(color, bright, clamp(strong * line * (0.62 + 0.5 * worn), 0.0, 1.0));
}

// What an area is made of: earth that burns, light, mist, stone that opens. It has
// no line of its own.
fn cover_ground(ground: vec3<f32>, at: vec2<f32>, local: vec2<f32>, far: f32, signal: Signal, matter: f32, still: vec4<f32>, moving: vec4<f32>) -> vec3<f32> {
    let much = signal.inside.a;
    let own = signal.inside.rgb;
    let ragged = still.g;
    let is_in = smoothstep(0.02, -0.28, far + (ragged - 0.5) * 0.3);
    if is_in <= 0.0 {
        return ground;
    }
    let near = clamp(1.0 + far / (signal.shape.y * 0.8), 0.0, 1.0);
    let beat = moving.r;
    // How far the nearest crack is: 0 on it, and about a half inside a piece.
    let away = (1.0 - still.b) * 0.56;
    if matter == 4.0 || matter == 8.0 {
        // Fire: soot, with embers in its cracks that light up and go out.
        let burnt = ground * mix(vec3(1.0), vec3(0.3, 0.2, 0.18), is_in * (0.6 + 0.4 * ragged) * min(much * 1.8, 1.0));
        // Some of the cracks burn and some are closed, never the same ones.
        let alive = smoothstep(0.32, 0.72, 0.5 * beat + 0.5 * still.r);
        let hot = (1.0 - smoothstep(0.01, 0.02 + 0.13 * alive, away)) * (0.12 + 0.88 * alive);
        let around = max(1.0 - away * 2.2, 0.0);
        let warm = own * (0.02 + 0.3 * around * around * (0.3 + alive) + 0.2 * near * near) * much;
        return burnt + (warm + mix(own, vec3(1.0, 0.6, 0.14), hot) * hot * 1.1 * much) * is_in;
    }
    if matter == 7.0 || matter == 2.0 {
        // Stone: dry, broken earth, with the sun on its edges.
        let open = 1.0 - smoothstep(0.015, 0.06, away);
        let lip = (1.0 - smoothstep(0.05, 0.13, away)) * (1.0 - open);
        let dry = mix(ground, own, (0.25 + 0.4 * ragged) * much) * (1.0 + 0.5 * lip * much);
        return mix(ground, mix(dry, vec3(0.03, 0.018, 0.016), open * min(much * 1.7, 0.9)), is_in);
    }
    if matter == 3.0 {
        // Light: rays that turn slowly around the middle.
        let turn = atan2(local.y, local.x);
        let part = -far / signal.shape.y;
        let rays = 0.5 + 0.5 * sin(turn * 9.0 + signals.time * 0.5 + sin(turn * 4.0 - signals.time * 0.3) * 1.4);
        let shown = 0.03 + 0.3 * rays * rays * smoothstep(1.0, 0.65, part) + 0.2 * near * near;
        // Warmer than its line, or on the grass it would turn green.
        let gold = own * vec3(1.0, 0.72, 0.6);
        return ground * (1.0 + much * is_in * vec3(0.7, 0.4, 0.1)) + gold * shown * much * is_in * (0.8 + 0.4 * beat);
    }
    // Mist that turns, with threads of light in it.
    let turned = grain_of(at * 0.13 + 0.09 * moving.rg);
    let mist = turned.g;
    let threads = 1.0 - smoothstep(0.0, 0.07, abs(turned.r - 0.5));
    let color = mix(ground, own * 0.5, clamp((0.12 + 0.8 * mist * near) * much, 0.0, 0.75) * is_in);
    return color + own * (threads * 0.5 + 0.12 * mist) * much * is_in;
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
@if(HAS_HOLES)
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
