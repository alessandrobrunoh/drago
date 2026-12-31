//! The strokes of the brush: what they are called, their colours, and the paint
//! that draws them. Their shapes are in `assets/shaders/strokes.wesl`.

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    mesh::{MeshVertexAttribute, MeshVertexBufferLayoutRef, VertexFormat},
    pbr::{Material, MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, Extent3d, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
        TextureDimension, TextureFormat,
    },
    shader::ShaderRef,
};

use crate::{combat::definition::Look, render::scene::sky::repeated};

/// A shape of the brush, in the order of the shader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Stroke {
    Disc,
    Flame,
    Smoke,
    /// A spark that flies: its point is ahead.
    Needle,
    Star,
    /// The flash of a blow.
    Spikes,
    /// A front that opens on the ground: its measure is how far it goes.
    Ring,
    /// The way of a blade.
    Cut,
    /// Light that stands up.
    Beam,
    Feather,
    /// The sign of a rune: its measure is one of [`super::sign`].
    Sigil,
    /// A letter that nobody can read.
    Glyph,
    Crack,
    /// A skin of light around somebody.
    Bubble,
    /// The flat colour of a round area.
    Pool,
    /// The tail of what flies.
    Wisp,
    Bolt,
    Drop,
    Leaf,
    Plus,
    Note,
    Footprint,
    Muted,
    Shout,
    /// The flat colour of an area with four corners.
    Strip,
    /// A small arrow that points down.
    Chevron,
    /// What burns under a ground that is cracked. It has the place on the ground
    /// for `uv`, so that it goes on from one tile to the next: its measure is how
    /// much of it is lit.
    Vein,
    /// The front of a wave on the ground, for [`super::Canvas::belt`]: its measure
    /// is how many times what it leaves behind goes in and out.
    Crest,
    /// A hand mirror, without the glass.
    Mirror,
    /// A face with only eyes and mouth: its age is how much of it is there.
    Mask,
}

impl Stroke {
    /// Whether it goes out by fading. All the others get thinner, and stay solid
    /// until the end.
    pub fn fades(self) -> bool {
        matches!(
            self,
            Self::Disc
                | Self::Smoke
                | Self::Ring
                | Self::Sigil
                | Self::Crack
                | Self::Bubble
                | Self::Pool
                | Self::Strip
                | Self::Footprint
                | Self::Muted
                | Self::Shout
        )
    }
}

/// The four tones of a look, from the darkest. They are bright by themselves,
/// without any light around them. None goes over one: it would be cut there, and
/// become white.
pub struct Tones(pub [[f32; 3]; 4]);

/// The tones of the strokes: those of the solid pieces, but stronger for steel,
/// and stone has no sun to light it up here.
const fn painted(look: Look) -> Tones {
    match look {
        // Slate, light blue, white.
        Look::Slash => Tones([
            [0.07, 0.10, 0.25],
            [0.20, 0.36, 0.70],
            [0.52, 0.78, 1.0],
            [0.94, 0.98, 1.0],
        ]),
        // Brown that goes to the violet, sand, cream.
        Look::Stone => Tones([
            [0.10, 0.05, 0.075],
            [0.30, 0.17, 0.16],
            [0.62, 0.44, 0.25],
            [0.96, 0.82, 0.55],
        ]),
        look => tones(look),
    }
}

/// The colours of the effects. The four runes are far from each other: ochre,
/// orange, gold and violet.
pub const fn tones(look: Look) -> Tones {
    Tones(match look {
        Look::Slash => [
            [0.10, 0.13, 0.22],
            [0.32, 0.42, 0.62],
            [0.60, 0.72, 0.92],
            [0.88, 0.94, 1.0],
        ],
        Look::Arrow => [
            [0.10, 0.05, 0.02],
            [0.42, 0.24, 0.09],
            [0.90, 0.68, 0.34],
            [1.0, 0.88, 0.60],
        ],
        // Amber, gold, cream.
        Look::Light => [
            [0.42, 0.13, 0.01],
            [0.86, 0.40, 0.02],
            [1.0, 0.68, 0.12],
            [1.0, 0.91, 0.58],
        ],
        // Deep red, orange, a warm yellow.
        Look::Fire => [
            [0.28, 0.01, 0.025],
            [0.84, 0.075, 0.01],
            [1.0, 0.29, 0.015],
            [1.0, 0.72, 0.15],
        ],
        // Blue, cyan, ice.
        Look::Frost => [
            [0.02, 0.08, 0.38],
            [0.04, 0.32, 0.90],
            [0.22, 0.74, 1.0],
            [0.74, 0.95, 1.0],
        ],
        Look::Dark => [
            [0.04, 0.006, 0.10],
            [0.18, 0.03, 0.36],
            [0.55, 0.12, 0.80],
            [0.84, 0.44, 1.0],
        ],
        Look::Stone => [
            [0.05, 0.036, 0.043],
            [0.14, 0.11, 0.105],
            [0.30, 0.24, 0.18],
            [0.62, 0.49, 0.30],
        ],
        Look::Rage => [
            [0.28, 0.0, 0.08],
            [0.78, 0.02, 0.05],
            [1.0, 0.13, 0.10],
            [1.0, 0.58, 0.40],
        ],
        Look::Leaf => [
            [0.02, 0.14, 0.05],
            [0.08, 0.48, 0.08],
            [0.38, 0.90, 0.18],
            [0.76, 1.0, 0.40],
        ],
        // Indigo, violet, lilac with some pink.
        Look::Arcane => [
            [0.08, 0.015, 0.32],
            [0.22, 0.05, 0.76],
            [0.52, 0.21, 1.0],
            [0.92, 0.66, 1.0],
        ],
    })
}

