//! Particles, projectiles and floating numbers. They follow what happened and
//! never decide it.

use std::f32::consts::TAU;

use bevy::{
    ecs::system::SystemParam,
    prelude::*,
    sprite::{Anchor, Text2dShadow},
};

use super::{
    DrawSet, Drawn, Shake, Zoom,
    atlas::{Atlas, Sheet, set_frame},
    frames, snapped,
    sprites::height,
};
use crate::{
    actors::{ActorKind, Faction, Player},
    combat::{
        cast::{ActiveSpell, Casting, CombatEvent, step_area},
        definition::{Look, Shape, Targeting},
        shapes::Area,
        spells::SpellId,
    },
    input::Clicked,
    items::chest::Chest,
    state::AppState,
    world::{
        grid::{Map, Zone},
        iso::{LAYER_EFFECT, LAYER_GROUND_SIGNAL, LAYER_LABEL, to_screen},
        random::Rng,
    },
};

/// Seconds a meteor or an arrow takes to come down.
const FALL_TIME: f32 = 0.45;
/// Height from which they fall, in art pixels.
const FALL_HEIGHT: f32 = 230.0;
/// Height at which arrows and orbs fly.
const FLIGHT_HEIGHT: f32 = 20.0;
const FLIGHT_SPEED: f32 = 620.0;
const NUMBER_TIME: f32 = 0.85;

#[derive(Component)]
struct Particle {
    at: Vec2,
    velocity: Vec2,
    /// Change of the vertical speed, negative to fall.
    pull: f32,
    age: f32,
    life: f32,
    look: Look,
    /// Frame it starts from: the later ones are smaller.
    first_frame: usize,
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

/// Something that will fall from the sky when a step hits.
#[derive(Component)]
struct Falling {
    to: Vec2,
    delay: f32,
    age: f32,
    caster: Entity,
    look: Look,
}

#[derive(Component)]
struct FloatingText {
    at: Vec2,
    age: f32,
}

#[derive(Component)]
struct ClickMark(f32);

struct VisualRng(Rng);

impl Default for VisualRng {
    fn default() -> Self {
        Self(Rng::new(0x51AE))
    }
}

pub struct EffectsPlugin;

impl Plugin for EffectsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                (
                    show_steps,
                    prepare_falls,
                    show_numbers,
                    mark_clicks,
                    ambient,
                ),
                (
                    move_particles,
                    move_projectiles,
                    move_falls,
                    move_numbers,
                    move_marks,
                ),
            )
                .chain()
                .in_set(DrawSet::Effects),
        );
    }
}

/// Creates particles.
#[derive(SystemParam)]
struct Sparks<'w, 's> {
    commands: Commands<'w, 's>,
    atlas: Res<'w, Atlas>,
    rng: Local<'s, VisualRng>,
}

