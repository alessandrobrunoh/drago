//! Shared runtime rules for the runic weapon spells.

use bevy::prelude::*;

use super::{
    cast::{ActiveSpell, CombatEvent, Cooldowns},
    damage::Dead,
    definition::{EffectKind, Escalation, Shape, Side},
    effects::{Field, ZONE_MARGIN},
    spells::SpellId,
    status::Zone,
};
use crate::{
    items::{catalog::ItemId, inventory::Inventory},
    mounts::Riding,
};

/// On the [`ActiveSpell`] of a spell that is switched on. The weapon, like the
/// rune of the spell, is captured at activation, so changing the equipped item
/// cannot silently change its effects.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct Toggled {
    /// None for who carries no items, such as an enemy.
    pub(super) weapon: Option<ItemId>,
    pub(super) elapsed: f32,
}

/// Targets already struck by a persistent crossing zone such as Barrier.
#[derive(Component, Clone, Debug, Default)]
pub struct RunicArea {
    struck: Vec<Entity>,
    denied: Option<(super::shapes::Area, Side)>,
}

impl RunicArea {
    /// How many it has already struck, for the limit of the spell.
    pub(super) fn count(&self) -> usize {
        self.struck.len()
    }

    pub(super) fn remember(&mut self, targets: impl IntoIterator<Item = Entity>) {
        for target in targets {
            if !self.struck.contains(&target) {
                self.struck.push(target);
            }
        }
    }

    pub(super) fn has_struck(&self, target: Entity) -> bool {
        self.struck.contains(&target)
    }

    pub(super) fn deny_passage(&mut self, area: super::shapes::Area, side: Side) {
        self.denied = Some((area, side));
    }

    /// Whether a character of `side` crosses this active wall.
    pub fn blocks_passage(&self, side: Side, from: Vec2, to: Vec2, radius: f32) -> bool {
        let Some((area, denied_side)) = self.denied else {
            return false;
        };
        if side != denied_side {
            return false;
        }
        let steps = (from.distance(to) / 0.1).ceil().max(1.0) as usize;
        (0..=steps).any(|step| area.touches(from.lerp(to, step as f32 / steps as f32), radius))
    }
}

/// Takes away what a switched on spell has in the world. The caller decides
/// whether a cooldown starts.
pub(super) fn switch_off(
    commands: &mut Commands,
    caster: Entity,
    spell: SpellId,
    active_spells: &Query<(Entity, &ActiveSpell)>,
) {
    for (entity, active) in active_spells {
        if active.caster == caster && active.spell == spell {
            commands.entity(entity).despawn();
        }
    }
}

/// Pulses the spells that are switched on and switches off those whose source,
/// mana or time is gone. The first pulse is in the step of the activation.
pub(super) fn tick_toggles(
    time: Res<Time>,
    mut field: Field,
    mut casters: Query<(
        Entity,
        &mut Cooldowns,
        Option<&Inventory>,
        Has<Riding>,
        Has<Dead>,
    )>,
    mut areas: Query<(Entity, &ActiveSpell, &mut Toggled)>,
) {
    for (area, active, mut toggle) in &mut areas {
        let (caster, spell) = (active.caster, active.spell);
        let Some(toggle_def) = spell.runic_def(active.rune).toggle else {
            field.commands().entity(area).despawn();
            continue;
        };
        let Ok((_, mut cooldowns, inventory, riding, dead)) = casters.get_mut(caster) else {
            field.commands().entity(area).despawn();
            continue;
        };
        // Death, leaving and arenas end it at no cost.
        if dead || !cooldowns.is_on(spell) {
            cooldowns.switch_off(spell, 0.0);
            field.commands().entity(area).despawn();
            continue;
        }
        // Only the spells of a weapon care about which one is held.
        let has_source = !riding
            && inventory.is_none_or(|inventory| {
                inventory.knows(spell, false)
                    && (!spell.is_runic()
                        || (inventory.weapon_item().map(|item| item.id) == toggle.weapon
                            && inventory.weapon_rune(false) == active.rune))
            });
        let is_over = cooldowns
            .toggle_left(spell)
            .is_none_or(|left| left.seconds <= time.delta_secs() / 2.0);
        if !has_source || is_over {
            cooldowns.switch_off(spell, toggle_def.cooldown);
            field.commands().entity(area).despawn();
            continue;
        }

        if !toggle.is_added() {
            toggle.bypass_change_detection().elapsed += time.delta_secs();
        }
        while toggle.elapsed >= toggle_def.every {
            if !field.spend_mana(caster, toggle_def.price()) {
                cooldowns.switch_off(spell, toggle_def.cooldown);
                field.commands().entity(area).despawn();
                break;
            }
            toggle.bypass_change_detection().elapsed -= toggle_def.every;
            pulse(&mut field, active, toggle_def.every);
        }
    }
    // A toggle whose area is gone ends at no cost.
    for (caster, mut cooldowns, ..) in &mut casters {
        let lost: Vec<_> = cooldowns
            .switched_on()
            .filter(|&spell| {
                !areas
                    .iter()
                    .any(|(_, active, _)| active.caster == caster && active.spell == spell)
            })
            .collect();
        for spell in lost {
            cooldowns.switch_off(spell, 0.0);
        }
    }
}

