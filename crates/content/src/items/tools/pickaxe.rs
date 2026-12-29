use drago_macros::tool;

#[tool(
    key = "pickaxe",
    name = "Piccone",
    weight = 3.0,
    tier = 1,
    gathers = Ore,
    recipe = [(Wood, 3), (Stone, 4)],
)]
pub struct Pickaxe {}
