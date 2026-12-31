//! What a spell shows at each of its steps.

use std::f32::consts::TAU;

use bevy::{platform::collections::HashMap, prelude::*};

use super::{
    armorer::bristle,
    brush::{Blade, CHEST, chance, level},
    live::mouth_of,
    runic::vanish,
    stage::Stage,
    steel::gash,
    swarm::Mote,
};
use crate::{
    actors::ActorKind,
    combat::{
        cast::CombatEvent,
        definition::{Look, Motion, Shape},
        projectile,
        shapes::Area,
        spells::SpellId,
        stats::Stat,
        status::Statuses,
    },
    items::{catalog::Rune, inventory::Held},
    mounts::Riding,
    render::{
        Drawn, Shake,
        scene::effects::{Dab, strokes::Stroke},
        sprites::{Visual, attack_of},
    },
};

type Striker = (
    &'static Drawn,
    &'static ActorKind,
    Option<&'static Held>,
    Option<&'static Riding>,
    Option<&'static Statuses>,
);

/// Metres from who strikes to the end of the picture of a blow.
const SWING_REACH: f32 = 1.9;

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
        if !stage.sees(from.0, 3.0) {
            continue;
        }
        if attack.look == Look::Slash {
            let way = (to.0 - from.0).normalize_or(Vec2::X);
            let beat = stage.swarm.beat(source, SpellId::Slash, 4.0);
            let blade = Blade {
                side: if beat % 2 == 0 { 1.0 } else { -1.0 },
                tilt: 0.3,
                ..Blade::new(way, SWING_REACH, 1.8)
            };
            stage.cut(Look::Slash, source, from.0, blade);
        } else {
            // Leave room for equipment bonuses, private to the wearer.
            let speed = statuses.map_or(1.0, |it| it.multiplier(Stat::AttackSpeed));
            let life = (attack.every * 0.6 / speed.max(1.0)).min(0.24);
            stage.fly(attack.look, from.0, to.0, life);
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
        let def = spell.runic_def(rune);
        match def.motion {
            Some(Motion::Blink { .. }) => {
                let from = previous.get(&caster).copied().unwrap_or(drawn.0);
                vanish(&mut stage, def.look, from);
                if from.distance(drawn.0) > 0.5 {
                    vanish(&mut stage, def.look, drawn.0);
                }
            }
            Some(Motion::Dash { .. } | Motion::Dodge { .. }) => {
                stage.dust(Look::Stone, drawn.0, 0.8, 7);
            }
            None => {}
        }
    }
    previous.clear();
    previous.extend(characters.iter().map(|(entity, drawn)| (entity, drawn.0)));
}

/// How much the ground shakes under the strongest ones.
fn shake_of(spell: SpellId) -> f32 {
    match spell {
        SpellId::Roar => 1.0,
        SpellId::MeteorRain | SpellId::Meteor | SpellId::TailSweep | SpellId::SnuffingWings => 0.8,
        SpellId::RunicCataclysm | SpellId::RunicGrip => 0.6,
        SpellId::StunningBlow | SpellId::Rupture => 0.5,
        SpellId::FireBreath => 0.4,
        SpellId::RunicTidalPull | SpellId::RunicOverhead => 0.3,
        SpellId::Flame | SpellId::WingBeat | SpellId::Gale => 0.2,
        _ => 0.0,
    }
}

/// A step of a spell, as the rules tell it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Happened {
    pub(super) caster: Entity,
    pub(super) spell: SpellId,
    pub(super) rune: Option<Rune>,
    pub(super) area: Area,
    pub(super) from: Vec2,
    pub(super) at: Vec2,
    /// From the feet of the caster to where fire comes out.
    pub(super) mouth: Vec3,
}

