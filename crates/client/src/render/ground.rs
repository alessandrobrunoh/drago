//! Ground and scenery around the player, created and removed one chunk at a time.

use bevy::{
    platform::collections::HashSet, prelude::*, sprite::Anchor, sprite_render::AlphaMode2d,
};
use drago_rules::gathering::Deposit;

use super::{
    Closeness, DrawSet,
    atlas::{Atlas, Frame, Sheet},
    city,
    cover::{Cover, Rim},
    dungeons, frames, snapped, standing,
    tiles::{Layers, Quads, draw_tile, light},
};
use crate::{
    actors::Position,
    config::{ACTIVE_CHUNK_RADIUS, CHUNK_SIZE, MAP_SEED},
    items::catalog::Source,
    online::LocalPlayer,
    siege::{Plot, SlotKind},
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
pub(super) struct InChunk(pub(super) IVec2);

/// One of the meshes of a chunk, by its place in [`Scenery::draw_ground`].
#[derive(Component)]
struct Layer(usize);

/// What is drawn for one tile alone.
#[derive(Component)]
struct OnTile(IVec2);

/// Trees and rocks drawn without anything left to gather.
#[derive(Resource, Default)]
struct Exhausted(HashSet<IVec2>);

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
            .init_resource::<Exhausted>()
            .add_systems(
                Update,
                (redraw_walls, redraw_deposits, update_chunks)
                    .chain()
                    .in_set(DrawSet::Dress),
            );
    }
}

