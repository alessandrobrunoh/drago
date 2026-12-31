// The strokes the effects are painted with: flames, smoke, cuts, light. All of
// them are in one mesh, already in their place, and each vertex says which
// stroke it belongs to. See `render/scene/effects/strokes.rs`.

import bevy_pbr::render::{
    mesh_view_bindings::globals,
    view_transformations::position_world_to_clip,
};

// Four tones for each look, from the darkest to the one in the middle of the fire.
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

// What a stroke is at a point: how hot, and how much of it there is.
struct Dab {
    heat: f32,
    cover: f32,
}

const NOTHING: Dab = Dab(0.0, 0.0);
const PI: f32 = 3.14159265;
const TAU: f32 = 6.2831853;

// Two soft noises, a ridged one and one made of cells, from 0 to 1.
fn noise(at: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(grain, repeated, at, 0.0);
}

fn turned(at: vec2<f32>, angle: f32) -> vec2<f32> {
    let c = cos(angle);
    let s = sin(angle);
    return vec2(at.x * c - at.y * s, at.x * s + at.y * c);
}

// Distance from a segment.
fn segment(at: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let way = b - a;
    let part = clamp(dot(at - a, way) / dot(way, way), 0.0, 1.0);
    return length(at - a - way * part);
}

// How hot each of the flat tones of a look is.
const EDGE: f32 = 0.06;
const SHADE: f32 = 0.24;
const BODY: f32 = 0.55;
const CORE: f32 = 0.9;
// The same for all the looks: only in the instant of a blow, and only in its
// middle.
const WHITE: f32 = 1.1;

// A line of the brush, with an edge as dark as that of the other shapes.
fn line(away: f32, thick: f32) -> Dab {
    let body = 1.0 - smoothstep(thick * 0.75, thick * 0.95, away);
    return Dab(mix(SHADE, CORE, body), 1.0 - smoothstep(thick * 1.6, thick * 1.9, away));
}

fn disc(p: vec2<f32>) -> Dab {
    return Dab(SHADE, smoothstep(1.0, 0.94, length(p)));
}

fn flame(p: vec2<f32>, seed: f32, age: f32) -> Dab {
    let up = p.y * 0.5 + 0.5;
    let wind = noise(vec2(p.x * 0.16 + seed, up * 0.3 - globals.time * 0.75 + seed * 3.0));
    let sway = (wind.r - 0.5) * 1.5 * up + (wind.g - 0.5) * 0.7 * up * up;
    let wide = 1.62 * sqrt(up + 0.01) * pow(max(1.0 - up, 0.0), 1.35);
    // Few long tongues, that break off as it goes out.
    let lick = noise(vec2(p.x * 0.17 + seed * 5.0, up * 0.1 - globals.time * 0.7 + seed)).g;
    let bite = (lick - 0.4) * 0.7 * up + age * age * 0.62;
    let inside = wide - abs(p.x + sway) - bite;
    let heat = tones_from(inside, 0.09, 0.2 + max(up - 0.2, 0.0) * 0.45 + age * 0.3);
    return Dab(heat, smoothstep(0.0, 0.03, inside));
}

// The tone of a shape from how far its border is: a dark edge as wide as `edge`,
// the body, and the core from `core` on.
fn tones_from(inside: f32, edge: f32, core: f32) -> f32 {
    return select(select(CORE, BODY, inside < core), SHADE, inside < edge);
}

// How far inside a cloud made of round puffs a point is.
fn puffs(p: vec2<f32>, seed: f32) -> f32 {
    var inside = 0.55 - length(p);
    for (var index = 0; index < 5; index++) {
        let turn = (f32(index) / 5.0 + seed) * TAU;
        let wide = 0.3 + 0.16 * fract(seed * 7.3 + f32(index) * 0.37);
        inside = max(inside, wide - length(p - vec2(cos(turn), sin(turn)) * 0.5));
    }
    return inside;
}

