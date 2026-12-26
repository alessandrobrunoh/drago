use drago_macros::material;

#[material(
    key = "ember_wood",
    name = "Legno di brace",
    tier = 3,
    source = Wood,
    needs_tool = 2
)]
pub struct EmberWood {}
