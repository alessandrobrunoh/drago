//! The solid pieces of the effects, made here once from few numbers: stones,
//! spikes, crystals, arrows, shields. What is cut or forged has flat faces and
//! light edges, stone is worn all over, like the models.

use std::f32::consts::TAU;

use bevy::{
    mesh::{MeshVertexAttribute, MeshVertexBufferLayoutRef, VertexFormat},
    pbr::{Material, MaterialPipeline, MaterialPipelineKey},
    platform::collections::HashMap,
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

use crate::{combat::definition::Look, world::random::cell};

/// The point of a piece before it is put in the world, in metres.
pub const REST: MeshVertexAttribute =
    MeshVertexAttribute::new("Rest", 7_340_073, VertexFormat::Float32x3);

/// The paint of all the pieces: the light of the world, or their own.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug, Default)]
pub struct ChipPaint {}

impl Material for ChipPaint {
    fn vertex_shader() -> ShaderRef {
        "shaders/chips.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/chips.wesl".into()
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.vertex.buffers = vec![layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_NORMAL.at_shader_location(1),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(2),
            Mesh::ATTRIBUTE_COLOR.at_shader_location(3),
            REST.at_shader_location(4),
        ])?];
        Ok(())
    }
}

/// A piece, about one metre large. What points somewhere points to the positive
/// `z`, and what stands goes up from the origin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Form {
    Rock,
    /// A stone with two flat sides, that comes out of the ground.
    Slab,
    Spike,
    /// Pointed on both sides, around its middle.
    Crystal,
    /// Grows from the ground, with smaller ones around.
    Cluster,
    Orb,
    Arrow,
    /// A curved blade that turns around its middle.
    Blade,
    Link,
    Plate,
    /// In front of its middle, one metre tall.
    Shield,
    Lance,
    Nail,
    /// Half of a trap, open towards the positive `x`.
    Jaw,
    /// A piece of broken glass, around its middle.
    Shard,
}

const FORMS: [Form; 15] = [
    Form::Rock,
    Form::Slab,
    Form::Spike,
    Form::Crystal,
    Form::Cluster,
    Form::Orb,
    Form::Arrow,
    Form::Blade,
    Form::Link,
    Form::Plate,
    Form::Shield,
    Form::Lance,
    Form::Nail,
    Form::Jaw,
    Form::Shard,
];

/// A corner of a face: its height on the scale of the tones, and a look of its
/// own when it is not made of what the rest is.
#[derive(Clone, Copy, Debug)]
pub struct Corner {
    pub at: Vec3,
    pub normal: Vec3,
    pub tone: f32,
    pub look: Option<Look>,
    /// Which corner of its triangle it is, from 0 to 1: the shader finds the edges
    /// with it. The one in the middle is in front of a diagonal, that is no edge.
    pub place: f32,
}

/// The [`Corner::place`] of a face whose edges are not seen.
const WORN: f32 = 2.0;

/// The corners of every form, three for each face.
pub struct Forms([Vec<Corner>; FORMS.len()]);

impl Default for Forms {
    fn default() -> Self {
        Self(FORMS.map(|form| {
            let mut clay = Clay::default();
            clay.shape(form);
            clay.corners
        }))
    }
}

impl Forms {
    pub fn of(&self, form: Form) -> &[Corner] {
        &self.0[form as usize]
    }
}

/// Where the pieces take shape.
#[derive(Default)]
struct Clay {
    corners: Vec<Corner>,
    look: Option<Look>,
}

impl Clay {
    /// Two faces on the same plane, or almost. Seen from the front the corners
    /// go counter-clockwise.
    fn face(&mut self, corners: [(Vec3, f32); 4]) {
        // Each face has its own tone, that changes a little across it.
        let own = corners.iter().map(|(_, tone)| tone).sum::<f32>() / 4.0;
        for [a, b, c] in [[0, 1, 2], [2, 3, 0]].map(|it| it.map(|index: usize| corners[index])) {
            let normal = (b.0 - a.0).cross(c.0 - a.0);
            if normal.length_squared() < 1e-10 {
                continue;
            }
            let normal = normal.normalize();
            for ((at, tone), place) in [a, b, c].into_iter().zip([0.0, 0.5, 1.0]) {
                self.corners.push(Corner {
                    at,
                    normal,
                    tone: own.lerp(tone, 0.6),
                    look: self.look,
                    place,
                });
            }
        }
    }