pub(super) fn show_steps(
    mut stage: Stage,
    mut events: MessageReader<CombatEvent>,
    casters: Query<&Visual>,
    mut shake: ResMut<Shake>,
) {
    for event in events.read() {
        match *event {
            CombatEvent::Burst { at, radius, .. } => stage.blast(Look::Fire, at, radius),
            CombatEvent::Step {
                caster,
                spell,
                area,
                from,
                at,
                rune,
            } => {
                shake.add(shake_of(spell));
                let mouth = casters.get(caster).map_or(Vec3::Y * CHEST, mouth_of);
                let happened = Happened {
                    caster,
                    spell,
                    rune,
                    area,
                    from,
                    at,
                    mouth,
                };
                if stage.sees(at, 14.0) || stage.sees(from, 14.0) {
                    show_step(&mut stage, happened);
                }
            }
            _ => {}
        }
    }
}

pub(super) fn show_step(stage: &mut Stage, happened: Happened) {
    let Happened {
        caster,
        spell,
        rune,
        area,
        from,
        at,
        ..
    } = happened;
    // The defences have their live pictures, and their pulses add nothing.
    if super::zones::is_zone(spell) {
        return;
    }
    let def = spell.runic_def(rune);
    let look = def.look;
    // Whoever a missile or a wave reaches is told on their own.
    if projectile::flight(def).is_some() || projectile::front(def, 0.0).is_some() {
        match area.shape {
            Shape::Circle { radius } => stage.blast(look, area.origin, radius),
            _ => {
                let look = rune.map_or(look, super::brush::look_of);
                stage.hit(look, stage.chest(at));
            }
        }
        return;
    }
    let beat = stage.swarm.beat(
        caster,
        spell,
        if spell == SpellId::RunicDance {
            4.5
        } else {
            0.6
        },
    );
    // Each branch of weapons draws its own spells, and so does the armor.
    if super::runic::step(stage, spell, rune, &area, (caster, at), beat)
        || super::tailor::show(stage, spell, &area, caster, [from, at])
        || super::armorer::show(stage, spell, &area, caster, [from, at])
        || super::steel::show(stage, spell, &area, caster)
    {
        return;
    }
    // The persistent picture already covers each tick, including empty ones.
    if def.is_channelled() || matches!(spell, SpellId::FirePool | SpellId::ProtectionCircle) {
        return;
    }
    if strengthens(stage, spell, look, caster, at) {
        return;
    }
    match (area.shape, look) {
        (Shape::Unit, _) if super::flight_time(spell, from, at) > 0.0 => {
            stage.fly(look, from, at, f32::INFINITY);
        }
        (Shape::Contact, _) | (Shape::Unit, Look::Slash | Look::Stone) => {
            blow(stage, spell, look, from, at);
        }
        (Shape::Unit, _) => {
            stage.wave(look, at, 1.5);
            stage.rise(look, at, 12);
        }
        (Shape::Cone { length, angle }, Look::Fire) => {
            breathe_fire(stage, &happened, length, angle.to_radians());
        }
        (Shape::Cone { length, angle }, Look::Stone) => {
            beat_wings(stage, &area, length, angle.to_radians());
        }
        (Shape::Cone { length, angle }, Look::Dark) => {
            shed_dust(stage, &area, length, angle.to_radians());
        }
        (Shape::Cone { length, angle }, _) => {
            swing(stage, &happened, length, angle.to_radians());
        }
        (Shape::Circle { radius }, Look::Rage) => {
            stage.shout(look, caster, area.origin, radius.min(5.0));
            stage.blast(look, area.origin, radius);
        }
        // Gifts for the whole group rain on everybody.
        (Shape::Circle { radius }, Look::Light | Look::Frost) if spell != SpellId::HolyCircle => {
            stage.wave(look, area.origin, radius);
            stage.shower(look, area.origin, radius * 0.9, (radius * 2.0) as usize);
            stage.pillar(look, at, 0.4);
        }
        (Shape::Circle { .. }, Look::Light) => stage.rise(look, area.origin, 4),
        (Shape::Circle { radius }, _) => {
            stage.blast(look, area.origin, radius);
            if matches!(spell, SpellId::Meteor | SpellId::MeteorRain) {
                stage.crack(Look::Stone, area.origin, radius * 0.9, 1.6);
                stage.spray(
                    Look::Stone,
                    stage.stand(area.origin) + Vec3::Y * 0.4,
                    9,
                    6.5,
                );
            }
        }
        (Shape::Line { length, width } | Shape::Path { length, width }, _) => {
            cleave(stage, look, &area, length, width);
        }
        (Shape::Wall { .. }, _) => {
            for _ in 0..12 {
                let point = stage.point_in(&area);
                stage.throw(look, stage.chest(point), Vec3::Y * 2.0, 1.0);
            }
        }
    }
}

