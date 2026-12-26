use drago_macros::material;

#[material(
    key = "obsidian",
    name = "Ossidiana",
    tier = 3,
    source = Stone,
    needs_tool = 2
)]
pub struct Obsidian {}
