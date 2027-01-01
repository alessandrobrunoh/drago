use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

/// Once around oneself: little on each, but on everybody.
#[spell(
    key = "runic_spin",
    name = "Giro di lama",
    cooldown = RHYTHM,
    cast_time = INSTANT,
    mana = 0.0,
    school = Physical,
    targeting = Caster,
    look = Slash,
    steps = [hit(circle(3.0), &[damage(55.0)])],
)]
pub struct RunicSpin {}

runic_variants!(
    RunicSpin,
    &[hit(circle(3.0), &[damage(145.0), inflict(RunicBurning)])],
    &[hit(
        circle(3.0),
        &[
            damage(55.0),
            shield_per_target(30.0, 3.0),
            to_caster(Stoneguard)
        ]
    )],
    &[hit(circle(4.0), &[damage(45.0), heal(170.0)])],
    &[hit(
        circle(4.0),
        &[damage(50.0), grant(Warded.shielding(80.0).lasting(3.0))]
    )],
    stone { threat: 200.0 },
    holy {
        cooldown: 2.0,
        cast_time: NORMAL,
        mana: 6.0
    },
    arcane { mana: 4.0 }
);
