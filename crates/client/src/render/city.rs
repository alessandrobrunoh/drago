//! Buildings, palisade and people of the city. They come and go with the rest of
//! the scenery: see [`super::ground`].

use bevy::{prelude::*, sprite::Anchor};

use super::{
    DrawSet, Zoom,
    atlas::{Atlas, Frame, Sheet, set_frame},
    cover::Cover,
    frames,
    ground::InChunk,
    names, snapped,
    sprites::height,
    standing,
};
use crate::{
    actors::ActorKind,
    items::catalog::NpcId,
    state::AppState,
    ui::{GOLD, TEXT},
    world::{
        grid::{Map, Tile, chunk_of, tile_center},
        iso::LAYER_SHADOW,
    },
};

/// Seconds for each frame of a breath.
const BREATH_FRAME: f32 = 0.24;

/// Somebody who stands in the city, waiting for customers.
#[derive(Component)]
struct Crafter(NpcId);

/// Name or trade over the head of a crafter.
#[derive(Component)]
struct Sign;

pub struct CityPlugin;

impl Plugin for CityPlugin {
    fn build(&self, app: &mut App) {
        // The ground has already created them when this set begins.
        app.add_systems(Update, (breathe, write_signs).in_set(DrawSet::Place));
    }
}

/// Creates what the city has in a chunk.
pub(super) fn furnish(
    commands: &mut Commands,
    map: &Map,
    atlas: &Atlas,
    chunk: IVec2,
    tiles: &[(IVec2, Tile)],
) {
    let Some(city) = map.city else {
        return;
    };
    let is_here = |spot: Vec2| chunk_of(spot) == chunk;
    let mut build = |frame: &Frame, spot: Vec2| {
        let bounds = frame.bounds(snapped(map, spot));
        commands.spawn((
            InChunk(chunk),
            atlas.sprite(Sheet::Environment, frame),
            standing(map, spot),
            Cover { bounds },
            DespawnOnExit(AppState::Playing),
        ));
    };
    for &(at, tile) in tiles.iter().filter(|(at, _)| city.has_palisade(*at)) {
        build(&frames::PALISADE[0][tile.variant()], tile_center(at));
    }
    for building in city.buildings().filter(|it| is_here(it.center)) {
        build(
            &frames::BUILDINGS[building.kind as usize][0],
            building.center,
        );
    }
    for (npc, spot) in city.npcs().filter(|(_, spot)| is_here(*spot)) {
        let place = standing(map, spot);
        commands
            .spawn((
                InChunk(chunk),
                Crafter(npc),
                atlas.sprite(Sheet::Characters, &frames::crafter(npc)[0]),
                place,
                DespawnOnExit(AppState::Playing),
            ))
            .with_child((
                atlas.sprite(Sheet::Environment, &frames::SHADOW_SMALL[0][0]),
                Transform::from_xyz(0.0, 0.0, LAYER_SHADOW - place.translation.z),
            ));
    }
}

fn breathe(time: Res<Time>, mut crafters: Query<(&Crafter, &mut Sprite, &mut Anchor)>) {
    for (crafter, mut sprite, mut anchor) in &mut crafters {
        let frames = frames::crafter(crafter.0);
        // Not all together.
        let step = (time.elapsed_secs() / BREATH_FRAME) as usize + crafter.0 as usize * 2;
        let frame = &frames[step % frames.len()];
        set_frame(&mut sprite, &mut anchor, frame, false);
    }
}

/// Written again when the zoom changes, to stay sharp.
fn write_signs(
    mut commands: Commands,
    atlas: Res<Atlas>,
    zoom: Res<Zoom>,
    crafters: Query<(Entity, Ref<Crafter>)>,
    old: Query<(Entity, &ChildOf), With<Sign>>,
) {
    for (entity, crafter) in &crafters {
        if !crafter.is_added() && !zoom.is_changed() {
            continue;
        }
        for (sign, _) in old.iter().filter(|(_, owner)| owner.parent() == entity) {
            commands.entity(sign).despawn();
        }
        let def = crafter.0.def();
        let top = height(ActorKind::Player, false);
        for (text, color, rise) in [(def.name, GOLD, top + 18.0), (def.trade, TEXT, top + 8.0)] {
            commands
                .entity(entity)
                .with_child((Sign, names::line(&atlas, &zoom, text, color, rise)));
        }
    }
}
