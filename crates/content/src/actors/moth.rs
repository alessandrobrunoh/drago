use drago_macros::enemy;

/// Weak and fast, never alone. It throws itself on who is in the light.
#[enemy(
    key = "moth",
    name = "Falenina",
    health = 220.0,
    mana = 30.0,
    mana_regen = 2.0,
    damage = 0.75,
    speed = 3.9,
    attack = melee(Physical, 25.0, 0.9),
    radius = 0.3,
    spells = [DustPuff],
)]
pub struct Moth {}
