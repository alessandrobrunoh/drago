//! What a spell shows at each of its steps.

use std::f32::consts::TAU;

use bevy::{platform::collections::HashMap, prelude::*};

use super::{
    FLIGHT_HEIGHT, Particle,
    stage::{Stage, swing},
};
use crate::{
    actors::ActorKind,
    combat::{
        cast::CombatEvent,
        definition::{AttackDef, Look, Motion, Shape},
        projectile,
        shapes::Area,
        spells::SpellId,
        stats::Stat,
        status::Statuses,
    },
    items::inventory::Held,
    mounts::Riding,
    render::{
        Drawn, Shake,
        atlas::Frame,
        frames,
        sprites::{Visual, attack_of},
    },
    world::iso::{LAYER_EFFECT, to_screen},
};

pub(super) fn attack_picture(attack: AttackDef, direction: Vec2) -> &'static [Frame] {
    match attack.look {
        Look::Slash => swing(SpellId::Slash, direction),
        look => super::stage::flight_frames(look, to_screen(direction)),
    }
}

type Striker = (
    &'static Drawn,
    &'static ActorKind,
    Option<&'static Held>,
    Option<&'static Riding>,
    Option<&'static Statuses>,
);

pub(super) fn show_attacks(
    mut stage: Stage,
    mut events: MessageReader<CombatEvent>,
    characters: Query<Striker>,
) {
    for event in events.read() {
        let CombatEvent::Attacked { source, target } = *event else {
            continue;
        };
        let (Ok((from, kind, held, riding, statuses)), Ok((to, ..))) =
            (characters.get(source), characters.get(target))
        else {
            continue;
        };
        let Some(attack) = attack_of(*kind, held, riding) else {
            continue;
        };
        // Leave room for equipment bonuses, private to the wearer.
        let speed = statuses.map_or(1.0, |s| s.multiplier(Stat::AttackSpeed));
        let life = (attack.every * 0.6 / speed.max(1.0)).min(0.24);
        let source = stage.map.to_screen(from.0);
        if attack.look == Look::Slash {
            let frames = attack_picture(attack, to.0 - from.0);
            stage.play(frames, source, LAYER_EFFECT, life, 0.0);
        } else {
            let target = stage.map.to_screen(to.0);
            stage.fly(attack.look, source, target, life);
        }
    }
}

pub(super) fn show_movements(
    mut stage: Stage,
    mut events: MessageReader<CombatEvent>,
    characters: Query<(Entity, &Drawn)>,
    mut previous: Local<HashMap<Entity, Vec2>>,
) {
    for event in events.read() {
        let CombatEvent::Released {
            caster,
            spell,
            rune,
        } = *event
        else {
            continue;
        };
        let Ok((_, drawn)) = characters.get(caster) else {
            continue;
        };
        match spell.runic_def(rune).motion {
            Some(Motion::Blink { .. }) => {
                let from = previous.get(&caster).copied().unwrap_or(drawn.0);
                for at in [from, drawn.0] {
                    let at = stage.map.to_screen(at);
                    match spell {
                        SpellId::Emerge => super::ambush::vanish(&mut stage, at),
                        SpellId::FireLeap => super::forge::vanish(&mut stage, at),
                        _ => stage.play(&frames::PILLAR[0], at, LAYER_EFFECT, 0.32, 0.0),
                    }
                }
            }
            Some(Motion::Dash { .. } | Motion::Dodge { .. }) => {
                let at = stage.map.to_screen(drawn.0);
                stage.burst(Look::Stone, at, 6, 50.0);
            }
            None => {}
        }
    }
    previous.clear();
    previous.extend(characters.iter().map(|(entity, drawn)| (entity, drawn.0)));
}

