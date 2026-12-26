//! What a spell shows at each of its steps.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{
    FALL_TIME, FLIGHT_HEIGHT, Falling, Particle,
    stage::{Stage, swing},
};
use crate::{
    combat::{
        cast::{Casting, CombatEvent, step_area},
        definition::{Look, Shape, Targeting},
        shapes::Area,
        spells::SpellId,
    },
    render::{
        Drawn, Shake,
        atlas::{Frame, Sheet},
        frames,
        sprites::Visual,
    },
    state::AppState,
    world::iso::{LAYER_EFFECT, to_screen},
};

pub(super) fn show_steps(
    mut stage: Stage,
    mut events: MessageReader<CombatEvent>,
    casters: Query<&Visual>,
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
        let source = stage.map.to_screen(from);
        let target = stage.map.to_screen(at);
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
                    let layer = stage.map.depth(at) + 0.05;
                    stage.play(&frames::PILLAR[0], target, layer, 0.5, 0.0);
                } else if spell != SpellId::Regeneration {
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
                if look != Look::Arrow {
                    stage.wave(look, target, radius);
                }
                for _ in 0..(radius * 6.0) as usize {
                    let point = stage.point_in(&area);
                    let place = stage.map.to_screen(point);
                    let speed = Vec2::new(0.0, stage.between(8.0, 32.0));
                    let life = stage.between(0.4, 0.8);
                    stage.emit(look, place, speed, 0.0, life);
                }
            }
            (Shape::Line { length, .. }, _) => {
                let end = area.origin + area.direction * length;
                let end = stage.map.to_screen(end);
                stage.fly(look, source, end);
                for _ in 0..24 {
                    let point = stage.point_in(&area);
                    let place = stage.map.to_screen(point) + chest * 0.7;
                    let speed = to_screen(area.direction) * 1.5;
                    stage.emit(Look::Light, place, speed, 0.0, 0.35);
                }
            }
        }
        match spell {
            SpellId::MeteorRain | SpellId::TailSweep => shake.add(0.8),
            SpellId::Roar => shake.add(1.0),
            SpellId::FireBreath => shake.add(0.4),
            SpellId::Flame | SpellId::WingBeat => shake.add(0.2),
            SpellId::StunningBlow => shake.add(0.5),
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

/// Meteors and rains of arrows start to fall during the cast, to land on time.
pub(super) fn prepare_falls(
    mut stage: Stage,
    casters: Query<(Entity, &Casting, &Drawn), Added<Casting>>,
) {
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
                let to = stage.map.to_screen(to);
                stage.commands.spawn((
                    Falling {
                        to,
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
