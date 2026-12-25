//! Animations of the spells, particles, projectiles and floating numbers. They
//! follow what happened and never decide it.

use std::f32::consts::TAU;

use bevy::{ecs::system::SystemParam, prelude::*, sprite::Anchor};

use super::{
    DrawSet, Drawn, Shake, Zoom,
    atlas::{Atlas, Frame, Sheet, set_frame},
    frames, snapped,
    sprites::{Footstep, Visual, height},
};
use crate::{
    actors::ActorKind,
    combat::{
        cast::{ActiveSpell, Casting, CombatEvent, step_area},
        definition::{Look, Shape, Side, Targeting},
        shapes::Area,
        spells::SpellId,
    },
    input::Clicked,
    items::chest::Chest,
    online::LocalPlayer,
    settings::Settings,
    state::AppState,
    world::{
        grid::{Map, Zone},
        iso::{LAYER_EFFECT, LAYER_GROUND_SIGNAL, LAYER_LABEL, depth, to_screen},
        random::Rng,
    },
};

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
        app.add_systems(
            Update,
            (
                (
                    show_steps,
                    prepare_falls,
                    show_numbers,
                    mark_clicks,
                    raise_dust,
                    ambient,
                ),
                (
                    play_animations,
                    move_particles,
                    move_projectiles,
                    move_falls,
                    move_numbers,
                ),
            )
                .chain()
                .in_set(DrawSet::Effects),
        );
    }
}

/// Seconds between a step and its arrow or orb reaching the target. The rules
/// hit at once: numbers and blows wait only on the screen.
pub fn flight_time(spell: SpellId, from: Vec2, to: Vec2) -> f32 {
    let def = spell.def();
    let flies = matches!(def.look, Look::Arrow | Look::Light | Look::Dark)
        && def.targeting == Targeting::Unit(Side::Hostile);
    if flies {
        from.distance(to) / FLIGHT_SPEED
    } else {
        0.0
    }
}

/// Creates particles and animations.
#[derive(SystemParam)]
struct Stage<'w, 's> {
    commands: Commands<'w, 's>,
    atlas: Res<'w, Atlas>,
    rng: Local<'s, VisualRng>,
}

impl Stage<'_, '_> {
    /// Random value between two limits.
    fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.rng.0.unit()
    }

    fn direction(&mut self) -> Vec2 {
        Vec2::from_angle(self.rng.0.unit() * TAU)
    }

    /// Plays an animation after a delay, in seconds.
    fn play(&mut self, frames: &'static [Frame], at: Vec2, layer: f32, life: f32, delay: f32) {
        self.commands.spawn((
            Animation {
                frames,
                age: -delay,
                life,
            },
            self.atlas.sprite(Sheet::Effects, &frames[0]),
            Transform::from_translation(at.round().extend(layer)),
            Visibility::Hidden,
            DespawnOnExit(AppState::Playing),
        ));
    }

    /// A ring that opens on the ground up to the radius of the spell.
    fn wave(&mut self, look: Look, at: Vec2, radius: f32) {
        let row = match look {
            Look::Rage => 1,
            Look::Frost => 2,
            Look::Light => 3,
            _ => 0,
        };
        let frames = &frames::SHOCKWAVES[row];
        let part = (radius / WAVE_FRAMES).min(1.0);
        let count = ((frames.len() as f32 * part).round() as usize).max(1);
        self.play(
            &frames[..count],
            at,
            LAYER_GROUND_SIGNAL + 2.0,
            0.07 * count as f32,
            0.0,
        );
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
            frames: &frames::SPARKS[look as usize],
        });
    }

    fn spawn(&mut self, particle: Particle) {
        self.commands.spawn((
            self.atlas.sprite(Sheet::Effects, &particle.frames[0]),
            Transform::from_translation(particle.at.round().extend(LAYER_EFFECT)),
            particle,
            Visibility::Hidden,
            DespawnOnExit(AppState::Playing),
        ));
    }

    /// Particles going up around a character.
    fn rise(&mut self, look: Look, feet: Vec2, count: usize) {
        for _ in 0..count {
            let shift = Vec2::new(self.between(-10.0, 10.0), self.between(-2.0, 17.0));
            let speed = Vec2::new(self.between(-4.0, 4.0), self.between(14.0, 42.0));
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

    /// The flash of a blow on someone.
    fn hit(&mut self, look: Look, at: Vec2, delay: f32) {
        let frames = &frames::IMPACTS[look as usize];
        self.play(frames, at, LAYER_EFFECT + 1.0, 0.25, delay);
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
        let frame = match look {
            Look::Arrow => &frames::ARROWS[0][arrow_frame(way)],
            _ => &orb(look)[0],
        };
        self.commands.spawn((
            Projectile {
                from,
                to,
                age: 0.0,
                life: (way.length() / FLIGHT_SPEED).max(0.03),
                look,
            },
            self.atlas.sprite(Sheet::Effects, frame),
            Transform::from_translation(from.round().extend(LAYER_EFFECT + 1.0)),
            DespawnOnExit(AppState::Playing),
        ));
    }
}

fn orb(look: Look) -> &'static [Frame] {
    &frames::ORBS[usize::from(look == Look::Dark)]
}