    /// Rings of corners one over the other along `y`: radius, height and tone.
    /// Uneven by as much as `rough`, always in the same way.
    fn rings(&mut self, sides: usize, seed: u64, rough: f32, rings: &[(f32, f32, f32)]) {
        let corner = |ring: usize, side: usize| {
            let (radius, height, tone) = rings[ring];
            let side = side % sides;
            let uneven = |it: u64| cell(seed ^ it, side as i32, ring as i32) - 0.5;
            let turn = (side as f32 + uneven(1) * rough * 0.9) / sides as f32 * TAU;
            let radius = radius * (1.0 + uneven(2) * rough);
            let at = Vec3::new(
                turn.cos() * radius,
                height + uneven(3) * rough * 0.18 * f32::from(u8::from(radius > 0.0)),
                turn.sin() * radius,
            );
            (at, (tone + uneven(4) * rough * 0.25).clamp(0.0, 1.0))
        };
        for ring in 0..rings.len() - 1 {
            for side in 0..sides {
                self.face([
                    corner(ring, side),
                    corner(ring + 1, side),
                    corner(ring + 1, side + 1),
                    corner(ring, side + 1),
                ]);
            }
        }
    }

    /// An outline as thick as `depth` along `z`, whose middle stands out. The
    /// corners go counter-clockwise seen from the positive `z`.
    fn plate(&mut self, outline: &[Vec2], middle: Vec2, depth: f32, belly: f32) {
        let half = depth / 2.0;
        for (index, a) in outline.iter().enumerate() {
            let b = outline[(index + 1) % outline.len()];
            for side in [1.0, -1.0] {
                let edge = |at: Vec2| (at.extend(half * side), 0.85);
                let inner = |at: Vec2| {
                    let at = middle + (at - middle) * 0.8;
                    (at.extend((half + belly * 0.4) * side), 0.5)
                };
                let heart = (middle.extend((half + belly) * side), 0.62);
                let (one, other) = if side > 0.0 { (*a, b) } else { (b, *a) };
                self.face([edge(one), edge(other), inner(other), inner(one)]);
                self.face([inner(one), inner(other), heart, heart]);
            }
            self.face([
                (a.extend(-half), 0.4),
                (b.extend(-half), 0.4),
                (b.extend(half), 0.7),
                (a.extend(half), 0.7),
            ]);
        }
    }

    /// Moves what was made since `from`.
    fn place(&mut self, from: usize, place: Transform) {
        for corner in &mut self.corners[from..] {
            corner.at = place.transform_point(corner.at);
            corner.normal = place.rotation * corner.normal;
        }
    }

