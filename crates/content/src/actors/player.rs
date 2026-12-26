use drago_macros::player;

/// Without equipment, which adds to these values and gives the spells.
#[player(
    key = "player",
    name = "Avventuriero",
    health = 1000.0,
    mana = 200.0,
    power = 1.0,
    speed = 4.0
)]
pub struct Player {}
