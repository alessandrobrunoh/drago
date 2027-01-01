// The strokes the effects are painted with: flames, smoke, cuts, light. All of
// them are in one mesh, already in their place, and each vertex says which
// stroke it belongs to. See `render/scene/effects/strokes.rs`.
//
// A stroke has a body, that hides what is behind as much as its look says, and a
// light around it, that is only added: one quad for both.

import bevy_pbr::render::{
    mesh_view_bindings::globals,
    view_transformations::position_world_to_clip,
};

// Four tones for each look, from the darkest to the one in the middle of the fire.
// The last part of the first one is how much it hides, and that of the second one
// how much it shines.
struct Look {
    dark: vec4<f32>,
    middle: vec4<f32>,
    light: vec4<f32>,
    core: vec4<f32>,
}

struct Paints {
    looks: array<Look, 10>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> paints: Paints;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var grain: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var repeated: sampler;

struct Vertex {
    @location(0) position: vec3<f32>,
    @location(1) uv: vec2<f32>,
    // Which stroke, its seed, its age from 0 to 1, and its look.
    @location(2) brush: vec4<f32>,
    // Opacity, strength, and one measure that only some strokes read.
    @location(3) tone: vec3<f32>,
}

struct Painted {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) brush: vec4<f32>,
    @location(2) @interpolate(flat) tone: vec3<f32>,
}

@vertex
fn vertex(in: Vertex) -> Painted {
    return Painted(position_world_to_clip(in.position), in.uv, in.brush, in.tone);
}

// What a stroke is at a point: how hot, how much of it there is, and how much of
// its light falls there.
struct Dab {
    heat: f32,
    cover: f32,
    glow: f32,
}

const NOTHING: Dab = Dab(0.0, 0.0, 0.0);
const PI: f32 = 3.14159265;
const TAU: f32 = 6.2831853;

// Noises with 8, 16 and 32 spots on each side of the picture, in the first, the
// second and the last part. The third one is a broken ground with 8 pieces on each
// side: 1 on its cracks, and less and less inside a piece.
fn noise(at: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(grain, repeated, at, 0.0);
}

fn squared(value: f32) -> f32 {
    return value * value;
}

// Distance from a segment.
fn segment(at: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let way = b - a;
    let part = clamp(dot(at - a, way) / dot(way, way), 0.0, 1.0);
    return length(at - a - way * part);
}

// Around a point, from 0 to 1: the noise is the same at both ends.
fn turn_of(p: vec2<f32>) -> f32 {
    return atan2(p.y, p.x) / TAU + 0.5;
}

// A written line: a bright heart, a worn edge, and its light.
fn line(away: f32, thick: f32, worn: f32) -> Dab {
    let body = 1.0 - smoothstep(thick * (0.35 + 0.5 * worn), thick * (0.9 + 0.7 * worn), away);
    let heart = 1.0 - smoothstep(0.0, thick, away);
    return Dab(0.5 + 0.5 * heart, body * (0.45 + 0.55 * worn), 0.42 * exp(-away / (thick * 2.6)));
}

// A soft spot.
fn disc(p: vec2<f32>) -> Dab {
    return Dab(0.2, smoothstep(1.0, 0.72, length(p)), 0.0);
}

// Light that falls on the ground.
fn light(p: vec2<f32>, seed: f32) -> Dab {
    let left = max(1.0 - dot(p, p), 0.0);
    let time = globals.time + seed * 31.0;
    let flicker = 0.85 + 0.08 * (sin(time * 11.0) + sin(time * 17.3));
    return Dab(0.0, 0.0, left * left * flicker);
}

// Tongues that rise, bend and break off. The heart is low, and the points go
// towards the red.
fn flame(p: vec2<f32>, seed: f32, age: f32) -> Dab {
    let up = clamp(p.y * 0.5 + 0.5, 0.0, 1.0);
    let time = globals.time * 0.5 + seed * 3.0;
    let wind = noise(vec2(p.x * 0.07 + seed, up * 0.15 - time * 0.7)).rg - 0.5;
    let x = p.x + (wind.x * 1.3 + wind.y * 0.5) * up;
    let lick = noise(vec2(x * 0.17 + seed * 5.0, up * 0.16 - time));
    let own = noise(vec2(seed * 7.3, up * 0.09 - time * 0.8));
    let jump = vec3(own.r, own.g, 1.0 - own.r);
    let sway = vec3(own.g, own.r, own.a) - 0.5;
    var inside = -1.0;
    for (var tongue = 0; tongue < 3; tongue++) {
        let side = f32(tongue) - 1.0;
        // The one in the middle is the tallest, the others jump.
        let tall = select(0.45 + 0.42 * jump[tongue], 0.98, tongue == 1);
        let high = up / tall;
        let middle = side * (0.42 - 0.2 * high) + sway[tongue] * 0.75 * high;
        let wide = select(0.62, 0.85, tongue == 1) * sqrt(up * 1.6 + 0.004) * pow(max(1.0 - high, 0.0), 0.95);
        inside = max(inside, wide - abs(x - middle));
    }
    inside -= (lick.g * 0.7 + lick.a * 0.6 - 0.56) * (0.16 + 0.8 * up) + age * age * 0.55;
    let heat = 0.14 + inside * 2.1 + (0.4 - up) * 0.55 - age * 0.25;
    let around = max(1.0 - length(vec2(p.x * 0.85, p.y * 0.85 + 0.3)), 0.0);
    return Dab(
        heat,
        smoothstep(0.0, 0.17, inside),
        0.55 * around * around * (1.0 - age) * smoothstep(-1.0, -0.6, p.y),
    );
}

