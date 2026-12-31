// The light of a cartoon: a side in the sun, that has its true colours, and a side
// in the shade, that is violet, with a clear line between them. Everything in the
// scene is lit by this, and by nothing else.

import bevy_pbr::render::{
    mesh_view_bindings::{lights, view},
    shadows::fetch_directional_shadow,
};

const SUN: vec3<f32> = vec3(1.05, 1.0, 0.94);
const SHADE: vec3<f32> = vec3(0.57, 0.55, 0.8);

// From 0, in the shade by itself or because of something else, to 1.
fn sunshine(at: vec4<f32>, pixel: vec2<f32>, normal: vec3<f32>) -> f32 {
    let facing = smoothstep(0.06, 0.16, dot(normal, lights.directional_lights[0].direction_to_light));
    if facing <= 0.0 {
        return 0.0;
    }
    let depth = dot(
        vec4(view.view_from_world[0].z, view.view_from_world[1].z, view.view_from_world[2].z, view.view_from_world[3].z),
        at,
    );
    return facing * smoothstep(0.3, 0.7, fetch_directional_shadow(0u, at, normal, depth, pixel));
}

fn toon(color: vec3<f32>, at: vec4<f32>, pixel: vec2<f32>, normal: vec3<f32>) -> vec3<f32> {
    return color * mix(SHADE, SUN, sunshine(at, pixel, normal));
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