// A cloud with an edge, a side in the shade and one in the light. It goes out
// eaten by a hole that grows from below.
fn smoke(p: vec2<f32>, seed: f32, age: f32) -> Dab {
    let hole = length(p - vec2(0.5 - fract(seed * 3.1), -0.6)) - age * age * 1.75;
    let inside = min(puffs(p, seed), hole);
    let lit = min(puffs(p + vec2(0.16, -0.2), seed), hole);
    let heat = select(select(BODY, SHADE, lit < 0.08), EDGE, inside < 0.055);
    return Dab(heat, smoothstep(0.0, 0.03, inside));
}

fn needle(p: vec2<f32>) -> Dab {
    let wide = smoothstep(-1.0, 0.55, p.x) * (1.0 - smoothstep(0.55, 1.0, p.x));
    let inside = wide - abs(p.y);
    return Dab(tones_from(inside, 0.2, 0.5), smoothstep(0.0, 0.08, inside));
}

fn star(p: vec2<f32>) -> Dab {
    let a = abs(p);
    let inside = 1.0 - sqrt(a.x) - sqrt(a.y);
    return Dab(tones_from(inside, 0.08, 0.26), smoothstep(0.0, 0.03, inside));
}

// The instant of a blow: four long points and four short ones, white only where
// they meet, that get thinner until nothing is left.
fn spikes(p: vec2<f32>, age: f32) -> Dab {
    let long = abs(p);
    let short = abs(turned(p, PI * 0.25)) * 1.75;
    let inside = 1.0 - age * 0.35 - min(sqrt(long.x) + sqrt(long.y), sqrt(short.x) + sqrt(short.y));
    let heat = select(select(WHITE, CORE, inside < 0.42), BODY, inside < 0.08);
    return Dab(heat, smoothstep(0.0, 0.02, inside));
}

// A thin front that opens. The measure is how far it goes, in metres: a large
// one is not thicker.
fn ring(p: vec2<f32>, age: f32, metres: f32) -> Dab {
    let left = 1.0 - age;
    let front = mix(0.2, 0.98, 1.0 - left * left * left);
    let behind = front - length(p);
    let wide = left * min(0.2 / max(metres, 0.1), 0.14);
    let heat = select(SHADE, BODY, behind < wide * 0.6);
    return Dab(heat, smoothstep(0.0, 0.01, min(behind, wide - behind)));
}

// The way of a blade: one solid crescent, pointed at both ends. Along `x` it
// goes from the start of the cut to its end, along `y` from the hand to the
// point. It is all there at once, and then its start and its belly get thinner.
fn cut(uv: vec2<f32>, age: f32) -> Dab {
    let head = min(age * 5.0, 1.0);
    let gone = max(age - 0.3, 0.0) / 0.7;
    let start = gone * 0.55;
    let along = (uv.x - start) / max(head - start, 0.001);
    if along <= 0.0 || along >= 1.0 {
        return NOTHING;
    }
    // Thicker towards the blade.
    let belly = sin(pow(along, 1.5) * PI);
    let wide = 0.58 * belly * (1.0 - gone);
    let away = 0.99 - (uv.y * 0.5 + 0.5);
    let part = away / max(wide, 0.001);
    var heat = select(select(EDGE, SHADE, part < 0.7), BODY, part < 0.34);
    if age < 0.22 && part < 0.45 {
        heat = select(CORE, WHITE, part < 0.14);
    }
    return Dab(heat, smoothstep(0.0, 0.02, min(away, wide - away)));
}

// Light that stands up, pointed at the top like a blade.
fn beam(uv: vec2<f32>) -> Dab {
    let up = uv.y * 0.5 + 0.5;
    let side = abs(uv.x) / max(1.0 - up * up, 0.001);
    // The foot is round: it stands on the ground.
    let foot = smoothstep(0.0, 0.02, up - 0.07 * uv.x * uv.x);
    let heat = select(select(SHADE, BODY, side < 0.75), CORE, side < 0.34);
    return Dab(heat, smoothstep(1.0, 0.9, side) * foot);
}

