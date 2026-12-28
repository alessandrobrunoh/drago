use drago_macros::buff;

/// Fury of a weapon without a rune.
#[buff(
    key = "runic_plain_fury",
    name = "Furore",
    duration = 6.0,
    attack_dealt = 0.1,
    primary_dealt = 0.1
)]
pub struct RunicPlainFury {}
