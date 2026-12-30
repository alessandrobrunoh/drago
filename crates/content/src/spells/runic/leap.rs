use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_leap",
    name = "Balzo",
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
    steps = [hit(circle(2.0), &[damage(40.0)])],
)]
pub struct RunicLeap {}

runic_variants!(
    RunicLeap,
    &[hit(circle(2.0), &[damage(95.0), inflict(RunicBurning)])],
    &[hit(circle(2.0), &[damage(45.0), push(2.5)])],
    &[hit(circle(2.0), &[heal(65.0)])],
    &[hit(
        circle(2.0),
        &[damage(35.0), grant(Warded.shielding(60.0).lasting(3.0))]
    )]
);
