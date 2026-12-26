use drago_macros::tool;

#[tool(
    key = "mallet",
    name = "Mazzuolo",
    tier = 1,
    gathers = Stone,
    recipe = [(Wood, 4), (Stone, 2)],
)]
pub struct Mallet {}