/// What makes somebody stronger, or heals them: each has a gesture of its own
/// around the body. False for the others.
fn strengthens(stage: &mut Stage, spell: SpellId, look: Look, caster: Entity, at: Vec2) -> bool {
    match spell {
        SpellId::Heal | SpellId::HolyTouch | SpellId::Purify => {
            stage.pillar(Look::Light, at, 0.42);
            stage.wave(Look::Light, at, 1.2);
            stage.rise(
                Look::Light,
                at,
                if spell == SpellId::HolyTouch { 5 } else { 10 },
            );
            if spell == SpellId::Purify {
                stage.shower(Look::Light, at, 0.8, 5);
            }
        }
        SpellId::HolyShield => {
            stage.act(at, 0.8, |brush, at, part| {
                let left = ((1.0 - part) * 2.0).min(1.0);
                let half = 1.05 + 0.7 * (1.0 - (part * 5.0).min(1.0)).powi(2);
                let middle = brush.stand(at) + Vec3::Y * CHEST;
                let dab = Dab::new(Stroke::Bubble, Look::Light).alpha(left);
                brush.face(dab, middle, half, 0.0);
            });
            stage.rise(Look::Light, at, 5);
        }
        SpellId::ArcaneShield => {
            stage.wrap(Look::Frost, caster, at);
            stage.gather(Look::Frost, caster, at);
        }
        SpellId::StoneSkin | SpellId::HeavyStep => {
            stage.gather(Look::Stone, caster, at);
            stage.after(0.45, |stage| {
                stage.flash(Look::Stone, stage.chest(at), 0.7);
                stage.dust(Look::Stone, at, 0.8, 7);
            });
        }
        SpellId::Spikes | SpellId::CounterBeat => {
            bristle(stage, look, caster, at);
            stage.wave(look, at, 1.3);
        }
        SpellId::WarCry | SpellId::FuriousBlade | SpellId::Bloodthirst | SpellId::Adrenaline => {
            // The fury goes up all around the body, faster and faster.
            stage.act_on(caster, at, 0.7, move |brush, at, part| {
                for index in 0..6 {
                    let turn = index as f32 / 6.0 * TAU + part * 4.0;
                    let foot = at + Vec2::from_angle(turn) * 0.5;
                    let foot = brush.stand(foot);
                    let tall = 0.75 + 0.7 * super::brush::swell(part, 0.3, 0.5);
                    brush.flame(look, foot, tall, chance(index, 0.3), part * 0.8);
                }
            });
            stage.wave(look, at, 1.5);
            stage.rise(look, at, 10);
            if spell == SpellId::WarCry {
                stage.shout(look, caster, at, 2.4);
            }
        }
        SpellId::Sprint | SpellId::QuickHand => {
            stage.dust(Look::Stone, at, 0.7, 5);
            stage.wave(look, at, 1.2);
            stage.rise(look, at, 9);
        }
        _ => return false,
    }
    true
}

