use drago_macros::enemy;

/// All that is left alive of the mother of Vharok. It never moves and never
/// strikes with its hands: when it does what is in the rules.
#[enemy(
    key = "heart",
    name = "Il Cuore",
    health = 24_000.0,
    mana = 1000.0,
    mana_regen = 50.0,
    damage = 1.0,
    physical_defence = 20.0,
    magic_defence = 20.0,
    speed = 0.0,
    attack = melee(Physical, 1.0, 10.0),
    immune_to = [
        Control::Stun,
        Control::Root,
        Control::Silence,
        Control::Taunt,
        Control::Shove,
    ],
    radius = 1.4,
    spells = [Heartbeat, Embers],
    gold = between(120, 200),
    fame = 5_000,
    loot = [any_of(PIECES, 50.0)],
)]
pub struct Heart {}
