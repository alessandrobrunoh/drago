//! Pushes, pulls and dashes: movements that nobody walks.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{
    action,
    cast::{ActiveSpell, CombatEvent},
    damage::{Dead, Health, Shielded},
    definition::{DodgeDirection, Motion, Shape, Side},
    effects::Field,
    runic::RunicArea,
    shapes::{Area, contact},
    status::Statuses,
};
use crate::{
    actors::{Allegiance, Body, Mover, Position, movement::stopped_by_walls, side_of},
    world::{grid::Map, pathfinding::is_line_clear},
};

/// Longest time for which a push or a pull takes the control away.
pub const LONGEST_SHOVE: f32 = 0.3;

/// The character is being moved, by someone else or by its own spell. It ends
/// against the first obstacle.
#[derive(Component, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shove {
    /// Tiles per second.
    pub velocity: Vec2,
    /// Seconds before it ends.
    pub left: f32,
    /// Cast that started it, for the dashes. `None` when someone else pushes.
    pub dash: Option<u32>,
}

impl Shove {
    /// Someone else moves the character by some tiles.
    pub fn forced(direction: Vec2, tiles: f32, seconds: f32) -> Self {
        Self {
            velocity: direction * tiles / seconds,
            left: seconds,
            dash: None,
        }
    }

    /// The character moves with its own spell.
    pub fn dash(direction: Vec2, tiles: f32, seconds: f32, cast: u32) -> Self {
        Self {
            dash: Some(cast),
            ..Self::forced(direction, tiles, seconds)
        }
    }

    pub fn is_forced(&self) -> bool {
        self.dash.is_none()
    }
}

/// Moves a character as its own spell asks, starting from where it stands.
pub(super) fn leap(
    commands: &mut Commands,
    map: &Map,
    who: Entity,
    from: Vec2,
    direction: Vec2,
    facing: Vec2,
    motion: Motion,
    cast: u32,
) {
    let mut actor = commands.entity(who);
    actor.insert(Mover::default());
    if let Motion::Dash { distance, time } = motion {
        actor.insert(Shove::dash(direction, distance, time, cast));
    } else if let Some(end) = arrival(map, from, direction, facing, motion) {
        actor.insert(Position(end));
        // A teleport passes the walls of the spells, a jump does not.
        if matches!(motion, Motion::Dodge { .. }) {
            actor.insert(Jumped { from });
        }
    }
}

/// Where a jump left from, until the walls on its way are looked at.
#[derive(Component)]
pub(super) struct Jumped {
    from: Vec2,
}

/// Where a jump ends, so that the preview shows the same place. `None` for a
/// dash, which covers the way over time.
pub fn arrival(
    map: &Map,
    from: Vec2,
    direction: Vec2,
    facing: Vec2,
    motion: Motion,
) -> Option<Vec2> {
    let end = match motion {
        Motion::Dash { .. } => return None,
        Motion::Blink { distance } => from + direction * distance,
        Motion::Dodge {
            distance,
            direction: dodge,
        } => {
            let back = -facing;
            let requested = direction.try_normalize().unwrap_or(back);
            let direction = match dodge {
                DodgeDirection::Back => back,
                DodgeDirection::BackOrSide => [back, facing.perp(), -facing.perp()]
                    .into_iter()
                    .max_by(|a, b| a.dot(requested).total_cmp(&b.dot(requested)))
                    .unwrap_or(back),
            };
            from + direction * distance
        }
    };
    Some(landing(map, from, end, true))
}

/// Use walking clearance, but for a blink only the landing has to be clear.
fn landing(map: &Map, from: Vec2, to: Vec2, blink: bool) -> Vec2 {
    let steps = (from.distance(to) / 0.1).ceil().max(1.0) as usize;
    let mut free = from;
    let mut blocked = None;
    for i in 1..=steps {
        let at = if i == steps {
            to
        } else {
            from.lerp(to, i as f32 / steps as f32)
        };
        if is_line_clear(map, at, at) {
            free = at;
            blocked = None;
        } else if blocked.is_none() {
            blocked = Some(at);
            if !blink {
                break;
            }
        }
    }
    if let Some(mut blocked) = blocked {
        // Refine the last free interval without crossing a second obstacle.
        for _ in 0..10 {
            let at = (free + blocked) / 2.0;
            if is_line_clear(map, at, at) {
                free = at;
            } else {
                blocked = at;
            }
        }
    }
    free
}