impl Sparks<'_, '_> {
    /// Random value between two limits.
    fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.rng.0.unit()
    }

    fn direction(&mut self) -> Vec2 {
        Vec2::from_angle(self.rng.0.unit() * TAU)
    }

    fn emit(&mut self, look: Look, at: Vec2, velocity: Vec2, pull: f32, life: f32) {
        // Not all born at the same moment, or they would look like one object.
        let wait = self.between(0.0, 0.08);
        self.spawn(Particle {
            at,
            velocity,
            pull,
            age: -wait,
            life,
            look,
            first_frame: 0,
        });
    }

    fn spawn(&mut self, particle: Particle) {
        let frame = &frames::SPARKS[particle.look as usize][particle.first_frame];
        self.commands.spawn((
            self.atlas.sprite(Sheet::Effects, frame),
            Transform::from_translation(particle.at.round().extend(LAYER_EFFECT)),
            particle,
            Visibility::Hidden,
            DespawnOnExit(AppState::Playing),
        ));
    }

    /// Particles going up around a character.
    fn rise(&mut self, look: Look, feet: Vec2, count: usize) {
        for _ in 0..count {
            let shift = Vec2::new(self.between(-13.0, 13.0), self.between(-3.0, 22.0));
            let speed = Vec2::new(self.between(-5.0, 5.0), self.between(18.0, 55.0));
            let life = self.between(0.4, 0.8);
            self.emit(look, feet + shift, speed, 0.0, life);
        }
    }

    /// Particles thrown out of a point, flattened by the point of view.
    fn burst(&mut self, look: Look, at: Vec2, count: usize, force: f32) {
        for _ in 0..count {
            let speed = self.direction() * self.between(0.3, 1.0) * force * Vec2::new(1.0, 0.6);
            let lift = Vec2::new(0.0, self.between(0.1, 0.6) * force);
            let life = self.between(0.25, 0.55);
            self.emit(look, at, speed + lift, -force * 2.2, life);
        }
    }

    /// Random point of an area on the ground.
    fn point_in(&mut self, area: &Area) -> Vec2 {
        let part = self.rng.0.unit();
        match area.shape {
            Shape::Unit => area.origin,
            Shape::Circle { radius } => area.origin + self.direction() * radius * part.sqrt(),
            Shape::Cone { length, angle } => {
                let turn = (self.rng.0.unit() - 0.5) * angle.to_radians();
                area.origin + Vec2::from_angle(turn).rotate(area.direction) * length * part.sqrt()
            }
            Shape::Line { length, width } => {
                let aside = (self.rng.0.unit() - 0.5) * width;
                area.origin + area.direction * length * part + area.direction.perp() * aside
            }
        }
    }

    fn fly(&mut self, look: Look, from: Vec2, to: Vec2) {
        let lift = Vec2::new(0.0, FLIGHT_HEIGHT);
        let (from, to) = (from + lift, to + lift);
        let way = to - from;
        let frame = if look == Look::Arrow {
            &frames::ARROWS[0][arrow_frame(way)]
        } else {
            &frames::SPARKS[look as usize][0]
        };
        self.commands.spawn((
            Projectile {
                from,
                to,
                age: 0.0,
                life: (way.length() / FLIGHT_SPEED).max(0.05),
                look,
            },
            self.atlas.sprite(Sheet::Effects, frame),
            Transform::from_translation(from.round().extend(LAYER_EFFECT + 1.0)),
            DespawnOnExit(AppState::Playing),
        ));
    }
}

/// Frames go clockwise from the right; on the screen Y points up.
fn arrow_frame(way: Vec2) -> usize {
    let turns = -way.to_angle() / TAU;
    (turns * 16.0).round().rem_euclid(16.0) as usize
}

