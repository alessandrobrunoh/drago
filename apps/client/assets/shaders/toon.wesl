// The light of a drawing: a side in the sun and a side in the shade, with a clear
// line between them, and shadows that have a colour of their own. Everything in
// the scene is lit by this, and by nothing else.

import bevy_pbr::render::{
    mesh_view_bindings::{lights, view},
    shadows::fetch_directional_shadow,
};

// Warm in the sun, violet in the shade.
const SUN: vec3<f32> = vec3(1.66, 1.56, 1.42);
const SHADE: vec3<f32> = vec3(0.62, 0.62, 0.96);
// Corners that never see the sky.
const CORNER: vec3<f32> = vec3(0.5, 0.44, 0.66);

struct Lit {
    // Where the point is, and the pixel of the screen.
    at: vec4<f32>,
    pixel: vec2<f32>,
    // Of the shape, and with what is carved on it.
    smooth_normal: vec3<f32>,
    normal: vec3<f32>,
    // How much sky it sees.
    open: f32,
}

fn sunshine(lit: Lit) -> f32 {
    let depth = dot(
        vec4(view.view_from_world[0].z, view.view_from_world[1].z, view.view_from_world[2].z, view.view_from_world[3].z),
        lit.at,
    );
    let seen = fetch_directional_shadow(0u, lit.at, lit.smooth_normal, depth, lit.pixel);
    return smoothstep(0.3, 0.7, seen);
}

fn toon(color: vec3<f32>, lit: Lit) -> vec3<f32> {
    let facing = dot(lit.normal, lights.directional_lights[0].direction_to_light);
    let sun = smoothstep(0.08, 0.2, facing) * sunshine(lit);
    // What looks at the sky is a little lighter, also in the shade.
    let sky = 0.86 + 0.2 * smoothstep(-0.2, 0.7, lit.normal.y);
    let light = mix(SHADE * sky, SUN * mix(0.9, 1.06, smoothstep(0.6, 0.72, facing)), sun);
    return color * light * mix(CORNER, vec3(1.0), smoothstep(0.1, 0.8, lit.open));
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
