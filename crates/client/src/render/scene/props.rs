//! Models that stand still: trees, rocks, plants, walls and buildings. Each file
//! is read once, and all its copies share their triangles and their paint.

use bevy::{
    asset::{LoadState, RecursiveDependencyLoadState},
    camera::primitives::Aabb,
    gltf::{Gltf, GltfMaterial, GltfMesh, GltfNode},
    light::NotShadowCaster,
    mesh::MeshTag,
    platform::collections::HashMap,
    prelude::*,
};

use super::{
    PIXELS,
    paint::{Mood, Paint, Paints},
    pixels_of_height, stand,
};
use crate::{
    config::MAP_SEED,
    items::catalog::Source,
    render::{DrawSet, cover::Cover},
    state::AppState,
    world::{
        grid::{Map, Prop, Tile, tile_center},
        random::cell,
        sources::Vein,
    },
};

/// Taller than this it can hide a person, in metres.
const TALL: f32 = 0.9;
/// Lower than this its shadow would not be seen.
const FLAT: f32 = 0.16;

/// A model on the ground, by the name of its file. With [`RED`] at the end, the
/// file without it in the colours of that side.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[component(immutable)]
#[require(Look)]
pub struct Statue(pub &'static str);

const RED: &str = "-red";

/// How a statue looks for now.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Look(pub Mood);

/// The model whose parts a statue has.
#[derive(Component)]
struct Built(&'static str);

/// A sprite that is drawn only until this model is there.
#[derive(Component, Clone, Copy, Debug)]
pub struct Flat(pub &'static str);

/// One mesh of a model.
#[derive(Clone)]
struct Part {
    mesh: Handle<Mesh>,
    paint: Handle<Paint>,
    place: Transform,
}

/// What is known of a file.
enum Shelf {
    Loading(Handle<Gltf>, Option<Handle<Image>>),
    Ready {
        parts: Vec<Part>,
        /// Metres from the middle to the farthest side, and to the top.
        half: f32,
        tall: f32,
    },
    Missing,
}

/// The models read so far.
#[derive(Resource, Default)]
pub struct Library(HashMap<&'static str, Shelf>);

impl Library {
    pub fn is_ready(&self, model: &str) -> bool {
        matches!(self.0.get(model), Some(Shelf::Ready { .. }))
    }

    pub fn is_loading(&self) -> bool {
        self.0.values().any(|it| matches!(it, Shelf::Loading(..)))
    }

    fn ask(&mut self, model: &'static str, assets: &AssetServer) {
        self.0.entry(model).or_insert_with(|| {
            let blue = model.strip_suffix(RED);
            let red = blue.map(|_| assets.load(format!("models/{model}.png")));
            let file = assets.load(format!("models/{}.glb", blue.unwrap_or(model)));
            Shelf::Loading(file, red)
        });
    }
}

pub struct PropsPlugin;

impl Plugin for PropsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Library>().add_systems(
            Update,
            (read_files, build, wear, hide_flat)
                .chain()
                .after(DrawSet::Dress)
                .before(DrawSet::Effects)
                .run_if(in_state(AppState::Playing)),
        );
    }
}

fn read_files(
    assets: Res<AssetServer>,
    files: Res<Assets<Gltf>>,
    nodes: Res<Assets<GltfNode>>,
    shapes: Res<Assets<GltfMesh>>,
    surfaces: Res<Assets<GltfMaterial>>,
    meshes: Res<Assets<Mesh>>,
    mut paints: ResMut<Assets<Paint>>,
    mut known: ResMut<Paints>,
    mut library: ResMut<Library>,
) {
    if !library.is_loading() {
        return;
    }
    for (name, shelf) in &mut library.0 {
        let Shelf::Loading(file, red) = &*shelf else {
            continue;
        };
        if matches!(assets.load_state(file), LoadState::Failed(_)) {
            *shelf = Shelf::Missing;
            continue;
        }
        if !matches!(
            assets.recursive_dependency_load_state(file),
            RecursiveDependencyLoadState::Loaded
        ) {
            continue;
        }
        let Some(gltf) = files.get(file) else {
            continue;
        };
        let nodes: Vec<&GltfNode> = gltf.nodes.iter().filter_map(|it| nodes.get(it)).collect();
        // The light copy of each part is what a game seen from here needs.
        let has_far = |name: &str| nodes.iter().any(|it| it.name == format!("{name}-far"));
        let mut parts = Vec::new();
        let (mut half, mut tall) = (0.0_f32, 0.0_f32);
        for node in nodes.iter().filter(|node| !has_far(&node.name)) {
            let Some(shape) = node.mesh.as_ref().and_then(|mesh| shapes.get(mesh)) else {
                continue;
            };
            for piece in &shape.primitives {
                let paint = piece
                    .material
                    .as_ref()
                    .and_then(|it| known.of_file(it.id(), red.as_ref(), &surfaces, &mut paints));
                let Some(paint) = paint else {
                    continue;
                };
                let bounds = meshes.get(&piece.mesh).and_then(bounds_of);
                if let Some(bounds) = bounds {
                    let (low, high) = (bounds.min(), bounds.max());
                    half = half.max(-low.x).max(high.x).max(-low.z).max(high.z);
                    tall = tall.max(high.y);
                }
                parts.push(Part {
                    mesh: piece.mesh.clone(),
                    paint,
                    place: node.transform,
                });
            }
        }
        if parts.is_empty() {
            warn!("the model {name} has nothing to draw");
            *shelf = Shelf::Missing;
        } else {
            *shelf = Shelf::Ready { parts, half, tall };
        }
    }
}

fn bounds_of(mesh: &Mesh) -> Option<Aabb> {
    use bevy::camera::primitives::MeshAabb;
    mesh.get_aabb()
}

type Waiting = (
    Entity,
    &'static Statue,
    &'static Look,
    &'static Transform,
    Option<&'static Built>,
);

/// Gives their parts to the statues whose file is there, and other ones to those
/// that became something else.
fn build(
    mut commands: Commands,
    assets: Res<AssetServer>,
    map: Res<Map>,
    mut library: ResMut<Library>,
    statues: Query<Waiting, Or<(Without<Built>, Changed<Statue>)>>,
) {
    for (entity, statue, look, place, built) in &statues {
        if built.is_some_and(|built| built.0 == statue.0) {
            continue;
        }
        if built.is_some() {
            commands
                .entity(entity)
                .despawn_children()
                .remove::<(Built, Cover)>();
        }
        library.ask(statue.0, &assets);
        let Some(Shelf::Ready { parts, half, tall }) = library.0.get(statue.0) else {
            continue;
        };
        let (half, tall) = (half * place.scale.x, tall * place.scale.y);
        let mut root = commands.entity(entity);
        root.insert((Built(statue.0), Visibility::default()));
        if tall > TALL {
            let ground = Vec2::new(place.translation.x, place.translation.z);
            let feet = map.to_screen(ground);
            root.insert(Cover {
                bounds: Rect::from_corners(
                    feet - Vec2::new(half * PIXELS * 0.8, 0.0),
                    feet + Vec2::new(half * PIXELS * 0.8, tall * pixels_of_height()),
                ),
                depth: map.depth(ground),
            });
        }
        root.with_children(|children| {
            for part in parts {
                let mut child = children.spawn((
                    Mesh3d(part.mesh.clone()),
                    MeshMaterial3d(part.paint.clone()),
                    MeshTag::from(look.0),
                    part.place,
                ));
                if tall < FLAT {
                    child.insert(NotShadowCaster);
                }
            }
        });
    }
}

fn wear(looks: Query<(&Look, &Children), Changed<Look>>, mut tags: Query<&mut MeshTag>) {
    for (look, parts) in &looks {
        for part in parts {
            if let Ok(mut tag) = tags.get_mut(*part) {
                *tag = look.0.into();
            }
        }
    }
}

/// The old pictures go away one by one, as their model gets there.
fn hide_flat(library: Res<Library>, mut flats: Query<(&Flat, &mut Visibility)>) {
    for (flat, mut visibility) in &mut flats {
        if library.is_ready(flat.0) {
            visibility.set_if_neq(Visibility::Hidden);
        }
    }
}

/// The model of what lies or stands on a tile, turned in a way that is always
/// the same. Trees and rocks tell what they give, and when it is over.
pub fn on_tile(
    map: &Map,
    at: IVec2,
    tile: Tile,
    spot: Vec2,
    vein: Option<Vein>,
    is_exhausted: bool,
) -> Option<(Statue, Transform)> {
    let prop = tile.prop()?;
    let variant = tile.variant();
    let one_of = |names: &[&'static str]| names[variant % names.len()];
    let ore = |tier: u8| ["ore-1", "ore-2", "ore-3"][usize::from(tier.clamp(1, 3)) - 1];
    let model = match (prop, vein.map(|vein| (vein.source, vein.tier))) {
        (_, Some((Source::Wood, _))) if is_exhausted => "stump",
        (_, Some((Source::Stone | Source::Ore, _))) if is_exhausted => "rubble",
        (_, Some((Source::Ore, tier))) => ore(tier),
        (Prop::Oak, _) => one_of(&["oak-1", "oak-2"]),
        (Prop::Birch, _) => one_of(&["birch-1", "birch-2"]),
        (Prop::Pine, _) => one_of(&["pine-1", "pine-2"]),
        (Prop::DeadTree, _) => one_of(&["dead-tree-1", "dead-tree-2"]),
        (Prop::Boulder, _) => one_of(&["boulder-1", "boulder-2", "boulder-3"]),
        (Prop::Crystal, _) => "crystal",
        (Prop::Pillar, _) => one_of(&["pillar-1", "pillar-2"]),
        (Prop::Stump, _) => "stump",
        (Prop::Bush, _) => one_of(&["bush-1", "bush-2"]),
        (Prop::Fern, _) => "fern",
        (Prop::Flowers, _) => one_of(&["flowers-1", "flowers-2"]),
        (Prop::Grass, _) => one_of(&["grass-1", "grass-2"]),
        (Prop::Mushrooms, _) => "mushrooms",
        (Prop::Pebbles, _) => "pebbles",
        (Prop::Bones, _) => "bones",
    };
    let turn = cell(MAP_SEED ^ 31, at.x, at.y) * std::f32::consts::TAU;
    let tier = vein.map_or(1, |vein| vein.tier);
    let size = 0.88 + 0.26 * cell(MAP_SEED ^ 32, at.x, at.y) + 0.07 * f32::from(tier - 1);
    let size = if map.is_giant(at) { size * 2.1 } else { size };
    let place = Transform::from_translation(stand(map, spot))
        .with_rotation(Quat::from_rotation_y(turn))
        .with_scale(Vec3::splat(size));
    Some((Statue(model), place))
}

/// Place of what looks at the lower left of the screen, or at the lower right:
/// the two sides that are seen.
pub fn facing(map: &Map, spot: Vec2, looks_right: bool) -> Transform {
    let turn = if looks_right {
        std::f32::consts::FRAC_PI_2
    } else {
        0.0
    };
    Transform::from_translation(stand(map, spot)).with_rotation(Quat::from_rotation_y(turn))
}

/// A run of wall on a tile: a post, and an arm towards each tile where the wall
/// goes on. The arm of the models goes towards the positive `x`.
pub fn wall(
    map: &Map,
    at: IVec2,
    [post, arm]: [&'static str; 2],
    goes_on: impl Fn(IVec2) -> bool,
) -> Vec<(Statue, Transform)> {
    let middle = stand(map, tile_center(at));
    let quarter = std::f32::consts::FRAC_PI_2;
    // Turned around `y`, the positive `x` goes to the negative `z` first.
    let sides = [
        (IVec2::X, 0.0),
        (IVec2::NEG_Y, quarter),
        (IVec2::NEG_X, 2.0 * quarter),
        (IVec2::Y, 3.0 * quarter),
    ];
    let mut pieces = vec![(
        Statue(post),
        Transform::from_translation(middle).with_rotation(Quat::from_rotation_y(
            (cell(MAP_SEED ^ 33, at.x, at.y) * 4.0).floor() * quarter,
        )),
    )];
    for (side, turn) in sides {
        if goes_on(at + side) {
            pieces.push((
                Statue(arm),
                Transform::from_translation(middle).with_rotation(Quat::from_rotation_y(turn)),
            ));
        }
    }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arms_of_a_wall_go_where_the_wall_goes_on() {
        for (side, turn) in [
            (IVec2::X, 0.0),
            (IVec2::NEG_Y, 1.0),
            (IVec2::NEG_X, 2.0),
            (IVec2::Y, 3.0),
        ] {
            let way = Quat::from_rotation_y(turn * std::f32::consts::FRAC_PI_2) * Vec3::X;
            assert!(Vec2::new(way.x, way.z).distance(side.as_vec2()) < 1e-5);
        }
    }
}
