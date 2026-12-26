use drago_macros::buff;

#[buff(
    key = "runic_stone_fury",
    name = "Furore di pietra",
    duration = 6.0,
    taken = -0.35,
    immune_to = [Control::Shove]
)]
pub struct RunicStoneFury {}
