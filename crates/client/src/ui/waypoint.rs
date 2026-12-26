//! A place that the player marks on the large map, to reach it with the small
//! one. Only for who looks: nobody else sees it, and nobody walks there alone.

use bevy::prelude::*;

use super::minimap::Area;
use crate::{actors::Position, online::LocalPlayer, render::DrawSet, state::AppState};

/// Tiles from it at which one has arrived.
const ARRIVED: f32 = 5.0;

#[derive(Resource, Default, Debug)]
pub struct Waypoint(pub Option<Vec2>);

pub(super) struct WaypointPlugin;

impl Plugin for WaypointPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Waypoint>()
            .add_systems(
                Update,
                arrive
                    .after(DrawSet::Input)
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(OnExit(AppState::Playing), forget);
    }
}

fn forget(mut waypoint: ResMut<Waypoint>) {
    waypoint.0 = None;
}

/// It is useless once there, and in another part of the world.
fn arrive(player: Single<&Position, With<LocalPlayer>>, mut waypoint: ResMut<Waypoint>) {
    let Some(at) = waypoint.0 else {
        return;
    };
    if player.0.distance(at) <= ARRIVED || Area::around(player.0) != Area::around(at) {
        waypoint.0 = None;
    }
}
