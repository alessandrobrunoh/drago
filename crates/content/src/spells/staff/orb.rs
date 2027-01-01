use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

/// It never misses who was chosen. With Holy it looks for a friend.
#[spell(
    key = "runic_orb",
    name = "Sfera",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Magic,
    range = 8.0,
    targeting = Unit(Hostile),
    look = Light,
    walk = Free,
    steps = [hit(Shape::Unit, &[damage(85.0)])],
)]
pub struct RunicOrb {}

runic_variants!(
    RunicOrb,
    &[hit(Shape::Unit, &[damage(235.0), inflict(RunicBurning)])],
    &[hit(
        Shape::Unit,
        &[
            damage(90.0),
            inflict(RunicWeakened.lasting(3.0)),
            to_caster(Stoneguard)
        ]
    )],
    &[hit(Shape::Unit, &[heal(270.0)])],
    &[
        hit(Shape::Unit, &[damage(80.0), inflict(ArcaneMark)]),
        hit(circle(3.0), &[grant(Warded.shielding(80.0).lasting(3.0))])
    ],
    stone { threat: 400.0 },
    holy {
        targeting: Unit(Allied),
        cooldown: 2.0,
        cast_time: NORMAL,
        mana: 6.0
    },
    arcane { mana: 4.0 }
);
