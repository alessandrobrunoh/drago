//! Ground and scenery around the player, created and removed one chunk at a time.

use bevy::{platform::collections::HashSet, prelude::*, sprite_render::AlphaMode2d};

use super::{
    Closeness, DrawSet,
    atlas::{Atlas, Frame, Sheet},
    cover::{Cover, Rim},
    frames, snapped, standing,
    tiles::{Layers, Quads, draw_tile, light},
};
use crate::{
    actors::Position,
    config::{ACTIVE_CHUNK_RADIUS, CHUNK_SIZE, MAP_SEED},
    online::LocalPlayer,
    state::AppState,
    world::{
        chunks::chunks_around,
        grid::{Map, Prop, Tile, chunk_of, tile_center},
        heights::FLOOR,
        iso::LAYER_GROUND,
        random::cell,
    },
};

/// Everything drawn for one chunk.
#[derive(Component)]
struct InChunk(IVec2);

#[derive(Resource)]
struct GroundMaterial(Handle<ColorMaterial>);

impl FromWorld for GroundMaterial {
    fn from_world(world: &mut World) -> Self {
        let texture = world.resource::<Atlas>().image(Sheet::Environment);
        let mut materials = world.resource_mut::<Assets<ColorMaterial>>();
        Self(materials.add(ColorMaterial {
            texture: Some(texture),
            alpha_mode: AlphaMode2d::Blend,
            ..default()
        }))
    }
}

pub struct GroundPlugin;

impl Plugin for GroundPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GroundMaterial>()
            .add_systems(Update, update_chunks.in_set(DrawSet::Dress));
    }
}

fn update_chunks(
    mut commands: Commands,
    map: Res<Map>,
    atlas: Res<Atlas>,
    player: Single<&Position, With<LocalPlayer>>,
    material: Res<GroundMaterial>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    drawn: Query<(Entity, &InChunk)>,
    closeness: Res<Closeness>,
    mut last: Local<Option<(IVec2, i32)>>,
) {
    let center = chunk_of(player.0);
    let mut radius = ACTIVE_CHUNK_RADIUS + i32::from(closeness.is_far());
    // What is drawn stays until the player walks away: the wheel often turns back.
    if let Some((before, reach)) = *last
        && before == center
        && !drawn.is_empty()
    {
        radius = radius.max(reach);
    }
    if *last == Some((center, radius)) && !drawn.is_empty() {
        return;
    }
    *last = Some((center, radius));
    let wanted: HashSet<IVec2> = chunks_around(center, radius).collect();
    let mut present = HashSet::new();
    for (entity, chunk) in &drawn {
        if wanted.contains(&chunk.0) {
            present.insert(chunk.0);
        } else {
            commands.entity(entity).despawn();
        }
    }
    for &chunk in wanted.difference(&present) {
        let tiles = tiles_of(&map, chunk);
        spawn_props(&mut commands, &map, &atlas, chunk, &tiles);
        // Stairs and faces reach a little into the nearer chunks, which cover
        // them. All the chunks together stay within one layer.
        let nearer = chunk.element_sum() as f32 * 0.0005;
        for (quads, layer) in draw_ground(&map, &tiles) {
            if quads.is_empty() {
                continue;
            }
            commands.spawn((
                InChunk(chunk),
                Mesh2d(meshes.add(quads.into_mesh())),
                MeshMaterial2d(material.0.clone()),
                Transform::from_xyz(0.0, 0.0, layer + nearer),
                DespawnOnExit(AppState::Playing),
            ));
        }
        for &(at, tile) in tiles.iter().filter(|(at, _)| map.is_rim(*at)) {
            let quads = draw_rim(&map, at, tile);
            // Each one becomes transparent on its own.
            let Some(own) = materials.get(&material.0).filter(|_| !quads.is_empty()) else {
                continue;
            };
            let own = own.clone();
            commands.spawn((
                InChunk(chunk),
                Rim,
                Cover {
                    bounds: quads.bounds(),
                },
                Mesh2d(meshes.add(quads.into_mesh())),
                MeshMaterial2d(materials.add(own)),
                Transform::from_xyz(0.0, 0.0, map.depth_of_tile(at)),
                Visibility::Hidden,
                DespawnOnExit(AppState::Playing),
            ));
        }
    }
}

/// From the farthest to the nearest. The void is there only next to the ground,
/// which can reach a little into it.
fn tiles_of(map: &Map, chunk: IVec2) -> Vec<(IVec2, Tile)> {
    let size = CHUNK_SIZE as i32;
    let is_land = |at: IVec2| map.tile(at).is_some_and(|tile| !tile.is_void());
    let is_near_land =
        |at: IVec2| (-1..=1).any(|y| (-1..=1).any(|x| is_land(at + IVec2::new(x, y))));
    (0..size)
        .flat_map(|y| (0..size).map(move |x| chunk * size + IVec2::new(x, y)))
        .filter_map(|at| Some((at, map.tile(at)?)))
        .filter(|(at, tile)| !tile.is_void() || is_near_land(*at))
        .collect()
}

