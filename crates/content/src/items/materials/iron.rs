use drago_macros::material;

#[material(
    key = "iron",
    name = "Ferro",
    tier = 2,
    source = Ore,
    needs_tool = 1
)]
pub struct Iron {}