/// Frames go clockwise from the right; on the screen Y points up.
fn arrow_frame(way: Vec2) -> usize {
    let turns = -way.to_angle() / TAU;
    (turns * 16.0).round().rem_euclid(16.0) as usize
}

/// The six frames of a swing towards a direction on the ground.
fn swing(spell: SpellId, direction: Vec2) -> &'static [Frame] {
    let row = usize::from(spell == SpellId::Claw);
    let turn = (direction.to_angle() / TAU * 16.0).round().rem_euclid(16.0) as usize;
    &frames::SWINGS[row][turn * 6..][..6]
}

fn show_steps(
    mut stage: Stage,
    mut events: MessageReader<CombatEvent>,
    casters: Query<(&Visual, &ActorKind)>,
    mut shake: ResMut<Shake>,
) {
    for event in events.read() {
        let CombatEvent::Step {
            caster,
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
        let chest = Vec2::new(0.0, FLIGHT_HEIGHT);
        match (area.shape, look) {
            (Shape::Unit, Look::Arrow) => stage.fly(look, source, target),
            (Shape::Unit, Look::Light | Look::Dark) if source != target => {
                stage.fly(look, source, target);
            }
            (Shape::Unit, Look::Slash) => {
                stage.hit(look, target + chest, 0.0);
                stage.burst(look, target + chest, 12, 80.0);
            }
            (Shape::Unit, _) => {
                if matches!(spell, SpellId::Heal | SpellId::Purify) {
                    let layer = depth(at) + 0.05;
                    stage.play(&frames::PILLAR[0], target, layer, 0.5, 0.0);
                } else if spell != SpellId::Regeneration {
                    stage.wave(look, target, 1.6);
                }
                stage.rise(look, target, 12);
            }
            (Shape::Cone { length, angle }, Look::Fire) => {
                let mouth = casters
                    .get(caster)
                    .map_or(chest, |(visual, kind)| visual.mouth(*kind));
                breathe_fire(&mut stage, &area, source + mouth, length, angle);
            }
            (Shape::Cone { length, angle }, _) => {
                let frames = swing(spell, area.direction);
                stage.play(frames, source, LAYER_EFFECT, 0.24, 0.0);
                for _ in 0..7 {
                    let turn = (stage.rng.0.unit() - 0.5) * angle.to_radians();
                    let way = Vec2::from_angle(turn).rotate(area.direction);
                    let place = to_screen(area.origin + way * length * 0.85) + chest * 0.6;
                    let life = stage.between(0.16, 0.32);
                    stage.emit(look, place, to_screen(way * 1.8), 0.0, life);
                }
            }
            (Shape::Circle { .. }, Look::Slash) => {
                stage.play(&frames::WHIRL[0], source, LAYER_EFFECT, 0.36, 0.0);
            }
            (Shape::Circle { radius }, Look::Stone | Look::Rage) => {
                stage.wave(look, target, radius);
                let count = (radius * 6.0) as usize;
                for step in 0..count {
                    let way = Vec2::from_angle(step as f32 / count as f32 * TAU);
                    let place = to_screen(area.origin + way * radius * 0.25);
                    let speed = to_screen(way * radius * 1.5);
                    let life = stage.between(0.25, 0.45);
                    let pull = if look == Look::Stone { -45.0 } else { 0.0 };
                    stage.emit(look, place + Vec2::new(0.0, 6.0), speed, pull, life);
                }
            }
            (Shape::Circle { .. }, Look::Fire) => {
                stage.play(&frames::EXPLOSION[0], target, LAYER_EFFECT, 0.5, 0.0);
                stage.burst(look, target, 16, 100.0);
                stage.burst(Look::Stone, target, 8, 85.0);
            }
            (Shape::Circle { radius }, _) => {
                if look != Look::Arrow {
                    stage.wave(look, target, radius);
                }
                for _ in 0..(radius * 6.0) as usize {
                    let place = to_screen(stage.point_in(&area));
                    let speed = Vec2::new(0.0, stage.between(8.0, 32.0));
                    let life = stage.between(0.4, 0.8);
                    stage.emit(look, place, speed, 0.0, life);
                }
            }
            (Shape::Line { length, .. }, _) => {
                let end = to_screen(area.origin + area.direction * length);
                stage.fly(look, source, end);
                for _ in 0..24 {
                    let place = to_screen(stage.point_in(&area)) + chest * 0.7;
                    let speed = to_screen(area.direction) * 1.5;
                    stage.emit(Look::Light, place, speed, 0.0, 0.35);
                }
            }
        }
        match spell {
            SpellId::MeteorRain | SpellId::TailSweep => shake.add(0.8),
            SpellId::Roar => shake.add(1.0),
            SpellId::FireBreath => shake.add(0.4),
            SpellId::StunningBlow => shake.add(0.5),
            _ => {}
        }
    }
}

/// A stream of flames that lasts until the next step of the breath.
fn breathe_fire(stage: &mut Stage, area: &Area, mouth: Vec2, length: f32, angle: f32) {
    for index in 0..78 {
        let turn = (stage.rng.0.unit() - 0.5) * angle.to_radians();
        let way = Vec2::from_angle(turn).rotate(area.direction);
        let life = stage.between(0.35, 0.6);
        let end = to_screen(area.origin + way * length * stage.between(0.7, 1.05));
        let wait = stage.between(0.0, 0.4);
        // Big flames in the middle of a cloud of sparks.
        let frames: &[Frame] = if index % 3 == 0 {
            &frames::SPARKS[Look::Fire as usize]
        } else {
            &frames::FLAMES[0]
        };
        stage.spawn(Particle {
            at: mouth,
            velocity: (end - mouth) / life,
            pull: 0.0,
            age: -wait,
            life,
            frames,
        });
    }
}

/// Meteors and rains of arrows start to fall during the cast, to land on time.
fn prepare_falls(mut stage: Stage, casters: Query<(Entity, &Casting, &Drawn), Added<Casting>>) {
    for (caster, casting, drawn) in &casters {
        let def = casting.spell.def();
        let is_rain =
            def.targeting == Targeting::Ground && matches!(def.look, Look::Fire | Look::Arrow);
        if !is_rain {
            continue;
        }
        for step in def.steps {
            let area = step_area(def, step, &casting.aim, drawn.0, drawn.0);
            let count = if def.look == Look::Fire { 1 } else { 10 };
            for _ in 0..count {
                let (to, frame) = if def.look == Look::Fire {
                    (area.origin, &frames::METEOR[0][0])
                } else {
                    (stage.point_in(&area), &frames::ARROWS[0][4])
                };
                let early = if count > 1 {
                    stage.between(0.0, 0.12)
                } else {
                    0.0
                };
                let sprite = stage.atlas.sprite(Sheet::Effects, frame);
                stage.commands.spawn((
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
    mut stage: Stage,
    zoom: Res<Zoom>,
    settings: Res<Settings>,
    mut events: MessageReader<CombatEvent>,
    mut shake: ResMut<Shake>,
    characters: Query<(&Drawn, &ActorKind, Has<LocalPlayer>)>,
) {
    const HURT: Color = Color::srgb(1.0, 0.36, 0.32);
    const DEALT: Color = Color::srgb(1.0, 0.95, 0.82);
    const GREAT: Color = Color::srgb(1.0, 0.78, 0.25);
    const HEALED: Color = Color::srgb(0.5, 0.95, 0.45);
    const BUFF: Color = Color::srgb(0.55, 0.85, 1.0);
    const DEBUFF: Color = Color::srgb(0.85, 0.55, 1.0);

    for event in events.read() {
        let (target, text, color, size) = match *event {
            CombatEvent::Damaged { target, amount, .. } => {
                let is_great = amount >= 120.0;
                let color = match characters.get(target) {
                    Ok((_, _, true)) => HURT,
                    _ if is_great => GREAT,
                    _ => DEALT,
                };
                let size = if is_great { 13.0 } else { 9.0 };
                (target, format!("{amount:.0}"), color, size)
            }
            CombatEvent::Healed { target, amount } => {
                (target, format!("+{amount:.0}"), HEALED, 9.0)
            }
            CombatEvent::StatusApplied { target, status } => {
                let color = if status.is_debuff { DEBUFF } else { BUFF };
                (target, status.name.to_owned(), color, 8.0)
            }
            CombatEvent::Cleansed { target } => (target, "Purificato".to_owned(), BUFF, 8.0),
            CombatEvent::Released { .. } | CombatEvent::Step { .. } => continue,
        };
        let Ok((drawn, kind, is_me)) = characters.get(target) else {
            continue;
        };
        let feet = to_screen(drawn.0);
        let mut delay = 0.0;
        match *event {
            CombatEvent::Healed { .. } => stage.rise(Look::Light, feet, 6),
            CombatEvent::Damaged {
                source,
                spell,
                amount,
                ..
            } => {
                let from = characters
                    .get(source)
                    .map_or(feet, |(drawn, ..)| to_screen(drawn.0));
                delay = flight_time(spell, from, feet);
                // Arrows and orbs show their own blow when they arrive.
                if delay == 0.0 {
                    let place = feet + Vec2::new(0.0, height(*kind) * 0.45);
                    // After the trail of the blade, not on top of it.
                    let is_swing = matches!(spell, SpellId::Slash | SpellId::Claw);
                    let wait = if is_swing { 0.1 } else { 0.0 };
                    stage.hit(spell.def().look, place, wait);
                }
                if is_me {
                    shake.push((feet - from).normalize_or_zero() * 2.5);
                    shake.add((amount / 250.0).clamp(0.25, 0.7));
                }
            }
            _ => {}
        }
        // Names of statuses stay above the numbers.
        let is_name = matches!(
            event,
            CombatEvent::StatusApplied { .. } | CombatEvent::Cleansed { .. }
        );
        if !settings.shows_numbers && !is_name {
            continue;
        }
        let rise = if is_name { 14.0 } else { 0.0 };
        let shift = Vec2::new(stage.between(-9.0, 9.0), rise + stage.between(0.0, 6.0));
        let at = feet + Vec2::new(0.0, height(*kind) * 0.85) + shift;
        let drift = if is_name {
            0.0
        } else {
            stage.between(-12.0, 12.0)
        };
        let font = stage.atlas.font(size / zoom.scale);
        let shadow = stage.atlas.text_shadow(text.clone(), size, zoom.scale);
        stage.commands.spawn((
            FloatingText {
                at,
                age: -delay,
                drift,
            },
            Text2d::new(text),
            // Drawn at the size it has on the window, to stay sharp.
            font,
            TextColor(color),
            Transform::from_translation(at.extend(LAYER_LABEL)).with_scale(Vec3::splat(zoom.scale)),
            Visibility::Hidden,
            DespawnOnExit(AppState::Playing),
            children![shadow],
        ));
    }
}

fn mark_clicks(mut stage: Stage, mut clicks: MessageReader<Clicked>) {
    for click in clicks.read() {
        let layer = LAYER_GROUND_SIGNAL + 1.0;
        stage.play(&frames::CLICK[0], snapped(click.0), layer, 0.3, 0.0);
    }
}

fn raise_dust(mut stage: Stage, mut footsteps: MessageReader<Footstep>, mut shake: ResMut<Shake>) {
    for step in footsteps.read() {
        let layer = depth(step.at) - 0.02;
        let place = to_screen(step.at);
        if step.kind == ActorKind::Dragon {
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

/// A few particles in the air, different in each zone, and over the open chest.
fn ambient(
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
    let middle = to_screen(player.0);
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
        frames: &frames::SPARKS[look as usize][2..],
    });
    if chest.is_unlocked {
        stage.rise(Look::Light, to_screen(map.arena.chest), 1);
    }
}

fn frame_at(frames: &'static [Frame], part: f32) -> &'static Frame {
    let index = (part * frames.len() as f32) as usize;
    &frames[index.min(frames.len() - 1)]
}

fn play_animations(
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
        let frame = frame_at(particle.frames, particle.age / particle.life);
        set_frame(&mut sprite, &mut anchor, frame, false);
    }
}

fn move_projectiles(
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
        let speed = stage.direction() * 9.0;
        if look == Look::Arrow {
            stage.emit(Look::Light, at, speed, 0.0, 0.16);
        } else {
            let frames = orb(look);
            let index = (projectile.age * 16.0) as usize % frames.len();
            set_frame(&mut sprite, &mut anchor, &frames[index], false);
            stage.emit(look, at, speed, 0.0, 0.3);
        }
        if part >= 1.0 {
            stage.hit(look, projectile.to, 0.0);
            stage.burst(look, projectile.to, 8, 50.0);
            stage.commands.entity(entity).despawn();
        }
    }
}

fn move_falls(
    time: Res<Time>,
    zoom: Res<Zoom>,
    mut stage: Stage,
    mut falls: Query<(
        Entity,
        &mut Falling,
        &mut Transform,
        &mut Sprite,
        &mut Anchor,
        &mut Visibility,
    )>,
    casters: Query<(), With<Casting>>,
    spells: Query<&ActiveSpell>,
) {
    for (entity, mut falling, mut transform, mut sprite, mut anchor, mut visibility) in &mut falls {
        let caster = falling.caster;
        falling.delay -= time.delta_secs();
        if falling.delay > 0.0 {
            // The cast was interrupted: nothing will fall.
            let is_real =
                casters.contains(caster) || spells.iter().any(|spell| spell.caster == caster);
            if !is_real {
                stage.commands.entity(entity).despawn();
            }
            continue;
        }
        falling.age += time.delta_secs();
        let part = falling.age / FALL_TIME;
        if part >= 1.0 {
            if falling.look == Look::Arrow {
                stage.hit(Look::Arrow, falling.to, 0.0);
            }
            stage.commands.entity(entity).despawn();
            continue;
        }
        visibility.set_if_neq(Visibility::Inherited);
        let up = Vec2::new(0.0, FALL_HEIGHT * (1.0 - part));
        let at = falling.to + up;
        transform.translation = zoom.fit(at).extend(transform.translation.z);
        if falling.look == Look::Fire {
            let frames = &frames::METEOR[0];
            let index = (falling.age * 14.0) as usize % frames.len();
            set_frame(&mut sprite, &mut anchor, &frames[index], false);
            let shift = Vec2::new(stage.between(-6.0, 6.0), 20.0);
            stage.emit(Look::Fire, at + shift, Vec2::new(0.0, 22.0), 0.0, 0.35);
        }
    }
}

fn move_numbers(
    mut commands: Commands,
    time: Res<Time>,
    zoom: Res<Zoom>,
    mut texts: Query<(
        Entity,
        &mut FloatingText,
        &mut Transform,
        &mut TextColor,
        &mut Visibility,
        &Children,
    )>,
    mut shadows: Query<&mut TextColor, Without<FloatingText>>,
) {
    for (entity, mut text, mut transform, mut color, mut visibility, parts) in &mut texts {
        text.age += time.delta_secs();
        if text.age < 0.0 {
            continue;
        }
        let part = text.age / NUMBER_TIME;
        if part >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        visibility.set_if_neq(Visibility::Inherited);
        // Fast at first, then almost still.
        let way = 1.0 - (1.0 - part).powi(3);
        transform.translation.x = text.at.x + text.drift * way;
        transform.translation.y = text.at.y + 20.0 * way;
        // It appears big and settles at once.
        let size = 1.0 + 0.7 * (1.0 - part * 7.0).max(0.0);
        transform.scale = Vec3::splat(zoom.scale * size);
        let strength = ((1.0 - part) * 3.0).min(1.0);
        color.0.set_alpha(strength);
        // Faster than the text, or the number would turn dark while it fades.
        for part in parts {
            if let Ok(mut shadow) = shadows.get_mut(*part) {
                shadow.0.set_alpha(strength * strength * 0.9);
            }
        }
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

    #[test]
    fn every_direction_has_its_swing() {
        for step in 0..64 {
            let way = Vec2::from_angle(step as f32 / 64.0 * TAU);
            assert_eq!(swing(SpellId::Slash, way).len(), 6);
            assert_eq!(swing(SpellId::Claw, way).len(), 6);
        }
        assert_eq!(swing(SpellId::Slash, Vec2::Y)[0], frames::SWINGS[0][24]);
    }

    #[test]
    fn only_arrows_and_orbs_arrive_late() {
        let far = Vec2::new(300.0, 0.0);
        assert!(flight_time(SpellId::Arrow, Vec2::ZERO, far) > 0.1);
        assert_eq!(flight_time(SpellId::Slash, Vec2::ZERO, far), 0.0);
        assert_eq!(flight_time(SpellId::StunningBlow, Vec2::ZERO, far), 0.0);
    }
}