/// One blow on one person.
fn blow(stage: &mut Stage, spell: SpellId, look: Look, from: Vec2, at: Vec2) {
    let chest = stage.chest(at);
    let way = (at - from).normalize_or(Vec2::X);
    let is_heavy = matches!(spell, SpellId::HeavyBlow | SpellId::StunningBlow);
    let reach = from.distance(at).clamp(1.2, 2.8) + 0.3;
    match spell {
        SpellId::Thrust => {
            stage.act(from, 0.24, move |brush, at, part| {
                let hand = brush.stand(at) + Vec3::Y * CHEST;
                let out = (part * 3.0).min(1.0);
                let dab = Dab::new(Stroke::Needle, look)
                    .alpha(1.0 - part * part)
                    .pull(0.5);
                let tip = hand + level(way) * reach * out;
                brush.canvas.streak(dab, hand, tip, 0.24);
            });
            stage.after(0.07, |stage| gash(stage, at));
        }
        _ if is_heavy => {
            // From above, and the ground feels it too.
            stage.act(from, 0.3, move |brush, at, part| {
                let middle = brush.stand(at) + Vec3::Y * CHEST * 0.9;
                brush.chop(Look::Slash, middle, way, reach, part);
            });
            stage.after(0.09, |stage| {
                stage.flash(Look::Slash, chest, 1.0);
                stage.crack(Look::Stone, at, 1.2, 1.0);
                stage.wave(Look::Stone, at, 1.5);
                stage.dust(Look::Stone, at, 1.0, 8);
                stage.spray(Look::Stone, stage.stand(at) + Vec3::Y * 0.2, 8, 5.0);
            });
            return;
        }
        _ => {}
    }
    stage.hit(look, chest);
}

/// A wide blow with a blade, or with claws.
fn swing(stage: &mut Stage, happened: &Happened, length: f32, angle: f32) {
    let Happened {
        caster,
        spell,
        area,
        ..
    } = *happened;
    let look = spell.def().look;
    let blade = Blade::new(area.direction, length, angle);
    if matches!(spell, SpellId::Claw | SpellId::CubClaw) {
        // Three claws, one beside the other.
        for (reach, wait) in [(1.0, 0.0), (0.82, 0.03), (0.64, 0.06)] {
            let blade = Blade {
                reach: length * reach,
                tilt: 0.35,
                ..blade
            };
            stage.after(wait, |stage| {
                stage.cut(Look::Rage, caster, area.origin, blade);
            });
        }
        return;
    }
    stage.cut(look, caster, area.origin, blade);
}

/// A cut that goes on beyond the blade, along a line.
fn cleave(stage: &mut Stage, look: Look, area: &Area, length: f32, width: f32) {
    let way = area.direction;
    stage.act(area.origin, 0.36, move |brush, at, part| {
        let far = length * (1.0 - (1.0 - part).powi(2));
        let middle = brush.aloft(at + way * (far - width).max(0.0), way);
        let ways = [level(way), (Vec3::Y + level(way.perp()) * 0.45).normalize()];
        let dab = Dab::new(Stroke::Cut, look)
            .age(0.3)
            .alpha(((1.0 - part) * 2.0).min(1.0))
            .pull(0.5);
        let reach = [width * 0.5, width * 1.15];
        brush.canvas.sweep(dab, middle, ways, [1.3, -0.75], reach);
    });
    for share in [0.2, 0.5, 0.8] {
        let place = area.origin + way * length * share;
        stage.after(share * 0.2, |stage| {
            stage.dust(Look::Stone, place, 0.5, 2);
        });
    }
    stage.crack(
        Look::Stone,
        area.origin + way * length * 0.6,
        width * 0.9,
        0.9,
    );
}

/// A gust that sweeps the ground up to the end of its cone.
fn beat_wings(stage: &mut Stage, area: &Area, length: f32, angle: f32) {
    let way = area.direction;
    stage.act(area.origin, 0.5, move |brush, at, part| {
        let far = length * (0.15 + 0.85 * (1.0 - (1.0 - part).powi(2)));
        let middle = brush.stand(at) + Vec3::Y * 0.4;
        for back in [0.0, 0.3] {
            let reach = far * (1.0 - back);
            let dab = Dab::new(Stroke::Cut, Look::Slash).age(0.3 + part * 0.7);
            let ways = [level(way), level(way.perp())];
            let turns = [-angle * 0.46, angle * 0.46];
            let reach = [reach * 0.8, reach];
            brush.canvas.sweep(dab, middle, ways, turns, reach);
        }
    });
    for index in 0..stage.room(length as usize + 2) {
        let turn = (stage.between(0.0, 1.0) - 0.5) * angle;
        let way = Vec2::from_angle(turn).rotate(area.direction);
        let life = stage.between(0.4, 0.65);
        let far = length * stage.between(0.6, 1.0);
        let at = stage.stand(area.origin + way * 0.6) + Vec3::Y * 0.25;
        let mut puff = Mote::new(Stroke::Smoke, Look::Stone, at, life);
        puff.velocity = level(way) * far / life + Vec3::Y * 0.5;
        puff.size = [0.2, 0.7];
        puff.dab = puff.dab.seed(chance(index, 0.2));
        let wait = stage.between(0.0, 0.12);
        stage.after(wait, |stage| stage.add_mote(puff));
    }
}

