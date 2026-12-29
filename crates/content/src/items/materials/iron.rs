use drago_macros::material;

#[material(
    key = "iron",
    name = "Ferro",
    weight = 1.0,
    tier = 2,
    source = Ore,
    needs_tool = 1
)]
pub struct Iron {}
