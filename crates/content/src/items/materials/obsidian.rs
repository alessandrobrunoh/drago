use drago_macros::material;

#[material(
    key = "obsidian",
    name = "Ossidiana",
    weight = 1.0,
    tier = 3,
    source = Stone,
    needs_tool = 2
)]
pub struct Obsidian {}
