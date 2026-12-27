use drago_macros::enemy;

/// The second face that the Faceless steals: weak, and it does not last. Called
/// during the fight, it leaves nothing.
#[enemy(
    key = "reflection",
    name = "Riflesso",
    health = 450.0,
    mana = 100.0,
    mana_regen = 2.0,
    damage = 0.4,
    healing = 0.4,
    speed = 3.6,
    attack = melee(Physical, 45.0, 1.2),
    spells = [MirrorCut],
)]
pub struct Reflection {}
