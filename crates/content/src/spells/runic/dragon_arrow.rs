use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_dragon_arrow",
    name = "Freccia del drago runica",
    cooldown = 30.0,
    cast_time = HEAVY,
    mana = 45.0,
    school = Physical,
    range = 9.0,
    targeting = Direction,
    look = Arrow,
    delivery = piercing(24.0, 2.5),
    walk = Still,
    is_arrow = true,
    max_targets = 15,
    escalation = Escalation::Ordered { multipliers: &[1.0, 1.1, 1.2, 1.3], default_multiplier: 1.0 },
    steps = [hit(line(9.0, 2.5), &[damage(12.0)])],
)]
pub struct RunicDragonArrow {}

runic_variants!(
    RunicDragonArrow,
    &[hit(line(9.0, 2.5), &[damage(320.0), inflict(RunicBurning)])],
    &[hit(line(9.0, 2.5), &[damage(130.0), push(3.0)])],
    &[hit(line(9.0, 2.5), &[damage(80.0), heal(170.0)])]
);
