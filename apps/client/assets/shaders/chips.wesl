// The solid pieces of the effects: stones, crystals, arrows, shields. All of
// them are in one mesh, already in their place, with the colours on the
// vertices. What does not shine has the painted light of the world, and what is
// cut or forged has light edges. See `render/scene/effects/forms.rs`.

import bevy_pbr::render::view_transformations::position_world_to_clip;
import package::shaders::painted::{Matter, painted, strokes, threshold};

struct Vertex {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    // How much it shines, and how much of it is gone. Over one it is a stone that
    // burns inside.
    @location(2) state: vec2<f32>,
    // The last part says which corner of its face it is: 0, a half or 1, and more
    // where the edges are not seen.
    @location(3) color: vec4<f32>,
    // The point before it is put in the world: the strokes lie there.
    @location(4) rest: vec3<f32>,
}

struct Solid {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec3<f32>,
    @location(1) @interpolate(flat) state: vec2<f32>,
    @location(2) normal: vec3<f32>,
    @location(3) rest: vec3<f32>,
    @location(4) world: vec3<f32>,
    // How far the two edges are that are not a diagonal.
    @location(5) edges: vec2<f32>,
}

// Where the sun of the scene is.
const SUN: vec3<f32> = vec3(-0.217, 0.774, 0.588);

@vertex
fn vertex(in: Vertex) -> Solid {
    let edges = vec2(step(in.color.a, 0.25), step(0.75, in.color.a));
    return Solid(
        position_world_to_clip(in.position),
        in.color.rgb,
        in.state,
        in.normal,
        in.rest,
        in.position,
        select(edges, vec2(1.0), in.color.a > 1.5),
    );
}

fn hash(at: vec3<f32>) -> vec3<f32> {
    var p = fract(at * vec3(0.1031, 0.1030, 0.0973));
    p += dot(p, p.yxz + 33.33);
    return fract((p.xxy + p.yxx) * p.zyx);
}

// How far the nearest crack of a stone is, from 0 on it to about 1. Only for the
// few that burn inside.
fn crack(at: vec3<f32>) -> f32 {
    let corner = floor(at);
    var near = vec2(9.0);
    for (var step = 0; step < 27; step++) {
        let square = corner + vec3(f32(step % 3 - 1), f32((step / 3) % 3 - 1), f32(step / 9 - 1));
        let away = distance(square + hash(square), at);
        if away < near.x {
            near = vec2(away, near.x);
        } else {
            near.y = min(near.y, away);
        }
    }
    return near.y - near.x;
}

@fragment
fn fragment(in: Solid) -> @location(0) vec4<f32> {
    // Small marks of the brush, in large patches.
    let tooth = strokes(in.rest, 0.42);
    let patches = strokes(in.rest.zxy + 1.3, 0.11);
    // It crumbles, instead of fading.
    if in.state.y > threshold(in.position.xy) * 0.6 + (tooth + 0.5) * 0.4 {
        discard;
    }
    let normal = normalize(in.normal);
    let wide = fwidth(in.edges);
    let near = in.edges / max(wide, vec2(1e-4));
    let edge = 1.0 - smoothstep(0.2, 1.5 + tooth, min(near.x, near.y));
    let facing = dot(normal, SUN);
    let shine = min(in.state.x, 1.0);

    var color = vec3(0.0);
    if shine < 0.99 || in.state.x > 1.0 {
        let own = in.color * (1.0 + 0.3 * patches);
        let worn = own * (1.0 + edge * (0.2 + 0.4 * max(facing, 0.0)));
        color = painted(worn, vec4(in.world, 1.0), in.position.xy, normal, Matter(0.3 * shine, 0.0, 0.0, 0.45), tooth);
    }
    if in.state.x > 1.0 {
        // Cracks full of fire, and its light on what is near them.
        let away = crack(in.rest * 1.9 + patches * 0.35) + tooth * 0.05;
        // Wide in some places, and closed in others.
        let open = max(0.08 + 0.34 * patches, 0.015);
        let lit = max(1.0 - away * 1.7, 0.0);
        color = color * 0.7 + vec3(1.0, 0.16, 0.012) * lit * lit * lit * (0.5 + patches);
        color = mix(color, vec3(1.0, 0.33, 0.03), 1.0 - smoothstep(open * 0.7, open * 1.3 + 0.01, away));
        color = mix(color, vec3(1.0, 0.74, 0.28), 1.0 - smoothstep(open * 0.2, open * 0.75, away));
    } else if shine > 0.0 {
        // Lit from inside: the sides in the shade keep the colour, those in the sun
        // are almost white, and the edges are the brightest.
        let lit = 0.55 + 0.55 * smoothstep(-0.4, 0.75, facing + tooth * 0.5);
        let bright = in.color * lit * (1.0 + tooth * 0.6) + in.color * edge * 0.6;
        color = mix(color, bright, shine);
    }
    return vec4(color, 1.0);
}
