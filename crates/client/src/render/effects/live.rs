//! What is seen for as long as a replicated spell lasts. It is painted from the
//! state of the spell in every frame, and nothing of it is remembered.

use std::f32::consts::TAU;

use bevy::{platform::collections::HashSet, prelude::*};

use super::brush::{Blade, Brush, CHEST, around, chance, level, look_of, scattered, swell};
use crate::{
    actors::{Allegiance, Stance, side_of},
    combat::{
        cast::{ActiveSpell, Casting, Channeling, CombatEvent, LockedAim, step_area},
        definition::{Delivery, Look, Shape, Side},
        projectile,
        spells::SpellId,
    },
    items::catalog::Rune,
    online::LocalPlayer,
    render::{
        Drawn,
        scene::{
            PIXELS,
            effects::{Canvas, Dab, across, forms::Form, strokes::Stroke, upwards},
            pixels_of_height, turned,
        },
        sprites::Visual,
    },
    world::{grid::Map, iso::to_screen},
};

/// Seconds a meteor or an arrow takes to come down, and from how high.
const FALL_TIME: f32 = 0.45;
const FALL_HEIGHT: f32 = 8.0;
/// Seconds an arrow stays in the ground.
const STUCK: f32 = 0.9;

/// Who keeps a spell going: where they are, and how they are turned.
#[derive(Clone, Copy, Debug)]
pub(super) struct Owner {
    pub(super) at: Vec2,
    pub(super) heading: f32,
}

/// An arrow in the air, with its rune behind it.
pub(super) fn arrow(brush: &mut Brush, rune: Option<Rune>, at: Vec3, way: Vec2, size: f32) {
    let look = rune.map_or(Look::Slash, look_of);
    let ahead = level(way);
    let place = Transform::from_translation(at)
        .with_rotation(turned(way.to_angle()))
        .with_scale(Vec3::splat(1.25 * size));
    brush.solid(Form::Arrow, look, place, 0.0);
    // The tail stops at the feathers: the arrow itself stays clear.
    let feathers = at - ahead * 0.35 * size;
    match rune {
        None => brush.tail(look, at - ahead * 1.6 * size, feathers, 0.09 * size, 0.55),
        Some(_) => {
            brush.tail(
                look,
                at - ahead * 2.4 * size,
                feathers,
                (0.2 * size).min(0.27),
                0.95,
            );
        }
    }
}

/// A ball of a look in the air. `time` makes it turn.
pub(super) fn orb(brush: &mut Brush, look: Look, at: Vec3, way: Vec2, size: f32, time: f32) {
    let ahead = level(way);
    let spin = Quat::from_axis_angle(level(way.perp()), time * 11.0);
    let place = |at: Vec3, size: f32| {
        Transform::from_translation(at)
            .with_rotation(spin)
            .with_scale(Vec3::splat(size))
    };
    let back = |far: f32| at - ahead * far * size;
    match look {
        Look::Stone => {
            brush.tail(look, back(1.5), at, 0.34 * size, 0.7);
            brush.solid(Form::Rock, look, place(at, 0.75 * size), 0.0);
            for (index, way) in around(3, time * 9.0) {
                let off = level(way) * 0.42 + Vec3::Y * 0.2 * (index as f32 - 1.0);
                let small = place(back(0.35) + off * size, 0.2 * size);
                brush.solid(Form::Rock, look, small, 0.0);
            }
        }
        Look::Arcane | Look::Frost => {
            brush.tail(look, back(1.7), at, 0.26 * size, 0.9);
            let turn = turned(way.to_angle())
                * Quat::from_rotation_z(time * 8.0)
                * Quat::from_rotation_x(TAU / 4.0);
            let crystal = Transform::from_translation(at)
                .with_rotation(turn)
                .with_scale(Vec3::splat(0.95 * size));
            brush.solid(Form::Crystal, look, crystal, 0.0);
            // Two smaller ones go around it.
            for side in [0.0, TAU / 2.0] {
                let turn = time * 13.0 + side;
                let off = level(way.perp()) * turn.cos() + Vec3::Y * turn.sin();
                let small = place(back(0.2) + off * 0.38 * size, 0.32 * size);
                brush.solid(Form::Crystal, look, small, 0.0);
            }
        }
        Look::Light => {
            brush.tail(look, back(1.9), at, 0.24 * size, 0.9);
            brush.solid(Form::Orb, look, place(at, 0.3 * size), 0.0);
            let star = Dab::new(Stroke::Star, look);
            brush.face(star, at, 0.62 * size, time * 5.0);
        }
        Look::Fire => {
            brush.tail(look, back(2.0), at + ahead * 0.2 * size, 0.42 * size, 1.0);
            brush.tail(look, back(1.2), at + ahead * 0.25 * size, 0.26 * size, 1.0);
            brush.solid(Form::Orb, look, place(at, 0.36 * size), 0.0);
        }
        look => {
            brush.tail(look, back(1.6), at, 0.32 * size, 0.9);
            brush.solid(Form::Orb, look, place(at, 0.36 * size), 0.0);
        }
    }
}

