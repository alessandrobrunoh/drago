//! Names that every attribute knows without importing them.

use crate::{
    ItemId,
    definition::{
        AttackDef, Dose, Effect, EffectKind, GoldRange, Look, Loot, MountDef, School, Side, Step,
    },
};
pub use crate::{
    Rune,
    definition::{
        ArrowBurst, Control, Delivery, DodgeDirection, Escalation, Look::*, Motion, NpcService::*,
        Recast, School::*, Shape, Side::*, Slot::*, Targeting::*, Toggle, Trail, TrailOrigin,
        Trigger, Walk::*,
    },
    doses::*,
};

/// Buffs on oneself start at once and do not even slow down the caster.
pub const INSTANT: f32 = 0.0;
/// Primary spells, repeated all the time.
pub const QUICK: f32 = 0.2;
pub const NORMAL: f32 = 0.35;
/// Blows that must be seen coming.
pub const HEAVY: f32 = 0.5;
/// Devastating spells.
pub const SLOW: f32 = 1.0;

/// Cooldown of the primary spells of the weapons.
pub const RHYTHM: f32 = 2.5;
/// Cooldown of the primary spells of the enemies.
pub const ENEMY_RHYTHM: f32 = 1.2;

/// An animal: share of the walking speed added, health, seconds to call it, and
/// kilograms that it carries without slowing down.
pub const fn steed(speed: f32, health: f32, call: f32, carries: f32) -> Option<MountDef> {
    Some(MountDef {
        speed,
        health,
        call,
        carries,
    })
}

/// Gold that an enemy leaves, both ends included.
pub const fn between(least: u32, most: u32) -> GoldRange {
    GoldRange { least, most }
}

/// One item of a group, with a chance out of a hundred. In a card it is written
/// `any_of(PLATE, 15.0)`, or `drop(Horse, 1.0)` for a single item.
/// [`Loot::times`] says how many pieces.
pub const fn any_of(items: &'static [ItemId], chance: f32) -> Loot {
    Loot {
        items,
        chance,
        least: 1,
        most: 1,
    }
}

const fn to(side: Side, kind: EffectKind) -> Effect {
    Effect {
        side,
        kind,
        on_caster: false,
    }
}

pub const fn damage(amount: f32) -> Effect {
    to(Side::Hostile, EffectKind::Damage(amount))
}

/// Adds damage to an enemy who already has this status.
pub const fn bonus_damage_if(status: crate::StatusId, amount: f32) -> Effect {
    to(
        Side::Hostile,
        EffectKind::ConditionalDamage { status, amount },
    )
}

pub const fn heal(amount: f32) -> Effect {
    to(Side::Allied, EffectKind::Heal(amount))
}

/// Heals the caster even when the area reaches no other character.
pub const fn heal_caster(amount: f32) -> Effect {
    Effect {
        on_caster: true,
        ..to(Side::Allied, EffectKind::HealCaster(amount))
    }
}

/// Heals the caster, when the step hits at least one enemy.
pub const fn feed(amount: f32) -> Effect {
    Effect {
        on_caster: true,
        ..to(Side::Hostile, EffectKind::Heal(amount))
    }
}

/// Gives mana to the allies.
pub const fn restore_mana(amount: f32) -> Effect {
    to(Side::Allied, EffectKind::RestoreMana(amount))
}

/// Gives a status to the enemies.
pub const fn inflict(status: Dose) -> Effect {
    to(Side::Hostile, EffectKind::Apply(status))
}

/// Applies a status after a target has been hit this many times in the window.
pub const fn inflict_after_hits(status: Dose, hits: u8, within: f32) -> Effect {
    to(
        Side::Hostile,
        EffectKind::ApplyAfterHits {
            dose: status,
            hits,
            within,
        },
    )
}

/// Applies a status on one numbered cast of a recast sequence.
pub const fn inflict_on_recast(status: Dose, cast: u8) -> Effect {
    to(
        Side::Hostile,
        EffectKind::ApplyOnRecast { dose: status, cast },
    )
}

/// Gives a status to the allies.
pub const fn grant(status: Dose) -> Effect {
    to(Side::Allied, EffectKind::Apply(status))
}

/// Gives a status to the caster, when the step hits at least one enemy.
pub const fn to_caster(status: Dose) -> Effect {
    Effect {
        on_caster: true,
        ..to(Side::Hostile, EffectKind::Apply(status))
    }
}

/// Gives the caster this much shield for each hostile target hit.
pub const fn shield_per_target(amount: f32, duration: f32) -> Effect {
    Effect {
        on_caster: true,
        ..to(
            Side::Hostile,
            EffectKind::ShieldPerTarget { amount, duration },
        )
    }
}

/// Removes from the allies every debuff that can be removed.
pub const fn cleanse() -> Effect {
    to(Side::Allied, EffectKind::Cleanse)
}

/// Removes one debuff from each ally.
pub const fn cleanse_one() -> Effect {
    to(Side::Allied, EffectKind::CleanseOne)
}

/// Removes from the enemies every buff that can be removed.
pub const fn purge() -> Effect {
    to(Side::Hostile, EffectKind::Purge)
}

