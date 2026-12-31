//! What all the models are painted with. Their colours are in the files, one for
//! each vertex; the two paints only add the colour of the side. How a model looks
//! for now is told by its [`MeshTag`], so that all its copies are still drawn
//! together.

use bevy::{
    mesh::{MeshTag, MeshVertexBufferLayoutRef},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

/// Blue, then red.
const SIDES: [Color; 2] = [Color::srgb_u8(58, 126, 214), Color::srgb_u8(206, 58, 46)];

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
#[bind_group_data(PaintKey)]
pub struct Paint {
    #[uniform(0)]
    team: LinearRgba,
    /// Some of its points may be missing. The video card has to paint also what is
    /// behind it, so only what is seen through now wears it.
    lets_through: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct PaintKey {
    lets_through: bool,
}

impl From<&Paint> for PaintKey {
    fn from(paint: &Paint) -> Self {
        Self {
            lets_through: paint.lets_through,
        }
    }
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
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if key.bind_group_data.lets_through
            && let Some(fragment) = &mut descriptor.fragment
        {
            fragment.shader_defs.push("LETS_THROUGH".into());
        }
        // Leaves and cloth have one side only, and are seen from both.
        descriptor.primitive.cull_mode = None;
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
pub struct Paints([Side; 2]);

struct Side {
    solid: Handle<Paint>,
    clear: Handle<Paint>,
}

impl FromWorld for Paints {
    fn from_world(world: &mut World) -> Self {
        let mut paints = world.resource_mut::<Assets<Paint>>();
        Self(SIDES.map(|side| {
            let mut paint = |lets_through| {
                paints.add(Paint {
                    team: side.to_linear(),
                    lets_through,
                })
            };
            Side {
                solid: paint(false),
                clear: paint(true),
            }
        }))
    }
}

impl Paints {
    /// The one a new model starts with: it lets see through, so that the video
    /// card gets to know it before a tree needs it. [`choose`] changes it.
    pub fn of(&self, is_red: bool) -> Handle<Paint> {
        self.0[usize::from(is_red)].clear.clone()
    }
}

/// Only what is seen through now has the paint for it.
fn choose(
    paints: Res<Paints>,
    mut models: Query<(&MeshTag, &mut MeshMaterial3d<Paint>), Changed<MeshTag>>,
) {
    for (tag, mut worn) in &mut models {
        let side = paints
            .0
            .iter()
            .find(|side| worn.0 == side.solid || worn.0 == side.clear);
        let Some(side) = side else {
            continue;
        };
        // The first byte is how clear it is.
        let paint = if tag.value & 255 == 0 {
            &side.solid
        } else {
            &side.clear
        };
        if worn.0 != *paint {
            worn.0 = paint.clone();
        }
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
            .init_resource::<Paints>()
            // One frame after they are spawned, see `Paints::of`.
            .add_systems(PreUpdate, choose);
    }
}
