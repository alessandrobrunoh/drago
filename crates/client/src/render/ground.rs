//! Ground and scenery around the player, created and removed one chunk at a time.

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    platform::collections::HashSet,
    prelude::*,
    sprite_render::AlphaMode2d,
};

use super::{
    Closeness, DrawSet, Drawn,
    atlas::{Atlas, Frame, Sheet},
    frames, snapped,
};
use crate::{
    actors::Position,
    config::{ACTIVE_CHUNK_RADIUS, CHUNK_SIZE, MAP_SEED},
    online::LocalPlayer,
    state::AppState,
    world::{
        chunks::chunks_around,
        grid::{Ground, Map, Prop, Tile, chunk_of, tile_center},
        iso::{LAYER_GROUND, TILE_WIDTH, depth, to_screen},
        random::{cell, layered_noise},
    },
};

/// Opacity of the scenery that hides the player.
const SEE_THROUGH: f32 = 0.38;
/// Seconds to become transparent or solid again.
const FADE_TIME: f32 = 0.2;

/// Everything drawn for one chunk.
#[derive(Component)]
struct InChunk(IVec2);

/// Scenery that can hide the player.
#[derive(Component)]
struct Tall {
    bounds: Rect,
}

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
        app.init_resource::<GroundMaterial>().add_systems(
            Update,
            (
                update_chunks.in_set(DrawSet::Dress),
                reveal_player.in_set(DrawSet::Effects),
            ),
        );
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
        let ground = draw_chunk(&mut commands, &map, &atlas, chunk, &tiles);
        // The ground of the nearer tiles covers what hangs behind it.
        let layers = [
            (ground, LAYER_GROUND),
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
    }
}

/// The void is not a tile to draw.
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
        for (side, offset) in [IVec2::Y, IVec2::X].into_iter().enumerate() {
            if map.tile(at + offset).is_some_and(Tile::is_void) {
                let frame = &frames::CLIFFS[side][tile.variant()];
                quads.push(frame, tile_corner(at), light(at));
            }
        }
    }
    quads
}

/// Fills the ground mesh and creates the scenery that stands on it.
fn draw_chunk(
    commands: &mut Commands,
    map: &Map,
    atlas: &Atlas,
    chunk: IVec2,
    tiles: &[(IVec2, Tile)],
) -> Quads {
    let mut quads = Quads::default();
    for &(at, tile) in tiles {
        let corner = tile_corner(at);
        let light = light(at);
        let own = material(tile);
        quads.push(&frames::TILES[own][tile.variant()], corner, light);
        let sides = [IVec2::NEG_X, IVec2::X, IVec2::NEG_Y, IVec2::Y];
        for (side, offset) in sides.into_iter().enumerate() {
            let Some(next) = map.tile(at + offset) else {
                continue;
            };
            if !next.is_void() && spreads_over(next, tile) {
                quads.push(&frames::EDGES[material(next)][side], corner, light);
            }
        }
    }
    // Shadows and plants go over the ground of every nearby tile.
    for &(at, tile) in tiles {
        let Some(prop) = tile.prop() else { continue };
        let spot = prop_spot(at, prop);
        if let Some(shadow) = shadow(prop) {
            quads.push(shadow, snapped(spot), 1.0);
        }
        let frame = &frames::PROPS[prop as usize][tile.variant()];
        if lies_flat(prop) {
            quads.push(frame, snapped(spot), light(at));
        } else {
            spawn_prop(commands, atlas, chunk, prop, frame, spot, light(at));
        }
    }
    quads
}

fn spawn_prop(
    commands: &mut Commands,
    atlas: &Atlas,
    chunk: IVec2,
    prop: Prop,
    frame: &Frame,
    spot: Vec2,
    light: f32,
) {
    let (mut sprite, anchor) = atlas.sprite(Sheet::Environment, frame);
    sprite.color = Color::srgb(light, light, light);
    let at = snapped(spot);
    let mut entity = commands.spawn((
        InChunk(chunk),
        sprite,
        anchor,
        Transform::from_translation(at.extend(depth(spot))),
        DespawnOnExit(AppState::Playing),
    ));
    if prop.is_tall() {
        entity.insert(Tall {
            bounds: frame.bounds(at),
        });
    }
}

/// Top left corner of the picture of a tile.
fn tile_corner(at: IVec2) -> Vec2 {
    to_screen(at.as_vec2()) - Vec2::new(TILE_WIDTH / 2.0, 0.0)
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

/// Wide, soft patches of lighter and darker ground.
fn light(at: IVec2) -> f32 {
    let noise = layered_noise(MAP_SEED ^ 77, at.x as f32 / 9.0, at.y as f32 / 9.0);
    0.86 + 0.2 * noise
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

/// Trees and rocks in front of the player become transparent.
fn reveal_player(
    time: Res<Time>,
    player: Single<&Drawn, With<LocalPlayer>>,
    mut scenery: Query<(&Tall, &Transform, &mut Sprite)>,
) {
    let feet = snapped(player.0);
    let body = Rect::from_corners(feet + Vec2::new(-7.0, 3.0), feet + Vec2::new(7.0, 30.0));
    let step = time.delta_secs() / FADE_TIME;
    for (tall, transform, mut sprite) in &mut scenery {
        let hides = transform.translation.z > depth(player.0)
            && !tall.bounds.inflate(-4.5).intersect(body).is_empty();
        let alpha = sprite.color.alpha();
        let target = if hides { SEE_THROUGH } else { 1.0 };
        if alpha != target {
            let next = alpha + (target - alpha).clamp(-step, step);
            sprite.color.set_alpha(next);
        }
    }
}
