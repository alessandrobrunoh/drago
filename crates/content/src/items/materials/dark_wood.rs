use drago_macros::material;

#[material(
    key = "dark_wood",
    name = "Legno scuro",
    weight = 0.5,
    tier = 2,
    source = Wood,
    needs_tool = 1
)]
pub struct DarkWood {}