fn pulse(field: &mut Field, active: &ActiveSpell, every: f32) {
    let ActiveSpell {
        spell,
        rune,
        cast,
        caster,
        ..
    } = *active;
    let def = spell.runic_def(rune);
    let Some((step, own, from)) = def
        .steps
        .first()
        .and_then(|step| Some((step, field.stance(caster)?, field.position(caster)?)))
    else {
        return;
    };
    let direction = field.facing(caster).unwrap_or(Vec2::X);
    let area = super::shapes::Area {
        shape: step.shape,
        origin: from + Vec2::from(step.offset) + direction * step.aim_offset,
        direction,
    };
    let zone = Zone::Toggle(spell, rune);
    let mut touched = field.touched(own, &area, None);
    // Another one like this on someone does not add up with it.
    touched.retain(|&(who, side)| {
        step.effects.iter().any(|effect| effect.side == side)
            && field.is_zone_free(who, zone, caster)
    });
    let touched = cap_targets(
        spell,
        step.shape,
        area.origin,
        from,
        touched,
        |who| field.position(who),
        |who| field.health(who),
    );
    let Some(strike) = field.spell_strike(caster, spell, rune, 0, cast) else {
        return;
    };
    let reached = field.hit(&strike, &area, &touched, step.effects);
    for &who in &reached {
        field.claim_zone(who, zone, caster, every + ZONE_MARGIN);
    }
    // Nobody takes from the bearer what its own spell gives to it.
    for effect in step.effects {
        if let EffectKind::Apply(dose) = effect.kind
            && effect.side == Side::Allied
        {
            field.keep(caster, dose.def, dose.duration);
        }
    }
    field.tell(CombatEvent::Step {
        caster,
        spell,
        rune,
        area,
        from,
        at: area.origin,
    });
    super::action::hit(field, &strike, spell, &reached);
}

/// Keep only the nearest runic targets. Cones and lines are ranked from the
/// caster, while the other shapes are ranked from their center.
pub(super) fn cap_targets(
    spell: SpellId,
    shape: Shape,
    center: Vec2,
    caster: Vec2,
    mut targets: Vec<(Entity, Side)>,
    position: impl Fn(Entity) -> Option<Vec2>,
    health: impl Fn(Entity) -> Option<f32>,
) -> Vec<(Entity, Side)> {
    // A runic spell and one with `max_targets` take only that many.
    let cap = spell.def().max_targets;
    if cap == 0 && !spell.is_runic() {
        return targets;
    }

    let origin = match shape {
        Shape::Cone { .. } | Shape::Line { .. } | Shape::Path { .. } => caster,
        Shape::Unit | Shape::Contact | Shape::Circle { .. } | Shape::Wall { .. } => center,
    };
    targets.sort_by(|(left, left_side), (right, right_side)| {
        let left_distance = position(*left).unwrap_or(origin).distance_squared(origin);
        let right_distance = position(*right).unwrap_or(origin).distance_squared(origin);
        target_order(
            *left_side,
            health(*left).unwrap_or(1.0),
            left_distance,
            *right_side,
            health(*right).unwrap_or(1.0),
            right_distance,
        )
    });
    targets.truncate(cap);
    targets
}

