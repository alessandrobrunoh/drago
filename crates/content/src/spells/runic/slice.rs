use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_slice",
    name = "Taglio",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Physical,
    range = 0.0,
    targeting = Direction,
    look = Slash,
    walk = Still,
    max_targets = 5,
    steps = [hit(cone(3.0, 90.0), &[damage(30.0)])],
)]
pub struct RunicSlice {}

runic_variants!(
    RunicSlice,
    &[hit(cone(3.0, 90.0), &[damage(70.0), inflict(RunicBurning)])],
    &[hit(
        cone(3.0, 90.0),
        &[damage(42.0), shield_per_target(16.0, 2.0)]
    )],
    &[hit(
        cone(3.0, 90.0),
        &[damage(32.0), heal(16.0), heal_caster(12.0)]
    )],
    &[hit(
        cone(3.0, 90.0),
        &[damage(35.0), inflict(ArcaneMark.lasting(3.0))]
    )],
    holy { mana: 4.0 }
);