fn feather(p: vec2<f32>) -> Dab {
    let bend = p.x - 0.16 * (1.0 - p.y * p.y);
    let up = p.y * 0.5 + 0.5;
    let wide = 0.42 * pow(max(1.0 - up, 0.0), 0.45) * smoothstep(0.1, 0.4, up);
    let barbs = abs(fract((p.y - abs(bend) * 1.1) * 4.5) - 0.5);
    let inside = wide * (0.86 + 0.24 * barbs) - abs(bend);
    let quill = 1.0 - smoothstep(0.02, 0.055, abs(bend));
    let is_quill = quill * step(-0.98, p.y) * step(p.y, 0.7);
    let heat = 0.52 + barbs * 0.35 + is_quill * 0.5 - abs(bend) * 0.4;
    return Dab(clamp(heat, 0.0, 1.0), max(smoothstep(0.0, 0.05, inside), is_quill));
}

// The signs of the runes, each in its own frame: a diamond for the fire, a
// square for the stone, a circle for the light and a triangle for the arcane.
fn sigil(p: vec2<f32>, which: f32, age: f32) -> Dab {
    var away = 9.0;
    let a = abs(p);
    let far = length(p);
    let thick = 0.021;
    if which < 0.5 {
        let frame = (a.x + a.y) * 0.7071;
        away = min(abs(frame - 0.66), abs(frame - 0.54) + 0.02);
        // A flame of three strokes.
        away = min(away, segment(p, vec2(0.0, 0.42), vec2(-0.24, -0.02)));
        away = min(away, segment(p, vec2(-0.24, -0.02), vec2(0.0, -0.36)));
        away = min(away, segment(p, vec2(0.0, -0.36), vec2(0.24, -0.06)));
        away = min(away, segment(p, vec2(0.24, -0.06), vec2(0.08, 0.1)));
    } else if which < 1.5 {
        let frame = max(a.x, a.y);
        away = min(abs(frame - 0.7), abs(frame - 0.58) + 0.02);
        // Two peaks.
        away = min(away, segment(p, vec2(-0.42, -0.3), vec2(-0.1, 0.32)));
        away = min(away, segment(p, vec2(-0.1, 0.32), vec2(0.12, -0.06)));
        away = min(away, segment(p, vec2(0.02, 0.1), vec2(0.2, 0.18)));
        away = min(away, segment(p, vec2(0.2, 0.18), vec2(0.42, -0.3)));
        away = min(away, segment(p, vec2(-0.42, -0.3), vec2(0.42, -0.3)));
    } else if which < 2.5 {
        away = min(abs(far - 0.92), abs(far - 0.8) + 0.02);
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
            away = min(away, edge + f32(step) * 0.02);
        }
        // An eye that is always open.
        let eye = vec2(a.x, abs(p.y + 0.04));
        away = min(away, abs(length(eye - vec2(0.0, -0.32)) - 0.5));
        away = min(away, abs(length(p + vec2(0.0, 0.04)) - 0.09));
        if abs(p.x) > 0.4 && far < 0.45 {
            away = max(away, 0.05);
        }
    }
    let drawn = line(away, thick);
    // It is written going around.
    let angle = fract(atan2(p.x, p.y) / TAU + 1.0);
    let written = smoothstep(0.0, 0.08, min(age * 3.2, 1.1) - angle);
    return Dab(min(drawn.heat, BODY), drawn.cover * written);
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
    return line(away, 0.13);
}

// The ground that opens: crooked lines from the middle.
fn crack(p: vec2<f32>, seed: f32, age: f32) -> Dab {
    let far = length(p);
    if far > 1.0 {
        return NOTHING;
    }
    let bend = (noise(vec2(far * 0.33 + seed, seed * 2.3)).r - 0.5) * 1.3
        + (noise(p * 0.45 + seed).b - 0.5) * 0.9;
    let count = 7.0;
    let part = (atan2(p.y, p.x) / TAU + seed) * count + bend;
    let own = noise(vec2(floor(part) * 0.173 + seed, 0.4)).r;
    let reach = 0.45 + own * 0.75;
    let away = abs(fract(part) - 0.5) / count * TAU * far;
    let grown = min(age * 7.0, 1.0);
    let wide = 0.075 * max(1.0 - far / (reach * grown + 0.01), 0.0);
    let inside = wide - away;
    let gone = smoothstep(0.65, 1.0, age);
    // Dark inside, with a light border.
    return Dab(select(BODY, EDGE, inside > 0.0), smoothstep(-0.018, -0.012, inside) * step(0.002, wide) * (1.0 - gone));
}