    fn shape(&mut self, form: Form) {
        // Up becomes ahead.
        let ahead = Transform::from_rotation(Quat::from_rotation_x(TAU / 4.0));
        match form {
            Form::Rock => {
                const RINGS: usize = 7;
                let rings: Vec<_> = (0..=RINGS)
                    .map(|ring| {
                        let part = ring as f32 / RINGS as f32;
                        let (radius, height) = (part * TAU / 2.0).sin_cos();
                        (radius * 0.5, -height * 0.5, 0.25 + 0.5 * part)
                    })
                    .collect();
                self.rings(10, 3, 0.0, &rings);
                self.chisel(5);
                self.wear();
            }
            Form::Slab => {
                self.rings(
                    8,
                    8,
                    0.5,
                    &[
                        (0.54, -0.25, 0.1),
                        (0.52, 0.3, 0.42),
                        (0.42, 0.62, 0.55),
                        (0.36, 0.86, 0.7),
                        (0.14, 1.0, 0.85),
                        (0.0, 1.0, 0.8),
                    ],
                );
                for corner in &mut self.corners {
                    corner.at.z *= 0.42;
                    corner.normal = (corner.normal * Vec3::new(1.0, 1.0, 2.4)).normalize();
                }
                self.wear();
            }
            Form::Spike => {
                self.rings(
                    5,
                    21,
                    0.4,
                    &[
                        (0.3, -0.2, 0.12),
                        (0.27, 0.25, 0.36),
                        (0.17, 0.66, 0.6),
                        (0.0, 1.0, 0.95),
                    ],
                );
                self.lean(0.16);
                self.wear();
            }
            Form::Crystal => self.rings(
                6,
                5,
                0.12,
                &[
                    (0.0, -0.5, 0.35),
                    (0.2, -0.2, 0.5),
                    (0.22, 0.12, 0.72),
                    (0.0, 0.5, 1.0),
                ],
            ),
            Form::Cluster => {
                for (index, (tall, lean, turn)) in [
                    (1.0, 0.04, 0.0),
                    (0.62, 0.5, 0.4),
                    (0.55, 0.55, 2.5),
                    (0.7, 0.42, 4.4),
                ]
                .into_iter()
                .enumerate()
                {
                    let from = self.corners.len();
                    let rings = [
                        (0.12, -0.15, 0.2),
                        (0.17, 0.3, 0.5),
                        (0.15, 0.68, 0.72),
                        (0.0, 1.0, 1.0),
                    ];
                    self.rings(6, 40 + index as u64, 0.14, &rings);
                    let turn = Quat::from_rotation_y(turn) * Quat::from_rotation_z(-lean);
                    self.place(
                        from,
                        Transform::from_rotation(turn).with_scale(Vec3::splat(tall)),
                    );
                }
            }
            Form::Orb => {
                let rings: Vec<_> = (0..=6)
                    .map(|ring| {
                        let turn = ring as f32 / 6.0 * TAU / 2.0;
                        (
                            turn.sin() * 0.5,
                            -turn.cos() * 0.5,
                            0.45 + 0.08 * ring as f32,
                        )
                    })
                    .collect();
                self.rings(9, 0, 0.0, &rings);
            }
            Form::Arrow => {
                self.look = Some(Look::Arrow);
                let shaft = [(0.018, -0.5, 0.35), (0.018, 0.4, 0.55), (0.0, 0.42, 0.55)];
                self.rings(4, 0, 0.0, &shaft);
                self.look = None;
                let head = [(0.0, 0.32, 0.25), (0.062, 0.36, 0.45), (0.0, 0.56, 0.95)];
                self.rings(4, 0, 0.0, &head);
                self.place(0, ahead);
                for turn in 0..3 {
                    let way = Quat::from_rotation_z(turn as f32 / 3.0 * TAU);
                    let from = self.corners.len();
                    for [a, b, c, d] in [[0, 1, 2, 3], [3, 2, 1, 0]] {
                        let points = [
                            (Vec3::new(0.0, 0.015, -0.24), 0.5),
                            (Vec3::new(0.0, 0.1, -0.36), 0.85),
                            (Vec3::new(0.0, 0.1, -0.54), 0.9),
                            (Vec3::new(0.0, 0.015, -0.48), 0.45),
                        ];
                        self.face([points[a], points[b], points[c], points[d]]);
                    }
                    self.place(from, Transform::from_rotation(way));
                }
            }
            Form::Blade => {
                let outline = [
                    Vec2::new(-0.5, -0.05),
                    Vec2::new(-0.1, -0.12),
                    Vec2::new(0.25, -0.05),
                    Vec2::new(0.5, 0.2),
                    Vec2::new(0.2, 0.12),
                    Vec2::new(-0.1, 0.06),
                    Vec2::new(-0.5, 0.05),
                ];
                self.plate(&outline, Vec2::new(0.02, -0.02), 0.03, 0.015);
                self.place(0, ahead);
            }
            Form::Link => {
                const PARTS: usize = 8;
                for part in 0..PARTS {
                    let ring = |part: usize| {
                        let turn = part as f32 / PARTS as f32 * TAU;
                        Vec3::new(turn.cos() * 0.26, 0.0, turn.sin() * 0.44)
                    };
                    let (a, b) = (ring(part), ring(part + 1));
                    let out = |at: Vec3| at.normalize() * 0.09;
                    let up = Vec3::Y * 0.09;
                    // Four sides around the wire.
                    let around = |at: Vec3| [at + out(at), at + up, at - out(at), at - up];
                    let (from, to) = (around(a), around(b));
                    for side in 0..4 {
                        let next = (side + 1) % 4;
                        let tone = [0.75, 0.95, 0.4, 0.25][side];
                        self.face([
                            (from[side], tone),
                            (from[next], tone),
                            (to[next], tone),
                            (to[side], tone),
                        ]);
                    }
                }
            }
            Form::Plate => {
                let outline = [
                    Vec2::new(-0.45, -0.3),
                    Vec2::new(0.4, -0.36),
                    Vec2::new(0.5, 0.2),
                    Vec2::new(0.05, 0.42),
                    Vec2::new(-0.5, 0.25),
                ];
                self.plate(&outline, Vec2::ZERO, 0.08, 0.08);
            }
            Form::Shield => {
                let half = [
                    Vec2::new(0.0, 1.0),
                    Vec2::new(-0.36, 0.9),
                    Vec2::new(-0.38, 0.5),
                    Vec2::new(-0.24, 0.2),
                ];
                let mirrored = half[1..].iter().rev().map(|at| Vec2::new(-at.x, at.y));
                let outline: Vec<Vec2> = half
                    .iter()
                    .copied()
                    .chain([Vec2::ZERO])
                    .chain(mirrored)
                    .collect();
                self.plate(&outline, Vec2::new(0.0, 0.62), 0.07, 0.09);
                let from = self.corners.len();
                let boss = [(0.13, 0.0, 0.7), (0.09, 0.07, 0.95), (0.0, 0.1, 1.0)];
                self.rings(8, 0, 0.0, &boss);
                self.place(from, ahead.with_translation(Vec3::new(0.0, 0.62, 0.1)));
            }
            Form::Lance => {
                self.look = Some(Look::Arrow);
                let pole = [(0.03, 0.0, 0.25), (0.03, 0.72, 0.5), (0.0, 0.74, 0.5)];
                self.rings(5, 0, 0.0, &pole);
                self.look = None;
                let point = [(0.0, 0.68, 0.4), (0.085, 0.76, 0.7), (0.0, 1.0, 1.0)];
                self.rings(4, 0, 0.0, &point);
            }
            Form::Nail => {
                for turn in [
                    Quat::IDENTITY,
                    Quat::from_rotation_z(1.9),
                    Quat::from_rotation_y(2.1) * Quat::from_rotation_z(1.9),
                    Quat::from_rotation_y(4.2) * Quat::from_rotation_z(1.9),
                ] {
                    let from = self.corners.len();
                    self.rings(4, 0, 0.0, &[(0.09, 0.0, 0.35), (0.0, 0.5, 0.95)]);
                    self.place(from, Transform::from_rotation(turn));
                }
            }
            Form::Shard => {
                let outline = [
                    Vec2::new(-0.3, -0.42),
                    Vec2::new(0.34, -0.16),
                    Vec2::new(0.04, 0.58),
                ];
                self.plate(&outline, Vec2::new(0.03, 0.0), 0.05, 0.02);
            }
            Form::Jaw => {
                const TEETH: usize = 6;
                let bow = |part: f32| {
                    let turn = (part - 0.5) * TAU / 2.0;
                    Vec3::new(turn.cos() * 0.5, 0.0, turn.sin() * 0.5)
                };
                for tooth in 0..TEETH {
                    let (a, b) = (
                        bow(tooth as f32 / TEETH as f32),
                        bow((tooth + 1) as f32 / TEETH as f32),
                    );
                    let up = Vec3::Y * 0.09;
                    let (inner_a, inner_b) = (a * 0.86, b * 0.86);
                    self.face([
                        (inner_a + up, 0.75),
                        (inner_b + up, 0.75),
                        (b + up, 0.6),
                        (a + up, 0.6),
                    ]);
                    self.face([(a, 0.2), (a + up, 0.45), (b + up, 0.45), (b, 0.2)]);
                    self.face([
                        (inner_b, 0.15),
                        (inner_b + up, 0.4),
                        (inner_a + up, 0.4),
                        (inner_a, 0.15),
                    ]);
                    let from = self.corners.len();
                    self.rings(4, 0, 0.0, &[(0.07, 0.0, 0.6), (0.0, 0.24, 1.0)]);
                    self.place(from, Transform::from_translation((a + b) * 0.46 + up));
                }
            }
        }
    }

