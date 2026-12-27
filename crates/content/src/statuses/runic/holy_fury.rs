use drago_macros::buff;

#[buff(
    key = "runic_holy_fury",
    name = "Furore sacro",
    duration = 6.0,
    primary_heal = 1.0,
    attack_heal = 15.0
)]
pub struct RunicHolyFury {}
