//! Towers and bases of the island in the sky, and the colour around it.

use bevy::{prelude::*, sprite::Anchor};

use super::{
    DrawSet,
    atlas::{Atlas, Frame, Sheet, set_frame},
    cover::Cover,
    dungeons, frames,
    scene::{
        paint::Mood,
        props::{self, Flat, Look, Statue},
    },
    standing,
};
use crate::{
    battle::{Battle, Team},
    config::TOWER_RADIUS,
    online::LocalPlayer,
    state::AppState,
    world::{
        grid::Map,
        island::{ISLAND, is_in_the_sky},
    },
};

/// Behind everything else.
const NIGHT: Color = Color::srgb_u8(24, 20, 37);
const DAY: Color = Color::srgb_u8(112, 164, 206);

/// Models of the two teams.
const TOWER: [&str; 2] = ["tower", "tower-red"];
const BANNER: [&str; 2] = ["banner", "banner-red"];

#[derive(Component)]
struct TowerSprite(usize);

#[derive(Component)]
struct TowerModel(usize);

pub struct BattleRenderPlugin;

impl Plugin for BattleRenderPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), spawn)
            .add_systems(OnExit(AppState::Playing), darken)
            .add_systems(
                Update,
                (paint_sky, paint_towers, dress_towers).in_set(DrawSet::Effects),
            );
    }
}

pub fn team_light(team: Team) -> LinearRgba {
    match team {
        Team::Blue => LinearRgba::new(0.06, 0.24, 0.9, 1.0),
        Team::Red => LinearRgba::new(0.8, 0.06, 0.05, 1.0),
    }
}

fn spawn(mut commands: Commands, atlas: Res<Atlas>, map: Res<Map>) {
    let building = |frame: &Frame, spot: Vec2| {
        let place = standing(&map, spot);
        let bounds = frame.bounds(place.translation.truncate());
        (
            atlas.sprite(Sheet::Environment, frame),
            place,
            Cover {
                bounds,
                depth: place.translation.z,
            },
            DespawnOnExit(AppState::Playing),
        )
    };
    for (index, spot) in ISLAND.towers.into_iter().enumerate() {
        let tower = building(&frames::TOWER[0][0], spot);
        commands.spawn((TowerSprite(index), Flat(TOWER[0]), tower));
        commands.spawn((
            TowerModel(index),
            Statue(TOWER[0]),
            Look(Mood {
                pale: 1.0,
                ..default()
            }),
            props::facing(&map, spot, false),
            DespawnOnExit(AppState::Playing),
        ));
    }
    for team in Team::ALL {
        // The flag is behind the middle, where people appear.
        let spot = team.base() - Vec2::splat(TOWER_RADIUS / 2.0);
        let model = BANNER[team as usize];
        let flag = building(&frames::FLAGS[0][team as usize], spot);
        commands.spawn((Flat(model), flag));
        commands.spawn((
            Statue(model),
            props::facing(&map, spot, false),
            DespawnOnExit(AppState::Playing),
        ));
    }
}

fn paint_sky(player: Single<&super::Drawn, With<LocalPlayer>>, mut color: ResMut<ClearColor>) {
    let wanted = if is_in_the_sky(player.0) {
        DAY
    } else {
        dungeons::night(player.0).unwrap_or(NIGHT)
    };
    if color.0 != wanted {
        color.0 = wanted;
    }
}

fn darken(mut color: ResMut<ClearColor>) {
    color.0 = NIGHT;
}

fn paint_towers(battle: Res<Battle>, mut towers: Query<(&TowerSprite, &mut Sprite, &mut Anchor)>) {
    for (tower, mut sprite, mut anchor) in &mut towers {
        let owner = battle.towers[tower.0].owner;
        let frame = &frames::TOWER[0][owner.map_or(0, |team| 1 + team as usize)];
        set_frame(&mut sprite, &mut anchor, frame, false);
    }
}

/// A tower wears the colours of who holds it, and none when nobody does.
fn dress_towers(
    mut commands: Commands,
    battle: Res<Battle>,
    mut towers: Query<(Entity, &TowerModel, &Statue, &mut Look)>,
) {
    for (entity, tower, statue, mut look) in &mut towers {
        let owner = battle.towers[tower.0].owner;
        let pale = if owner.is_none() { 1.0 } else { 0.0 };
        if look.0.pale != pale {
            look.0.pale = pale;
        }
        // Without its colours one is like the other.
        if let Some(team) = owner
            && statue.0 != TOWER[team as usize]
        {
            commands.entity(entity).insert(Statue(TOWER[team as usize]));
        }
    }
}
