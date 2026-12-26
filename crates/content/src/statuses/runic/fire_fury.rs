use drago_macros::buff;

#[buff(
    key = "runic_fire_fury",
    name = "Furore di fuoco",
    duration = 6.0,
    attack_dealt = 0.3,
    primary_dealt = 0.3
)]
pub struct RunicFireFury {}
