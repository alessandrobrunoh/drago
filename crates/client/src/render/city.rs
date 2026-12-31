//! Buildings, palisade, vault and people of the city. They come and go with the rest of
//! the scenery: see [`super::ground`].

use bevy::prelude::*;

use super::{
    DrawSet, Zoom,
    atlas::{Atlas, Frame, Sheet},
    cover::Cover,
    frames,
    ground::InChunk,
    names,
    scene::{
        people::Townsfolk,
        props::{self, Flat, Statue},
    },
    sprites::height,
    standing,
};
use crate::{
    actors::ActorKind,
    state::AppState,
    ui::{GOLD, TEXT},
    world::grid::{Map, Tile, chunk_of, tile_center},
};

/// What is written over something, from the bottom to the top.
#[derive(Component)]
struct Title {
    lines: Vec<(&'static str, Color)>,
    /// Pixels from the ground to the first line.
    rise: f32,
}

/// A line of a [`Title`].
#[derive(Component)]
struct Sign;

pub struct CityPlugin;

impl Plugin for CityPlugin {
    fn build(&self, app: &mut App) {
        // The ground has already created them when this set begins.
        app.add_systems(Update, write_signs.in_set(DrawSet::Place));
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
    let mut build = |frame: &Frame, spot: Vec2, model: &'static str| {
        let place = standing(map, spot);
        let cover = Cover {
            bounds: frame.bounds(place.translation.truncate()),
            depth: place.translation.z,
        };
        commands.spawn((
            InChunk(chunk),
            atlas.sprite(Sheet::Environment, frame),
            place,
            cover,
            Flat(model),
            DespawnOnExit(AppState::Playing),
        ));
    };
    let mut models = Vec::new();
    for &(at, tile) in tiles.iter().filter(|(at, _)| city.has_palisade(*at)) {
        let pieces = ["palisade-post", "palisade-arm"];
        build(
            &frames::PALISADE[0][tile.variant()],
            tile_center(at),
            pieces[0],
        );
        models.extend(props::wall(map, at, pieces, |next| city.has_palisade(next)));
    }
    for building in city.buildings().filter(|it| is_here(it.center)) {
        let model = ["free-shop", "shop", "house"][building.kind as usize];
        build(
            &frames::BUILDINGS[building.kind as usize][0],
            building.center,
            model,
        );
        // The door looks at the middle of the city, if it can be seen from here.
        let way = city.center - building.center;
        let place = props::facing(map, building.center, way.x > way.y);
        models.push((Statue(model), place));
    }
    for (npc, spot) in city.npcs().filter(|(_, spot)| is_here(*spot)) {
        let def = npc.def();
        commands.spawn((
            InChunk(chunk),
            Townsfolk { npc, spot },
            Title {
                lines: vec![(def.trade, TEXT), (def.name, GOLD)],
                rise: height(ActorKind::Player, false) + 8.0,
            },
            standing(map, spot),
            Visibility::default(),
            DespawnOnExit(AppState::Playing),
        ));
    }
    for spot in city.vaults().filter(|spot| is_here(*spot)) {
        let vault: &Frame = &frames::VAULT[0][0];
        commands.spawn((
            InChunk(chunk),
            Title {
                lines: vec![("Deposito", GOLD)],
                rise: vault.bounds(Vec2::ZERO).max.y + 8.0,
            },
            atlas.sprite(Sheet::Environment, vault),
            standing(map, spot),
            Flat("vault"),
            DespawnOnExit(AppState::Playing),
        ));
        let way = city.center - spot;
        models.push((Statue("vault"), props::facing(map, spot, way.x > way.y)));
    }
    for model in models {
        commands.spawn((InChunk(chunk), model, DespawnOnExit(AppState::Playing)));
    }
}

/// Written again when the zoom changes, to stay sharp.
fn write_signs(
    mut commands: Commands,
    atlas: Res<Atlas>,
    zoom: Res<Zoom>,
    titles: Query<(Entity, Ref<Title>)>,
    old: Query<(Entity, &ChildOf), With<Sign>>,
) {
    for (entity, title) in &titles {
        if !title.is_added() && !zoom.is_changed() {
            continue;
        }
        for (sign, _) in old.iter().filter(|(_, owner)| owner.parent() == entity) {
            commands.entity(sign).despawn();
        }
        for (line, (text, color)) in title.lines.iter().enumerate() {
            let rise = title.rise + line as f32 * 10.0;
            commands
                .entity(entity)
                // The picture under it can be hidden: see `scene/props.rs`.
                .with_child((
                    Sign,
                    Visibility::Visible,
                    names::line(&atlas, &zoom, text, *color, rise),
                ));
        }
    }
}
