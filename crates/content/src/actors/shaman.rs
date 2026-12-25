use drago_macros::enemy;

#[enemy(
    key = "shaman",
    name = "Sciamano",
    health = 300.0,
    power = 0.6,
    speed = 2.8,
    spells = [Heal, Curse],
)]
pub struct Shaman {}
