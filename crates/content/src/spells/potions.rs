//! What the potions cast. No mana: the price is one piece of the potion.

use drago_macros::spell;

/// About a quarter of the health of a person.
#[spell(
    key = "healing_draught",
    name = "Pozione di Cura",
    cooldown = 30.0,
    cast_time = INSTANT,
    mana = 0.0,
    targeting = Caster,
    look = Light,
    steps = [hit(Shape::Unit, &[heal(250.0)])],
)]
pub struct HealingDraught {}

#[spell(
    key = "stone_draught",
    name = "Pozione di Pietra",
    cooldown = 45.0,
    cast_time = INSTANT,
    mana = 0.0,
    targeting = Caster,
    look = Stone,
    steps = [hit(Shape::Unit, &[grant(StoneDrunk)])],
)]
pub struct StoneDraught {}

#[spell(
    key = "fire_flask",
    name = "Fiala Incendiaria",
    cooldown = 20.0,
    cast_time = QUICK,
    mana = 0.0,
    school = Magic,
    targeting = Ground,
    range = 7.0,
    look = Fire,
    steps = [hit(circle(2.0), &[damage(80.0), inflict(Burning)])],
)]
pub struct FireFlask {}
