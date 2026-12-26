use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_leap",
    name = "Balzo runico",
    cooldown = 16.0,
    cast_time = INSTANT,
    mana = 25.0,
    school = Magic,
    range = 0.0,
    targeting = Direction,
    look = Light,
    motion = blink(5.0),
    walk = Free,
    max_targets = 5,
    steps = [hit(circle(2.0), &[damage(12.0)])],
)]
pub struct RunicLeap {}

runic_variants!(
    RunicLeap,
    &[hit(circle(2.0), &[damage(95.0), inflict(RunicBurning)])],
    &[hit(circle(2.0), &[damage(60.0), push(2.0)])],
    &[hit(circle(2.0), &[heal(65.0)])]
);
