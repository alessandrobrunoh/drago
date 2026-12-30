use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_fan",
    name = "Ventaglio",
    cooldown = 12.0,
    cast_time = NORMAL,
    mana = 25.0,
    school = Physical,
    range = 6.0,
    targeting = Direction,
    look = Arrow,
    delivery = fan(5, 60.0, 20.0, 0.5),
    walk = Still,
    is_arrow = true,
    max_targets = 5,
    steps = [hit(Shape::Unit, &[damage(48.0)])],
)]
pub struct RunicFan {}

runic_variants!(
    RunicFan,
    &[hit(Shape::Unit, &[damage(120.0)])],
    &[hit(Shape::Unit, &[damage(55.0), push(2.0)])],
    &[hit(Shape::Unit, &[damage(40.0), heal(70.0)])],
    &[hit(
        Shape::Unit,
        &[damage(40.0), inflict(RunicWeakened.lasting(3.0))]
    )]
);