    /// Cuts a ball with some planes, like a stone that broke many times.
    fn chisel(&mut self, seed: u64) {
        const CUTS: i32 = 9;
        let cuts: Vec<(Vec3, f32)> = (0..CUTS)
            .map(|cut| {
                let own = |it: i32| cell(seed, cut, it);
                let up = 1.0 - (cut as f32 + 0.5) / CUTS as f32 * 2.0;
                let turn = cut as f32 * 2.4 + own(0) * 0.9;
                let far = (1.0 - up * up).sqrt();
                let way = Vec3::new(turn.cos() * far, up, turn.sin() * far);
                (way, 0.29 + 0.16 * own(1))
            })
            .collect();
        for corner in &mut self.corners {
            let way = corner.at.normalize_or(Vec3::Y);
            let far = cuts.iter().fold(0.5_f32, |far, (cut, depth)| {
                let towards = way.dot(*cut);
                if towards > 0.1 {
                    far.min(depth / towards)
                } else {
                    far
                }
            });
            corner.at = way * far;
        }
        for face in self.corners.chunks_mut(3) {
            let normal = (face[1].at - face[0].at).cross(face[2].at - face[0].at);
            let normal = normal.normalize_or(face[0].normal);
            for corner in face {
                corner.normal = normal;
            }
        }
    }

