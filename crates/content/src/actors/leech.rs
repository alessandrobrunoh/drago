use drago_macros::enemy;

/// Pulls people to its mouth and gets its health back from theirs. Its tongue
/// can be dodged, and who walks away stops the meal.
#[enemy(
    key = "leech",
    name = "Sanguisuga",
    health = 520.0,
    mana = 80.0,
    mana_regen = 3.0,
    damage = 0.75,
    healing = 1.0,
    magic_defence = 20.0,
    speed = 2.7,
    attack = melee(Physical, 40.0, 1.4),
    spells = [Drain, Grasp],
)]
pub struct Leech {}
