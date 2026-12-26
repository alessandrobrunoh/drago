use drago_macros::player;

/// Without equipment, which adds to these values and gives attack and spells.
#[player(
    key = "player",
    name = "Avventuriero",
    health = 1000.0,
    health_regen = 0.03,
    mana = 200.0,
    mana_regen = 3.5,
    damage = 1.0,
    speed = 4.0,
    // Nobody can take the commands away from a person.
    immune_to = [Control::Taunt],
)]
pub struct Player {}
