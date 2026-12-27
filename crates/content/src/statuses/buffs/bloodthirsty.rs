use drago_macros::buff;

#[buff(
    key = "bloodthirsty",
    name = "Sete di sangue",
    duration = 6.0,
    lifesteal = 0.2
)]
pub struct Bloodthirsty {}
