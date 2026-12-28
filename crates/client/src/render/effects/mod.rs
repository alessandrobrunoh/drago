//! Animations of the spells, particles, projectiles and floating numbers. They
//! follow what happened and never decide it.

mod ambient;
mod ambush;
mod armorer;
mod dawn;
mod forge;
mod gains;
mod live;
mod motion;
mod numbers;
mod runic;
mod spells;
mod stage;
mod steel;
mod tailor;
#[cfg(test)]
mod tests;
mod weight;
mod wild;

pub use stage::flight_time;

use bevy::prelude::*;

use super::{DrawSet, atlas::Frame};
use crate::{combat::definition::Look, world::random::Rng};
use ambient::{ambient, animals_come_and_go, mark_clicks, raise_dust};
use gains::{move_gains, show_gains};
use motion::{move_particles, move_projectiles, play_animations};
use numbers::{move_numbers, show_numbers};
use spells::show_steps;

/// Seconds a meteor or an arrow takes to come down.
const FALL_TIME: f32 = 0.45;
/// Height from which they fall, in art pixels.
const FALL_HEIGHT: f32 = 175.0;
/// Height at which arrows and orbs fly.
const FLIGHT_HEIGHT: f32 = 15.0;
const FLIGHT_SPEED: f32 = 900.0;
const NUMBER_TIME: f32 = 0.8;
/// Tiles reached by the pictures of the shock waves, one for each frame.
const WAVE_FRAMES: f32 = 4.0;

/// Pictures shown once, one after the other.
#[derive(Component)]
struct Animation {
    frames: &'static [Frame],
    age: f32,
    life: f32,
}

/// A rune sigil that appears at the center of the rune-backed spell's effect.
#[derive(Component)]
struct RuneMark {
    age: f32,
    life: f32,
}

#[derive(Component)]
struct Particle {
    at: Vec2,
    velocity: Vec2,
    /// Change of the vertical speed, negative to fall.
    pull: f32,
    age: f32,
    life: f32,
    frames: &'static [Frame],
}

/// Something that flies between two points and bursts on arrival.
#[derive(Component)]
struct Projectile {
    from: Vec2,
    to: Vec2,
    age: f32,
    life: f32,
    look: Look,
}

#[derive(Component)]
struct FloatingText {
    target: Entity,
    amount: f32,
    tint: Color,
    at: Vec2,
    /// Negative until the blow is seen.
    age: f32,
    drift: f32,
}

struct VisualRng(Rng);

impl Default for VisualRng {
    fn default() -> Self {
        Self(Rng::new(0x51AE))
    }
}

pub struct EffectsPlugin;

impl Plugin for EffectsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<stage::Budget>();
        app.add_systems(
            Update,
            (
                stage::count_effects,
                (
                    show_steps,
                    live::draw_live,
                    spells::show_attacks,
                    spells::show_movements,
                    forge::show_flare_ups,
                    show_numbers,
                    show_gains,
                    mark_clicks,
                    raise_dust,
                    animals_come_and_go,
                    ambient,
                ),
                (
                    play_animations,
                    move_particles,
                    move_projectiles,
                    move_numbers,
                    move_gains,
                    move_rune_marks,
                ),
            )
                .chain()
                .in_set(DrawSet::Effects),
        );
    }
}

fn move_rune_marks(
    mut commands: Commands,
    time: Res<Time>,
    mut marks: Query<(Entity, &mut RuneMark, &mut Sprite, &mut Transform)>,
) {
    for (entity, mut mark, mut sprite, mut transform) in &mut marks {
        mark.age += time.delta_secs();
        let progress = (mark.age / mark.life).clamp(0.0, 1.0);
        if progress == 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        // Flat on the ground, like everything that is not standing.
        transform.scale = Vec3::new(1.0, 0.6, 1.0) * (1.0 + progress * 0.8);
        sprite.color = Color::WHITE.with_alpha(1.0 - progress);
    }
}
