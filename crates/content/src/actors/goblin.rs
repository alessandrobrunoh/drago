use drago_macros::enemy;

#[enemy(
    key = "goblin",
    name = "Goblin",
    health = 250.0,
    power = 0.6,
    speed = 3.2,
    spells = [StunningBlow, Slash],
)]
pub struct Goblin {}
