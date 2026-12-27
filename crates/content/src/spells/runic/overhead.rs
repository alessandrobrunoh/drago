use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_overhead",
    name = "Fendente dall'alto runico",
    cooldown = 12.0,
    cast_time = HEAVY,
    mana = 25.0,
    school = Physical,
    range = 0.0,
    targeting = Direction,
    look = Slash,
    walk = Still,
    max_targets = 3,
    steps = [hit(line(3.5, 1.5), &[damage(12.0)])],
)]
pub struct RunicOverhead {}

runic_variants!(
    RunicOverhead,
    &[hit(line(3.5, 1.5), &[damage(230.0), inflict(RunicBurning)])],
    &[hit(
        line(3.5, 1.5),
        &[damage(120.0), inflict(Stunned.lasting(0.8))]
    )],
    &[hit(line(3.5, 1.5), &[damage(80.0), heal(110.0)])]
);