/// Where a missile is, and whether it still flies.
pub(super) fn position(brush: &Brush, active: &ActiveSpell) -> Option<Vec3> {
    let def = active.spell.runic_def(active.rune);
    let (speed, _) = projectile::flight(def)?;
    (speed * active.elapsed < def.range).then(|| {
        let ground = projectile::position_at(active, active.elapsed);
        brush.aloft(ground, active.aim.direction)
    })
}

/// Paints a missile. False when it is not one, or not any more.
pub(super) fn missile(brush: &mut Brush, active: &ActiveSpell, owner: Owner) -> bool {
    let Some(at) = position(brush, active) else {
        return false;
    };
    let way = active.aim.direction;
    let time = active.elapsed;
    let look = active.spell.runic_def(active.rune).look;
    match active.spell {
        SpellId::RunicDragonArrow => dragon_arrow(brush, active.rune, at, way, time),
        SpellId::ThrownBlade => {
            let turn = time * 26.0;
            let place = Transform::from_translation(at - Vec3::Y * 0.15)
                .with_rotation(Quat::from_rotation_y(-turn))
                .with_scale(Vec3::splat(1.35));
            brush.solid(Form::Blade, look, place, 0.0);
            for side in [0.0, TAU / 2.0] {
                let blade = Blade {
                    side: -1.0,
                    ..Blade::new(Vec2::from_angle(turn + side), 0.95, 2.2)
                };
                brush.cut(look, at, blade, 0.42);
            }
        }
        SpellId::Chain => {
            let from = brush.stand(owner.at) + Vec3::Y * CHEST;
            links(brush, from, at);
            let place = Transform::from_translation(at)
                .with_rotation(turned(way.to_angle()))
                .with_scale(Vec3::splat(0.75));
            brush.solid(Form::Nail, Look::Slash, place, 0.0);
        }
        // An arrow with a rune does not turn into a ball of fire.
        spell if spell.def().look == Look::Arrow => arrow(brush, active.rune, at, way, 1.0),
        SpellId::Fireball => orb(brush, look, at, way, 1.35, time),
        _ => orb(brush, look, at, way, 1.0, time),
    }
    true
}

/// As wide as what it hits: two tails that wind around a very long arrow.
fn dragon_arrow(brush: &mut Brush, rune: Option<Rune>, at: Vec3, way: Vec2, time: f32) {
    const PARTS: usize = 28;
    let look = rune.map_or(Look::Slash, look_of);
    let ahead = level(way);
    arrow(brush, rune, at, way, 2.6);
    let long = 5.0 * (time * 7.0).min(1.0);
    for side in [0.0, TAU / 2.0] {
        let points: Vec<Vec3> = (0..=PARTS)
            .map(|part| {
                let part = part as f32 / PARTS as f32;
                let turn = part * TAU * 1.3 - time * 16.0 + side;
                let wide = 1.15 * (1.0 - part * 0.75) * (0.35 + 0.65 * (part * 4.0).min(1.0));
                at - ahead * long * (1.0 - part)
                    + level(way.perp()) * turn.cos() * wide
                    + Vec3::Y * turn.sin() * wide * 0.6
            })
            .collect();
        let dab = Dab::new(Stroke::Wisp, look).seed(side * 0.3);
        brush.canvas.ribbon(dab, &points, |_| 0.27);
    }
}

