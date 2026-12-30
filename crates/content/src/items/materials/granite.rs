use drago_macros::material;

#[material(
    key = "granite",
    name = "Granito",
    weight = 1.0,
    tier = 2,
    source = Stone,
    needs_tool = 1
)]
pub struct Granite {}
