use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_grip",
    name = "Morsa runica",
    cooldown = 40.0,
    cast_time = 0.8,
    mana = 55.0,
    school = Magic,
    range = 7.0,
    targeting = Ground,
    look = Light,
    walk = Still,
    max_targets = 10,
    escalation = Escalation::Area { starts_at: 3, per_target: 0.05, max_bonus: 0.25 },
    steps = [
        hit(circle(3.0), &[inflict(Stunned.lasting(0.8))]),
        hit(circle(3.0), &[damage(12.0)]).after(0.3),
    ],
)]
pub struct RunicGrip {}

runic_variants!(
    RunicGrip,
    &[
        hit(circle(3.0), &[inflict(Stunned.lasting(0.8))]),
        hit(circle(3.0), &[damage(330.0)]).after(0.3),
    ],
    &[
        hit(circle(3.0), &[inflict(Stunned.lasting(0.8))]),
        hit(circle(3.0), &[damage(140.0), inflict(Stunned.lasting(0.7))]).after(0.3),
    ],
    &[
        hit(circle(3.0), &[inflict(Stunned.lasting(0.8))]),
        hit(circle(3.0), &[damage(80.0), heal(190.0)]).after(0.3),
    ]
);