// A skin around somebody: only its border, whoever is inside has to be seen.
fn bubble(p: vec2<f32>) -> Dab {
    let far = length(p);
    if far > 1.0 {
        return NOTHING;
    }
    // A line around, a band inside it and two shines, like glass in a drawing.
    let is_line = smoothstep(0.93, 0.94, far) * smoothstep(1.0, 0.985, far);
    let band = smoothstep(0.8, 0.81, far + 0.1 * dot(p, vec2(0.7, -0.7))) * (1.0 - is_line);
    let arc = abs(far - 0.74) - 0.05;
    let turn = atan2(p.y, p.x);
    let is_shine = step(arc, 0.0) * step(abs(turn - 2.3), 0.38) + step(arc, 0.0) * step(abs(turn - 1.72), 0.09);
    let heat = select(BODY, CORE, is_line + is_shine > 0.5);
    return Dab(heat, max(max(is_line, is_shine), band * 0.3));
}

// The flat colour of an area on the ground: nearly nothing inside, for who
// stands there and for the other areas under it, and a clear rim. The line of
// who it belongs to is drawn around it by `render/signals`.
fn pool(p: vec2<f32>) -> Dab {
    return area(length(p));
}

const QUIET: f32 = 0.3;
const RIM: f32 = 1.2;

fn area(far: f32) -> Dab {
    let cover = mix(QUIET, RIM, smoothstep(0.945, 0.952, far));
    return Dab(BODY, smoothstep(1.0, 0.99, far) * cover);
}

// The same along a line.
fn strip(p: vec2<f32>) -> Dab {
    return area(max(abs(p.x), abs(p.y)));
}

// A small arrow that points down.
fn chevron(p: vec2<f32>) -> Dab {
    let away = segment(vec2(abs(p.x), p.y), vec2(0.0, -0.42), vec2(0.66, 0.3));
    let inside = 0.27 - away;
    return Dab(select(BODY, EDGE, inside < 0.09), smoothstep(0.0, 0.03, inside));
}

// What burns under a cracked ground, from its place on it. The more it is lit
// the wider the cracks are, and the more its light reaches what is around.
fn vein(ground: vec2<f32>, lit: f32) -> Dab {
    let wide = 0.05 + 0.11 * lit;
    let inside = (noise(ground * 0.1).b - 1.0 + wide) / wide;
    let is_crack = smoothstep(0.0, 0.1, inside);
    let hot = select(BODY, CORE, lit > 0.9);
    let heat = select(SHADE, hot, inside > 0.4 && lit > 0.4);
    return Dab(heat, max(is_crack * (0.4 + 0.6 * lit), 0.04 + 0.16 * lit));
}

// The front of a wave: its line is exactly at the outer side, and what follows
// goes in and out like the edge of a flame.
fn crest(uv: vec2<f32>, waves: f32) -> Dab {
    let ragged = noise(vec2(uv.x * waves, globals.time * 0.5)).g;
    let inside = uv.y + 0.95 - ragged * 1.3;
    let heat = select(select(BODY, CORE, uv.y > 0.6), SHADE, inside < 0.35);
    return Dab(heat, smoothstep(0.0, 0.04, inside) * smoothstep(1.0, 0.96, uv.y));
}

// A round frame with a grip. The glass is another stroke behind it.
fn hand_mirror(p: vec2<f32>) -> Dab {
    let frame = abs(length((p - vec2(0.0, 0.32)) * vec2(1.0, 0.92)) - 0.5) - 0.1;
    let grip = segment(p, vec2(0.0, -0.3), vec2(0.0, -0.8)) - 0.1;
    let knob = length(p - vec2(0.0, -0.84)) - 0.14;
    let inside = -min(frame, min(grip, knob));
    return Dab(select(BODY, EDGE, inside < 0.035), smoothstep(0.0, 0.015, inside));
}

