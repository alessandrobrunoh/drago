use drago_macros::tool;

#[tool(
    key = "mallet",
    name = "Mazzuolo",
    tier = 1,
    gathers = Stone,
    recipe = [(Wood, 4), (Stone, 2)],
)]
pub struct Mallet {}

#[tool(key = "mallet_2", tier = 2, like = Mallet)]
pub struct Mallet2 {}

#[tool(key = "mallet_3", tier = 3, like = Mallet)]
pub struct Mallet3 {}