// A cloud with its light and its shade, eaten at the edges. What shines boils
// inside and cools down, the rest is dust in the sun.
fn smoke(p: vec2<f32>, seed: f32, age: f32, shine: f32) -> Dab {
    let place = seed * vec2(3.17, 7.71);
    let large = noise(p * 0.085 + place + vec2(0.0, -age * 0.06));
    let small = noise(p * 0.12 + place * 1.7 + vec2(0.0, age * 0.05));
    let far = length(p);
    let mass = 1.0 - far - ((large.r * 0.4 + large.g * 0.6 + small.a * 0.4 - 0.7) * 1.7 + 0.2) * (0.35 + 1.1 * far) - age * age * 0.75;
    // Towards the sun of the scene: on the left, high.
    let beyond = noise((p + vec2(-0.3, 0.42)) * 0.085 + place + vec2(0.0, -age * 0.06)).r;
    let side = dot(p, vec2(-0.45, 0.62));
    let dust = 0.36 + side * 0.4 + (large.r - beyond) * 0.95 + (small.a - 0.5) * 0.3;
    let fire = min(0.02 + mass * 1.5, 0.75) + (small.a - 0.45) * 0.75 + (large.g - 0.5) * 0.35 - age * 0.55;
    let heat = mix(clamp(dust, 0.05, 0.95), fire, shine);
    let cover = smoothstep(0.0, mix(0.32, 0.42, shine), mass) * (1.0 - age * age * 0.5);
    return Dab(heat, cover * mix(0.8, 1.0, shine), shine * 0.4 * squared(max(1.0 - far, 0.0)) * squared(1.0 - age));
}

// A round fire that boils: what flies and burns.
fn blaze(p: vec2<f32>, seed: f32) -> Dab {
    let far = length(p);
    let boil = noise(p * 0.11 + vec2(seed, seed * 3.0 - globals.time * 0.5));
    let inside = 0.7 - far - (boil.g * 0.5 + boil.a * 0.3 - 0.3) * (0.3 + far);
    // Never white all over: something has to be seen in it.
    let heat = min(0.2 + inside * 1.45, 0.72) + (boil.a - 0.5) * 0.5 + (boil.g - 0.5) * 0.3;
    return Dab(heat, smoothstep(0.0, 0.2, inside), 0.5 * squared(max(1.0 - far, 0.0)));
}

// A spark that flies: a hot head, and what it leaves behind.
fn needle(p: vec2<f32>) -> Dab {
    let wide = smoothstep(-1.0, 0.55, p.x) * (1.0 - smoothstep(0.55, 1.0, p.x));
    let inside = wide * 0.75 - abs(p.y);
    let side = 1.0 - min(abs(p.y) / 1.3, 1.0);
    return Dab(0.25 + inside * 1.5, smoothstep(0.0, 0.3, inside), 0.5 * wide * side * side);
}

// A point of light, with four thin rays that are hardly there. Fire has none: an
// ember is a hot piece of something.
fn star(p: vec2<f32>, seed: f32, look: u32) -> Dab {
    let far = length(p);
    let around = squared(max(1.0 - far, 0.0));
    if look == 3u || look == 5u || look == 7u {
        let ragged = noise(p * 0.06 + seed).g;
        let inside = 0.42 - far - (ragged - 0.4) * 0.35;
        return Dab(0.4 + inside * 1.9, smoothstep(0.0, 0.14, inside), 0.55 * around);
    }
    let a = abs(p);
    let rays = max(0.022 / (a.y + 0.022) * squared(max(1.0 - a.x, 0.0)), 0.022 / (a.x + 0.022) * squared(max(1.0 - a.y, 0.0)));
    let heart = exp(-far * far * 30.0);
    let cover = clamp(heart * 1.4 + rays * 0.85, 0.0, 1.0);
    return Dab(0.6 + heart * 0.6, cover, 0.5 * around * around);
}

// The instant of a blow: rays of every length that leave a white heart, and get
// thinner until nothing is left.
fn spikes(p: vec2<f32>, seed: f32, age: f32) -> Dab {
    let far = length(p);
    let turn = turn_of(p);
    let own = noise(vec2(turn, seed + 0.13));
    let fine = noise(vec2(turn * 2.0, seed * 3.0 + 0.61)).g;
    let reach = 0.14 + 0.8 * squared(own.g * own.g) + 0.42 * squared(fine);
    let inside = 1.0 - far / (reach * (1.0 - age * 0.3)) - age * 0.45;
    let heat = 0.2 + 0.4 * inside + 0.75 * exp(-far * far * 26.0) - age * 0.25;
    return Dab(heat, smoothstep(0.0, 0.35, inside), 0.8 * squared(max(1.0 - far, 0.0)) * (1.0 - age));
}

