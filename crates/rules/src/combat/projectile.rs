//! Spells that fly. The clients know only where they start and when: from there
//! they compute the position on their own. Waves, which grow around who casts
//! them, work in the same way.

use bevy::prelude::*;
use bevy_replicon::prelude::Replicated;

use super::{
    action,
    cast::{ActiveSpell, CombatEvent, LockedAim},
    definition::{Delivery, Shape, Side, SpellDef, Step},
    effects::Field,
    shapes::{Area, contact},
    spells::SpellId,
};
use crate::{state::AppState, world::grid::Map};

/// Something that flies, or a wave. Each one is an [`ActiveSpell`] of its own,
/// and those that leave together have the same number of cast. Only the server
/// has this.
#[derive(Component, Clone, Debug, Default)]
pub struct Missile {
    /// Who it already hit, for those that go through, or passed, for a wave.
    pub struck: Vec<Entity>,
}

struct Impact {
    distance: f32,
    who: Entity,
    at: Vec2,
    direction: Vec2,
}

impl Impact {
    fn area(&self, step: &Step) -> Area {
        Area {
            shape: step.shape,
            origin: self.at + Vec2::from(step.offset) + self.direction * step.aim_offset,
            direction: self.direction,
        }
    }
}

/// Speed and width of what a spell throws. `None` for the others.
pub fn flight(def: &SpellDef) -> Option<(f32, f32)> {
    match def.delivery {
        Delivery::Projectile { speed, width, .. } => Some((speed, width)),
        Delivery::Area | Delivery::Wave { .. } => None,
    }
}

/// Radius of the wave of a spell, some seconds after it left. `None` for the
/// others.
pub fn front(def: &SpellDef, elapsed: f32) -> Option<f32> {
    match def.delivery {
        Delivery::Wave { speed } => Some((speed * elapsed).clamp(0.0, def.range)),
        Delivery::Area | Delivery::Projectile { .. } => None,
    }
}

/// Where a projectile is, some seconds after it left.
pub fn position_at(active: &ActiveSpell, elapsed: f32) -> Vec2 {
    let def = active.spell.runic_def(active.rune);
    let speed = flight(def).map_or(0.0, |(speed, _)| speed);
    active.aim.origin + active.aim.direction * (speed * elapsed).min(def.range)
}

/// Throws the projectiles of a spell. They leave together, with the number of
/// their cast.
pub(super) fn launch(
    commands: &mut Commands,
    spell: SpellId,
    rune: Option<drago_content::Rune>,
    recast: u8,
    cast: u32,
    caster: Entity,
    aim: &LockedAim,
) {
    let def = spell.runic_def(rune);
    for direction in directions(def, aim.direction) {
        commands.spawn((
            ActiveSpell {
                spell,
                rune,
                recast,
                cast,
                caster,
                aim: LockedAim { direction, ..*aim },
                elapsed: 0.0,
                next_step: 0,
                trail: None,
            },
            Missile::default(),
            Replicated,
            DespawnOnExit(AppState::Playing),
        ));
    }
}

