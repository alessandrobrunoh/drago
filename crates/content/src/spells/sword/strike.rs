use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

/// One blow on one enemy. With Holy and Arcane it does something for the friends
/// around that enemy too.
#[spell(
    key = "runic_strike",
    name = "Colpo netto",
    cooldown = RHYTHM,
    cast_time = INSTANT,
    mana = 0.0,
    school = Physical,
    range = 3.0,
    targeting = Unit(Hostile),
    look = Slash,
    steps = [hit(Shape::Unit, &[damage(90.0)])],
)]
pub struct RunicStrike {}

runic_variants!(
    RunicStrike,
    &[hit(Shape::Unit, &[damage(245.0), inflict(RunicBurning)])],
    &[hit(
        Shape::Unit,
        &[
            damage(95.0),
            inflict(RunicWeakened.lasting(3.0)),
            to_caster(Stoneguard)
        ]
    )],
    &[
        hit(Shape::Unit, &[damage(75.0)]),
        hit(circle(4.0), &[heal(190.0)])
    ],
    &[
        hit(
            Shape::Unit,
            &[damage(80.0), inflict(ArcaneMark.lasting(3.0))]
        ),
        hit(circle(4.0), &[grant(Warded.shielding(80.0).lasting(3.0))])
    ],
    stone { threat: 400.0 },
    holy {
        cooldown: 2.0,
        cast_time: NORMAL,
        mana: 6.0
    },
    arcane { mana: 4.0 }
);
