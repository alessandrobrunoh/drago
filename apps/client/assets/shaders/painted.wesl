// The painted light, one for the whole scene: warm where the sun is, violet in the
// shade, with a ragged border between them as a brush leaves it. It is the look
// called «Dipinto 1» in `tools/models/painted.js`: whoever changes one of them
// changes the other, and `tools/models/look.js`.

import bevy_pbr::render::{
    mesh_view_bindings::{lights, view},
    shadows::fetch_directional_shadow,
};

// What each light gives to a white wall that looks straight at it: the sky from
// above, the ground from below, the sun, and the fire behind.
const SKY: vec3<f32> = vec3(0.462, 0.398, 0.462);
const EARTH: vec3<f32> = vec3(0.276, 0.141, 0.238);
const SUN: vec3<f32> = vec3(0.748, 0.551, 0.316);
const FIRE: vec3<f32> = vec3(0.637, 0.203, 0.052);
// Where the fire is: behind, on the right of the screen.
const BACK: vec3<f32> = vec3(-0.289, 0.408, -0.866);

const LIT: vec3<f32> = vec3(1.13, 1.02, 0.92);
const SHADE: vec3<f32> = vec3(0.64, 0.62, 0.86);
// Skin has blood under it, also in the shade.
const BLUSH: vec3<f32> = vec3(0.87, 0.64, 0.65);

struct Matter {
    // How much it behaves like each of them, from 0 to 1.
    metal: f32,
    skin: f32,
    leather: f32,
    // How strong the brush is.
    stroke: f32,
}

// `tooth` is where the brush has left more paint or less, from -0.5 to 0.5.
fn painted(color: vec3<f32>, at: vec4<f32>, pixel: vec2<f32>, normal: vec3<f32>, matter: Matter, tooth: f32) -> vec3<f32> {
    let sun = lights.directional_lights[0].direction_to_light;
    let facing = dot(normal, sun);
    let plane = facing + tooth * matter.stroke;
    var sunlit = 0.0;
    // Who looks away from the sun has no need to ask.
    if plane > -0.25 {
        let depth = dot(
            vec4(view.view_from_world[0].z, view.view_from_world[1].z, view.view_from_world[2].z, view.view_from_world[3].z),
            at,
        );
        sunlit = fetch_directional_shadow(0u, at, normal, depth, pixel);
    }
    let light = mix(EARTH, SKY, normal.y * 0.5 + 0.5)
        + SUN * max(facing, 0.0) * sunlit
        + FIRE * max(dot(normal, BACK), 0.0);
    let lit = (smoothstep(-0.25, 0.16, plane) * 0.55 + smoothstep(0.44, 0.72, plane) * 0.45) * (0.25 + 0.75 * sunlit);
    var base = color * mix(light, vec3(1.0), 0.24) * mix(mix(SHADE, BLUSH, matter.skin), LIT, lit);
    base *= 1.0 + tooth * matter.stroke * (1.25 + matter.leather);
    if matter.metal > 0.0 {
        let seen = normalize(view.world_position - at.xyz);
        let graze = pow(1.0 - saturate(dot(normal, seen)), 3.2);
        let gleam = smoothstep(0.78, 0.97, dot(normal, normalize(sun + seen)) + 0.12 * tooth);
        // The gleam has the colour of the metal, or bronze and rust would look like tin.
        base += matter.metal * (gleam * (0.05 + 0.75 * color) + graze * lit * (0.05 + 0.6 * color));
    }
    return base / (1.0 + 0.24 * base);
}

fn dab(cell: vec3<f32>) -> f32 {
    var p = fract(cell * 0.1031);
    p += dot(p, p.zyx + 31.32);
    return fract((p.x + p.y) * p.z);
}

// Broad, slanted strokes that stay on a thing as it moves. `rest` is a point of it
// before it is put in the world. From -0.5 to 0.5, and nothing where they would be
// smaller than a pixel: they would only flicker.
fn strokes(rest: vec3<f32>, grain: f32) -> f32 {
    let slant = vec3(rest.x + rest.y * 0.45, rest.y - rest.x * 0.3, rest.z + rest.y * 0.3);
    let p = slant * vec3(32.0, 12.0, 36.0) * grain;
    let wide = fwidth(p);
    let i = floor(p);
    let f = fract(p);
    let t = f * f * (3.0 - 2.0 * f);
    let e = vec2(0.0, 1.0);
    let low = mix(mix(dab(i), dab(i + e.yxx), t.x), mix(dab(i + e.xyx), dab(i + e.yyx), t.x), t.y);
    let high = mix(mix(dab(i + e.xxy), dab(i + e.yxy), t.x), mix(dab(i + e.xyy), dab(i + e.yyy), t.x), t.y);
    return (mix(low, high, t.z) - 0.5) * (1.0 - smoothstep(0.4, 1.1, max(wide.x, max(wide.y, wide.z))));
}

// From 0 to 1, different in each pixel of a small square: to let see through.
fn threshold(at: vec2<f32>) -> f32 {
    let p = vec2<u32>(at) % 4u;
    let row = array<vec4<f32>, 4>(
        vec4(0.0, 8.0, 2.0, 10.0),
        vec4(12.0, 4.0, 14.0, 6.0),
        vec4(3.0, 11.0, 1.0, 9.0),
        vec4(15.0, 7.0, 13.0, 5.0),
    );
    return (row[p.y][p.x] + 0.5) / 16.0;
}