/// Moves what flies, and strikes who is on its way.
pub(super) fn fly(
    time: Res<Time>,
    mut field: Field,
    mut missiles: Query<(Entity, &mut ActiveSpell, &mut Missile)>,
) {
    let mut flying: Vec<_> = missiles.iter_mut().collect();
    flying.sort_by_key(|(_, active, _)| active.cast);
    for group in flying.chunk_by_mut(|a, b| a.1.cast == b.1.cast) {
        let first = *group[0].1;
        let def = first.spell.runic_def(first.rune);
        let Delivery::Projectile {
            speed,
            width,
            pierces,
            ..
        } = def.delivery
        else {
            continue;
        };
        let Some(own) = field.stance(first.caster).filter(|_| {
            field
                .health(first.caster)
                .is_some_and(|health| health > 0.0)
        }) else {
            for (entity, ..) in group {
                field.commands().entity(*entity).despawn();
            }
            continue;
        };

        let mut impacts = Vec::new();
        for (entity, active, missile) in &mut *group {
            let active = active.bypass_change_detection();
            let from = position_at(active, active.elapsed);
            active.elapsed += time.delta_secs();
            let to = position_at(active, active.elapsed);
            let bounds = Area {
                origin: (from + to) / 2.0,
                direction: active.aim.direction,
                shape: Shape::Circle {
                    radius: (from.distance(to) + width) / 2.0,
                },
            };
            let candidates =
                field
                    .touched(own, &bounds, None)
                    .into_iter()
                    .filter_map(|(who, side)| {
                        if !def.affects(side)
                            // What a runic weapon throws is for the others.
                            || (who == first.caster && first.spell.is_runic())
                            || (side == Side::Hostile && field.is_out_of_reach(who))
                            || (pierces && missile.struck.contains(&who))
                            || field.health(who)? <= 0.0
                        {
                            return None;
                        }
                        Some((who, field.position(who)?, field.radius(who)?))
                    });
            let mut hits = sweep(from, to, width, pierces, candidates);
            // A raised shield takes the blow, and nobody behind it is reached.
            let wall = hits.iter().position(|(_, who, _)| {
                def.affects(Side::Hostile)
                    && field.side(own, *who) == Some(Side::Hostile)
                    && field.statuses(*who).is_some_and(|statuses| {
                        statuses.iter().any(|status| status.def.stops_projectiles)
                    })
            });
            if let Some(wall) = wall {
                hits.truncate(wall + 1);
            }
            if wall.is_some()
                || (!pierces && !hits.is_empty())
                || active.elapsed * speed >= def.range
            {
                field.commands().entity(*entity).despawn();
            }
            for (distance, who, at) in hits {
                impacts.push(Impact {
                    distance,
                    who,
                    at,
                    direction: active.aim.direction,
                });
            }
        }
        impacts.sort_by(|a, b| a.distance.total_cmp(&b.distance));
        // A runic spell with a limit keeps it along the whole flight.
        let cap = Some(first.spell.runic_cap())
            .filter(|cap| first.spell.is_runic() && *cap > 0)
            .unwrap_or(usize::MAX);
        let passed = group[0].2.struck.len();
        impacts.retain(|hit| {
            let struck = &group[0].2.struck;
            if struck.contains(&hit.who) || struck.len() >= cap {
                return false;
            }
            // Even if this arrow ends, its siblings remember the hit.
            for (_, _, missile) in &mut *group {
                missile.struck.push(hit.who);
            }
            true
        });
        if !impacts.is_empty() {
            strike(&mut field, &first, &impacts, passed);
        }
    }
}

/// Starts the wave of a spell around its caster.
pub(super) fn spread(
    commands: &mut Commands,
    spell: SpellId,
    rune: Option<drago_content::Rune>,
    recast: u8,
    cast: u32,
    caster: Entity,
    aim: &LockedAim,
) {
    commands.spawn((
        ActiveSpell {
            spell,
            rune,
            recast,
            cast,
            caster,
            aim: *aim,
            elapsed: 0.0,
            next_step: 0,
            trail: None,
        },
        Missile::default(),
        Replicated,
        DespawnOnExit(AppState::Playing),
    ));
}

/// Moves the waves. Each one asks once, when it passes over a character,
/// whether something shelters it: who comes out later has nothing to fear.
pub(super) fn surge(
    time: Res<Time>,
    map: Res<Map>,
    mut field: Field,
    mut waves: Query<(Entity, &mut ActiveSpell, &mut Missile)>,
) {
    for (entity, mut active, mut missile) in &mut waves {
        let active = active.bypass_change_detection();
        let def = active.spell.runic_def(active.rune);
        if front(def, 0.0).is_none() {
            continue;
        }
        active.elapsed += time.delta_secs();
        let radius = front(def, active.elapsed).unwrap_or_default();
        let is_alive = field
            .health(active.caster)
            .is_some_and(|health| health > 0.0);
        let Some(own) = field.stance(active.caster).filter(|_| is_alive) else {
            field.commands().entity(entity).despawn();
            continue;
        };
        if radius >= def.range {
            field.commands().entity(entity).despawn();
        }
        let origin = active.aim.origin;
        let reached = Area {
            origin,
            direction: active.aim.direction,
            shape: Shape::Circle { radius },
        };
        let mut impacts = Vec::new();
        for (who, side) in field.touched(own, &reached, None) {
            if !def.affects(side) || missile.struck.contains(&who) {
                continue;
            }
            missile.struck.push(who);
            let Some(at) = field.position(who) else {
                continue;
            };
            let is_shielded = side == Side::Hostile && field.is_out_of_reach(who);
            if is_shielded || map.is_sheltered(origin, at) {
                continue;
            }
            impacts.push(Impact {
                distance: origin.distance(at),
                who,
                at,
                direction: (at - origin)
                    .try_normalize()
                    .unwrap_or(active.aim.direction),
            });
        }
        impacts.sort_by(|a, b| a.distance.total_cmp(&b.distance));
        if !impacts.is_empty() {
            strike(&mut field, active, &impacts, 0);
        }
    }
}

