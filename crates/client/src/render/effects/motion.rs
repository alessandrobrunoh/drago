//! Moves and removes what the other files create.

use bevy::{prelude::*, sprite::Anchor};

use super::{
    Animation, Particle, Projectile,
    stage::{Stage, orb},
};
use crate::{
    combat::definition::Look,
    render::{
        Zoom,
        atlas::{Frame, set_frame},
    },
};

fn frame_at(frames: &'static [Frame], part: f32) -> &'static Frame {
    let index = (part * frames.len() as f32) as usize;
    &frames[index.min(frames.len() - 1)]
}

pub(super) fn play_animations(
    mut commands: Commands,
    time: Res<Time>,
    mut animations: Query<(
        Entity,
        &mut Animation,
        &mut Sprite,
        &mut Anchor,
        &mut Visibility,
    )>,
) {
    for (entity, mut animation, mut sprite, mut anchor, mut visibility) in &mut animations {
        animation.age += time.delta_secs();
        if animation.age < 0.0 {
            continue;
        }
        if animation.age >= animation.life {
            commands.entity(entity).despawn();
            continue;
        }
        visibility.set_if_neq(Visibility::Inherited);
        let frame = frame_at(animation.frames, animation.age / animation.life);
        set_frame(&mut sprite, &mut anchor, frame, false);
    }
}

pub(super) fn move_particles(
    mut commands: Commands,
    time: Res<Time>,
    mut particles: Query<(
        Entity,
        &mut Particle,
        &mut Transform,
        &mut Sprite,
        &mut Anchor,
        &mut Visibility,
    )>,
) {
    let seconds = time.delta_secs();
    for (entity, mut particle, mut transform, mut sprite, mut anchor, mut visibility) in
        &mut particles
    {
        particle.age += seconds;
        if particle.age < 0.0 {
            continue;
        }
        if particle.age >= particle.life {
            commands.entity(entity).despawn();
            continue;
        }
        visibility.set_if_neq(Visibility::Inherited);
        let pull = particle.pull;
        particle.velocity.y += pull * seconds;
        let velocity = particle.velocity;
        particle.at += velocity * seconds;
        transform.translation = particle.at.round().extend(transform.translation.z);
        let frame = frame_at(particle.frames, particle.age / particle.life);
        set_frame(&mut sprite, &mut anchor, frame, false);
    }
}

pub(super) fn move_projectiles(
    time: Res<Time>,
    zoom: Res<Zoom>,
    mut stage: Stage,
    mut projectiles: Query<(
        Entity,
        &mut Projectile,
        &mut Transform,
        &mut Sprite,
        &mut Anchor,
    )>,
) {
    for (entity, mut projectile, mut transform, mut sprite, mut anchor) in &mut projectiles {
        let look = projectile.look;
        projectile.age += time.delta_secs();
        let part = (projectile.age / projectile.life).min(1.0);
        let at = projectile.from.lerp(projectile.to, part);
        transform.translation = zoom.fit(at).extend(transform.translation.z);
        if look != Look::Arrow {
            let frames = orb(look);
            let index = (projectile.age * 16.0) as usize % frames.len();
            set_frame(&mut sprite, &mut anchor, &frames[index], false);
        }
        if part >= 1.0 {
            stage.hit(look, projectile.to, 0.0);
            stage.burst(look, projectile.to, 8, 50.0);
            stage.commands.entity(entity).despawn();
        }
    }
}

