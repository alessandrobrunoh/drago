use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_fury",
    name = "Furore",
    cooldown = 18.0,
    cast_time = INSTANT,
    mana = 25.0,
    school = Physical,
    range = 0.0,
    targeting = Caster,
    look = Rage,
    max_targets = 1,
    steps = [hit(Shape::Unit, &[grant(RunicPlainFury)])],
)]
pub struct RunicFury {}

runic_variants!(
    RunicFury,
    &[hit(Shape::Unit, &[grant(RunicFireFury)])],
    &[hit(Shape::Unit, &[grant(RunicStoneFury)])],
    &[hit(Shape::Unit, &[grant(RunicHolyFury.lasting(6.0))])],
    &[hit(Shape::Unit, &[grant(RunicArcaneFury)])]
);