// A front that opens: a bright edge that is where it is, and what it drags behind
// torn in the way it goes. The measure is how far it goes, in metres: a large one
// is not thicker.
fn ring(p: vec2<f32>, age: f32, metres: f32) -> Dab {
    let left = 1.0 - age;
    let front = mix(0.2, 0.95, 1.0 - left * left * left);
    let far = length(p);
    let behind = front - far;
    let size = max(metres, 0.6);
    let edge = min(0.06 / size, 0.055);
    let drag = min(0.55 / size, 0.4) * (0.35 + 0.65 * left);
    // Most of it is empty, and it can be as large as the screen.
    if behind > max(drag, edge * 9.0) || behind < -edge * 9.0 {
        return NOTHING;
    }
    let torn = noise(vec2(turn_of(p), far * 0.12 * size - age * 0.2));
    let bright = exp(-squared(behind / edge)) * (0.15 + 0.95 * smoothstep(0.2, 0.75, torn.g * 0.7 + torn.r * 0.4));
    let part = clamp(behind / drag, 0.0, 1.0);
    let trail = step(0.0, behind) * squared(1.0 - part) * smoothstep(0.3, 0.75, torn.a * 0.6 + torn.g * 0.55 - part * 0.25);
    let cover = (bright + trail * 0.7) * smoothstep(0.0, 0.35, left);
    return Dab(0.3 + bright * 0.65 + trail * 0.25, min(cover, 1.0), 0.45 * left * exp(-abs(behind) / (edge * 2.6)));
}

// The way of a blade: a crescent, pointed at both ends. Along `x` it goes from the
// start of the cut to its end, along `y` from the hand to the point, that is at 1:
// beyond it there is only light. The edge is white hot, the body burns, and the
// belly is torn along the way of the blade.
fn cut(uv: vec2<f32>, seed: f32, age: f32, shine: f32) -> Dab {
    let head = min(age * 5.0, 1.0);
    let gone = max(age - 0.25, 0.0) / 0.75;
    let start = gone * 0.5;
    let along = (uv.x - start) / max(head - start, 0.001);
    if along <= 0.0 || along >= 1.0 {
        return NOTHING;
    }
    let belly = pow(sin(pow(along, 1.35) * PI), 0.85);
    let away = 0.5 - uv.y * 0.5;
    let wide = 0.95 * belly * (1.0 - gone * 0.55) + 0.001;
    let part = away / wide;
    let flow = noise(vec2(uv.x * 0.34 - age * 0.35 + seed, away * 0.85 + seed * 2.0));
    let fine = noise(vec2(uv.x * 0.5 - age * 0.5, away * 1.5)).g;
    let left = 1.0 - squared(gone);
    // Outside: the light of the edge.
    let halo = exp(-max(-away, 0.0) * 17.0) * belly * belly;
    if part <= 0.0 {
        return Dab(0.0, 0.0, 0.5 * halo * left);
    }
    // Whole at the edge, then only streaks.
    let streak = smoothstep(0.3, 0.75, flow.g * 0.55 + fine * 0.55);
    let solid = 1.0 - smoothstep(0.05, 0.36, part);
    let body = max(solid, streak * squared(max(1.0 - part, 0.0)) * 0.95);
    // It goes out eaten from the inside.
    let eaten = smoothstep(gone * 0.95 - 0.2, gone * 0.95 + 0.12, flow.r * 0.75 + (1.0 - part) * 0.3);
    // The white is only a thread.
    let hot = exp(-part * 11.0);
    let heat = 0.18 + hot * 0.95 + 0.42 * (1.0 - part) + (fine - 0.5) * 0.4 * (1.0 - hot) - gone * 0.5;
    let cover = smoothstep(0.0, 0.035, away) * body * eaten * left;
    return Dab(max(heat, 0.12), cover, (0.3 * halo + 0.2 * squared(max(1.0 - part, 0.0))) * left * shine);
}

// Light that comes from above: a bright heart in a soft shaft, that is lost in the
// air at the top.
fn beam(uv: vec2<f32>, seed: f32) -> Dab {
    let up = uv.y * 0.5 + 0.5;
    let side = uv.x * uv.x;
    let veil = noise(vec2(uv.x * 0.11 + seed, up * 0.05 - globals.time * 0.07 + seed)).g;
    let foot = smoothstep(-0.02, 0.05, up - 0.05 * side);
    let fade = foot * pow(clamp(1.0 - up, 0.0, 1.0), 0.75);
    let heart = exp(-side * 26.0);
    let shaft = exp(-side * 4.2) * (0.35 + 0.75 * veil);
    let edge = smoothstep(1.3, 0.8, abs(uv.x));
    return Dab(0.5 + heart * 0.75, clamp(shaft * 0.75 + heart * 0.7, 0.0, 1.0) * fade * edge, 0.32 * exp(-side * 2.0) * fade * edge);
}

