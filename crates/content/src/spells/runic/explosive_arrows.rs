use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_explosive_arrows",
    name = "Frecce esplosive",
    cooldown = 20.0,
    cast_time = INSTANT,
    mana = 25.0,
    school = Physical,
    range = 0.0,
    targeting = Caster,
    look = Arrow,
    max_targets = 1,
    steps = [hit(Shape::Unit, &[grant(RunicPlainExplosive)])],
)]
pub struct RunicExplosiveArrows {}

runic_variants!(
    RunicExplosiveArrows,
    &[hit(Shape::Unit, &[grant(RunicFireExplosive)])],
    &[hit(Shape::Unit, &[grant(RunicStoneExplosive)])],
    &[hit(Shape::Unit, &[grant(RunicHolyExplosive)])],
    &[hit(Shape::Unit, &[grant(RunicArcaneExplosive)])]
);
