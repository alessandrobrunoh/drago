//! What all the models are painted with. Their colours are in the files, one for
//! each vertex; the two paints only add the colour of the side. How a model looks
//! for now is told by its [`MeshTag`], so that all its copies are still drawn
//! together.

use bevy::{
    mesh::{MeshTag, MeshVertexBufferLayoutRef},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, Face, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

/// Blue, then red.
const SIDES: [Color; 2] = [Color::srgb_u8(63, 167, 255), Color::srgb_u8(255, 74, 74)];

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Paint {
    #[uniform(0)]
    team: LinearRgba,
}

impl Material for Paint {
    fn vertex_shader() -> ShaderRef {
        "shaders/paint.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/paint.wesl".into()
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // The dark line around a shape is a larger one seen from inside.
        descriptor.primitive.cull_mode = Some(Face::Back);
        Ok(())
    }
}

/// How a model looks for now. All go from 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mood {
    /// How much is seen through it.
    pub clear: f32,
    /// Light of a blow, or of the mouse over it.
    pub flash: f32,
    /// How much of its colours is lost: nobody owns it, or it is over.
    pub pale: f32,
    /// How much the wind bends it: metres for each metre of its height.
    pub wind: f32,
}

impl From<Mood> for MeshTag {
    fn from(mood: Mood) -> Self {
        let byte = |part: f32| (part.clamp(0.0, 1.0) * 255.0).round() as u32;
        let [clear, flash, pale, wind] = [mood.clear, mood.flash, mood.pale, mood.wind].map(byte);
        Self::new(clear | flash << 8 | pale << 16 | wind << 24)
    }
}

/// For the blue side, that nature and buildings wear too, and for the red one.
#[derive(Resource)]
pub struct Paints([Handle<Paint>; 2]);

impl FromWorld for Paints {
    fn from_world(world: &mut World) -> Self {
        let mut paints = world.resource_mut::<Assets<Paint>>();
        Self(SIDES.map(|side| {
            paints.add(Paint {
                team: side.to_linear(),
            })
        }))
    }
}

impl Paints {
    pub fn of(&self, is_red: bool) -> Handle<Paint> {
        self.0[usize::from(is_red)].clone()
    }
}

/// A copy of a body with its paint already on: Bevy does not draw what gets
/// another kind of material once it is spawned.
pub fn dress(
    source: &WorldAsset,
    paint: &Handle<Paint>,
    types: &AppTypeRegistry,
) -> Option<WorldAsset> {
    let mut copy = source
        .clone_with(types)
        .inspect_err(|problem| error!("a body cannot be copied: {problem}"))
        .ok()?;
    let world = &mut copy.world;
    let bare: Vec<Entity> = world
        .query_filtered::<Entity, With<MeshMaterial3d<StandardMaterial>>>()
        .iter(world)
        .collect();
    for entity in bare {
        world
            .entity_mut(entity)
            .remove::<MeshMaterial3d<StandardMaterial>>()
            .insert((MeshMaterial3d(paint.clone()), MeshTag::default()));
    }
    Some(copy)
}

pub struct PaintPlugin;

impl Plugin for PaintPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<Paint>::default())
            // To copy them with the bodies.
            .register_type::<MeshMaterial3d<Paint>>()
            .register_type::<MeshTag>()
            .init_resource::<Paints>();
    }
}
