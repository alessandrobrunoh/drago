// The models: flat colours in the light of a cartoon, let through or lit up as
// their tag says. See `render/scene/paint.rs`.

import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, decompress_vertex},
    mesh_functions,
    mesh_view_bindings::globals,
    skinning,
    view_transformations::position_world_to_clip,
};
import package::shaders::toon::{threshold, toon};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> team: vec4<f32>;

// What a part is, by the alpha of its colour: `KIND` in `tools/models/src/toy.ts`.
const TEAM: f32 = 0.75;
const GLOW: f32 = 0.5;

fn byte(tag: u32, place: u32) -> f32 {
    return f32((tag >> (place * 8u)) & 255u) / 255.0;
}

@vertex
fn vertex(packed: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let index = packed.instance_index;
    let point = decompress_vertex(packed, index);
@if(SKINNED)
    let world = skinning::skin_model(point.joint_indices, point.joint_weights, index);
@else
    let world = mesh_functions::get_world_from_local(index);
    var at = mesh_functions::mesh_position_local_to_world(world, vec4(point.position, 1.0));
@if(SKINNED)
    out.world_normal = skinning::skin_normals(world, point.normal);
@else
    out.world_normal = mesh_functions::mesh_normal_local_to_world(point.normal, index);

    // The wind: more on what is high, and never the same in two places.
    let wind = byte(mesh_functions::get_tag(index), 3u);
    if wind > 0.0 {
        let foot = world[3].xyz;
        let high = max(at.y - foot.y, 0.0);
        let beat = globals.time * 1.7 + dot(foot.xz, vec2(0.7, 0.45));
        let bend = wind * high * (0.6 + 0.4 * sin(globals.time * 0.6 + foot.x * 0.2));
        at.x += bend * sin(beat + at.y * 0.8);
        at.z += bend * 0.6 * cos(beat * 0.83 + at.x * 1.3);
    }
    out.world_position = at;
    out.position = position_world_to_clip(at.xyz);
@if(VERTEX_COLORS)
    out.color = point.color;
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = index;
    return out;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let tag = mesh_functions::get_tag(in.instance_index);
    let clear = byte(tag, 0u);
    if clear > threshold(in.position.xy) {
        discard;
    }
@if(VERTEX_COLORS)
    let paint = in.color;
@else
    let paint = vec4(0.6, 0.6, 0.7, 1.0);
    var color = paint.rgb;
    if abs(paint.a - TEAM) < 0.1 {
        color *= team.rgb;
    }
    // Neither what has its own light nor the dark lines.
    if paint.a > (TEAM + GLOW) * 0.5 {
        color = toon(color, in.world_position, in.position.xy, normalize(in.world_normal));
    }
    color = mix(color, vec3(dot(color, vec3(0.3, 0.6, 0.1))), byte(tag, 2u));
    color = mix(color, vec3(1.0), byte(tag, 1u) * 0.8);
    return vec4(color, 1.0);
}
