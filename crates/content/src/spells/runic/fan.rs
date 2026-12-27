use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_fan",
    name = "Ventaglio runico",
    cooldown = 12.0,
    cast_time = NORMAL,
    mana = 25.0,
    school = Physical,
    range = 6.0,
    targeting = Direction,
    look = Arrow,
    delivery = fan(5, 60.0, 20.0, 0.5),
    walk = Slowed(0.3),
    is_arrow = true,
    max_targets = 5,
    steps = [hit(cone(6.0, 60.0), &[damage(12.0)])],
)]
pub struct RunicFan {}

runic_variants!(
    RunicFan,
    &[hit(cone(6.0, 60.0), &[damage(120.0)])],
    &[hit(cone(6.0, 60.0), &[damage(70.0), push(1.5)])],
    &[hit(cone(6.0, 60.0), &[damage(50.0), heal(60.0)])]
);
