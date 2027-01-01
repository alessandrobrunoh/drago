use drago_macros::buff;

#[buff(
    key = "rolling",
    name = "Capriola",
    duration = 0.5,
    evasive = true,
    cleansable = false
)]
pub struct Rolling {}
