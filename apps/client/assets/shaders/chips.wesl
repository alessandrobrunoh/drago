// The solid pieces of the effects: stones, crystals, arrows, shields. All of
// them are in one mesh, already in their place, with the colours on the
// vertices. They have two flat tones and ask nothing to the lights of the
// scene. See `render/scene/effects/forms.rs`.

import bevy_pbr::render::view_transformations::position_world_to_clip;

struct Vertex {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    // How much it shines, and how much of it is gone.
    @location(2) state: vec2<f32>,
    @location(3) color: vec4<f32>,
}

struct Solid {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec3<f32>,
    @location(1) @interpolate(flat) gone: f32,
}

// Where the sun of the scene is.
const SUN: vec3<f32> = vec3(-0.217, 0.774, 0.588);
// What a piece that does not shine gets from the sun, and the violet of the
// side in the shade.
const LIT: vec3<f32> = vec3(1.3, 1.25, 1.17);
const SHADED: vec3<f32> = vec3(0.66, 0.6, 0.86);

@vertex
fn vertex(in: Vertex) -> Solid {
    // The faces are flat, and so is their light.
    let is_lit = dot(in.normal, SUN) > 0.3;
    let dull = select(SHADED, LIT, is_lit);
    let bright = select(vec3(0.62), vec3(1.0), is_lit);
    let raw = in.color.rgb * mix(dull, bright, in.state.x);
    // Too much light must not turn a colour into white.
    let color = raw / max(1.0, max(raw.r, max(raw.g, raw.b)));
    return Solid(position_world_to_clip(in.position), color, in.state.y);
}

// From 0 to 1, different in each pixel of a small square.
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

@fragment
fn fragment(in: Solid) -> @location(0) vec4<f32> {
    if in.gone > threshold(in.position.xy) {
        discard;
    }
    return vec4(in.color, 1.0);
}
