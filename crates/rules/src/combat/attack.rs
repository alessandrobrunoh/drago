//! The blow that a character repeats on its own, without spending mana.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{
    cast::{Casting, Channeling, CombatEvent},
    control::Freedom,
    damage::Dead,
    definition::{AttackDef, Effect, EffectKind, Shape, Side},
    effects::Field,
    shapes::Area,
    shove::Shove,
    stats::Stat,
};
use crate::{actors::Mover, world::grid::Map};

/// Weapon with which the character strikes: that in the hands of a player, or
/// the claws of an enemy. Without it there is no auto attack.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Arms(pub Option<AttackDef>);

/// Who the character strikes as soon as it can. Orders and enemy AI choose it
/// at every step, and bring the character close enough.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AutoAttack {
    pub target: Option<Entity>,
    /// Seconds before the next blow, with a normal attack speed.
    pub(super) wait: f32,
}

/// Strikes the chosen targets that are within reach.
pub(super) fn strike(
    time: Res<Time>,
    map: Res<Map>,
    mut field: Field,
    mut attackers: Query<
        (
            Entity,
            &Arms,
            &mut AutoAttack,
            &Mover,
            Option<&Shove>,
            Has<Casting>,
            Has<Channeling>,
        ),
        Without<Dead>,
    >,
) {
    for (source, arms, mut auto, mover, shove, casting, channeling) in &mut attackers {
        // Keep the fraction of a step left over, but never bank unused blows.
        if auto.wait > 0.0 {
            let speed = field.stat(source, Stat::AttackSpeed).unwrap_or(1.0);
            auto.wait -= time.delta_secs() * speed;
        } else if auto.wait < 0.0 {
            auto.wait = 0.0;
        }
        let Some(chosen) = auto.target else {
            continue;
        };
        let Some(statuses) = field.statuses(source) else {
            continue;
        };
        // A spell may have taunted the attacker since it chose its target.
        let target = statuses.taunted_by().unwrap_or(chosen);
        let Some(own) = field.stance(source) else {
            continue;
        };
        if field.side(own, target) != Some(Side::Hostile)
            || field.health(target).unwrap_or_default() <= 0.0
        {
            auto.target = None;
            continue;
        }
        let Some(attack) = arms.0 else {
            continue;
        };
        if auto.wait > 0.00001
            || casting
            || channeling
            || mover.is_moving()
            || !Freedom::of(statuses, shove).attack
            || field.health(source).unwrap_or_default() <= 0.0
            || field.is_shielded(source)
            || field.is_out_of_reach(target)
        {
            continue;
        }
        let (Some(from), Some(at), Some(radius)) = (
            field.position(source),
            field.position(target),
            field.radius(target),
        ) else {
            continue;
        };
        let is_walled = attack.is_close() && map.has_barrier(from, at);
        if from.distance(at) > attack.range + radius || is_walled {
            continue;
        }
        let direction = (at - from).try_normalize().unwrap_or(Vec2::X);
        field.face(source, direction);
        field.tell(CombatEvent::Attacked { source, target });
        if let Some(blow) = field.attack_strike(source, &attack) {
            let area = Area {
                shape: Shape::Unit,
                origin: at,
                direction,
            };
            let damage = Effect {
                side: Side::Hostile,
                kind: EffectKind::Damage(attack.damage),
                on_caster: false,
            };
            let reached = field.hit(&blow, &area, &[(target, Side::Hostile)], &[damage]);
            if blow.attack_heal > 0.0 && !reached.is_empty() {
                field.affect(&blow, source, EffectKind::Heal(blow.attack_heal));
            }
            auto.wait += attack.every;
        }
    }
}