fn feather(p: vec2<f32>) -> Dab {
    let bend = p.x - 0.16 * (1.0 - p.y * p.y);
    let up = p.y * 0.5 + 0.5;
    let wide = 0.42 * pow(max(1.0 - up, 0.0), 0.45) * smoothstep(0.1, 0.4, up);
    let barbs = abs(fract((p.y - abs(bend) * 1.1) * 4.5) - 0.5);
    let inside = wide * (0.86 + 0.24 * barbs) - abs(bend);
    let quill = 1.0 - smoothstep(0.02, 0.055, abs(bend));
    let is_quill = quill * step(-0.98, p.y) * step(p.y, 0.7);
    let heat = 0.6 + barbs * 0.35 + is_quill * 0.4 - abs(bend) * 0.6;
    return Dab(clamp(heat, 0.0, 1.0), max(smoothstep(0.0, 0.08, inside), is_quill), 0.4 * squared(max(1.0 - length(p), 0.0)));
}

// The signs of the runes, each in its own frame: a diamond for the fire, a
// square for the stone, a circle for the light and a triangle for the arcane.
fn sigil(p: vec2<f32>, which: f32, age: f32) -> Dab {
    var away = 9.0;
    let a = abs(p);
    let far = length(p);
    if which < 0.5 {
        let frame = (a.x + a.y) * 0.7071;
        away = min(abs(frame - 0.66), abs(frame - 0.54) + 0.012);
        // A flame of three strokes.
        away = min(away, segment(p, vec2(0.0, 0.42), vec2(-0.24, -0.02)));
        away = min(away, segment(p, vec2(-0.24, -0.02), vec2(0.0, -0.36)));
        away = min(away, segment(p, vec2(0.0, -0.36), vec2(0.24, -0.06)));
        away = min(away, segment(p, vec2(0.24, -0.06), vec2(0.08, 0.1)));
    } else if which < 1.5 {
        let frame = max(a.x, a.y);
        away = min(abs(frame - 0.7), abs(frame - 0.58) + 0.012);
        // Two peaks.
        away = min(away, segment(p, vec2(-0.42, -0.3), vec2(-0.1, 0.32)));
        away = min(away, segment(p, vec2(-0.1, 0.32), vec2(0.12, -0.06)));
        away = min(away, segment(p, vec2(0.02, 0.1), vec2(0.2, 0.18)));
        away = min(away, segment(p, vec2(0.2, 0.18), vec2(0.42, -0.3)));
        away = min(away, segment(p, vec2(-0.42, -0.3), vec2(0.42, -0.3)));
    } else if which < 2.5 {
        away = min(abs(far - 0.92), abs(far - 0.8) + 0.012);
        away = min(away, abs(far - 0.22));
        // Eight rays, long and short.
        let part = atan2(p.y, p.x) / TAU * 8.0;
        let ray = floor(part + 0.5);
        let way = vec2(cos(ray / 8.0 * TAU), sin(ray / 8.0 * TAU));
        let reach = select(0.5, 0.7, abs(ray % 2.0) < 0.5);
        away = min(away, segment(p, way * 0.32, way * reach));
    } else {
        let up = vec2(0.0, 0.92);
        let left = vec2(-0.8, -0.5);
        let right = vec2(0.8, -0.5);
        for (var step = 0; step < 2; step++) {
            let size = 1.0 - f32(step) * 0.2;
            let edge = min(segment(p, up * size, left * size), min(segment(p, left * size, right * size), segment(p, right * size, up * size)));
            away = min(away, edge + f32(step) * 0.012);
        }
        // An eye that is always open.
        let eye = vec2(a.x, abs(p.y + 0.04));
        away = min(away, abs(length(eye - vec2(0.0, -0.32)) - 0.5));
        away = min(away, abs(length(p + vec2(0.0, 0.04)) - 0.09));
        if abs(p.x) > 0.4 && far < 0.45 {
            away = max(away, 0.05);
        }
    }
    // It is written going around.
    let angle = fract(atan2(p.x, p.y) / TAU + 1.0);
    let written = smoothstep(0.0, 0.08, min(age * 3.2, 1.1) - angle);
    let worn = noise(p * 0.23 + which * 0.31);
    if which > 0.5 && which < 1.5 {
        // Carved: a dark groove, and the light on its lower lip.
        let groove = 1.0 - smoothstep(0.012, 0.03, away - (worn.a - 0.5) * 0.02);
        let lip = 1.0 - smoothstep(0.02, 0.055, away);
        return Dab(mix(0.8, 0.0, groove), max(groove * 0.85, lip * 0.55 * worn.g) * written, 0.0);
    }
    let drawn = line(away, 0.026, smoothstep(0.2, 0.62, worn.g * 0.6 + worn.a * 0.4));
    return Dab(drawn.heat * 0.92, drawn.cover * written, drawn.glow * written);
}

