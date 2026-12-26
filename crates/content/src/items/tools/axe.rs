use drago_macros::tool;

#[tool(
    key = "axe",
    name = "Ascia",
    tier = 1,
    gathers = Wood,
    recipe = [(Wood, 3), (Stone, 3)],
)]
pub struct Axe {}

#[tool(key = "axe_2", tier = 2, like = Axe)]
pub struct Axe2 {}

#[tool(key = "axe_3", tier = 3, like = Axe)]
pub struct Axe3 {}
