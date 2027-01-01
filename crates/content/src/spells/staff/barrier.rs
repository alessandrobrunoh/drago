use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

/// It works on whoever is there when it rises, and on whoever crosses it later:
/// once for each person.
#[spell(
    key = "runic_barrier",
    name = "Muro",
    cooldown = 18.0,
    cast_time = NORMAL,
    mana = 30.0,
    school = Magic,
    targeting = Direction,
    look = Light,
    area_duration = 5.0,
    steps = [hit(wall(7.0, 0.6), &[damage(130.0)]).forward(1.5)],
)]
pub struct RunicBarrier {}

runic_variants!(
    RunicBarrier,
    &[hit(
        wall(7.0, 0.6),
        &[damage(380.0), inflict(RunicBurning.lasting(6.0))]
    )
    .forward(1.5)],
    &[hit(wall(7.0, 0.6), &[deny_passage()]).forward(1.5)],
    &[hit(wall(7.0, 0.6), &[heal(300.0), cleanse_one()]).forward(1.5)],
    &[hit(
        wall(7.0, 0.6),
        &[
            purge(),
            grant(ArcaneSurge),
            grant(ArcaneWard.shielding(200.0))
        ]
    )
    .forward(1.5)]
);
