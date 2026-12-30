use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_wave",
    name = "Onda",
    cooldown = 12.0,
    cast_time = QUICK,
    mana = 25.0,
    school = Physical,
    range = 0.0,
    targeting = Direction,
    look = Slash,
    walk = Still,
    max_targets = 8,
    steps = [hit(line(6.0, 2.0), &[damage(70.0)])],
)]
pub struct RunicWave {}

runic_variants!(
    RunicWave,
    &[hit(line(6.0, 2.0), &[damage(170.0)])],
    &[hit(line(6.0, 2.0), &[damage(80.0), push(3.0)])],
    &[hit(line(6.0, 2.0), &[damage(58.0), heal(78.0)])],
    &[hit(line(6.0, 2.0), &[damage(55.0), purge()])]
);
