use drago_macros::tool;

#[tool(
    key = "pickaxe",
    name = "Piccone",
    tier = 1,
    gathers = Ore,
    recipe = [(Wood, 3), (Stone, 4)],
)]
pub struct Pickaxe {}

#[tool(key = "pickaxe_2", tier = 2, like = Pickaxe)]
pub struct Pickaxe2 {}

#[tool(key = "pickaxe_3", tier = 3, like = Pickaxe)]
pub struct Pickaxe3 {}
