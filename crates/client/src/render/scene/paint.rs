//! What all the models are painted with: their own material, that can also let
//! see through and light up. How much is told by the [`MeshTag`] of each one, so
//! that all the copies of a model are still drawn together.

use bevy::{
    gltf::{GltfMaterial, GltfMeshName},
    mesh::{MeshTag, skinning::SkinnedMesh},
    pbr::{ExtendedMaterial, MaterialExtension, gltf::standard_material_from_gltf_material},
    platform::collections::HashMap,
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

/// End of the name of the light skin of a model.
pub const FAR: &str = "-far";

pub type Paint = ExtendedMaterial<StandardMaterial, Tagged>;

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Tagged {
    /// Light along the borders of the model.
    #[uniform(100)]
    pub glow: LinearRgba,
}

impl Default for Tagged {
    fn default() -> Self {
        Self {
            glow: LinearRgba::BLACK,
        }
    }
}

impl MaterialExtension for Tagged {
    fn fragment_shader() -> ShaderRef {
        "shaders/paint.wesl".into()
    }
}

/// How a model looks for now. Both go from 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mood {
    /// How much is seen through it.
    pub clear: f32,
    /// Light of a blow, or of the mouse over it.
    pub flash: f32,
    /// How much of its colours is lost: nobody owns it, or it is over.
    pub pale: f32,
}

impl From<Mood> for MeshTag {
    fn from(mood: Mood) -> Self {
        let byte = |part: f32| (part.clamp(0.0, 1.0) * 255.0).round() as u32;
        Self::new(byte(mood.clear) | byte(mood.flash) << 8 | byte(mood.pale) << 16)
    }
}

/// The paints made so far, by the material of the file and by what changes it.
#[derive(Resource, Default)]
pub struct Paints {
    of_files: HashMap<(AssetId<GltfMaterial>, bool), Handle<Paint>>,
    of_scenes: HashMap<(AssetId<StandardMaterial>, bool), Handle<Paint>>,
}

impl Paints {
    /// The paint of a material read from a file, with another picture for the red
    /// side. Nothing until it is there.
    pub fn of_file(
        &mut self,
        id: AssetId<GltfMaterial>,
        red: Option<&Handle<Image>>,
        files: &Assets<GltfMaterial>,
        paints: &mut Assets<Paint>,
    ) -> Option<Handle<Paint>> {
        let key = (id, red.is_some());
        if let Some(known) = self.of_files.get(&key) {
            return Some(known.clone());
        }
        let mut base = standard_material_from_gltf_material(files.get(id)?);
        if red.is_some() {
            base.base_color_texture = red.cloned();
        }
        let paint = paints.add(ExtendedMaterial {
            base,
            extension: Tagged::default(),
        });
        self.of_files.insert(key, paint.clone());
        Some(paint)
    }

    /// A copy of a body with its paint already on, and only the light skins: the
    /// others are for who looks from near. Nothing until all of it is there.
    ///
    /// Bevy does not draw what gets another kind of material once it is spawned.
    pub fn dress(
        &mut self,
        source: &WorldAsset,
        red: Option<&Handle<Image>>,
        types: &AppTypeRegistry,
        materials: &Assets<StandardMaterial>,
        paints: &mut Assets<Paint>,
    ) -> Option<WorldAsset> {
        let mut copy = source
            .clone_with(types)
            .inspect_err(|problem| error!("a body cannot be copied: {problem}"))
            .ok()?;
        let world = &mut copy.world;
        // Not by the names of the entities: the root has the name of the file, and
        // all of it would go away.
        let names: Vec<(Entity, String)> = world
            .query::<(Entity, &GltfMeshName)>()
            .iter(world)
            .map(|(entity, name)| (entity, name.0.clone()))
            .collect();
        for (heavy, name) in &names {
            let light = format!("{name}{FAR}");
            if names.iter().any(|(_, other)| *other == light) {
                world.despawn(*heavy);
            }
        }
        let bare: Vec<(Entity, AssetId<StandardMaterial>, bool)> = world
            .query::<(Entity, &MeshMaterial3d<StandardMaterial>, Has<SkinnedMesh>)>()
            .iter(world)
            .map(|(entity, material, is_skin)| (entity, material.id(), is_skin))
            .collect();
        for (entity, material, is_skin) in bare {
            let red = red.filter(|_| is_skin).cloned();
            let paint = self.of_scene(material, red, materials, paints)?;
            world
                .entity_mut(entity)
                .remove::<MeshMaterial3d<StandardMaterial>>()
                .insert((MeshMaterial3d(paint), MeshTag::default()));
        }
        Some(copy)
    }

    /// The paint of a body, with another picture for the red side.
    fn of_scene(
        &mut self,
        id: AssetId<StandardMaterial>,
        red: Option<Handle<Image>>,
        materials: &Assets<StandardMaterial>,
        paints: &mut Assets<Paint>,
    ) -> Option<Handle<Paint>> {
        let key = (id, red.is_some());
        if let Some(known) = self.of_scenes.get(&key) {
            return Some(known.clone());
        }
        let mut base = materials.get(id)?.clone();
        if red.is_some() {
            base.base_color_texture = red;
        }
        let paint = paints.add(ExtendedMaterial {
            base,
            extension: Tagged::default(),
        });
        self.of_scenes.insert(key, paint.clone());
        Some(paint)
    }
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