fn show_steps(
    mut sparks: Sparks,
    mut events: MessageReader<CombatEvent>,
    mut shake: ResMut<Shake>,
) {
    for event in events.read() {
        let CombatEvent::Step {
            spell,
            area,
            from,
            at,
        } = *event
        else {
            continue;
        };
        let look = spell.def().look;
        let source = to_screen(from);
        let target = to_screen(at);
        match (area.shape, look) {
            (Shape::Unit, Look::Arrow) => sparks.fly(look, source, target),
            (Shape::Unit, Look::Light | Look::Dark) if source != target => {
                sparks.fly(look, source, target);
            }
            (Shape::Unit, Look::Slash) => {
                sparks.burst(look, target + Vec2::new(0.0, 20.0), 14, 90.0);
            }
            (Shape::Unit, _) => sparks.rise(look, target, 18),
            (Shape::Cone { length, angle }, Look::Fire) => {
                // A stream that lasts until the next step of the breath.
                for _ in 0..90 {
                    let turn = (sparks.rng.0.unit() - 0.5) * angle.to_radians();
                    let way = Vec2::from_angle(turn).rotate(area.direction);
                    let life = sparks.between(0.35, 0.6);
                    let reach = length * sparks.between(0.6, 1.0);
                    let mouth = to_screen(area.origin + way * 0.6) + Vec2::new(0.0, 14.0);
                    let wait = sparks.between(0.0, 0.4);
                    sparks.spawn(Particle {
                        at: mouth,
                        velocity: to_screen(way * reach) / life,
                        pull: -20.0,
                        age: -wait,
                        life,
                        look,
                        first_frame: 0,
                    });
                }
            }
            (Shape::Cone { length, angle }, _) => {
                // A crescent that opens from one side to the other.
                for step in 0..22 {
                    let part = step as f32 / 21.0;
                    let turn = (part - 0.5) * angle.to_radians();
                    let way = Vec2::from_angle(turn).rotate(area.direction);
                    let reach = length * sparks.between(0.6, 0.95);
                    let place = to_screen(area.origin + way * reach) + Vec2::new(0.0, 12.0);
                    let speed = to_screen(way.perp() * 1.6 + way);
                    let life = sparks.between(0.16, 0.32);
                    sparks.emit(look, place, speed, 0.0, life);
                }
            }
            (Shape::Circle { radius }, Look::Slash | Look::Stone | Look::Rage) => {
                let count = (radius * 9.0) as usize;
                for step in 0..count {
                    let way = Vec2::from_angle(step as f32 / count as f32 * TAU);
                    let start = if look == Look::Slash { 0.75 } else { 0.25 };
                    let place = to_screen(area.origin + way * radius * start);
                    let turn = if look == Look::Slash { 5.0 } else { 0.0 };
                    let speed = to_screen(way * radius * 1.5 + way.perp() * turn);
                    let life = sparks.between(0.25, 0.45);
                    let pull = if look == Look::Stone { -60.0 } else { 0.0 };
                    sparks.emit(look, place + Vec2::new(0.0, 8.0), speed, pull, life);
                }
            }
            (Shape::Circle { .. }, Look::Fire) => {
                sparks.burst(look, target, 34, 130.0);
                sparks.burst(Look::Stone, target, 10, 110.0);
            }
            (Shape::Circle { radius }, _) => {
                for _ in 0..(radius * 9.0) as usize {
                    let place = to_screen(sparks.point_in(&area));
                    let speed = Vec2::new(0.0, sparks.between(10.0, 42.0));
                    let life = sparks.between(0.4, 0.8);
                    sparks.emit(look, place, speed, 0.0, life);
                }
            }
            (Shape::Line { length, .. }, _) => {
                let end = to_screen(area.origin + area.direction * length);
                sparks.fly(look, source, end);
                for _ in 0..24 {
                    let place = to_screen(sparks.point_in(&area)) + Vec2::new(0.0, 14.0);
                    let speed = to_screen(area.direction) * 1.5;
                    sparks.emit(look, place, speed, 0.0, 0.35);
                }
            }
        }
        if matches!(
            spell,
            SpellId::MeteorRain | SpellId::TailSweep | SpellId::Roar
        ) {
            shake.0 = 0.25;
        }
    }
}

/// Meteors and rains of arrows start to fall during the cast, to land on time.
fn prepare_falls(mut sparks: Sparks, casters: Query<(Entity, &Casting, &Drawn), Added<Casting>>) {
    for (caster, casting, drawn) in &casters {
        let def = casting.spell.def();
        let is_rain =
            def.targeting == Targeting::Ground && matches!(def.look, Look::Fire | Look::Arrow);
        if !is_rain {
            continue;
        }
        for step in def.steps {
            let area = step_area(def, step, &casting.aim, drawn.0, drawn.0);
            let count = if def.look == Look::Fire { 1 } else { 9 };
            for _ in 0..count {
                let (to, frame) = if def.look == Look::Fire {
                    (area.origin, &frames::METEOR[0][0])
                } else {
                    (sparks.point_in(&area), &frames::ARROWS[0][4])
                };
                let early = if count > 1 {
                    sparks.between(0.0, 0.12)
                } else {
                    0.0
                };
                let sprite = sparks.atlas.sprite(Sheet::Effects, frame);
                sparks.commands.spawn((
                    Falling {
                        to: to_screen(to),
                        delay: def.cast_time + step.at - FALL_TIME - early,
                        age: 0.0,
                        caster,
                        look: def.look,
                    },
                    sprite,
                    Transform::from_xyz(0.0, 0.0, LAYER_EFFECT + 2.0),
                    Visibility::Hidden,
                    DespawnOnExit(AppState::Playing),
                ));
            }
        }
    }
}