// A letter that nobody can read, from its seed.
fn glyph(p: vec2<f32>, seed: f32) -> Dab {
    let bits = u32(fract(seed * 7.137) * 254.0) + 1u;
    var away = segment(p, vec2(0.0, -0.8), vec2(0.0, 0.8));
    let ends = array<vec4<f32>, 8>(
        vec4(0.0, 0.8, 0.5, 0.35),
        vec4(0.0, 0.2, 0.5, 0.65),
        vec4(0.0, 0.8, -0.5, 0.35),
        vec4(0.0, 0.1, -0.5, 0.5),
        vec4(0.0, -0.1, 0.5, -0.5),
        vec4(0.0, -0.8, 0.5, -0.35),
        vec4(0.0, -0.1, -0.5, -0.5),
        vec4(0.5, 0.35, 0.5, -0.35),
    );
    for (var index = 0u; index < 8u; index++) {
        if ((bits >> index) & 1u) == 1u {
            away = min(away, segment(p, ends[index].xy, ends[index].zw));
        }
    }
    let drawn = line(away, 0.1, 0.8);
    return Dab(drawn.heat, drawn.cover, drawn.glow * smoothstep(1.25, 0.9, max(abs(p.x), abs(p.y))));
}

// The ground that opens: broken lines from the middle, and thinner ones between
// them. In what shines they are full of fire, that goes out.
fn crack(p: vec2<f32>, seed: f32, age: f32, shine: f32) -> Dab {
    let far = length(p);
    if far > 1.0 {
        return NOTHING;
    }
    let place = p * 0.42 + seed;
    let rough = noise(place);
    let bend = 0.24 * (sin(far * 9.0 + seed * 40.0) + sin(far * 21.0 - seed * 70.0)) + (rough.a - 0.5) * 0.5 + (rough.g - 0.5) * 0.55;
    let count = 9.0;
    let turn = turn_of(p) * count + bend;
    let own = fract(sin(floor(turn) * 12.99 + seed * 78.2) * 437.6);
    let reach = 0.35 + own * 0.8;
    let away = abs(fract(turn) - 0.5) / count * TAU * far;
    let grown = min(age * 7.0, 1.0);
    // Light makes a crack look larger than it is.
    let slim = 1.0 - 0.45 * shine;
    let wide = 0.026 * slim * max(1.0 - far / (reach * grown + 0.01), 0.0);
    // The pieces the ground breaks into: less and less open towards the border.
    let pieces = noise(p * 0.3 + seed * 1.7).b;
    let part = max(1.0 - far * (0.85 + 0.5 * rough.g) / (grown + 0.01), 0.0);
    let thin = (pieces - 1.0 + 0.15 * slim * part) * 0.17;
    let inside = max(wide - away - 0.002, thin);
    let left = 1.0 - smoothstep(0.6, 1.0, age);
    let open = smoothstep(-0.002, 0.005, inside) * step(0.02, part + wide * 20.0);
    // The broken edge, that takes the sun.
    let lip = smoothstep(-0.016, -0.003, inside) * (1.0 - open) * 0.6 * smoothstep(0.0, 0.25, part);
    let hot = shine * clamp(1.25 - far * 0.7 - age * 1.5, 0.0, 1.1);
    let heat = mix(mix(0.0, hot, step(0.001, shine)), 0.62, lip * (1.0 - shine));
    let around = shine * smoothstep(-0.09, 0.0, inside) * hot * 0.45;
    return Dab(heat, max(open * 0.88, lip) * left, around * left);
}

// A skin around somebody: only its border, whoever is inside has to be seen. It is
// thicker towards the edge, as glass is, and something moves on it.
fn bubble(p: vec2<f32>, seed: f32) -> Dab {
    let far = length(p);
    if far > 1.0 {
        return NOTHING;
    }
    let shine = smoothstep(0.32, 0.0, length((p - vec2(-0.42, 0.55)) * vec2(1.0, 1.5)));
    if far < 0.45 {
        // The middle has nothing else to show.
        return Dab(0.45 + shine * 0.5, shine * 0.35 + 0.03, 0.06 * far);
    }
    let skin = noise(p * 0.12 + vec2(seed + globals.time * 0.03, seed - globals.time * 0.045));
    let edge = smoothstep(1.0, 0.965, far);
    let rim = pow(far, 7.0) * edge;
    let wave = smoothstep(0.45, 0.85, skin.g) * squared(far * far) * edge;
    let cover = rim * (0.4 + 0.5 * skin.g) + wave * 0.22 + shine * 0.35 + 0.03;
    return Dab(0.45 + rim * 0.5 + shine * 0.5, min(cover, 0.95) * edge, 0.25 * rim + 0.06 * far);
}