/// Moves the enemies away from the caster.
pub const fn push(tiles: f32) -> Effect {
    to(Side::Hostile, EffectKind::Push(tiles))
}

/// Moves the enemies towards the caster, up to right in front of it.
pub const fn pull(tiles: f32) -> Effect {
    to(Side::Hostile, EffectKind::Pull(tiles))
}

/// Pulls enemies to a point ahead of the caster, for a Clap.
pub const fn pull_to_point(forward: f32) -> Effect {
    to(Side::Hostile, EffectKind::PullToPoint(forward))
}

/// Pulls enemies toward the center of the affected area.
pub const fn pull_to_center(tiles: f32) -> Effect {
    to(Side::Hostile, EffectKind::PullToCenter(tiles))
}

/// Moves the enemies out of the area, on the side from which they came.
pub const fn repel(tiles: f32) -> Effect {
    to(Side::Hostile, EffectKind::Repel(tiles))
}

/// Stops enemies from passing through a persistent area.
pub const fn deny_passage() -> Effect {
    to(Side::Hostile, EffectKind::DenyPassage)
}

/// Casts another spell where the enemy stands.
pub const fn raise(spell: crate::SpellId) -> Effect {
    to(Side::Hostile, EffectKind::Raise(spell))
}

/// Casts another spell where the ally stands.
pub const fn raise_for_ally(spell: crate::SpellId) -> Effect {
    to(Side::Allied, EffectKind::Raise(spell))
}

pub const fn circle(radius: f32) -> Shape {
    Shape::Circle { radius }
}

/// `angle` is the full opening, in degrees.
pub const fn cone(length: f32, angle: f32) -> Shape {
    Shape::Cone { length, angle }
}

pub const fn line(length: f32, width: f32) -> Shape {
    Shape::Line { length, width }
}

/// Across the aimed direction, centered on the aimed point.
pub const fn wall(length: f32, width: f32) -> Shape {
    Shape::Wall { length, width }
}

/// A step as soon as the cast ends. [`Step::after`] and [`Step::moved`] change it.
pub const fn hit(shape: Shape, effects: &'static [Effect]) -> Step {
    Step {
        at: 0.0,
        shape,
        offset: (0.0, 0.0),
        aim_offset: 0.0,
        effects,
    }
}

/// What happens to the first enemy that the caster touches while it dashes. The
/// dash ends there.
pub const fn first_touched(effects: &'static [Effect]) -> Step {
    hit(Shape::Contact, effects)
}

/// The same step repeated at regular intervals, starting right away.
pub const fn repeat<const COUNT: usize>(
    every: f32,
    shape: Shape,
    effects: &'static [Effect],
) -> [Step; COUNT] {
    let mut steps = [hit(shape, effects); COUNT];
    let mut index = 0;
    while index < COUNT {
        steps[index].at = every * index as f32;
        index += 1;
    }
    steps
}

/// All the steps moved ahead, towards where the spell is aimed.
pub const fn ahead<const COUNT: usize>(mut steps: [Step; COUNT], tiles: f32) -> [Step; COUNT] {
    let mut index = 0;
    while index < COUNT {
        steps[index] = steps[index].forward(tiles);
        index += 1;
    }
    steps
}

/// One thing that flies up to the first character it touches.
pub const fn projectile(speed: f32, width: f32) -> Delivery {
    fan(1, 0.0, speed, width)
}

/// One thing that flies through everybody.
pub const fn piercing(speed: f32, width: f32) -> Delivery {
    Delivery::Projectile {
        count: 1,
        angle: 0.0,
        speed,
        width,
        pierces: true,
    }
}

/// Many that leave together, spread over an angle in degrees.
pub const fn fan(count: u8, angle: f32, speed: f32, width: f32) -> Delivery {
    Delivery::Projectile {
        count,
        angle,
        speed,
        width,
        pierces: false,
    }
}

/// A ring that grows around the caster, up to the range of the spell.
pub const fn wave(speed: f32) -> Delivery {
    Delivery::Wave { speed }
}

/// Runs in the aimed direction.
pub const fn dash(distance: f32, time: f32) -> Motion {
    Motion::Dash { distance, time }
}

/// Appears farther on in the aimed direction.
pub const fn blink(distance: f32) -> Motion {
    Motion::Blink { distance }
}

/// An auto attack from close by. [`AttackDef::reaching`] makes it longer.
pub const fn melee(school: School, damage: f32, every: f32) -> AttackDef {
    AttackDef {
        school,
        damage,
        every,
        range: 2.0,
        look: Look::Slash,
        is_arrow: false,
    }
}

/// An auto attack with arrows.
pub const fn arrows(damage: f32, every: f32, range: f32) -> AttackDef {
    AttackDef {
        school: School::Physical,
        damage,
        every,
        range,
        look: Look::Arrow,
        is_arrow: true,
    }
}

/// An auto attack with a magic bolt.
pub const fn bolts(damage: f32, every: f32, range: f32, look: Look) -> AttackDef {
    AttackDef {
        school: School::Magic,
        damage,
        every,
        range,
        look,
        is_arrow: false,
    }
}
