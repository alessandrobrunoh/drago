//! Clicks, dust, and what floats in the air of each zone.

use bevy::prelude::*;

use super::{stage::Stage, swarm::Mote};
use crate::{
    actors::Position,
    combat::definition::Look,
    input::Clicked,
    items::chest::Chest,
    mounts::{Parked, Riding},
    online::LocalPlayer,
    render::{
        Drawn, Shake,
        scene::effects::{Dab, strokes::Stroke},
        sprites::{Footstep, flies, is_big},
    },
    world::grid::{Map, Zone},
};

/// Where we have told our character to go: a ring that closes on the point.
pub(super) fn mark_clicks(mut stage: Stage, mut clicks: MessageReader<Clicked>) {
    for click in clicks.read() {
        stage.act(click.0, 0.35, |brush, at, part| {
            let ring = Dab::new(Stroke::Ring, Look::Leaf)
                .age((1.0 - part) * 0.75)
                .alpha(((1.0 - part) * 3.0).min(1.0));
            brush.lay(ring, at, 0.55, 0.0);
        });
    }
}

/// One puff of dust that stays low.
fn puff(stage: &mut Stage, ground: Vec2, half: f32, life: f32) {
    let at = stage.stand(ground) + Vec3::Y * half * 0.4;
    let mut puff = Mote::new(Stroke::Smoke, Look::Stone, at, life);
    puff.velocity = Vec3::Y * stage.between(0.2, 0.5);
    puff.size = [half * 0.5, half * 1.2];
    puff.spin = stage.between(-0.8, 0.8);
    puff.dab = puff.dab.seed(stage.between(0.0, 1.0)).alpha(0.6).power(1.3);
    stage.add_mote(puff);
}

pub(super) fn raise_dust(
    mut stage: Stage,
    mut footsteps: MessageReader<Footstep>,
    mut shake: ResMut<Shake>,
) {
    for step in footsteps.read().filter(|step| !flies(step.kind)) {
        if is_big(step.kind) {
            shake.add(0.22);
            stage.dust(Look::Stone, step.at, 0.9, 7);
        } else {
            puff(&mut stage, step.at, 0.2, 0.4);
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
        stage.dust(Look::Stone, at, 1.1, 8);
        for _ in 0..2 {
            let place = at + stage.direction() * 0.5;
            puff(&mut stage, place, 0.55, 0.55);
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
    *wait = 0.4;
    let ground = player.0 + Vec2::new(stage.between(-11.0, 11.0), stage.between(-11.0, 11.0));
    let drift = Vec3::new(
        stage.between(-0.25, 0.25),
        stage.between(-0.05, 0.3),
        stage.between(-0.25, 0.25),
    );
    let zone = map
        .tile_at(player.0)
        .map_or(Zone::Meadow, |tile| tile.zone());
    let (look, speed) = match zone {
        Zone::Meadow | Zone::Forest => (Look::Light, drift),
        Zone::Rocks => (Look::Frost, drift * 0.6),
        Zone::Ash => (Look::Fire, drift + Vec3::Y * 0.8),
    };
    let at = stage.stand(ground) + Vec3::Y * stage.between(0.4, 2.2);
    let life = stage.between(1.4, 2.8);
    let mut mote = Mote::new(Stroke::Star, look, at, life);
    mote.velocity = speed;
    mote.size = [0.11, 0.05];
    stage.add_mote(mote);
    if chest.is_unlocked {
        stage.rise(Look::Light, map.arena.chest, 1);
    }
}