/// The dust of the wings of a moth: a slow cloud that hangs in the air.
fn shed_dust(stage: &mut Stage, area: &Area, length: f32, angle: f32) {
    for index in 0..stage.room((length * 1.8) as usize) {
        let turn = (stage.between(0.0, 1.0) - 0.5) * angle;
        let way = Vec2::from_angle(turn).rotate(area.direction);
        let life = stage.between(0.7, 1.1);
        let far = length * stage.between(0.35, 1.0);
        let at = stage.chest(area.origin + way * 0.5);
        let is_cloud = index % 2 == 0;
        let stroke = if is_cloud {
            Stroke::Smoke
        } else {
            Stroke::Star
        };
        let mut mote = Mote::new(stroke, Look::Dark, at, life);
        // The air stops it, so it needs more speed to get there.
        mote.velocity = level(way) * far * 2.6 + Vec3::Y * stage.between(-0.8, 0.4);
        mote.drag = 2.4;
        mote.spin = stage.between(-1.0, 1.0);
        if is_cloud {
            mote.size = [0.25, 0.8];
            mote.dab = mote.dab.seed(chance(index, 0.6));
        } else {
            mote.size = [0.32, 0.2];
        }
        let wait = stage.between(0.0, 0.2);
        stage.after(wait, |stage| stage.add_mote(mote));
    }
}

/// A stream of flames that lasts until the next step of the breath.
fn breathe_fire(stage: &mut Stage, happened: &Happened, length: f32, angle: f32) {
    let area = happened.area;
    let mouth = stage.stand(happened.from) + happened.mouth;
    // Few: whoever stands in the fire has to be seen.
    for index in 0..stage.room((length * 3.0) as usize) {
        let turn = (stage.between(0.0, 1.0) - 0.5) * angle;
        let way = Vec2::from_angle(turn).rotate(area.direction);
        let life = stage.between(0.4, 0.62);
        let far = length * stage.between(0.75, 1.02);
        let end = stage.stand(area.origin + way * far) + Vec3::Y * 0.3;
        let is_ember = index % 4 == 0;
        let is_smoke = index % 7 == 3;
        let stroke = if is_ember {
            Stroke::Needle
        } else {
            Stroke::Smoke
        };
        let mut mote = Mote::new(stroke, Look::Fire, mouth, life);
        mote.velocity = (end - mouth) / life;
        mote.dab = mote.dab.seed(chance(index, 0.4));
        mote.spin = stage.between(-2.0, 2.0);
        mote.size = [0.16, stage.between(0.45, 0.75)];
        if is_ember {
            mote.way = super::swarm::Way::Along;
            mote.slim = 0.22;
            mote.size = [0.3, 0.15];
        } else if is_smoke {
            mote.dab = Dab::new(Stroke::Smoke, Look::Stone).seed(chance(index, 0.4));
        }
        let wait = stage.between(0.0, 0.4);
        stage.after(wait, |stage| stage.add_mote(mote));
    }
    // What the breath touches keeps burning for a moment.
    for index in 0..stage.room(length as usize) {
        let place = stage.point_in(&area);
        let wait = 0.25 + 0.3 * chance(index, 0.7);
        stage.after(wait, |stage| {
            stage.act(place, 0.6, move |brush, at, part| {
                let tall = 0.9 * super::brush::swell(part, 0.2, 0.6);
                let foot = brush.stand(at);
                brush.flame(Look::Fire, foot, tall, chance(index, 0.1), part * 0.8);
            });
        });
    }
}
