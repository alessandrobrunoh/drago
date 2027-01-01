use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

/// It stays on the ground for four seconds. With Arcane nothing stays: whoever
/// is there gets a shield at once, and cannot be stunned as long as it holds.
#[spell(
    key = "runic_circle",
    name = "Cerchio",
    cooldown = 5.0,
    cast_time = QUICK,
    mana = 5.0,
    school = Magic,
    range = 8.0,
    targeting = Ground,
    look = Light,
    walk = Free,
    area_duration = 4.0,
    steps = repeat::<4>(1.0, circle(3.0), &[damage(30.0)]),
)]
pub struct RunicCircle {}

runic_variants!(
    RunicCircle,
    &repeat::<4>(1.0, circle(3.0), &[damage(85.0)]),
    &repeat::<4>(
        1.0,
        circle(3.0),
        &[damage(30.0), inflict(Hampered.lasting(1.2))]
    ),
    &repeat::<4>(1.0, circle(4.0), &[heal(85.0)]),
    &[hit(
        circle(3.0),
        &[
            damage(70.0),
            grant(ArcaneWard.shielding(160.0).lasting(3.0))
        ]
    )],
    stone { threat: 100.0 },
    holy {
        cooldown: 4.5,
        cast_time: NORMAL,
        mana: 8.0
    },
    // Longer than the shield, or nobody could ever be stunned.
    arcane {
        cooldown: 8.0,
        cast_time: INSTANT,
        area_duration: 0.0,
        mana: 10.0
    }
);