fn sweep(
    from: Vec2,
    to: Vec2,
    width: f32,
    pierces: bool,
    candidates: impl Iterator<Item = (Entity, Vec2, f32)>,
) -> Vec<(f32, Entity, Vec2)> {
    let mut hits: Vec<_> = candidates
        .filter_map(|(who, at, radius)| {
            let distance = contact(from, to, at, radius + width / 2.0)?;
            Some((distance, who, at))
        })
        .collect();
    hits.sort_by(|a, b| a.0.total_cmp(&b.0));
    if !pierces {
        hits.truncate(1);
    }
    hits
}

/// One hit per step across the whole fan, so overlapping bursts count once.
fn strike(field: &mut Field, active: &ActiveSpell, impacts: &[Impact], passed: usize) {
    let ActiveSpell {
        caster,
        spell,
        rune,
        recast,
        cast,
        ..
    } = *active;
    let Some(own) = field.stance(caster) else {
        return;
    };
    for step in spell.runic_def(rune).steps {
        let Some(mut strike) = field.spell_strike(caster, spell, rune, recast, cast) else {
            return;
        };
        strike.passed = passed;
        let mut touched = Vec::new();
        for impact in impacts {
            let area = impact.area(step);
            for target in field.touched(own, &area, Some(impact.who)) {
                if !touched.contains(&target) {
                    touched.push(target);
                }
            }
            field.tell(CombatEvent::Step {
                caster,
                spell,
                rune,
                area,
                from: strike.from,
                at: area.origin,
            });
        }
        touched = super::runic::cap_targets(
            spell,
            step.shape,
            impacts[0].area(step).origin,
            strike.from,
            touched,
            |who| field.position(who),
            |who| field.health(who),
        );
        let reached = field.hit(&strike, &impacts[0].area(step), &touched, step.effects);
        action::hit(field, &strike, spell, &reached);
    }
}

/// Directions of the projectiles that leave together, spread around the aim.
pub fn directions(def: &SpellDef, aim: Vec2) -> impl Iterator<Item = Vec2> {
    let (count, angle) = match def.delivery {
        Delivery::Projectile { count, angle, .. } => (count, angle.to_radians()),
        Delivery::Area | Delivery::Wave { .. } => (0, 0.0),
    };
    (0..count).map(move |index| {
        let share = if count > 1 {
            f32::from(index) / f32::from(count - 1) - 0.5
        } else {
            0.0
        };
        Vec2::from_angle(angle * share).rotate(aim)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fast_missile_crosses_every_body_in_order_only_when_piercing() {
        let bodies = [7.0, 1.0, 4.0, 9.0, -1.0]
            .into_iter()
            .map(|x| (Entity::PLACEHOLDER, Vec2::X * x, 0.3));
        let hits = sweep(Vec2::ZERO, Vec2::X * 8.0, 0.4, true, bodies.clone());
        let distances: Vec<_> = hits.iter().map(|hit| hit.0).collect();
        assert_eq!(distances, [0.5, 3.5, 6.5]);
        let hits = sweep(Vec2::ZERO, Vec2::X * 8.0, 0.4, false, bodies);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].2, Vec2::X);
    }
}