// A pale face with two eyes and a mouth. It takes shape from above.
fn blank_face(p: vec2<f32>, age: f32) -> Dab {
    let away = length(vec2(p.x * (1.3 + 0.35 * max(-p.y, 0.0)), p.y));
    let shown = p.y - 1.0 + 2.0 * age;
    let inside = min(0.97 - away, shown);
    let eye = length((vec2(abs(p.x), p.y) - vec2(0.31, 0.14)) * vec2(1.0, 1.6)) - 0.17;
    let mouth = segment(vec2(abs(p.x), p.y), vec2(0.0, -0.52), vec2(0.24, -0.42)) - 0.05;
    let is_dark = inside < 0.08 || min(eye, mouth) < 0.0;
    return Dab(select(CORE, EDGE, is_dark), smoothstep(0.0, 0.03, inside));
}

// A tail, from its end to what it follows: a smooth blade with a little wave.
fn wisp(uv: vec2<f32>, seed: f32) -> Dab {
    let wave = noise(vec2(uv.x * 0.12 - globals.time * 0.5 + seed, seed)).g - 0.5;
    let wide = pow(clamp(uv.x, 0.0, 1.0), 0.8) * sqrt(clamp((1.0 - uv.x) * 5.0, 0.0, 1.0));
    let inside = wide * 0.85 - abs(uv.y + wave * 0.5 * (1.0 - uv.x));
    return Dab(tones_from(inside, 0.2, 0.52), smoothstep(0.0, 0.05, inside));
}

fn bolt(uv: vec2<f32>, seed: f32) -> Dab {
    let beat = floor(globals.time * 22.0) * 0.317;
    let bend = (noise(vec2(uv.x * 0.4 + seed, beat)).r - 0.5) * 1.5
        + (noise(vec2(uv.x * 1.6 + seed, beat + 0.5)).b - 0.5) * 0.7;
    let ends = smoothstep(0.0, 0.12, uv.x) * smoothstep(1.0, 0.88, uv.x);
    return line(abs(uv.y - bend * ends), 0.16);
}

fn drop(p: vec2<f32>) -> Dab {
    let up = p.y * 0.5 + 0.5;
    let wide = 0.95 * sqrt(max(up, 0.0)) * pow(max(1.0 - up, 0.0), 0.95);
    let inside = wide - abs(p.x);
    let shine = smoothstep(0.2, 0.0, length(p - vec2(-0.13, -0.38)));
    return Dab(clamp(0.35 + inside * 0.5 + shine, 0.0, 1.0), smoothstep(0.0, 0.07, inside));
}

fn leaf(p: vec2<f32>) -> Dab {
    let wide = 0.45 * (1.0 - p.y * p.y);
    let inside = wide - abs(p.x);
    let rib = 1.0 - smoothstep(0.015, 0.06, abs(p.x));
    return Dab(clamp(0.45 + select(0.18, -0.05, p.x > 0.0) + rib * 0.35, 0.0, 1.0), smoothstep(0.0, 0.05, inside));
}

fn plus(p: vec2<f32>) -> Dab {
    let a = abs(p);
    let arms = min(max(a.x - 0.78, a.y - 0.27), max(a.x - 0.27, a.y - 0.78));
    return Dab(clamp(0.55 - arms * 1.7, 0.0, 1.0), smoothstep(0.03, -0.05, arms));
}

fn note(p: vec2<f32>) -> Dab {
    let head = length((p - vec2(-0.25, -0.6)) * vec2(0.85, 1.2)) - 0.3;
    let stem = segment(p, vec2(0.02, -0.55), vec2(0.02, 0.75)) - 0.07;
    let flag = segment(p, vec2(0.02, 0.75), vec2(0.5, 0.3)) - 0.1;
    let away = min(head, min(stem, flag));
    return Dab(clamp(0.6 - away * 1.5, 0.0, 1.0), smoothstep(0.03, -0.03, away));
}

