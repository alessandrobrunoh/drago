// The models: their own colours in the light of a drawing, let through or lit up
// as their tag says. See `render/scene/paint.rs`.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_functions::get_tag,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, main_pass_post_lighting_processing},
};
import package::shaders::toon::{Lit, threshold, toon};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> glow: vec4<f32>;

// How much of the carving is seen: the rest would be small, busy shades.
const CARVED: f32 = 0.45;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    let tag = get_tag(in.instance_index);
    let clear = f32(tag & 255u) / 255.0;
    let flash = f32((tag >> 8u) & 255u) / 255.0;
    if clear > threshold(in.position.xy) {
        discard;
    }
    var pbr = pbr_input_from_standard_material(in, is_front);
    let base = alpha_discard(
        pbr.material.flags,
        pbr.material.alpha_cutoff,
        pbr.material.base_color,
    );
    let pale = f32((tag >> 16u) & 255u) / 255.0;
    let grey = dot(base.rgb, vec3(0.3, 0.6, 0.1));
    let color = mix(base.rgb, vec3(grey), pale);

    let smooth_normal = normalize(pbr.world_normal);
    let normal = normalize(mix(smooth_normal, pbr.N, CARVED));
    let lit = Lit(in.world_position, in.position.xy, smooth_normal, normal, pbr.diffuse_occlusion.r);
    var seen = toon(color, lit);
    // A line of light on the side of the sky, as in a drawing: it cuts the body
    // out of the ground.
    let edge = 1.0 - max(dot(normal, pbr.V), 0.0);
    let rim = smoothstep(0.62, 0.78, edge) * smoothstep(0.0, 0.5, normal.y);
    seen += (color * 1.1 + 0.05) * rim * (1.0 - pale);
    seen += pbr.material.emissive.rgb;
    seen += (color + 0.25) * flash * (0.5 + 1.5 * edge) + glow.rgb * edge;

    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, vec4(seen, base.a));
    return out;
}
