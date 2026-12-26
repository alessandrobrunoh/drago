//! Clicks, dust, and what floats in the air of each zone.

use bevy::prelude::*;

use super::{Particle, stage::Stage};
use crate::{
    actors::Position,
    combat::definition::Look,
    input::Clicked,
    items::chest::Chest,
    mounts::{Parked, Riding},
    online::LocalPlayer,
    render::{
        Drawn, Shake, frames, snapped,
        sprites::{Footstep, flies, is_big},
    },
    world::{
        grid::{Map, Zone},
        iso::LAYER_GROUND_SIGNAL,
    },
};

pub(super) fn mark_clicks(mut stage: Stage, mut clicks: MessageReader<Clicked>) {
    for click in clicks.read() {
        let layer = LAYER_GROUND_SIGNAL + 1.0;
        let place = snapped(&stage.map, click.0);
        stage.play(&frames::CLICK[0], place, layer, 0.3, 0.0);
    }
}

pub(super) fn raise_dust(
    mut stage: Stage,
    mut footsteps: MessageReader<Footstep>,
    mut shake: ResMut<Shake>,
) {
    for step in footsteps.read().filter(|step| !flies(step.kind)) {
        let layer = stage.map.depth(step.at) - 0.02;
        let place = stage.map.to_screen(step.at);
        if is_big(step.kind) {
            shake.add(0.22);
            for side in [-20.0, 0.0, 20.0] {
                let place = place + Vec2::new(side, stage.between(-4.0, 4.0));
                stage.play(&frames::DUST[0], place, layer, 0.45, 0.0);
            }
        } else {
            let place = place + Vec2::new(stage.between(-2.0, 2.0), 0.0);
            stage.play(&frames::DUST[0], place, layer, 0.32, 0.0);
        }
    }
}

/// A cloud of dust where an animal comes from nowhere, or goes back there.
pub(super) fn animals_come_and_go(
    mut stage: Stage,
    riders: Query<(&Drawn, Ref<Riding>)>,
    people: Query<&Drawn>,
    mut left: RemovedComponents<Riding>,
    animals: Query<(Entity, &Position), With<Parked>>,
    mut waiting: Local<Vec<(Entity, Vec2)>>,
) {
    let mut clouds: Vec<Vec2> = riders
        .iter()
        .filter(|(_, riding)| riding.is_added())
        .map(|(drawn, _)| drawn.0)
        .collect();
    let gone = waiting
        .iter()
        .filter(|(animal, _)| !animals.contains(*animal));
    clouds.extend(gone.map(|(_, at)| *at));
    waiting.clear();
    waiting.extend(animals.iter().map(|(animal, at)| (animal, at.0)));
    for drawn in left.read().filter_map(|entity| people.get(entity).ok()) {
        // Who just got off sees the animal stay where it is.
        if waiting.iter().all(|(_, at)| at.distance(drawn.0) > 1.0) {
            clouds.push(drawn.0);
        }
    }
    for at in clouds {
        let layer = stage.map.depth(at) + 0.02;
        let place = stage.map.to_screen(at);
        for side in [-14.0, -5.0, 5.0, 14.0] {
            let place = place + Vec2::new(side, stage.between(-3.0, 9.0));
            stage.play(&frames::DUST[0], place, layer, 0.45, 0.0);
        }
    }
}

/// A few particles in the air, different in each zone, and over the open chest.
pub(super) fn ambient(
    time: Res<Time>,
    map: Res<Map>,
    chest: Res<Chest>,
    player: Single<&Drawn, With<LocalPlayer>>,
    mut stage: Stage,
    mut wait: Local<f32>,
) {
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    *wait = 0.14;
    let middle = map.to_screen(player.0);
    let place = middle + Vec2::new(stage.between(-255.0, 255.0), stage.between(-145.0, 145.0));
    let drift = Vec2::new(stage.between(-7.0, 7.0), stage.between(-2.0, 8.0));
    let zone = map
        .tile_at(player.0)
        .map_or(Zone::Meadow, |tile| tile.zone());
    let (look, speed) = match zone {
        Zone::Meadow | Zone::Forest => (Look::Light, drift),
        Zone::Rocks => (Look::Frost, drift * 0.6),
        Zone::Ash => (Look::Fire, drift + Vec2::new(5.0, 20.0)),
    };
    let life = stage.between(1.2, 2.4);
    stage.spawn(Particle {
        at: place,
        velocity: speed,
        pull: 0.0,
        age: 0.0,
        life,
        // The last frames are the smallest.
        frames: &frames::SPARKS[super::stage::effect_row(look)][2..],
    });
    if chest.is_unlocked {
        stage.rise(Look::Light, map.to_screen(map.arena.chest), 1);
    }
}
