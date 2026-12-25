//! Ground and scenery around the player, created and removed one chunk at a time.

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    platform::collections::HashSet,
    prelude::*,
    sprite_render::AlphaMode2d,
};

use super::{
    DrawSet,
    atlas::{Atlas, Frame, Sheet},
    cover::{Cover, Rim},
    frames, snapped, standing,
};
use crate::{
    actors::Position,
    config::{CHUNK_SIZE, MAP_SEED},
    online::LocalPlayer,
    state::AppState,
    world::{
        chunks::chunks_around,
        grid::{Ground, Map, Prop, Tile, chunk_of, tile_center},
        heights::FLOOR,
        iso::{LAYER_GROUND, STEP_HEIGHT, TILE_HEIGHT, TILE_WIDTH, to_screen},
        random::{cell, layered_noise},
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

/// Collects rectangles of the same image into one mesh.
#[derive(Default)]
struct Quads {
    positions: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Quads {
    fn push(&mut self, frame: &Frame, at: Vec2, light: f32) {
        let (width, height) = frames::SHEET_SIZES[Sheet::Environment as usize];
        let sheet = Vec2::new(width.into(), height.into());
        let area = frame.bounds(at);
        let part = frame.rect();
        let (from, to) = (part.min / sheet, part.max / sheet);
        let first = self.positions.len() as u32;
        self.positions.extend([
            [area.min.x, area.max.y, 0.0],
            [area.max.x, area.max.y, 0.0],
            [area.max.x, area.min.y, 0.0],
            [area.min.x, area.min.y, 0.0],
        ]);
        self.uvs.extend([
            [from.x, from.y],
            [to.x, from.y],
            [to.x, to.y],
            [from.x, to.y],
        ]);
        self.colors.extend([[light, light, light, 1.0]; 4]);
        self.indices
            .extend([0, 3, 2, 0, 2, 1].map(|corner| first + corner));
    }

    fn into_mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U32(self.indices))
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
    mut last: Local<Option<IVec2>>,
) {
    let center = chunk_of(player.0);
    if *last == Some(center) && !drawn.is_empty() {
        return;
    }
    *last = Some(center);
    let wanted: HashSet<IVec2> = chunks_around(center).collect();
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
        // High ground reaches over the chunks behind its own.
        let nearer = 0.01 * chunk.element_sum() as f32;
        let layers = [
            (draw_ground(&map, &tiles), LAYER_GROUND + nearer),
            // The ground of the nearer tiles covers what hangs behind it.
            (draw_cliffs(&map, &tiles), LAYER_GROUND - 1.0),
        ];
        for (quads, layer) in layers {
            if quads.positions.is_empty() {
                continue;
            }
            commands.spawn((
                InChunk(chunk),
                Mesh2d(meshes.add(quads.into_mesh())),
                MeshMaterial2d(material.0.clone()),
                Transform::from_xyz(0.0, 0.0, layer),
                DespawnOnExit(AppState::Playing),
            ));
        }
        for &(at, tile) in tiles.iter().filter(|(at, _)| map.is_rim(*at)) {
            let mut quads = Quads::default();
            draw_tile(&mut quads, &map, at, tile);
            draw_flat_prop(&mut quads, &map, at, tile);
            // Each one becomes transparent on its own.
            let Some(own) = materials.get(&material.0).cloned() else {
                continue;
            };
            let corner = tile_corner(at, tile);
            commands.spawn((
                InChunk(chunk),
                Rim,
                Cover {
                    bounds: Rect::from_corners(
                        corner,
                        corner + Vec2::new(TILE_WIDTH, -TILE_HEIGHT),
                    ),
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

/// From the farthest to the nearest. The void is not a tile to draw.
fn tiles_of(map: &Map, chunk: IVec2) -> Vec<(IVec2, Tile)> {
    let size = CHUNK_SIZE as i32;
    (0..size)
        .flat_map(|y| (0..size).map(move |x| chunk * size + IVec2::new(x, y)))
        .filter_map(|at| Some((at, map.tile(at)?)))
        .filter(|(_, tile)| !tile.is_void())
        .collect()
}

/// Rock under the two sides of the island that face the player.
fn draw_cliffs(map: &Map, tiles: &[(IVec2, Tile)]) -> Quads {
    let mut quads = Quads::default();
    for &(at, tile) in tiles {
        for (side, offset) in FACING.into_iter().enumerate() {
            if map.tile(at + offset).is_some_and(Tile::is_void) {
                let frame = &frames::CLIFFS[side][tile.variant()];
                quads.push(frame, tile_corner(at, tile), light(at, tile));
            }
        }
    }
    quads
}

/// The two sides of a tile that face the player: bottom left and bottom right.
const FACING: [IVec2; 2] = [IVec2::Y, IVec2::X];

fn draw_ground(map: &Map, tiles: &[(IVec2, Tile)]) -> Quads {
    let mut quads = Quads::default();
    for &(at, tile) in tiles {
        draw_tile(&mut quads, map, at, tile);
    }
    // Shadows and plants go over the ground of every nearby tile.
    for &(at, tile) in tiles {
        if let Some(prop) = tile.prop()
            && let Some(shadow) = shadow(prop)
        {
            quads.push(shadow, snapped(map, prop_spot(at, prop)), 1.0);
        }
        draw_flat_prop(&mut quads, map, at, tile);
    }
    quads
}

/// The top of a tile, then the faces that go down from it.
fn draw_tile(quads: &mut Quads, map: &Map, at: IVec2, tile: Tile) {
    let corner = tile_corner(at, tile);
    let light = light(at, tile);
    let next = |offset: IVec2| map.tile(at + offset).filter(|next| !next.is_void());
    if let Some(slope) = tile.stairs() {
        let look = (cell(MAP_SEED ^ 13, at.x, at.y) * 4.0) as usize;
        quads.push(&frames::STAIRS[slope as usize][look], corner, light);
    } else {
        quads.push(
            &frames::TILES[material(tile)][tile.variant()],
            corner,
            light,
        );
        let sides = [IVec2::NEG_X, IVec2::X, IVec2::NEG_Y, IVec2::Y];
        for (side, offset) in sides.into_iter().enumerate() {
            if let Some(next) = next(offset)
                && next.height() == tile.height()
                && next.stairs().is_none()
                && spreads_over(next, tile)
            {
                quads.push(&frames::EDGES[material(next)][side], corner, light);
            }
        }
        for (side, offset) in [IVec2::NEG_Y, IVec2::NEG_X].into_iter().enumerate() {
            let Some(next) = next(offset) else {
                continue;
            };
            if next.height() > tile.height() {
                quads.push(&frames::SHADOW_WALL[side][0], corner, 1.0);
            } else if next.height() < tile.height() && !map.is_joined(at, at + offset) {
                // The wall on that side is hidden: only its edge can be seen.
                quads.push(&frames::RIDGES[side][0], corner, light);
            }
        }
    }
    for (side, offset) in FACING.into_iter().enumerate() {
        let Some(next) = next(offset).filter(|_| !map.is_joined(at, at + offset)) else {
            continue;
        };
        let mut done = 0;
        let drop = tile.height().saturating_sub(next.height());
        while done < drop {
            let top = corner - Vec2::new(0.0, f32::from(done) * STEP_HEIGHT);
            if drop - done >= FLOOR && tile.stairs().is_none() {
                let row = tile.zone() as usize * 2 + side;
                quads.push(&frames::WALLS[row][tile.variant()], top, light);
                done += FLOOR;
            } else {
                quads.push(&frames::LOW_WALLS[side][tile.variant()], top, light);
                done += 1;
            }
        }
    }
}

fn draw_flat_prop(quads: &mut Quads, map: &Map, at: IVec2, tile: Tile) {
    if let Some(prop) = tile.prop().filter(|prop| lies_flat(*prop)) {
        let frame = &frames::PROPS[prop as usize][tile.variant()];
        let spot = snapped(map, prop_spot(at, prop));
        quads.push(frame, spot, light(at, tile));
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
        let Some(prop) = tile.prop().filter(|prop| !lies_flat(*prop)) else {
            continue;
        };
        let frame = &frames::PROPS[prop as usize][tile.variant()];
        let (mut sprite, anchor) = atlas.sprite(Sheet::Environment, frame);
        let light = light(at, tile);
        sprite.color = Color::srgb(light, light, light);
        let place = standing(map, prop_spot(at, prop));
        let mut entity = commands.spawn((
            InChunk(chunk),
            sprite,
            anchor,
            place,
            DespawnOnExit(AppState::Playing),
        ));
        if prop.is_tall() {
            entity.insert(Cover {
                bounds: frame.bounds(place.translation.truncate()),
            });
        }
    }
}

/// Top left corner of the picture of a tile.
fn tile_corner(at: IVec2, tile: Tile) -> Vec2 {
    let lift = f32::from(tile.height()) * STEP_HEIGHT;
    to_screen(at.as_vec2()) + Vec2::new(-TILE_WIDTH / 2.0, lift)
}

/// Row of [`frames::TILES`].
fn material(tile: Tile) -> usize {
    let zone = tile.zone() as usize;
    match tile.ground() {
        Ground::Wild => zone,
        Ground::Path => 4 + zone,
        Ground::Arena => 8,
        Ground::Sky => 9,
    }
}

/// Grass grows over trails and slabs, and each zone over the previous one.
fn spreads_over(next: Tile, tile: Tile) -> bool {
    let rank = |tile: Tile| {
        let zone = tile.zone() as usize;
        match tile.ground() {
            Ground::Sky => 20,
            Ground::Wild => 10 + zone,
            Ground::Arena => 5,
            Ground::Path => zone,
        }
    };
    rank(next) > rank(tile)
}

/// Wide, soft patches of lighter and darker ground. High ground is nearer to
/// the light.
fn light(at: IVec2, tile: Tile) -> f32 {
    let noise = layered_noise(MAP_SEED ^ 77, at.x as f32 / 9.0, at.y as f32 / 9.0);
    0.86 + 0.2 * noise + 0.04 * f32::from(tile.height())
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