fn links(brush: &mut Brush, from: Vec3, to: Vec3) {
    let way = to - from;
    let count = (way.length() / 0.24).ceil() as usize;
    let along = Quat::from_rotation_arc(Vec3::Z, way.normalize_or(Vec3::Z));
    for index in 0..count {
        let part = (index as f32 + 0.5) / count as f32;
        // It hangs a little, and every other link is on its side.
        let sag = Vec3::NEG_Y * (part * (1.0 - part)) * 0.9;
        let turn = Quat::from_rotation_z(if index % 2 == 0 { 0.0 } else { TAU / 4.0 });
        let place = Transform::from_translation(from + way * part + sag)
            .with_rotation(along * turn)
            .with_scale(Vec3::splat(0.34));
        brush.solid(Form::Link, Look::Slash, place, 0.0);
    }
}

/// What comes down from the sky. The same places before and after the release
/// keep the first volley continuous.
fn rain(brush: &mut Brush, spell: SpellId, rune: Option<Rune>, aim: &LockedAim, elapsed: f32) {
    let count = match spell {
        SpellId::RunicSkyRain => 8,
        SpellId::SkyArrow
        | SpellId::Meteor
        | SpellId::MeteorRain
        | SpellId::Embers
        | SpellId::Bile => 1,
        _ => return,
    };
    // From the top right, so that its shadow is beside whoever is under it.
    let down = (Vec3::NEG_Y * FALL_HEIGHT - across() * 2.2).normalize();
    let def = spell.def();
    for (index, step) in def.steps.iter().enumerate() {
        let left = step.at - elapsed;
        if !(-STUCK..FALL_TIME).contains(&left) {
            continue;
        }
        let area = step_area(def, step, aim, aim.origin, aim.point);
        let Shape::Circle { radius } = area.shape else {
            continue;
        };
        for piece in 0..count {
            let offset = if count == 1 {
                Vec2::ZERO
            } else {
                let turn = (index * count + piece) as f32 * 2.4;
                let far = ((piece as f32 + 0.5) / count as f32).sqrt();
                Vec2::from_angle(turn) * radius * far
            };
            let foot = brush.stand(area.origin + offset);
            let at = foot - down * FALL_HEIGHT * (left / FALL_TIME).max(0.0);
            if def.look == Look::Arrow {
                let size = if spell == SpellId::SkyArrow {
                    2.4
                } else {
                    1.35
                };
                falling_arrow(brush, rune, at, down, size, left);
            } else if left > 0.0 {
                falling_ball(
                    brush,
                    def.look,
                    at,
                    down,
                    (radius * 0.42).max(0.45),
                    elapsed,
                );
            }
        }
    }
}

fn falling_arrow(
    brush: &mut Brush,
    rune: Option<Rune>,
    at: Vec3,
    down: Vec3,
    size: f32,
    left: f32,
) {
    let look = rune.map_or(Look::Slash, look_of);
    let place = Transform::from_translation(at - down * 0.4 * size)
        .with_rotation(Quat::from_rotation_arc(Vec3::Z, down))
        .with_scale(Vec3::splat(size));
    if left > 0.0 {
        brush.solid(Form::Arrow, look, place, 0.0);
        let (wide, alpha) = if rune.is_some() {
            (0.2, 0.9)
        } else {
            (0.09, 0.6)
        };
        // Up to the feathers: the arrow itself stays clear.
        let feathers = at - down * 0.75 * size;
        brush.tail(look, at - down * 2.6 * size, feathers, wide * size, alpha);
    } else {
        let gone = (-left / STUCK - 0.5).max(0.0) * 2.0;
        brush.solid(Form::Arrow, look, place, gone);
    }
}

fn falling_ball(brush: &mut Brush, look: Look, at: Vec3, down: Vec3, size: f32, time: f32) {
    let place = Transform::from_translation(at)
        .with_rotation(Quat::from_axis_angle(across(), time * 9.0))
        .with_scale(Vec3::splat(size * 1.5));
    if look == Look::Fire {
        // Burnt stone, with the fire that it leaves behind.
        brush.solid(Form::Rock, Look::Stone, place, 0.0);
    } else {
        brush.solid(Form::Orb, look, place, 0.0);
    }
    brush.tail(
        look,
        at - down * size * 6.5,
        at + down * size * 0.4,
        size * 1.25,
        0.95,
    );
    brush.tail(
        look,
        at - down * size * 3.6,
        at + down * size * 0.7,
        size * 0.8,
        1.0,
    );
}