pub(super) fn show_steps(
    mut stage: Stage,
    mut events: MessageReader<CombatEvent>,
    casters: Query<&Visual>,
    mut shake: ResMut<Shake>,
) {
    for event in events.read() {
        if let CombatEvent::Burst { at, radius, .. } = *event {
            let at = stage.map.to_screen(at);
            stage.wave(Look::Rage, at, radius);
            stage.burst(Look::Fire, at, 10, 85.0);
            continue;
        }
        let CombatEvent::Step {
            caster,
            spell,
            area,
            from,
            at,
            rune,
        } = *event
        else {
            continue;
        };
        let def = spell.runic_def(rune);
        let look = def.look;
        let source = stage.map.to_screen(from);
        let target = stage.map.to_screen(at);
        let chest = Vec2::new(0.0, FLIGHT_HEIGHT);
        let hits_on_its_own =
            projectile::flight(def).is_some() || projectile::front(def, 0.0).is_some();
        // What stays on the ground has the rune in it already.
        if let Some(rune) = rune
            && !hits_on_its_own
            && !super::runic::is_lasting(spell)
        {
            stage.rune_mark(rune, stage.map.to_screen(super::runic::middle(&area)), 0.55);
        }
        if !hits_on_its_own && super::runic::step(&mut stage, spell, rune, &area, target) {
            match spell {
                SpellId::RunicCataclysm | SpellId::RunicGrip => shake.add(0.6),
                SpellId::RunicTidalPull | SpellId::RunicOverhead => shake.add(0.3),
                _ => {}
            }
            continue;
        }
        // Each branch of weapons draws its own spells, and so does the armor.
        if super::weight::show(&mut stage, spell, &area, source, target)
            || super::tailor::show(&mut stage, spell, &area, source, target)
            || super::armorer::show(&mut stage, spell, &area, source, target)
            || super::forge::show(&mut stage, spell, &area, source, target)
            || super::ambush::show(&mut stage, spell, &area, source + chest, target + chest)
            || super::wild::show(&mut stage, spell, &area, source, target)
        {
            continue;
        }
        // Whoever a wave reaches is told on its own, as with projectiles.
        if hits_on_its_own {
            stage.hit(look, target + chest, 0.0);
            stage.burst(look, target + chest, 5, 65.0);
            continue;
        }
        if super::dawn::step(&mut stage, spell, &area, target)
            || super::steel::show(&mut stage, spell, &area)
        {
            continue;
        }
        // The persistent picture already covers each tick, including empty ones.
        if def.is_channelled()
            || matches!(
                spell,
                SpellId::FireWall | SpellId::FirePool | SpellId::ProtectionCircle
            )
        {
            continue;
        }
        match (area.shape, look) {
            (Shape::Unit, _) if super::flight_time(spell, source, target) > 0.0 => {
                stage.fly(look, source, target, f32::INFINITY);
            }
            (Shape::Contact, _) | (Shape::Unit, Look::Slash) => {
                stage.hit(look, target + chest, 0.0);
                stage.burst(look, target + chest, 12, 80.0);
            }
            (Shape::Unit, _) => {
                if matches!(
                    spell,
                    SpellId::Heal | SpellId::HolyTouch | SpellId::Purify | SpellId::Sprout
                ) {
                    let layer = stage.map.depth(at) + 0.05;
                    stage.play(&frames::PILLAR[0], target, layer, 0.5, 0.0);
                } else {
                    stage.wave(look, target, 1.6);
                }
                stage.rise(look, target, 12);
            }
            (Shape::Cone { length, angle }, Look::Fire) => {
                let mouth = casters.get(caster).map_or(chest, Visual::mouth);
                breathe_fire(&mut stage, &area, source + mouth, length, angle);
            }
            (Shape::Cone { length, angle }, Look::Stone) => {
                raise_dust(&mut stage, &area, length, angle);
            }
            (Shape::Cone { length, angle }, Look::Dark) => {
                shed_dust(&mut stage, &area, length, angle);
            }
            (Shape::Cone { length, angle }, _) => {
                let frames = swing(spell, area.direction);
                stage.play(frames, source, LAYER_EFFECT, 0.24, 0.0);
                for _ in 0..7 {
                    let turn = (stage.rng.0.unit() - 0.5) * angle.to_radians();
                    let way = Vec2::from_angle(turn).rotate(area.direction);
                    let end = area.origin + way * length * 0.85;
                    let place = stage.map.to_screen(end) + chest * 0.6;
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
                    let place = stage.map.to_screen(area.origin + way * radius * 0.25);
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
                stage.wave(look, target, radius);
                if look == Look::Arrow {
                    stage.hit(look, target, 0.0);
                    continue;
                }
                for _ in 0..(radius * 6.0) as usize {
                    let point = stage.point_in(&area);
                    let place = stage.map.to_screen(point);
                    let speed = Vec2::new(0.0, stage.between(8.0, 32.0));
                    let life = stage.between(0.4, 0.8);
                    stage.emit(look, place, speed, 0.0, life);
                }
            }
            (Shape::Line { .. } | Shape::Wall { .. } | Shape::Path { .. }, _) => {
                for _ in 0..24 {
                    let point = stage.point_in(&area);
                    let place = stage.map.to_screen(point) + chest * 0.7;
                    let speed = to_screen(area.direction) * 1.5;
                    stage.emit(look, place, speed, 0.0, 0.35);
                }
            }
        }
        match spell {
            SpellId::MeteorRain
            | SpellId::Meteor
            | SpellId::TailSweep
            | SpellId::Earthquake
            | SpellId::SnuffingWings => {
                shake.add(0.8);
            }
            SpellId::Roar => shake.add(1.0),
            SpellId::FireBreath => shake.add(0.4),
            SpellId::Flame | SpellId::WingBeat | SpellId::Gale => shake.add(0.2),
            SpellId::StunningBlow | SpellId::Rupture => shake.add(0.5),
            _ => {}
        }
    }
}

/// A gust that sweeps the ground up to the end of its cone.
fn raise_dust(stage: &mut Stage, area: &Area, length: f32, angle: f32) {
    for index in 0..40 {
        let turn = (stage.rng.0.unit() - 0.5) * angle.to_radians();
        let way = Vec2::from_angle(turn).rotate(area.direction);
        let life = stage.between(0.3, 0.5);
        let end = area.origin + way * length * stage.between(0.6, 1.0);
        let end = stage.map.to_screen(end);
        let start = stage.map.to_screen(area.origin + way * 0.6) + Vec2::new(0.0, 5.0);
        let wait = stage.between(0.0, 0.1);
        let frames: &[Frame] = if index % 3 == 0 {
            &frames::SPARKS[Look::Stone as usize]
        } else {
            &frames::DUST[0]
        };
        stage.spawn(Particle {
            at: start,
            velocity: (end - start) / life,
            pull: 0.0,
            age: -wait,
            life,
            frames,
        });
    }
}

/// The dust of the wings of a moth: a slow cloud that hangs in the air.
fn shed_dust(stage: &mut Stage, area: &Area, length: f32, angle: f32) {
    for index in 0..(length * 7.0) as usize {
        let turn = (stage.rng.0.unit() - 0.5) * angle.to_radians();
        let way = Vec2::from_angle(turn).rotate(area.direction);
        let life = stage.between(0.45, 0.8);
        let end = area.origin + way * length * stage.between(0.35, 1.0);
        let lift = Vec2::new(0.0, stage.between(4.0, 16.0));
        let end = stage.map.to_screen(end) + lift;
        let start = stage.map.to_screen(area.origin + way * 0.5) + Vec2::new(0.0, FLIGHT_HEIGHT);
        let wait = stage.between(0.0, 0.2);
        let frames: &[Frame] = if index % 3 == 0 {
            &frames::DUST[0]
        } else {
            &frames::SPARKS[Look::Dark as usize]
        };
        stage.spawn(Particle {
            at: start,
            velocity: (end - start) / life,
            pull: 0.0,
            age: -wait,
            life,
            frames,
        });
    }
}

/// A stream of flames that lasts until the next step of the breath.
fn breathe_fire(stage: &mut Stage, area: &Area, mouth: Vec2, length: f32, angle: f32) {
    for index in 0..78 {
        let turn = (stage.rng.0.unit() - 0.5) * angle.to_radians();
        let way = Vec2::from_angle(turn).rotate(area.direction);
        let life = stage.between(0.35, 0.6);
        let end = area.origin + way * length * stage.between(0.7, 1.05);
        let end = stage.map.to_screen(end);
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