/// Meshes of a chunk, each one with its layer.
fn draw_ground(map: &Map, tiles: &[(IVec2, Tile)]) -> Vec<(Quads, f32)> {
    let mut layers = Layers::default();
    for &(at, tile) in tiles {
        draw_tile(&mut layers, map, at, tile);
    }
    // Shadows and plants go over the ground of every nearby tile.
    for &(at, tile) in tiles {
        draw_flat_prop(&mut layers, map, at, tile);
    }
    // The ground of the nearer tiles covers what hangs behind it.
    let mut meshes = vec![(layers.hangs, LAYER_GROUND - 1.0)];
    for (floor, (ground, over)) in layers.floors.into_iter().enumerate() {
        let layer = LAYER_GROUND + floor as f32 * 0.2;
        meshes.extend([(ground, layer), (over, layer + 0.1)]);
    }
    meshes
}

/// The part of a tile that can cover who walks behind it.
fn draw_rim(map: &Map, at: IVec2, tile: Tile) -> Quads {
    let mut layers = Layers::default();
    draw_tile(&mut layers, map, at, tile);
    draw_flat_prop(&mut layers, map, at, tile);
    let mut quads = Quads::default();
    for (ground, over) in layers.floors.into_iter().skip(1) {
        quads.append(ground);
        quads.append(over);
    }
    quads
}

/// The shadow of what stands on a tile, and the plants that lie on it.
fn draw_flat_prop(layers: &mut Layers, map: &Map, at: IVec2, tile: Tile) {
    let Some(prop) = tile.prop() else {
        return;
    };
    let place = prop_spot(at, prop);
    let (_, over) = &mut layers.floors[usize::from(tile.height() / FLOOR)];
    if let Some(shadow) = shadow(prop) {
        over.push(shadow, snapped(map, place), 1.0);
    }
    // Nothing grows across an edge.
    if lies_flat(prop) && map.is_whole(place, 0.3) {
        let frame = &frames::PROPS[prop as usize][tile.variant()];
        let light = light(at, tile.height().into());
        over.push(frame, snapped(map, place), light);
    }
}

/// Creates the scenery that characters can walk behind.
fn spawn_props(
    commands: &mut Commands,
    map: &Map,
    atlas: &Atlas,
    chunk: IVec2,
    tiles: &[(IVec2, Tile)],
) {
    for &(at, tile) in tiles {
        let (frame, spot, is_tall) = match tile.prop() {
            _ if tile.is_wall() => (ruin(map, at, tile), tile_center(at), true),
            Some(prop) if !lies_flat(prop) => {
                let frame = &frames::PROPS[prop as usize][tile.variant()];
                (frame, prop_spot(at, prop), prop.is_tall())
            }
            _ => continue,
        };
        let (mut sprite, anchor) = atlas.sprite(Sheet::Environment, frame);
        let light = light(at, tile.height().into());
        sprite.color = Color::srgb(light, light, light);
        let place = standing(map, spot);
        let mut entity = commands.spawn((
            InChunk(chunk),
            sprite,
            anchor,
            place,
            DespawnOnExit(AppState::Playing),
        ));
        if is_tall {
            entity.insert(Cover {
                bounds: frame.bounds(place.translation.truncate()),
            });
        }
    }
}

/// Piece of a ruined wall that joins those on the tiles next to it.
fn ruin(map: &Map, at: IVec2, tile: Tile) -> &'static Frame {
    let joins = [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y]
        .into_iter()
        .enumerate()
        .filter(|(_, side)| map.tile(at + side).is_some_and(Tile::is_wall))
        .map(|(bit, _)| 1 << bit)
        .sum::<usize>();
    &frames::RUINS[joins][tile.variant()]
}

/// Slightly off the middle of the tile, so that rows are not visible.
fn prop_spot(at: IVec2, prop: Prop) -> Vec2 {
    let reach = if prop.blocks() { 0.24 } else { 0.7 };
    let shift = Vec2::new(
        cell(MAP_SEED ^ 11, at.x, at.y) - 0.5,
        cell(MAP_SEED ^ 12, at.x, at.y) - 0.5,
    );
    tile_center(at) + shift * reach
}

/// Whether characters always walk over it, never behind it.
fn lies_flat(prop: Prop) -> bool {
    matches!(
        prop,
        Prop::Flowers | Prop::Grass | Prop::Mushrooms | Prop::Pebbles | Prop::Bones
    )
}

fn shadow(prop: Prop) -> Option<&'static Frame> {
    match prop {
        Prop::Oak | Prop::Birch | Prop::Pine => Some(&frames::SHADOW_LARGE[0][0]),
        Prop::DeadTree | Prop::Boulder | Prop::Crystal | Prop::Pillar => {
            Some(&frames::SHADOW_MEDIUM[0][0])
        }
        Prop::Stump | Prop::Bush | Prop::Fern => Some(&frames::SHADOW_SMALL[0][0]),
        _ => None,
    }
}
