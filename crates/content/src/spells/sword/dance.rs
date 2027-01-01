use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

/// Three turns of the blade while running forward. A stun or a silence stops
/// both the turns and the run. It moves by itself, so an order to walk does not.
#[spell(
    key = "runic_dance",
    name = "Danza della lama",
    cooldown = 18.0,
    cast_time = INSTANT,
    mana = 30.0,
    school = Physical,
    targeting = Direction,
    look = Slash,
    motion = dash(6.0, 0.9),
    channel = 0.9,
    walk = Free,
    steps = repeat::<3>(0.4, circle(2.5), &[damage(60.0)]),
)]
pub struct RunicDance {}

runic_variants!(
    RunicDance,
    &repeat::<3>(0.4, circle(2.5), &[damage(160.0)]),
    &repeat::<3>(
        0.4,
        circle(2.5),
        &[
            damage(60.0),
            inflict(Hampered.lasting(1.0)),
            to_caster(Stoneguard)
        ]
    ),
    &repeat::<3>(0.4, circle(3.5), &[damage(40.0), heal(120.0)]),
    &repeat::<3>(
        0.4,
        circle(3.5),
        &[
            damage(45.0),
            grant(ArcaneSurge),
            grant(ArcaneWard.shielding(170.0))
        ]
    ),
    stone { threat: 150.0 }
);
