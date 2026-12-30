use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_halo",
    name = "Alone",
    cooldown = 10.0,
    cast_time = INSTANT,
    mana = 0.0,
    school = Magic,
    range = 0.0,
    targeting = Caster,
    look = Light,
    walk = Free,
    max_targets = 8,
    toggle = Toggle { mana_per_second: 8.0, every: 1.0, cooldown: 10.0, duration: 10.0 },
    steps = [hit(circle(3.0), &[damage(4.0)])],
)]
pub struct RunicHalo {}

runic_variants!(
    RunicHalo,
    &[hit(circle(3.0), &[damage(10.0)])],
    &[hit(circle(3.0), &[grant(RunicHaloStone.lasting(1.5))])],
    &[hit(circle(3.0), &[heal(6.0)])],
    &[hit(circle(3.0), &[grant(RunicHaloArcane)])]
);
