use drago_macros::enemy;

/// Spells of its first half of health. The rest of the fight is in the rules.
#[enemy(
    key = "dragon",
    name = "Vharok, il Drago di Cenere",
    health = 10_000.0,
    mana = 1000.0,
    mana_regen = 20.0,
    damage = 1.2,
    physical_defence = 30.0,
    magic_defence = 30.0,
    speed = 2.5,
    attack = melee(Physical, 30.0, 1.5).reaching(3.0),
    immune_to = [
        Control::Stun,
        Control::Root,
        Control::Silence,
        Control::Taunt,
        Control::Shove,
    ],
    radius = 1.4,
    spells = [FireBreath, TailSweep, Claw],
)]
pub struct Dragon {}
