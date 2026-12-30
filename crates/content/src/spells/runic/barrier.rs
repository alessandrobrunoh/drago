use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_barrier",
    name = "Barriera",
    cooldown = 18.0,
    cast_time = HEAVY,
    mana = 35.0,
    school = Magic,
    range = 0.0,
    targeting = Direction,
    look = Light,
    walk = Still,
    max_targets = 10,
    area_duration = 4.0,
    steps = [hit(wall(6.0, 0.5), &[damage(36.0)]).forward(1.0)],
)]
pub struct RunicBarrier {}

runic_variants!(
    RunicBarrier,
    &[hit(wall(6.0, 0.5), &[damage(90.0), inflict(RunicBurning)]).forward(1.0)],
    &[hit(wall(6.0, 0.5), &[deny_passage()]).forward(1.0)],
    &[hit(wall(6.0, 0.5), &[heal(70.0), cleanse_one()]).forward(1.0)],
    // It works on whoever crosses it, of either side.
    &[hit(
        wall(6.0, 0.5),
        &[
            grant(Warded.shielding(60.0).lasting(3.0)),
            grant(ArcaneSurge),
            purge(),
        ]
    )
    .forward(1.0)]
);