fn footprint(p: vec2<f32>) -> Dab {
    let sole = length((p - vec2(0.0, 0.3)) * vec2(1.9, 1.35)) - 0.8;
    let heel = length((p - vec2(0.0, -0.65)) * vec2(1.5, 1.6)) - 0.45;
    let away = min(sole, heel);
    return Dab(clamp(0.35 - away * 0.8, 0.0, 1.0), smoothstep(0.02, -0.06, away));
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
    return line(away, 0.12);
}

// Who has been called out: a mark over the head.
fn shout(p: vec2<f32>) -> Dab {
    let up = clamp((p.y + 0.2) / 1.1, 0.0, 1.0);
    let bar = max(abs(p.x) - 0.13 - up * 0.17, abs(p.y - 0.33) - 0.6);
    let point = length(p - vec2(0.0, -0.66)) - 0.2;
    let away = min(bar, point);
    return Dab(clamp(0.45 - away * 2.4, 0.0, 1.0), smoothstep(0.05, -0.02, away));
}

// Painted with few flat tones, never with a soft gradient.
fn toned(look: Look, heat: f32) -> vec3<f32> {
    let low = mix(look.dark.rgb, look.middle.rgb, smoothstep(0.13, 0.16, heat));
    let high = mix(low, look.light.rgb, smoothstep(0.38, 0.42, heat));
    let hot = mix(high, look.core.rgb, smoothstep(0.7, 0.75, heat));
    return mix(hot, vec3(1.0), smoothstep(1.02, 1.06, heat));
}

@fragment
fn fragment(in: Painted) -> @location(0) vec4<f32> {
    let kind = u32(in.brush.x + 0.5);
    let seed = in.brush.y;
    let age = in.brush.z;
    var dab = NOTHING;
    switch kind {
        case 0u: { dab = disc(in.uv); }
        case 1u: { dab = flame(in.uv, seed, age); }
        case 2u: { dab = smoke(in.uv, seed, age); }
        case 3u: { dab = needle(in.uv); }
        case 4u: { dab = star(in.uv); }
        case 5u: { dab = spikes(in.uv, age); }
        case 6u: { dab = ring(in.uv, age, in.tone.z); }
        case 7u: { dab = cut(in.uv, age); }
        case 8u: { dab = beam(in.uv); }
        case 9u: { dab = feather(in.uv); }
        case 10u: { dab = sigil(in.uv, in.tone.z, age); }
        case 11u: { dab = glyph(in.uv, seed); }
        case 12u: { dab = crack(in.uv, seed, age); }
        case 13u: { dab = bubble(in.uv); }
        case 14u: { dab = pool(in.uv); }
        case 15u: { dab = wisp(in.uv, seed); }
        case 16u: { dab = bolt(in.uv, seed); }
        case 17u: { dab = drop(in.uv); }
        case 18u: { dab = leaf(in.uv); }
        case 19u: { dab = plus(in.uv); }
        case 20u: { dab = note(in.uv); }
        case 21u: { dab = footprint(in.uv); }
        case 22u: { dab = muted(in.uv); }
        case 23u: { dab = shout(in.uv); }
        case 24u: { dab = strip(in.uv); }
        case 25u: { dab = chevron(in.uv); }
        case 26u: { dab = vein(in.uv, in.tone.z); }
        case 27u: { dab = crest(in.uv, in.tone.z); }
        case 28u: { dab = hand_mirror(in.uv); }
        default: { dab = blank_face(in.uv, age); }
    }
    let cover = clamp(dab.cover * in.tone.x, 0.0, 1.0);
    if cover < 0.004 {
        discard;
    }
    let raw = toned(paints.looks[u32(in.brush.w + 0.5)], dab.heat) * in.tone.y;
    // However strong it is, it keeps its hue instead of turning white.
    let color = raw / max(1.0, max(raw.r, max(raw.g, raw.b)));
    return vec4(color * cover, cover);
}
