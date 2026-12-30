use drago_macros::buff;

#[buff(
    key = "runic_halo_arcane",
    name = "Alone arcano",
    duration = 1.5,
    mana_regen = 0.6,
    dealt = 0.05,
    heal_dealt = 0.05
)]
pub struct RunicHaloArcane {}
