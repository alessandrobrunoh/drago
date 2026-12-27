use drago_macros::enemy;

/// Spells of its first half of health. The rest of the fight is in the rules.
#[enemy(
    key = "dragon",
    name = "Vharok, il Drago di Cenere",
    health = 110_000.0,
    mana = 1000.0,
    mana_regen = 20.0,
    damage = 1.8,
    physical_defence = 30.0,
    magic_defence = 30.0,
    speed = 2.5,
    attack = melee(Physical, 60.0, 1.5).reaching(3.0),
    immune_to = [
        Control::Stun,
        Control::Root,
        Control::Silence,
        Control::Taunt,
        Control::Shove,
    ],
    radius = 1.4,
    spells = [Roar, FireBreath, TailSweep, Claw],
    // Its items are in the chest.
    gold = between(300, 500),
    fame = 20_000,
)]
pub struct Dragon {}