/// Light that gathers in the hands of who prepares a spell, and the sign of the
/// rune where it will be.
fn coming(brush: &mut Brush, cast: &Casting, owner: Owner) {
    let def = cast.spell.runic_def(cast.rune);
    let part = cast.progress();
    let hands =
        brush.stand(owner.at) + Vec3::Y * 1.15 + level(Vec2::from_angle(owner.heading)) * 0.4;
    let look = def.look;
    if !matches!(look, Look::Arrow) || cast.rune.is_some() {
        // One that grows, and three that fall into it.
        let star = Dab::new(Stroke::Star, look);
        brush.face(star, hands, 0.15 + 0.3 * part, cast.elapsed * 3.0);
        for (index, way) in around(3, cast.elapsed * 5.0) {
            let own = (cast.elapsed * 2.6 + index as f32 * 0.37).fract();
            let off = (across() * way.x + upwards() * way.y) * 0.75 * (1.0 - own);
            let dab = Dab::new(Stroke::Star, look).alpha(own);
            brush.face(dab, hands + off, 0.13, own * 4.0);
        }
    }

    // Nobody is told where a trap is about to be hidden.
    let (Some(rune), Some(step)) = (cast.rune, def.steps.first()) else {
        return;
    };
    let is_told = def.delivery == Delivery::Area
        && cast.spell != SpellId::RunicTrap
        && !matches!(step.shape, Shape::Unit | Shape::Contact);
    if is_told {
        let area = step_area(def, step, &cast.aim, cast.aim.origin, cast.aim.point);
        let size = super::runic::sign_size(area.shape);
        let dab = Dab::new(Stroke::Sigil, look)
            .age(part)
            .alpha(0.3 + 0.5 * part);
        brush.sigil(rune, super::runic::middle(&area), size, 0.0, dab);
    }
}

/// What a spell leaves on the ground or around its caster.
pub(super) fn ground(brush: &mut Brush, active: &ActiveSpell, owner: Owner, mouth: Vec3) {
    let def = active.spell.runic_def(active.rune);
    let Some(step) = def.steps.first() else {
        return;
    };
    if super::zones::lasting(brush, active, owner.at)
        || super::runic::lasting(brush, active, owner.at)
    {
        return;
    }
    let time = active.elapsed;
    let left = (def.duration().max(step.at) - time + 0.5).clamp(0.0, 1.0);
    match (active.spell, step.shape) {
        (SpellId::FirePool, Shape::Circle { radius }) => {
            fire_pool(brush, active.aim.point, radius, time, left);
        }
        (SpellId::HolyCircle, Shape::Circle { radius }) => {
            holy_circle(brush, active.aim.point, radius, time, left);
        }
        // Small shields that go around whoever stands inside.
        (SpellId::ProtectionCircle, Shape::Circle { radius }) => {
            let center = active.aim.point;
            brush.pool(Look::Frost, center, radius, 0.4 * left);
            for (_, way) in around(8, time * 0.5) {
                let foot = brush.stand(center + way * radius * 0.93) + Vec3::Y * 0.12;
                let up = (time * 5.0).min(1.0) * left;
                let place = Transform::from_translation(foot)
                    .with_rotation(turned(way.to_angle()))
                    .with_scale(Vec3::splat(0.75 * up));
                brush
                    .canvas
                    .solid(Form::Shield, Look::Frost, place, 0.4, 0.0);
            }
        }
        // The light behind the blade while it goes around with its owner.
        (SpellId::Whirlwind, Shape::Circle { radius }) => {
            let middle = brush.stand(owner.at) + Vec3::Y * CHEST * 0.85;
            for (turn, reach) in [(0.0, radius), (TAU / 2.0, radius * 0.86)] {
                let blade = Blade::new(Vec2::from_angle(owner.heading + turn - 1.25), reach, 2.7);
                brush.cut(Look::Slash, middle, blade, 0.42);
            }
        }
        (SpellId::FireTongue, Shape::Cone { length, angle }) => {
            for index in 0..14 {
                let part = (time * 2.6 + index as f32 / 14.0).fract();
                let turn = (chance(index, 0.6) - 0.5) * angle.to_radians();
                let way = Vec2::from_angle(turn).rotate(active.aim.direction);
                let end = brush.stand(owner.at + way * length) + Vec3::Y * 0.4;
                let at = mouth.lerp(end, part);
                let dab = Dab::new(Stroke::Flame, Look::Fire)
                    .seed(chance(index, 0.2))
                    .age(part * 0.9)
                    .alpha(1.0 - part * part * 0.6);
                // The flames lie down along the breath.
                let seen = Vec2::new((end - mouth).dot(across()), (end - mouth).dot(upwards()));
                brush.face(dab, at, 0.3 + 0.65 * part, seen.to_angle() - TAU / 4.0);
            }
        }
        // What it drinks goes from the prey to its mouth.
        (SpellId::Drain, Shape::Cone { length, angle }) => {
            for index in 0..9 {
                let part = (time * 1.7 + index as f32 / 9.0).fract();
                let turn = (chance(index, 0.6) - 0.5) * angle.to_radians();
                let way = Vec2::from_angle(turn).rotate(active.aim.direction);
                let start = brush.stand(owner.at + way * length) + Vec3::Y * 0.7;
                let bend = Vec3::Y * 0.5 * (part * TAU / 2.0).sin();
                let back = start.lerp(mouth, (part - 0.3).max(0.0));
                let at = start.lerp(mouth, part) + bend;
                brush.tail(Look::Rage, back + bend * 0.7, at, 0.15, 1.0 - part * 0.4);
            }
        }
        _ => {
            super::tailor::lasting(brush, active, owner.at);
            super::armorer::lasting(brush, active, owner.at);
        }
    }
}