/// In the order of [`Look`].
const LOOKS: [Look; 10] = [
    Look::Slash,
    Look::Arrow,
    Look::Light,
    Look::Fire,
    Look::Frost,
    Look::Dark,
    Look::Stone,
    Look::Rage,
    Look::Leaf,
    Look::Arcane,
];

impl Tones {
    /// The colour at a height of the scale, from 0 to 1.
    pub fn at(&self, tone: f32) -> Vec3 {
        let place = tone.clamp(0.0, 1.0) * 3.0;
        let low = (place as usize).min(2);
        Vec3::from(self.0[low]).lerp(Vec3::from(self.0[low + 1]), place - low as f32)
    }
}

#[derive(ShaderType, Clone, Copy, Debug)]
struct Shades {
    tones: [Vec4; 4],
}

#[derive(ShaderType, Clone, Copy, Debug)]
struct Paints {
    looks: [Shades; LOOKS.len()],
}

/// The paint of all the strokes.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct StrokePaint {
    #[uniform(0)]
    paints: Paints,
    #[texture(1)]
    #[sampler(2)]
    grain: Handle<Image>,
}

impl StrokePaint {
    pub fn new(images: &mut Assets<Image>) -> Self {
        Self {
            paints: Paints {
                looks: LOOKS.map(|look| Shades {
                    tones: painted(look).0.map(|tone| Vec3::from(tone).extend(1.0)),
                }),
            },
            grain: images.add(grain()),
        }
    }
}

/// Stroke, seed, age and look of each vertex, and opacity, strength and measure.
pub const BRUSH: MeshVertexAttribute =
    MeshVertexAttribute::new("Brush", 7_340_071, VertexFormat::Float32x4);
pub const TONE: MeshVertexAttribute =
    MeshVertexAttribute::new("Tone", 7_340_072, VertexFormat::Float32x3);

impl Material for StrokePaint {
    fn vertex_shader() -> ShaderRef {
        "shaders/strokes.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/strokes.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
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
            Mesh::ATTRIBUTE_UV_0.at_shader_location(1),
            BRUSH.at_shader_location(2),
            TONE.at_shader_location(3),
        ])?];
        // A stroke can be turned in any way.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// Pixels on each side of the picture of the grain.
const SIDE: i32 = 256;

/// Four noises whose opposite sides meet: two with nothing but large round
/// shapes, a ridged one and a denser one.
fn grain() -> Image {
    let mut data = Vec::with_capacity((SIDE * SIDE * 4) as usize);
    // Spread over the whole scale: noise stays too close to the middle.
    let spread = |value: f32| ((value - 0.5) * 1.3 + 0.5).clamp(0.0, 1.0);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let at = Vec2::new(x as f32, y as f32) / SIDE as f32;
            let ridged = |value: f32| 1.0 - (value * 2.0 - 1.0).abs();
            for value in [
                spread(repeated(11, at, 8)),
                spread(repeated(23, at, 16)),
                ridged(repeated(37, at, 8)),
                spread(repeated(53, at, 32)),
            ] {
                #[expect(clippy::cast_possible_truncation, reason = "from 0 to 255")]
                #[expect(clippy::cast_sign_loss, reason = "never below zero")]
                data.push((value * 255.0) as u8);
            }
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: SIDE as u32,
            height: SIDE as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    });
    image
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_are_in_the_order_of_the_shader() {
        for (index, look) in LOOKS.into_iter().enumerate() {
            assert_eq!(look as usize, index);
        }
    }

    #[test]
    fn tones_go_from_the_dark_to_the_light() {
        for look in LOOKS {
            let light = [0.0, 0.33, 0.66, 1.0].map(|tone| tones(look).at(tone).element_sum());
            assert!(light.is_sorted(), "{look:?} {light:?}");
        }
    }

    /// Who shares a battle must never be confused: no two runes are close.
    #[test]
    fn the_runes_have_colours_of_their_own() {
        let runes = [Look::Fire, Look::Stone, Look::Light, Look::Arcane];
        for (index, one) in runes.into_iter().enumerate() {
            for other in runes.into_iter().skip(index + 1) {
                let hue = |look: Look| tones(look).at(0.66).normalize();
                let away = hue(one).distance(hue(other));
                // Stone has the hue of the light, but it does not shine.
                let light = |look: Look| tones(look).at(0.66).max_element();
                let is_dull = (light(one) / light(other)).max(light(other) / light(one)) > 2.0;
                assert!(away > 0.25 || is_dull, "{one:?} {other:?} {away}");
            }
        }
    }
}
