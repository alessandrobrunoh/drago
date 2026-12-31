// The models: the colours of their points in the painted light, let through or lit
// up as their tag says. See `render/scene/paint.rs`.

import bevy_pbr::render::{
    forward_io::{Vertex, decompress_vertex},
    mesh_functions,
    mesh_view_bindings::globals,
    skinning,
    view_transformations::position_world_to_clip,
};
import package::shaders::painted::{Matter, painted, strokes, threshold};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> team: vec4<f32>;

struct Painted {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    // The point before bones, wind and place: the strokes lie there.
    @location(2) rest: vec3<f32>,
    @location(3) color: vec4<f32>,
    @location(4) @interpolate(flat) instance_index: u32,
}

fn byte(tag: u32, place: u32) -> f32 {
    return f32((tag >> (place * 8u)) & 255u) / 255.0;
}

@vertex
fn vertex(packed: Vertex) -> Painted {
    var out: Painted;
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
    out.rest = point.position;
@if(VERTEX_COLORS)
    out.color = point.color;
@else
    out.color = vec4(0.6, 0.6, 0.7, 1.0);
    out.instance_index = index;
    return out;
}

// What a part is made of, by the alpha of its colour: `KIND` in
// `tools/models/src/toy.ts`. The last number is how fine its strokes are.
struct Kind {
    matter: Matter,
    grain: f32,
}

fn kind_of(alpha: f32) -> Kind {
    if alpha > 0.975 {
        // Cloth, leather, leaves, scales.
        return Kind(Matter(0.0, 0.0, 0.2, 0.34), 0.4);
    }
    if alpha > 0.925 {
        return Kind(Matter(0.0, 1.0, 0.0, 0.1), 0.6);
    }
    if alpha > 0.85 {
        return Kind(Matter(0.0, 0.0, 0.0, 0.55), 0.3);
    }
    if alpha > 0.75 {
        return Kind(Matter(1.0, 0.0, 0.0, 0.3), 0.5);
    }
    if alpha > 0.65 {
        return Kind(Matter(0.0, 0.0, 0.6, 0.5), 0.35);
    }
    return Kind(Matter(0.0, 0.0, 0.0, 0.34), 0.4);
}

@fragment
fn fragment(in: Painted, @builtin(front_facing) is_front: bool) -> @location(0) vec4<f32> {
    let kind = kind_of(in.color.a);
    let tooth = strokes(in.rest, kind.grain);
    let tag = mesh_functions::get_tag(in.instance_index);
@if(LETS_THROUGH)
    if byte(tag, 0u) > threshold(in.position.xy) {
        discard;
    }
    var color = in.color.rgb;
    // What has its own light is 0.5, what has the colour of the side is 0.6.
    if in.color.a > 0.55 {
        if in.color.a < 0.65 {
            color *= team.rgb;
        }
        // A leaf seen from below.
        let normal = normalize(in.world_normal) * select(-1.0, 1.0, is_front);
        color = painted(color, in.world_position, in.position.xy, normal, kind.matter, tooth);
    }
    color = mix(color, vec3(dot(color, vec3(0.3, 0.6, 0.1))), byte(tag, 2u));
    // The light of a blow is warm, and lets see what it falls on.
    let struck = byte(tag, 1u);
    color = color * (1.0 + 1.1 * struck) + vec3(0.32, 0.2, 0.11) * struck;
    return vec4(color, 1.0);
}
