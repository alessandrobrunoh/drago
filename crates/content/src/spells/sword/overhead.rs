use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

/// From above, on whoever is in front.
#[spell(
    key = "runic_overhead",
    name = "Fendente dall'alto",
    cooldown = 16.0,
    cast_time = INSTANT,
    mana = 30.0,
    school = Physical,
    targeting = Direction,
    look = Slash,
    steps = [hit(line(4.0, 2.0), &[damage(170.0), inflict(Stunned)])],
)]
pub struct RunicOverhead {}

runic_variants!(
    RunicOverhead,
    &[hit(
        line(4.0, 2.0),
        &[damage(450.0), inflict(Stunned.lasting(1.0))]
    )],
    &[hit(
        line(4.0, 2.0),
        &[damage(170.0), inflict(Stunned.lasting(1.8))]
    )],
    &[
        hit(line(4.0, 2.0), &[damage(110.0)]),
        hit(circle(4.0), &[heal(320.0), cleanse_one()])
    ],
    &[
        hit(line(4.0, 2.0), &[damage(130.0), inflict(ArcaneMark)]),
        hit(circle(4.0), &[grant(ArcaneWard.shielding(200.0))])
    ],
    stone { threat: 400.0 }
);