    /// Rounds the edges, that then have no line of light: for what is old stone.
    fn wear(&mut self) {
        let key = |at: Vec3| (at * 500.0).round().as_ivec3().to_array();
        let mut around: HashMap<[i32; 3], Vec3> = HashMap::default();
        for corner in &self.corners {
            *around.entry(key(corner.at)).or_default() += corner.normal;
        }
        for corner in &mut self.corners {
            let round = around[&key(corner.at)].normalize_or(corner.normal);
            corner.normal = corner.normal.lerp(round, 0.35).normalize_or(round);
            corner.place = WORN;
        }
    }

    /// Bends what stands towards the positive `z`, more at the top.
    fn lean(&mut self, much: f32) {
        for corner in &mut self.corners {
            corner.at.z += corner.at.y * corner.at.y * much;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_form_is_solid_and_small() {
        let forms = Forms::default();
        for (index, form) in FORMS.into_iter().enumerate() {
            assert_eq!(form as usize, index);
            let corners = forms.of(form);
            assert!(!corners.is_empty() && corners.len() % 3 == 0, "{form:?}");
            assert!(corners.len() <= 600, "{form:?} has {}", corners.len());
            for corner in corners {
                assert!(corner.normal.is_normalized(), "{form:?}");
                assert!(corner.at.length() < 1.4, "{form:?} {}", corner.at);
                assert!((0.0..=1.0).contains(&corner.tone), "{form:?}");
            }
        }
    }

    /// A face that looks inside is not drawn.
    #[test]
    fn the_faces_of_what_is_round_look_outside() {
        let forms = Forms::default();
        for form in [Form::Rock, Form::Crystal, Form::Orb] {
            for face in forms.of(form).chunks(3) {
                let middle = (face[0].at + face[1].at + face[2].at) / 3.0;
                assert!(face[0].normal.dot(middle) > 0.0, "{form:?} {middle}");
            }
        }
    }
}