// What a fire leaves on the ground: soot, with something that still burns in it.
fn scorch(p: vec2<f32>, seed: f32, age: f32, shine: f32) -> Dab {
    let far = length(p);
    if far > 1.15 || age > 0.99 {
        return NOTHING;
    }
    let rough = noise(p * 0.32 + seed);
    let mass = 1.0 - far - (rough.g * 0.6 + rough.a * 0.3 - 0.25) * (0.3 + far);
    let left = 1.0 - smoothstep(0.55, 1.0, age);
    // Its cracks go out from the outside, some before the others.
    let veins = smoothstep(0.87, 0.97, rough.b + 0.05 * mass);
    let hot = shine * veins * clamp(1.5 - age * 1.9 - rough.r * 0.6 - far * 0.35, 0.0, 1.0);
    let cover = smoothstep(0.0, 0.45, mass) * 0.72 * left;
    // The light of the burst, here and not in a stroke of its own: it is as large.
    let burst = 1.3 * squared(max(1.0 - far * far, 0.0)) * squared(max(1.0 - age * 2.6, 0.0));
    return Dab(hot, max(cover, hot * step(0.0, mass) * left), hot * 0.4 * step(0.0, mass) + burst);
}

// A small arrow that points down.
fn chevron(p: vec2<f32>) -> Dab {
    let away = segment(vec2(abs(p.x), p.y), vec2(0.0, -0.42), vec2(0.66, 0.3));
    let inside = 0.25 - away;
    return Dab(0.3 + inside * 3.0 + p.y * 0.15, smoothstep(0.0, 0.05, inside), 0.3 * smoothstep(-0.3, 0.0, inside));
}

// What burns under a cracked ground, from its place on it. The more it is lit
// the wider the cracks are, and the more its light reaches what is around.
fn vein(ground: vec2<f32>, lit: f32) -> Dab {
    let rough = noise(ground * 0.085);
    // Not all of them are as open.
    let wide = (0.03 + 0.11 * lit) * (0.35 + 1.1 * rough.r * rough.r);
    let inside = (rough.b + (noise(ground * 0.21).a - 0.5) * 0.04 - 1.0 + wide) / wide;
    let beat = 0.85 + 0.3 * (noise(ground * 0.03 + globals.time * 0.06).r - 0.5);
    let heat = 0.18 + inside * 0.75 * (0.4 + 0.6 * lit) * beat + 0.25 * lit;
    let near = smoothstep(1.0 - wide * 4.5, 1.0, rough.b);
    return Dab(heat, smoothstep(0.0, 0.25, inside) * (0.45 + 0.55 * lit), near * near * 0.45 * lit * beat + 0.05 * lit);
}

// The front of a wave: its line is exactly at the outer side, and what follows
// goes in and out like the edge of a flame.
fn crest(uv: vec2<f32>, waves: f32) -> Dab {
    let ragged = noise(vec2(uv.x * waves, globals.time * 0.35 + uv.y * 0.1));
    let inside = uv.y + 0.95 - ragged.g * 1.2 - ragged.a * 0.35;
    let edge = smoothstep(1.0, 0.93, uv.y);
    let front = smoothstep(0.45, 0.95, uv.y);
    return Dab(0.15 + inside * 0.35 + front * 0.65, smoothstep(0.0, 0.5, inside) * edge, 0.35 * front * edge);
}

// A round frame with a grip. The glass is another stroke behind it.
fn hand_mirror(p: vec2<f32>) -> Dab {
    let frame = abs(length((p - vec2(0.0, 0.32)) * vec2(1.0, 0.92)) - 0.5) - 0.1;
    let grip = segment(p, vec2(0.0, -0.3), vec2(0.0, -0.8)) - 0.1;
    let knob = length(p - vec2(0.0, -0.84)) - 0.14;
    let inside = -min(frame, min(grip, knob));
    let wear = noise(p * 0.3).g - 0.5;
    let heat = 0.1 + smoothstep(0.0, 0.09, inside) * 0.5 + dot(p, vec2(-0.2, 0.25)) + wear * 0.35;
    return Dab(clamp(heat, 0.05, 0.95), smoothstep(0.0, 0.015, inside), 0.0);
}

// A pale face with two eyes and a mouth. It takes shape from above.
fn blank_face(p: vec2<f32>, age: f32) -> Dab {
    let away = length(vec2(p.x * (1.3 + 0.35 * max(-p.y, 0.0)), p.y));
    let shown = p.y - 1.0 + 2.0 * age;
    let inside = min(0.97 - away, shown);
    let eye = length((vec2(abs(p.x), p.y) - vec2(0.31, 0.14)) * vec2(1.0, 1.6)) - 0.17;
    let mouth = segment(vec2(abs(p.x), p.y), vec2(0.0, -0.52), vec2(0.24, -0.42)) - 0.05;
    let hollow = smoothstep(0.06, -0.02, min(eye, mouth));
    let round = 0.45 + smoothstep(0.0, 0.5, inside) * 0.4 + dot(p, vec2(-0.12, 0.16));
    return Dab(mix(round, 0.02, hollow), smoothstep(0.0, 0.04, inside), 0.0);
}

