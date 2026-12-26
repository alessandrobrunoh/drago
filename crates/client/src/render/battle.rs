//! Towers and bases of the island in the sky, and the clouds around it.

use bevy::{prelude::*, sprite::Anchor};

use super::{
    DrawSet,
    atlas::{Atlas, Frame, Sheet, set_frame},
    cover::Cover,
    dungeons, frames, snapped, standing,
};
use crate::{
    battle::{Battle, Team},
    config::{MAP_SEED, TOWER_RADIUS},
    online::LocalPlayer,
    state::AppState,
    world::{
        grid::Map,
        island::{ISLAND, is_in_the_sky},
        iso::LAYER_GROUND,
        random::cell,
    },
};

/// Behind everything else.
const NIGHT: Color = Color::srgb_u8(24, 20, 37);
const DAY: Color = Color::srgb_u8(112, 164, 206);
const CLOUDS: i32 = 34;
/// Pixels per second.
const WIND: f32 = 4.0;

#[derive(Component)]
struct TowerSprite(usize);

#[derive(Component)]
struct Cloud {
    speed: f32,
}

pub struct BattleRenderPlugin;

impl Plugin for BattleRenderPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), spawn)
            .add_systems(OnExit(AppState::Playing), darken)
            .add_systems(
                Update,
                (paint_sky, paint_towers, move_clouds).in_set(DrawSet::Effects),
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
            Cover { bounds },
            DespawnOnExit(AppState::Playing),
        )
    };
    for (index, spot) in ISLAND.towers.into_iter().enumerate() {
        let tower = building(&frames::TOWER[0][0], spot);
        commands.spawn((TowerSprite(index), tower));
    }
    for team in Team::ALL {
        // The flag is behind the middle, where people appear.
        let spot = team.base() - Vec2::splat(TOWER_RADIUS / 2.0);
        commands.spawn(building(&frames::FLAGS[0][team as usize], spot));
    }
    let middle = snapped(&map, ISLAND.center);
    for index in 0..CLOUDS {
        let random = |salt: u64| cell(MAP_SEED ^ 0x90 ^ salt, index, salt as i32);
        let place = Vec2::new(random(1) - 0.5, random(2) - 0.5) * CLOUD_AREA;
        let frame = &frames::CLOUDS[0][index as usize % frames::CLOUDS[0].len()];
        let (mut sprite, anchor) = atlas.sprite(Sheet::Environment, frame);
        sprite.color = Color::WHITE.with_alpha(0.55 + 0.4 * random(3));
        commands.spawn((
            Cloud {
                speed: WIND * (0.5 + random(4)),
            },
            sprite,
            anchor,
            // Under the ground: they are seen only beyond its edge.
            Transform::from_translation((middle + place).extend(LAYER_GROUND - 3.0)),
            DespawnOnExit(AppState::Playing),
        ));
    }
}

/// Pixels covered by the clouds, around the island.
const CLOUD_AREA: Vec2 = Vec2::new(5200.0, 2800.0);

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

fn move_clouds(
    time: Res<Time>,
    map: Res<Map>,
    player: Single<&super::Drawn, With<LocalPlayer>>,
    mut clouds: Query<(&Cloud, &mut Transform)>,
) {
    if !is_in_the_sky(player.0) {
        return;
    }
    let end = snapped(&map, ISLAND.center).x + CLOUD_AREA.x / 2.0;
    for (cloud, mut transform) in &mut clouds {
        transform.translation.x += cloud.speed * time.delta_secs();
        if transform.translation.x > end {
            transform.translation.x -= CLOUD_AREA.x;
        }
    }
}
