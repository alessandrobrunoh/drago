use drago_macros::buff;

#[buff(
    key = "kindled",
    name = "Mente accesa",
    duration = 6.0,
    dealt = 0.2,
    heal_dealt = 0.2
)]
pub struct Kindled {}
