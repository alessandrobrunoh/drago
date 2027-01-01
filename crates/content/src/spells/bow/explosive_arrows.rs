use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

/// Ten shots, counted by the status: auto attacks, Q and E.
#[spell(
    key = "runic_explosive_arrows",
    name = "Frecce esplosive",
    cooldown = 24.0,
    cast_time = INSTANT,
    mana = 30.0,
    targeting = Caster,
    look = Arrow,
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