fn show_numbers(
    mut commands: Commands,
    atlas: Res<Atlas>,
    zoom: Res<Zoom>,
    mut sparks: Sparks,
    mut events: MessageReader<CombatEvent>,
    characters: Query<(&Drawn, &ActorKind, &Faction)>,
) {
    const HURT: Color = Color::srgb(1.0, 0.36, 0.32);
    const DEALT: Color = Color::srgb(1.0, 0.95, 0.82);
    const HEALED: Color = Color::srgb(0.5, 0.95, 0.45);
    const BUFF: Color = Color::srgb(0.55, 0.85, 1.0);
    const DEBUFF: Color = Color::srgb(0.85, 0.55, 1.0);

    for event in events.read() {
        let (target, text, color, size) = match *event {
            CombatEvent::Damaged { target, amount } => {
                let color = match characters.get(target) {
                    Ok((_, _, Faction::Player)) => HURT,
                    _ => DEALT,
                };
                let size = if amount >= 150.0 { 14.0 } else { 10.0 };
                (target, format!("{amount:.0}"), color, size)
            }
            CombatEvent::Healed { target, amount } => {
                (target, format!("+{amount:.0}"), HEALED, 10.0)
            }
            CombatEvent::StatusApplied {
                target,
                name,
                is_debuff,
            } => {
                let color = if is_debuff { DEBUFF } else { BUFF };
                (target, name.to_owned(), color, 9.0)
            }
            CombatEvent::Cleansed { target } => (target, "Purificato".to_owned(), BUFF, 9.0),
            CombatEvent::Released { .. } | CombatEvent::Step { .. } => continue,
        };
        let Ok((drawn, kind, _)) = characters.get(target) else {
            continue;
        };
        let feet = to_screen(drawn.0);
        match event {
            CombatEvent::Healed { .. } | CombatEvent::Cleansed { .. } => {
                sparks.rise(Look::Light, feet, 8);
            }
            CombatEvent::Damaged { .. } => {
                sparks.burst(Look::Slash, feet + Vec2::new(0.0, 20.0), 4, 60.0);
            }
            _ => {}
        }
        // Names of statuses stay above the numbers.
        let is_name = matches!(
            event,
            CombatEvent::StatusApplied { .. } | CombatEvent::Cleansed { .. }
        );
        let rise = if is_name { 18.0 } else { 0.0 };
        let shift = Vec2::new(sparks.between(-12.0, 12.0), rise + sparks.between(0.0, 8.0));
        let at = feet + Vec2::new(0.0, height(*kind) * 0.85) + shift;
        commands.spawn((
            FloatingText { at, age: 0.0 },
            Text2d::new(text),
            // Drawn at the size it has on the window, to stay sharp.
            atlas.font(size / zoom.scale),
            TextColor(color),
            Text2dShadow {
                offset: Vec2::new(1.0, -1.0) / zoom.scale,
                color: Color::srgba(0.08, 0.05, 0.12, 0.9),
            },
            Transform::from_translation(at.extend(LAYER_LABEL)).with_scale(Vec3::splat(zoom.scale)),
            DespawnOnExit(AppState::Playing),
        ));
    }
}

fn mark_clicks(mut commands: Commands, atlas: Res<Atlas>, mut clicks: MessageReader<Clicked>) {
    for click in clicks.read() {
        commands.spawn((
            ClickMark(0.0),
            atlas.sprite(Sheet::Effects, &frames::CLICK[0][0]),
            Transform::from_translation(snapped(click.0).extend(LAYER_GROUND_SIGNAL + 1.0)),
            DespawnOnExit(AppState::Playing),
        ));
    }
}

/// A few particles in the air, different in each zone, and over the open chest.
fn ambient(
    time: Res<Time>,
    map: Res<Map>,
    chest: Res<Chest>,
    player: Single<&Drawn, With<Player>>,
    mut sparks: Sparks,
    mut wait: Local<f32>,
) {
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    *wait = 0.14;
    let middle = to_screen(player.0);
    let place = middle + Vec2::new(sparks.between(-340.0, 340.0), sparks.between(-190.0, 190.0));
    let drift = Vec2::new(sparks.between(-9.0, 9.0), sparks.between(-3.0, 10.0));
    let zone = map
        .tile_at(player.0)
        .map_or(Zone::Meadow, |tile| tile.zone());
    let (look, speed) = match zone {
        Zone::Meadow | Zone::Forest => (Look::Light, drift),
        Zone::Rocks => (Look::Frost, drift * 0.6),
        Zone::Ash => (Look::Fire, drift + Vec2::new(6.0, 26.0)),
    };
    let life = sparks.between(1.2, 2.4);
    sparks.spawn(Particle {
        at: place,
        velocity: speed,
        pull: 0.0,
        age: 0.0,
        life,
        look,
        first_frame: 2,
    });
    if chest.is_unlocked {
        sparks.rise(Look::Light, to_screen(map.arena.chest), 1);
    }
}

