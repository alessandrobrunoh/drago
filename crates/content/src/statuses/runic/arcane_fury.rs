use drago_macros::buff;

#[buff(
    key = "runic_arcane_fury",
    name = "Furore arcano",
    duration = 6.0,
    speed = 0.2,
    mana_regen = 1.0
)]
pub struct RunicArcaneFury {}