pub(super) fn is_primary_spell(spell: SpellId) -> bool {
    matches!(
        spell,
        SpellId::RunicSlice
            | SpellId::RunicThrust
            | SpellId::RunicArrow
            | SpellId::RunicRunningShot
            | SpellId::RunicOrb
            | SpellId::RunicSpark
    )
}

/// Damage and healing multiplier for the order and size of an effect's hit set.
pub(super) fn escalation_multiplier(
    escalation: Option<Escalation>,
    order: usize,
    total: usize,
) -> Option<f32> {
    match escalation? {
        Escalation::Area {
            starts_at,
            per_target,
            max_bonus,
        } => {
            let extra_targets = total.saturating_sub(starts_at.saturating_sub(1));
            Some(1.0 + (extra_targets as f32 * per_target).min(max_bonus))
        }
        Escalation::Ordered {
            multipliers,
            default_multiplier,
        } => Some(
            multipliers
                .get(order)
                .copied()
                .unwrap_or(default_multiplier),
        ),
    }
}

fn target_order(
    left_side: Side,
    left_health: f32,
    left_distance: f32,
    right_side: Side,
    right_health: f32,
    right_distance: f32,
) -> std::cmp::Ordering {
    let side_order = |side| match side {
        Side::Allied => 0,
        Side::Hostile => 1,
    };
    side_order(left_side)
        .cmp(&side_order(right_side))
        .then_with(|| match left_side {
            Side::Allied => left_health.total_cmp(&right_health),
            Side::Hostile => left_distance.total_cmp(&right_distance),
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::cast::{Aim, lock_aim};
    use crate::combat::{
        definition::Dose,
        spells::StatusId,
        status::{Given, Giver, Statuses},
    };

    #[test]
    fn caps_prioritize_injured_allies_then_nearby_enemies() {
        assert_eq!(
            target_order(Side::Allied, 0.2, 8.0, Side::Allied, 0.7, 1.0),
            std::cmp::Ordering::Less
        );
        assert_eq!(
            target_order(Side::Hostile, 1.0, 1.0, Side::Hostile, 1.0, 4.0),
            std::cmp::Ordering::Less
        );
        assert_eq!(
            target_order(Side::Allied, 1.0, 9.0, Side::Hostile, 0.0, 0.0),
            std::cmp::Ordering::Less
        );
    }

    #[test]
    fn crowd_escalation_starts_with_the_third_target_and_caps() {
        let escalation = Some(Escalation::Area {
            starts_at: 3,
            per_target: 0.05,
            max_bonus: 0.25,
        });
        assert_eq!(escalation_multiplier(escalation, 0, 2), Some(1.0));
        assert_eq!(escalation_multiplier(escalation, 0, 4), Some(1.1));
        assert_eq!(escalation_multiplier(escalation, 0, 20), Some(1.25));
    }

    #[test]
    fn dragon_arrow_escalates_in_hit_order_and_leaves_the_rest_unchanged() {
        let escalation = Some(Escalation::Ordered {
            multipliers: &[1.0, 1.1, 1.2, 1.3],
            default_multiplier: 1.0,
        });
        let factors: Vec<_> = (0..5)
            .map(|order| escalation_multiplier(escalation, order, 5).unwrap())
            .collect();
        assert_eq!(factors, [1.0, 1.1, 1.2, 1.3, 1.0]);
    }

    #[test]
    fn dance_starts_the_matching_cooldown_when_recast_window_expires() {
        let mut cooldowns = Cooldowns::default();
        cooldowns.record_recast(SpellId::RunicDance, None);
        cooldowns.tick(3.0);
        assert!(cooldowns.is_ready(SpellId::RunicDance));
        cooldowns.tick(1.0);
        assert_eq!(cooldowns.remaining(SpellId::RunicDance), 14.0);
    }

    #[test]
    fn third_dance_cast_starts_the_long_cooldown_immediately() {
        let mut cooldowns = Cooldowns::default();
        for _ in 0..3 {
            cooldowns.record_recast(SpellId::RunicDance, None);
        }
        assert_eq!(cooldowns.remaining(SpellId::RunicDance), 30.0);
    }

    #[test]
    fn two_point_aim_clamps_anchor_but_keeps_second_point_direction() {
        let def = SpellId::RunicCataclysm.runic_def(None);
        let locked = lock_aim(
            def,
            Vec2::ZERO,
            Vec2::X,
            Aim {
                point: Vec2::X * 10.0,
                second_point: Some(Vec2::new(10.0, 10.0)),
                unit: None,
            },
        );
        assert_eq!(locked.point, Vec2::X * 5.0);
        assert_eq!(locked.direction, Vec2::Y);
    }

    #[test]
    fn coincident_two_point_aim_uses_caster_to_anchor_direction() {
        let def = SpellId::RunicCataclysm.runic_def(None);
        let locked = lock_aim(
            def,
            Vec2::ZERO,
            Vec2::X,
            Aim {
                point: Vec2::Y * 2.0,
                second_point: Some(Vec2::Y * 2.0),
                unit: None,
            },
        );
        assert_eq!(locked.direction, Vec2::Y);
    }

    #[test]
    fn backflip_strikes_along_the_facing_whatever_the_aim() {
        let def = SpellId::RunicBackflip.runic_def(None);
        let aim = Aim {
            point: Vec2::Y * 3.0,
            second_point: None,
            unit: None,
        };
        assert_eq!(lock_aim(def, Vec2::ZERO, Vec2::X, aim).direction, Vec2::X);
    }

    #[test]
    fn pull_to_point_uses_destination_while_pull_to_center_caps_distance() {
        let to_point = crate::combat::effects::pull_vector(Vec2::ZERO, Vec2::Y * 4.0, None);
        assert_eq!(to_point, Some((Vec2::Y, 4.0)));

        let to_center = crate::combat::effects::pull_vector(Vec2::ZERO, Vec2::Y * 4.0, Some(2.0));
        assert_eq!(to_center, Some((Vec2::Y, 2.0)));
    }

    #[test]
    fn two_stuns_from_one_cast_use_one_control_resistance_count() {
        let mut statuses = Statuses::default();
        let giver = Giver {
            author: Entity::PLACEHOLDER,
            cast: 1,
            damage: 1.0,
            healing: 1.0,
        };
        let stun = StatusId::Stunned.def();
        assert_eq!(
            statuses.apply(Dose::new(stun).lasting(0.8), giver),
            Given::Added
        );
        assert_eq!(
            statuses.apply(Dose::new(stun).lasting(1.2), giver),
            Given::Renewed
        );
        assert_eq!(statuses.resistance().iter().next().unwrap().1, 0.5);
    }

    #[test]
    fn orb_root_requires_three_hits_inside_its_window() {
        let mut statuses = Statuses::default();
        let rooted = Dose::new(StatusId::Rooted.def()).lasting(1.0);
        assert!(!statuses.record_hit(rooted, 3, 5.0));
        assert!(!statuses.record_hit(rooted, 3, 5.0));
        assert!(statuses.record_hit(rooted, 3, 5.0));
    }

    #[test]
    fn orb_root_counter_expires_after_its_window() {
        let mut statuses = Statuses::default();
        let rooted = Dose::new(StatusId::Rooted.def()).lasting(1.0);
        assert!(!statuses.record_hit(rooted, 3, 5.0));
        statuses.tick(5.1);
        assert!(!statuses.record_hit(rooted, 3, 5.0));
        assert!(!statuses.record_hit(rooted, 3, 5.0));
    }

    #[test]
    fn runic_slows_share_a_six_second_ten_second_budget() {
        let mut statuses = Statuses::default();
        let slow = Dose::new(StatusId::Hampered.def()).lasting(4.0);
        let giver = |cast| Giver {
            author: Entity::PLACEHOLDER,
            cast,
            damage: 1.0,
            healing: 1.0,
        };
        assert_eq!(statuses.apply_limited(slow, giver(1), true), Given::Added);
        assert_eq!(statuses.apply_limited(slow, giver(2), true), Given::Renewed);
        assert_eq!(statuses.apply_limited(slow, giver(3), true), Given::Refused);
    }
}