/// Flames that light up and go out here and there on burning ground.
pub(super) fn fire_pool(brush: &mut Brush, center: Vec2, radius: f32, time: f32, left: f32) {
    let grown = (time * 5.0).min(1.0) * left;
    brush.pool(Look::Fire, center, radius * (0.6 + 0.4 * grown), 0.6 * left);
    let count = (radius * radius) as usize + 3;
    for (index, off) in scattered(count) {
        let beat = time * (0.9 + 0.5 * chance(index, 0.1)) + chance(index, 0.8);
        let part = beat.fract();
        let foot = brush.stand(center + off * radius * 0.88);
        let tall = (0.8 + 0.6 * chance(index + beat as usize * 7, 0.4)) * grown;
        let tall = tall * (0.5 + swell(part, 0.25, 0.5));
        brush.flame(Look::Fire, foot, tall, chance(index, 0.5), part * 0.8);
    }
}

/// The signs of a look that go up from an area for as long as it lasts: few, one
/// apart from the other.
pub(super) fn embers(
    brush: &mut Brush,
    look: Look,
    center: Vec2,
    radius: f32,
    time: f32,
    left: f32,
) {
    let stroke = match look {
        Look::Light => Stroke::Plus,
        Look::Arcane => Stroke::Glyph,
        Look::Leaf => Stroke::Leaf,
        _ => Stroke::Star,
    };
    for (index, off) in scattered(radius.ceil() as usize) {
        let part = (time * 0.65 + chance(index, 0.35)).fract();
        let sway = Vec3::X * (part * 5.0 + index as f32).sin() * 0.12;
        let at = brush.stand(center + off * radius * 0.9) + Vec3::Y * (0.1 + 1.7 * part) + sway;
        let dab = Dab::new(stroke, look)
            .seed(chance(index, 0.6))
            .alpha(swell(part, 0.2, 0.5) * left);
        brush.face(dab, at, 0.22, 0.0);
    }
}