#[derive(Component)]
pub(super) struct Contact(Entity);

/// Moves who is pushed, pulled or dashing, up to the first obstacle, and stops
/// at a wall of a spell who jumped over it.
pub(super) fn move_shoved(
    mut commands: Commands,
    time: Res<Time>,
    map: Res<Map>,
    mut moving: Query<(
        Allegiance,
        &Position,
        &Body,
        &Health,
        Has<Dead>,
        &mut Mover,
        &mut Shove,
    )>,
    targets: Query<
        (Allegiance, &Position, &Body, &Health, Option<&Statuses>),
        (Without<Dead>, Without<Shielded>),
    >,
    spells: Query<(Entity, &ActiveSpell)>,
    jumpers: Query<(Entity, &Jumped, &Position, &Body)>,
    walls: Query<(&RunicArea, &ActiveSpell)>,
    stances: Query<Allegiance>,
) {
    for (who, jump, position, body) in &jumpers {
        let end = stopped_by_walls(&walls, &stances, who, jump.from, position.0, body.0);
        commands
            .entity(who)
            .insert(Position(end))
            .remove::<Jumped>();
    }
    for (own, position, body, health, dead, mut mover, mut shove) in &mut moving {
        let who = own.0;
        mover.stop();
        if dead || health.current <= 0.0 {
            commands.entity(who).remove::<Shove>();
            continue;
        }
        let dt = shove.left.min(time.delta_secs());
        let from = position.0;
        let to = from + shove.velocity * dt;
        let free = landing(&map, from, to, false);
        let mut end = stopped_by_walls(&walls, &stances, who, from, free, body.0);
        shove.left -= dt;
        let mut done = end != to || shove.left <= 0.00001;
        if let Some(cast) = shove.dash
            && let Some((spell, _)) = spells.iter().find(|(_, active)| {
                active.caster == who
                    && active.cast == cast
                    && active
                        .spell
                        .runic_def(active.rune)
                        .steps
                        .iter()
                        .any(|s| s.shape == Shape::Contact)
            })
        {
            let first = targets
                .iter()
                .filter(|(other, _, _, health, statuses)| {
                    health.current > 0.0
                        && side_of(own.into(), (*other).into()) == Side::Hostile
                        && !statuses.is_some_and(|it| it.is_untouchable() || it.is_evasive())
                })
                .filter(|(_, at, ..)| !map.has_barrier(from, at.0))
                .filter_map(|(other, at, radius, ..)| {
                    let distance = contact(from, end, at.0, body.0 + radius.0)?;
                    Some((distance, other.0))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((distance, target)) = first {
                end = from.move_towards(end, distance);
                commands.entity(spell).insert(Contact(target));
                done = true;
            }
        }
        // All dashes see positions from the same instant.
        commands.entity(who).insert(Position(end));
        if done {
            commands.entity(who).remove::<Shove>();
        }
    }
}

pub(super) fn strike_contacts(mut field: Field, contacts: Query<(Entity, &ActiveSpell, &Contact)>) {
    for (entity, active, contact) in &contacts {
        field.commands().entity(entity).remove::<Contact>();
        let caster = active.caster;
        let spell = active.spell;
        let (Some(own), Some(at)) = (field.stance(caster), field.position(contact.0)) else {
            continue;
        };
        for step in spell
            .runic_def(active.rune)
            .steps
            .iter()
            .filter(|s| s.shape == Shape::Contact)
        {
            let Some(strike) =
                field.spell_strike(caster, spell, active.rune, active.recast, active.cast)
            else {
                break;
            };
            let area = Area {
                shape: step.shape,
                origin: at + Vec2::from(step.offset) + active.aim.direction * step.aim_offset,
                direction: active.aim.direction,
            };
            let touched = field.touched(own, &area, Some(contact.0));
            let reached = field.hit(&strike, &area, &touched, step.effects);
            action::hit(&mut field, &strike, spell, &reached);
            field.tell(CombatEvent::Step {
                caster,
                spell,
                rune: active.rune,
                area,
                from: strike.from,
                at,
            });
        }
    }
}
