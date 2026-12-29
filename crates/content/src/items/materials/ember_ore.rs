use drago_macros::material;

#[material(
    key = "ember_ore",
    name = "Metallo di brace",
    weight = 1.0,
    tier = 3,
    source = Ore,
    needs_tool = 2
)]
pub struct EmberOre {}
