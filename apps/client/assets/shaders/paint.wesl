// The models: their own material, let through or lit up as their tag says. See
// `render/scene/paint.rs`.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_functions::get_tag,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> glow: vec4<f32>;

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
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    let tag = get_tag(in.instance_index);
    let clear = f32(tag & 255u) / 255.0;
    let flash = f32((tag >> 8u) & 255u) / 255.0;
    if clear > threshold(in.position.xy) {
        discard;
    }
    var pbr = pbr_input_from_standard_material(in, is_front);
    pbr.material.base_color = alpha_discard(
        pbr.material.flags,
        pbr.material.alpha_cutoff,
        pbr.material.base_color,
    );
    let pale = f32((tag >> 16u) & 255u) / 255.0;
    let grey = dot(pbr.material.base_color.rgb, vec3(0.3, 0.6, 0.1));
    let faded = mix(pbr.material.base_color.rgb, vec3(grey), pale);
    pbr.material.base_color = vec4(faded, pbr.material.base_color.a);
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr);
    let edge = 1.0 - max(dot(pbr.N, pbr.V), 0.0);
    let lit = out.color.rgb + (pbr.material.base_color.rgb + 0.25) * flash * (0.5 + 1.5 * edge) + glow.rgb * edge;
    out.color = vec4(lit, out.color.a);
    out.color = main_pass_post_lighting_processing(pbr, out.color);
    return out;
}