fn move_particles(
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
        let part = particle.age / particle.life;
        let count = (4 - particle.first_frame) as f32;
        let index = particle.first_frame + (part * count) as usize;
        let frame = &frames::SPARKS[particle.look as usize][index.min(3)];
        set_frame(&mut sprite, &mut anchor, frame, false);
    }
}

fn move_projectiles(
    time: Res<Time>,
    mut sparks: Sparks,
    mut projectiles: Query<(Entity, &mut Projectile, &mut Transform)>,
) {
    for (entity, mut projectile, mut transform) in &mut projectiles {
        projectile.age += time.delta_secs();
        let part = (projectile.age / projectile.life).min(1.0);
        let at = projectile.from.lerp(projectile.to, part);
        transform.translation = at.round().extend(transform.translation.z);
        if projectile.look != Look::Arrow {
            let speed = sparks.direction() * 12.0;
            sparks.emit(projectile.look, at, speed, 0.0, 0.3);
        }
        if part >= 1.0 {
            sparks.burst(projectile.look, projectile.to, 10, 60.0);
            sparks.commands.entity(entity).despawn();
        }
    }
}

fn move_falls(
    time: Res<Time>,
    mut sparks: Sparks,
    mut falls: Query<(Entity, &mut Falling, &mut Transform, &mut Visibility)>,
    casters: Query<(), With<Casting>>,
    spells: Query<&ActiveSpell>,
) {
    for (entity, mut falling, mut transform, mut visibility) in &mut falls {
        let caster = falling.caster;
        falling.delay -= time.delta_secs();
        if falling.delay > 0.0 {
            // The cast was interrupted: nothing will fall.
            let is_real =
                casters.contains(caster) || spells.iter().any(|spell| spell.caster == caster);
            if !is_real {
                sparks.commands.entity(entity).despawn();
            }
            continue;
        }
        falling.age += time.delta_secs();
        let part = falling.age / FALL_TIME;
        if part >= 1.0 {
            sparks.commands.entity(entity).despawn();
            continue;
        }
        visibility.set_if_neq(Visibility::Inherited);
        let up = Vec2::new(0.0, FALL_HEIGHT * (1.0 - part));
        let at = falling.to + up;
        transform.translation = at.round().extend(transform.translation.z);
        if falling.look == Look::Fire {
            let shift = Vec2::new(sparks.between(-7.0, 7.0), 26.0);
            sparks.emit(Look::Fire, at + shift, Vec2::new(0.0, 30.0), 0.0, 0.35);
        }
    }
}

fn move_numbers(
    mut commands: Commands,
    time: Res<Time>,
    mut texts: Query<(Entity, &mut FloatingText, &mut Transform, &mut TextColor)>,
) {
    for (entity, mut text, mut transform, mut color) in &mut texts {
        text.age += time.delta_secs();
        let part = text.age / NUMBER_TIME;
        if part >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        // Fast at first, then almost still.
        let lift = 26.0 * (1.0 - (1.0 - part).powi(3));
        transform.translation.y = text.at.y + lift;
        color.0.set_alpha(((1.0 - part) * 3.0).min(1.0));
    }
}

fn move_marks(
    mut commands: Commands,
    time: Res<Time>,
    mut marks: Query<(Entity, &mut ClickMark, &mut Sprite, &mut Anchor)>,
) {
    for (entity, mut mark, mut sprite, mut anchor) in &mut marks {
        mark.0 += time.delta_secs() / 0.32;
        if mark.0 >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let frame = &frames::CLICK[0][(mark.0 * 4.0) as usize];
        set_frame(&mut sprite, &mut anchor, frame, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_turn_clockwise_from_the_right() {
        assert_eq!(arrow_frame(Vec2::X), 0);
        assert_eq!(arrow_frame(Vec2::NEG_Y), 4);
        assert_eq!(arrow_frame(Vec2::NEG_X), 8);
        assert_eq!(arrow_frame(Vec2::Y), 12);
    }
}