// A tail, from its end to what it follows: torn into tongues where it is old.
fn wisp(uv: vec2<f32>, seed: f32) -> Dab {
    let part = clamp(uv.x, 0.0, 1.0);
    let old = 1.0 - part;
    let wave = noise(vec2(part * 0.11 - globals.time * 0.45 + seed, seed)).g - 0.5;
    let y = uv.y + wave * 0.6 * old;
    let torn = noise(vec2(part * 0.2 - globals.time * 0.85 + seed, y * 0.09 + seed * 3.0));
    let wide = pow(part, 0.75) * sqrt(clamp(old * 6.0, 0.0, 1.0));
    let inside = wide * 0.95 - abs(y) - (torn.g * 0.9 + torn.a * 0.4 - 0.45) * (0.12 + old * 0.9);
    // Threads that run along it, hotter and colder.
    let thread = noise(vec2(part * 0.07 - globals.time * 0.7 + seed, y * 0.3 + seed)).g - 0.5;
    let heat = part * 0.38 + inside * 0.48 + thread * 0.42;
    let side = max(1.0 - abs(uv.y) / 1.45, 0.0);
    return Dab(heat, smoothstep(0.0, 0.3, inside) * (0.8 + 0.5 * thread), 0.4 * side * side * wide);
}

fn bolt(uv: vec2<f32>, seed: f32) -> Dab {
    let beat = floor(globals.time * 22.0) * 0.317;
    let bend = (noise(vec2(uv.x * 0.4 + seed, beat)).r - 0.5) * 1.5
        + (noise(vec2(uv.x * 1.6 + seed, beat + 0.5)).g - 0.5) * 0.8;
    let ends = smoothstep(0.0, 0.12, uv.x) * smoothstep(1.0, 0.88, uv.x);
    let away = abs(uv.y - bend * ends);
    let side = smoothstep(1.4, 0.9, abs(uv.y));
    return Dab(1.15 - away * 3.0, 1.0 - smoothstep(0.04, 0.16, away), 0.6 * exp(-away * 3.6) * side);
}

fn drop(p: vec2<f32>) -> Dab {
    let up = p.y * 0.5 + 0.5;
    let wide = 0.95 * sqrt(max(up, 0.0)) * pow(max(1.0 - up, 0.0), 0.95);
    let inside = wide - abs(p.x);
    let shine = smoothstep(0.2, 0.0, length(p - vec2(-0.13, -0.38)));
    return Dab(clamp(0.35 + inside * 0.5 + shine, 0.0, 1.0), smoothstep(0.0, 0.1, inside), 0.35 * squared(max(1.0 - length(p), 0.0)));
}

fn leaf(p: vec2<f32>) -> Dab {
    let wide = 0.45 * (1.0 - p.y * p.y);
    let inside = wide - abs(p.x);
    let rib = 1.0 - smoothstep(0.015, 0.06, abs(p.x));
    let veins = abs(fract((p.y + abs(p.x) * 0.8) * 3.5) - 0.5);
    let heat = 0.4 + select(0.2, -0.08, p.x > 0.0) + rib * 0.3 + veins * 0.2;
    return Dab(clamp(heat, 0.0, 1.0), smoothstep(0.0, 0.06, inside), 0.0);
}

// The sign of what heals: two strokes of light that cross.
fn plus(p: vec2<f32>) -> Dab {
    let a = abs(p);
    let upright = a.x / (0.2 * (1.0 - a.y * 0.75) + 0.001) + smoothstep(0.55, 0.95, a.y) * 2.0;
    let across = a.y / (0.2 * (1.0 - a.x * 0.75) + 0.001) + smoothstep(0.55, 0.95, a.x) * 2.0;
    let inside = 1.0 - min(upright, across);
    return Dab(0.55 + inside * 0.6, smoothstep(0.0, 0.45, inside), 0.75 * squared(max(1.0 - length(p), 0.0)));
}

fn note(p: vec2<f32>) -> Dab {
    let head = length((p - vec2(-0.25, -0.6)) * vec2(0.85, 1.2)) - 0.3;
    let stem = segment(p, vec2(0.02, -0.55), vec2(0.02, 0.75)) - 0.07;
    let flag = segment(p, vec2(0.02, 0.75), vec2(0.5, 0.3)) - 0.1;
    let away = min(head, min(stem, flag));
    return Dab(clamp(0.6 - away * 1.5, 0.0, 1.0), smoothstep(0.03, -0.03, away), 0.3 * smoothstep(0.35, 0.0, away));
}

fn footprint(p: vec2<f32>) -> Dab {
    let sole = length((p - vec2(0.0, 0.3)) * vec2(1.9, 1.35)) - 0.8;
    let heel = length((p - vec2(0.0, -0.65)) * vec2(1.5, 1.6)) - 0.45;
    let away = min(sole, heel);
    return Dab(clamp(0.35 - away * 0.8, 0.0, 1.0), smoothstep(0.02, -0.12, away), 0.0);
}

