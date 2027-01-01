use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

/// Three arrows for the eye, one cone for the rules: it takes everybody there.
#[spell(
    key = "runic_fan",
    name = "Freccia multipla",
    cooldown = RHYTHM,
    cast_time = INSTANT,
    mana = 0.0,
    school = Physical,
    targeting = Direction,
    look = Arrow,
    is_arrow = true,
    steps = [hit(cone(7.0, 45.0), &[damage(60.0), inflict(Hampered.lasting(1.0))])],
)]
pub struct RunicFan {}

runic_variants!(
    RunicFan,
    &[hit(
        cone(7.0, 45.0),
        &[
            damage(165.0),
            inflict(Hampered.lasting(1.0)),
            inflict(RunicBurning)
        ]
    )],
    &[hit(
        cone(7.0, 45.0),
        &[
            damage(60.0),
            inflict(Hampered.lasting(1.5)),
            to_caster(Stoneguard)
        ]
    )],
    &[hit(
        cone(7.0, 45.0),
        &[damage(50.0), inflict(Hampered.lasting(1.0)), heal(180.0)]
    )],
    &[hit(
        cone(7.0, 45.0),
        &[
            damage(60.0),
            inflict(Hampered.lasting(1.0)),
            grant(Warded.shielding(80.0).lasting(3.0))
        ]
    )],
    stone { threat: 200.0 },
    holy {
        cooldown: 2.0,
        cast_time: NORMAL,
        mana: 6.0
    },
    arcane { mana: 4.0 }
);
