use drago_macros::tool;

#[tool(
    key = "axe",
    name = "Ascia",
    weight = 3.0,
    tier = 1,
    gathers = Wood,
    recipe = [(Wood, 3), (Stone, 3)],
)]
pub struct Axe {}