fn holy_circle(brush: &mut Brush, center: Vec2, radius: f32, time: f32, left: f32) {
    let grown = (time * 4.0).min(1.0) * left;
    brush.pool(Look::Light, center, radius, 0.55 * grown);
    for (index, way) in around(6, time * 0.35) {
        let foot = brush.stand(center + way * radius * 0.9);
        let shimmer = 0.45 + 0.2 * (time * 3.0 + index as f32 * 2.1).sin();
        brush.beam(Look::Light, foot, 0.3, 2.2 * grown, shimmer * left);
    }
    embers(brush, Look::Light, center, radius, time, left);
}

type Caster = (
    &'static Drawn,
    Option<&'static Visual>,
    Option<&'static Channeling>,
);

pub(super) fn draw_live(
    (map, time): (Res<Map>, Res<Time>),
    mut canvas: ResMut<Canvas>,
    mut events: MessageReader<CombatEvent>,
    active: Query<(Entity, &ActiveSpell)>,
    casts: Query<(&Casting, &Drawn, Option<&Visual>)>,
    casters: Query<Caster>,
    me: Query<Allegiance, With<LocalPlayer>>,
    stances: Query<Allegiance>,
    mut stopped: Local<HashSet<Entity>>,
) {
    // A hit can arrive before the despawn. Its direction identifies a fan member.
    stopped.retain(|entity| active.contains(*entity));
    for event in events.read() {
        if let CombatEvent::Step {
            caster,
            spell,
            rune,
            area,
            ..
        } = *event
            && matches!(
                spell.runic_def(rune).delivery,
                Delivery::Projectile { pierces: false, .. }
            )
        {
            for (entity, flight) in &active {
                if flight.caster == caster
                    && flight.spell == spell
                    && flight.aim.direction == area.direction
                {
                    stopped.insert(entity);
                }
            }
        }
    }

    let mut brush = Brush {
        canvas: &mut canvas,
        map: &map,
        now: time.elapsed_secs(),
    };
    for (cast, drawn, visual) in &casts {
        let owner = Owner {
            at: drawn.0,
            heading: visual.map_or(cast.aim.direction.to_angle(), Visual::heading),
        };
        coming(&mut brush, cast, owner);
        rain(
            &mut brush,
            cast.spell,
            cast.rune,
            &cast.aim,
            -cast.remaining(),
        );
    }
    let me = me.single().ok().map(Stance::from);
    for (entity, spell) in &active {
        if stopped.contains(&entity) {
            continue;
        }
        // The ground of the enemies is a little stronger than that of the others.
        brush.canvas.is_hostile = me
            .zip(stances.get(spell.caster).ok().map(Stance::from))
            .is_some_and(|(me, other)| side_of(me, other) == Side::Hostile);
        let found = casters.get(spell.caster).ok();
        let owner = Owner {
            at: found.map_or(spell.aim.origin, |(drawn, ..)| drawn.0),
            heading: found
                .and_then(|(_, visual, _)| visual)
                .map_or(spell.aim.direction.to_angle(), Visual::heading),
        };
        if missile(&mut brush, spell, owner) {
            continue;
        }
        let goes_on = !spell.spell.runic_def(spell.rune).is_channelled()
            || found
                .and_then(|(_, _, channel)| channel)
                .is_some_and(|channel| channel.cast == spell.cast);
        if goes_on {
            let mouth = found
                .and_then(|(_, visual, _)| visual)
                .map_or(Vec3::Y * CHEST, mouth_of);
            let mouth = brush.stand(owner.at) + mouth;
            ground(&mut brush, spell, owner, mouth);
            rain(
                &mut brush,
                spell.spell,
                spell.rune,
                &spell.aim,
                spell.elapsed,
            );
        }
    }
    brush.canvas.is_hostile = false;
}

/// From the feet to where the fire comes out, in metres. The pictures tell it on
/// the screen: the scene needs to know how high it is.
pub(super) fn mouth_of(visual: &Visual) -> Vec3 {
    let way = Vec2::from_angle(visual.heading());
    let seen = visual.mouth();
    // Along the way they look, as far as it is seen across the pictures.
    let along = to_screen(way);
    let far = if along.x.abs() > 0.25 * PIXELS {
        seen.x / along.x
    } else {
        0.6
    }
    .clamp(0.3, 2.6);
    let high = (seen.y - far * along.y) / pixels_of_height();
    level(way) * far + Vec3::Y * high.clamp(0.5, 3.4)
}