// A mouth that cannot speak.
fn muted(p: vec2<f32>) -> Dab {
    let far = length(p);
    var away = abs(far - 0.8);
    if far < 0.82 {
        away = min(away, segment(p, vec2(-0.55, 0.55), vec2(0.55, -0.55)));
    }
    let mouth = segment(p, vec2(-0.34, -0.06), vec2(0.34, -0.06));
    away = min(away, mouth + 0.03);
    for (var tooth = -1; tooth <= 1; tooth++) {
        let x = f32(tooth) * 0.22;
        away = min(away, segment(p, vec2(x, -0.2), vec2(x, 0.08)) + 0.05);
    }
    return line(away, 0.1, 0.9);
}

// Who has been called out: a mark over the head.
fn shout(p: vec2<f32>) -> Dab {
    let up = clamp((p.y + 0.2) / 1.1, 0.0, 1.0);
    let bar = max(abs(p.x) - 0.13 - up * 0.17, abs(p.y - 0.33) - 0.6);
    let point = length(p - vec2(0.0, -0.66)) - 0.2;
    let away = min(bar, point);
    return Dab(clamp(0.5 - away * 2.6 + p.y * 0.15, 0.0, 1.0), smoothstep(0.05, -0.02, away), 0.5 * smoothstep(0.3, 0.0, away));
}

// From the cold to the white hot. Only what shines gets there.
fn toned(look: Look, heat: f32) -> vec3<f32> {
    let low = mix(look.dark.rgb, look.middle.rgb, smoothstep(0.02, 0.32, heat));
    let high = mix(low, look.light.rgb, smoothstep(0.26, 0.6, heat));
    let hot = mix(high, look.core.rgb, smoothstep(0.56, 0.92, heat));
    return mix(hot, vec3(1.0, 0.97, 0.9), smoothstep(0.92, 1.2, heat) * min(look.middle.a * 1.4, 1.0));
}

@fragment
fn fragment(in: Painted) -> @location(0) vec4<f32> {
    let kind = u32(in.brush.x + 0.5);
    let seed = in.brush.y;
    let age = in.brush.z;
    let name = u32(in.brush.w + 0.5);
    let look = paints.looks[name];
    let shine = look.middle.a;
    var dab = NOTHING;
    switch kind {
        case 0u: { dab = disc(in.uv); }
        case 1u: { dab = flame(in.uv, seed, age); }
        case 2u: { dab = smoke(in.uv, seed, age, shine); }
        case 3u: { dab = needle(in.uv); }
        case 4u: { dab = star(in.uv, seed, name); }
        case 5u: { dab = spikes(in.uv, seed, age); }
        case 6u: { dab = ring(in.uv, age, in.tone.z); }
        case 7u: { dab = cut(in.uv, seed, age, shine); }
        case 8u: { dab = beam(in.uv, seed); }
        case 9u: { dab = feather(in.uv); }
        case 10u: { dab = sigil(in.uv, in.tone.z, age); }
        case 11u: { dab = glyph(in.uv, seed); }
        case 12u: { dab = crack(in.uv, seed, age, shine); }
        case 13u: { dab = bubble(in.uv, seed); }
        case 14u: { dab = light(in.uv, seed); }
        case 15u: { dab = wisp(in.uv, seed); }
        case 16u: { dab = bolt(in.uv, seed); }
        case 17u: { dab = drop(in.uv); }
        case 18u: { dab = leaf(in.uv); }
        case 19u: { dab = plus(in.uv); }
        case 20u: { dab = note(in.uv); }
        case 21u: { dab = footprint(in.uv); }
        case 22u: { dab = muted(in.uv); }
        case 23u: { dab = shout(in.uv); }
        case 24u: { dab = scorch(in.uv, seed, age, shine); }
        case 25u: { dab = chevron(in.uv); }
        case 26u: { dab = vein(in.uv, in.tone.z); }
        case 27u: { dab = crest(in.uv, in.tone.z); }
        case 28u: { dab = hand_mirror(in.uv); }
        case 29u: { dab = blank_face(in.uv, age); }
        default: { dab = blaze(in.uv, seed); }
    }
    let cover = clamp(dab.cover * in.tone.x, 0.0, 1.0);
    let glow = max(dab.glow, 0.0) * min(in.tone.x, 1.5) * shine;
    if cover + glow < 0.006 {
        discard;
    }
    let raw = toned(look, dab.heat) * in.tone.y;
    // However strong it is, it keeps its hue instead of turning white.
    let color = raw / max(1.0, max(raw.r, max(raw.g, raw.b)));
    // Soot hides what is behind also in what is made of light.
    let hides = mix(max(look.dark.a, 0.75), look.dark.a, smoothstep(0.05, 0.4, dab.heat));
    // Where the body already is, its light adds little, or it would only be white.
    let around = mix(look.middle.rgb, look.light.rgb, 0.6) * glow * (1.0 - 0.7 * cover) * min(in.tone.y, 1.0);
    return vec4(color * cover + around, cover * hides);
}
