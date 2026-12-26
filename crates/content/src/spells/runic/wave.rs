use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_wave",
    name = "Onda runica",
    cooldown = 12.0,
    cast_time = QUICK,
    mana = 25.0,
    school = Physical,
    range = 0.0,
    targeting = Direction,
    look = Slash,
    walk = Still,
    max_targets = 8,
    steps = [hit(line(6.0, 2.0), &[damage(12.0)])],
)]
pub struct RunicWave {}

runic_variants!(
    RunicWave,
    &[hit(line(6.0, 2.0), &[damage(170.0)])],
    &[hit(line(6.0, 2.0), &[damage(100.0), push(2.5)])],
    &[hit(line(6.0, 2.0), &[damage(60.0), heal(75.0)])]
);