fn update_chunks(
    mut commands: Commands,
    map: Res<Map>,
    atlas: Res<Atlas>,
    exhausted: Res<Exhausted>,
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
    let scenery = Scenery {
        map: &map,
        exhausted: &exhausted.0,
    };
    for &chunk in wanted.difference(&present) {
        let tiles = tiles_of(&map, chunk);
        spawn_props(&mut commands, &scenery, &atlas, chunk, &tiles);
        city::furnish(&mut commands, &map, &atlas, chunk, &tiles);
        // Stairs and faces reach a little into the nearer chunks, which cover
        // them. All the chunks together stay within one layer.
        let nearer = chunk.element_sum() as f32 * 0.0005;
        for (index, (quads, layer)) in scenery.draw_ground(&tiles).into_iter().enumerate() {
            if quads.is_empty() {
                continue;
            }
            commands.spawn((
                InChunk(chunk),
                Layer(index),
                Mesh2d(meshes.add(quads.into_mesh())),
                MeshMaterial2d(material.0.clone()),
                Transform::from_xyz(0.0, 0.0, layer + nearer),
                DespawnOnExit(AppState::Playing),
            ));
        }
        for &(at, tile) in tiles.iter().filter(|(at, _)| map.is_rim(*at)) {
            let quads = scenery.draw_rim(at, tile);
            // Each one becomes transparent on its own.
            let Some(own) = materials.get(&material.0).filter(|_| !quads.is_empty()) else {
                continue;
            };
            let own = own.clone();
            commands.spawn((
                InChunk(chunk),
                OnTile(at),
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

/// Draws the walls that rise and removes those that fall on the plot of the
/// territory, the only place where the map changes. The map is what is followed:
/// what is remembered here is only what was last drawn.
fn redraw_walls(
    mut commands: Commands,
    map: Res<Map>,
    atlas: Res<Atlas>,
    exhausted: Res<Exhausted>,
    grounds: Query<&InChunk, With<Layer>>,
    pictures: Query<(Entity, &OnTile), With<Sprite>>,
    mut walls: Local<HashSet<IVec2>>,
) {
    let Some(plot) = map.plot else {
        return;
    };
    let now: HashSet<IVec2> = (0..Plot::slots().len())
        .flat_map(|slot| plot.tiles(slot))
        .filter(|at| map.tile(*at).is_some_and(Tile::is_wall))
        .collect();
    if now == *walls {
        return;
    }
    // A wall also changes how those next to it join.
    let changed: HashSet<IVec2> = now
        .symmetric_difference(&walls)
        .flat_map(|&at| {
            [IVec2::ZERO, IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y].map(|side| at + side)
        })
        .collect();
    *walls = now;
    for (entity, _) in pictures.iter().filter(|(_, on)| changed.contains(&on.0)) {
        commands.entity(entity).despawn();
    }
    // The chunks that are not drawn will be drawn from the map as it is.
    let drawn: HashSet<IVec2> = grounds.iter().map(|chunk| chunk.0).collect();
    let scenery = Scenery {
        map: &map,
        exhausted: &exhausted.0,
    };
    for at in changed {
        let chunk = chunk_of(tile_center(at));
        if drawn.contains(&chunk)
            && let Some(tile) = map.tile(at)
        {
            spawn_props(&mut commands, &scenery, &atlas, chunk, &[(at, tile)]);
        }
    }
}

/// Draws again the trees and the rocks whose last piece was taken, and those that
/// are full again. Their shadows belong to the ground of the whole chunk. Every
/// entity stays, or what is transparent nearby would blink.
fn redraw_deposits(
    mut commands: Commands,
    map: Res<Map>,
    atlas: Res<Atlas>,
    deposits: Query<&Deposit>,
    mut exhausted: ResMut<Exhausted>,
    mut meshes: ResMut<Assets<Mesh>>,
    props: Query<(Entity, &OnTile), With<Sprite>>,
    grounds: Query<(&InChunk, &Layer, &Mesh2d)>,
    rims: Query<(&OnTile, &Mesh2d), With<Rim>>,
) {
    let now: HashSet<IVec2> = deposits
        .iter()
        .filter(|deposit| deposit.left == 0)
        .map(|deposit| deposit.at)
        .collect();
    if now == exhausted.0 {
        return;
    }
    let changed: HashSet<IVec2> = now.symmetric_difference(&exhausted.0).copied().collect();
    exhausted.0 = now;
    let scenery = Scenery {
        map: &map,
        exhausted: &exhausted.0,
    };
    for (entity, on) in props.iter().filter(|(_, on)| changed.contains(&on.0)) {
        let picture = map
            .tile(on.0)
            .and_then(|tile| scenery.picture(&atlas, on.0, tile));
        let Some((picture, cover)) = picture else {
            continue;
        };
        let mut entity = commands.entity(entity);
        entity.insert(picture);
        match cover {
            Some(cover) => entity.insert(cover),
            None => entity.remove::<Cover>(),
        };
    }
    for (on, mesh) in rims.iter().filter(|(on, _)| changed.contains(&on.0)) {
        if let Some(tile) = map.tile(on.0) {
            let quads = scenery.draw_rim(on.0, tile);
            let _ = meshes.insert(&mesh.0, quads.into_mesh());
        }
    }
    let chunks: HashSet<IVec2> = changed
        .iter()
        .map(|at| chunk_of(tile_center(*at)))
        .collect();
    for chunk in chunks {
        let drawn: Vec<_> = grounds
            .iter()
            .filter(|(other, ..)| other.0 == chunk)
            .collect();
        if drawn.is_empty() {
            continue;
        }
        let layers = scenery.draw_ground(&tiles_of(&map, chunk));
        for (index, (quads, _)) in layers.into_iter().enumerate() {
            let layer = drawn.iter().find(|(_, layer, _)| layer.0 == index);
            if let Some((.., mesh)) = layer {
                let _ = meshes.insert(&mesh.0, quads.into_mesh());
            }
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

/// How something on a tile is drawn.
struct Look {
    frame: &'static Frame,
    shadow: Option<&'static Frame>,
    /// Whether it can hide a character standing behind it.
    is_tall: bool,
}

/// The map as it is now, with what was gathered to the last piece.
struct Scenery<'a> {
    map: &'a Map,
    exhausted: &'a HashSet<IVec2>,
}

impl Scenery<'_> {
    /// Trees and rocks show what they give. Those that give nothing, as around
    /// the arena, look as if they were of the first tier.
    fn look(&self, at: IVec2, tile: Tile, prop: Prop) -> Look {
        /// Row of [`frames::RAW`] with what is left of a rock.
        const RUBBLE: usize = 7;
        let usual = |prop: Prop| Look {
            frame: dungeons::furniture(at, prop, tile.variant())
                .unwrap_or(&frames::PROPS[prop as usize][tile.variant()]),
            shadow: shadow(prop),
            is_tall: prop.is_tall(),
        };
        let raw = |row: usize| Look {
            frame: &frames::RAW[row][tile.variant()],
            ..usual(prop)
        };
        if self.map.is_giant(at) {
            return Look {
                frame: &frames::GIANTS[prop as usize][tile.variant()],
                shadow: Some(&frames::SHADOW_DRAGON[0][0]),
                is_tall: true,
            };
        }
        let Some(vein) = self.map.vein(at) else {
            return usual(prop);
        };
        let is_exhausted = self.exhausted.contains(&at);
        let tier = usize::from(vein.tier);
        match vein.source {
            Source::Wood if is_exhausted => usual(Prop::Stump),
            Source::Stone | Source::Ore if is_exhausted => Look {
                shadow: Some(&frames::SHADOW_SMALL[0][0]),
                is_tall: false,
                ..raw(RUBBLE)
            },
            Source::Wood if tier > 1 && prop == Prop::Oak => raw(0),
            Source::Wood if tier > 1 && prop == Prop::Birch => raw(1),
            Source::Stone if tier > 1 => raw(tier),
            Source::Ore => raw(3 + tier),
            Source::Wood | Source::Stone => usual(prop),
        }
    }

    /// Meshes of a chunk, each one with its layer.
    fn draw_ground(&self, tiles: &[(IVec2, Tile)]) -> Vec<(Quads, f32)> {
        let mut layers = Layers::default();
        for &(at, tile) in tiles {
            draw_tile(&mut layers, self.map, at, tile);
        }
        // Shadows and plants go over the ground of every nearby tile.
        for &(at, tile) in tiles {
            self.draw_flat_prop(&mut layers, at, tile);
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
    fn draw_rim(&self, at: IVec2, tile: Tile) -> Quads {
        let mut layers = Layers::default();
        draw_tile(&mut layers, self.map, at, tile);
        self.draw_flat_prop(&mut layers, at, tile);
        let mut quads = Quads::default();
        for (ground, over) in layers.floors.into_iter().skip(1) {
            quads.append(ground);
            quads.append(over);
        }
        quads
    }

    /// The shadow of what stands on a tile, and the plants that lie on it.
    fn draw_flat_prop(&self, layers: &mut Layers, at: IVec2, tile: Tile) {
        let Some(prop) = tile.prop() else {
            return;
        };
        let map = self.map;
        let look = self.look(at, tile, prop);
        let place = prop_spot(at, prop);
        let (_, over) = &mut layers.floors[usize::from(tile.height() / FLOOR)];
        if let Some(shadow) = look.shadow {
            over.push(shadow, snapped(map, place), 1.0);
        }
        // Nothing grows across an edge.
        if lies_flat(prop) && map.is_whole(place, 0.3) {
            let light = light(at, tile.height().into());
            over.push(look.frame, snapped(map, place), light);
        }
    }

    /// What characters can walk behind on a tile, if there is something.
    fn picture(
        &self,
        atlas: &Atlas,
        at: IVec2,
        tile: Tile,
    ) -> Option<((Sprite, Anchor, Transform), Option<Cover>)> {
        let (look, spot) = match tile.prop() {
            _ if tile.is_wall() => {
                // A gate of the territory is of wood, unlike the walls.
                let is_gate = self
                    .map
                    .plot
                    .and_then(|plot| plot.slot_at(at))
                    .is_some_and(|slot| Plot::slots()[slot].kind == SlotKind::Gate);
                let look = Look {
                    frame: if is_gate {
                        &frames::PALISADE[0][tile.variant()]
                    } else {
                        ruin(self.map, at, tile)
                    },
                    shadow: None,
                    is_tall: true,
                };
                (look, tile_center(at))
            }
            Some(prop) if !lies_flat(prop) => (self.look(at, tile, prop), prop_spot(at, prop)),
            _ => return None,
        };
        let (mut sprite, anchor) = atlas.sprite(Sheet::Environment, look.frame);
        let light = light(at, tile.height().into());
        sprite.color = Color::srgb(light, light, light);
        let place = standing(self.map, spot);
        let cover = look.is_tall.then(|| Cover {
            bounds: look.frame.bounds(place.translation.truncate()),
        });
        Some(((sprite, anchor, place), cover))
    }
}

/// Creates the scenery that characters can walk behind.
fn spawn_props(
    commands: &mut Commands,
    scenery: &Scenery,
    atlas: &Atlas,
    chunk: IVec2,
    tiles: &[(IVec2, Tile)],
) {
    for &(at, tile) in tiles {
        let Some((picture, cover)) = scenery.picture(atlas, at, tile) else {
            continue;
        };
        let mut entity = commands.spawn((
            InChunk(chunk),
            OnTile(at),
            picture,
            DespawnOnExit(AppState::Playing),
        ));
        if let Some(cover) = cover {
            entity.insert(cover);
        }
    }
}

/// Piece of a wall that joins those on the tiles next to it.
fn ruin(map: &Map, at: IVec2, tile: Tile) -> &'static Frame {
    let joins = [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y]
        .into_iter()
        .enumerate()
        .filter(|(_, side)| map.tile(at + side).is_some_and(Tile::is_wall))
        .map(|(bit, _)| 1 << bit)
        .sum::<usize>();
    dungeons::wall(at, joins, tile.variant()).unwrap_or(&frames::RUINS[joins][tile.variant()])
}

/// Slightly off the middle of the tile, so that rows are not visible.
pub(super) fn prop_spot(at: IVec2, prop: Prop) -> Vec2 {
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
