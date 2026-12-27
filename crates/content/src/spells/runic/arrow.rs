use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_arrow",
    name = "Freccia runica",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Physical,
    range = 8.0,
    targeting = Direction,
    look = Arrow,
    delivery = piercing(20.0, 0.5),
    walk = Slowed(0.3),
    is_arrow = true,
    max_targets = 4,
    steps = [hit(Shape::Unit, &[damage(12.0)])],
)]
pub struct RunicArrow {}

runic_variants!(
    RunicArrow,
    &[hit(Shape::Unit, &[damage(50.0), inflict(RunicBurning)])],
    &[hit(
        Shape::Unit,
        &[damage(45.0), inflict(RunicWeakened.lasting(2.0))]
    )],
    &[hit(Shape::Unit, &[damage(50.0), heal(16.0)])]
);
