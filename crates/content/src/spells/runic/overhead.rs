use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_overhead",
    name = "Fendente dall'alto",
    cooldown = 12.0,
    cast_time = HEAVY,
    mana = 25.0,
    school = Physical,
    range = 0.0,
    targeting = Direction,
    look = Slash,
    walk = Still,
    max_targets = 3,
    steps = [hit(line(3.5, 1.5), &[damage(90.0)])],
)]
pub struct RunicOverhead {}

runic_variants!(
    RunicOverhead,
    &[hit(line(3.5, 1.5), &[damage(230.0), inflict(RunicBurning)])],
    &[hit(
        line(3.5, 1.5),
        &[damage(110.0), inflict(Stunned.lasting(0.9))]
    )],
    &[hit(line(3.5, 1.5), &[damage(80.0), heal(110.0)])],
    &[hit(line(3.5, 1.5), &[damage(70.0), inflict(Silenced)])]
);
