use drago_macros::tool;

#[tool(
    key = "pickaxe",
    name = "Piccone",
    tier = 1,
    gathers = Ore,
    recipe = [(Wood, 3), (Stone, 4)],
)]
pub struct Pickaxe {}
