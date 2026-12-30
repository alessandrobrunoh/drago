use drago_macros::material;

#[material(
    key = "copper",
    name = "Rame",
    weight = 1.0,
    tier = 1,
    source = Ore
)]
pub struct Copper {}
