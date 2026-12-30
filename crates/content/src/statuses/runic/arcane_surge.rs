use drago_macros::buff;

#[buff(
    key = "arcane_surge",
    name = "Flusso",
    duration = 4.0,
    dealt = 0.1,
    heal_dealt = 0.1
)]
pub struct ArcaneSurge {}
