use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_grip",
    name = "Morsa",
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
        hit(circle(3.0), &[damage(130.0)]).after(0.3),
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
        // 0.3 s after the first stun, so 1.5 s in all.
        hit(circle(3.0), &[damage(140.0), inflict(Stunned.lasting(1.2))]).after(0.3),
    ],
    &[
        hit(circle(3.0), &[inflict(Stunned.lasting(0.8))]),
        hit(circle(3.0), &[damage(80.0), heal(190.0)]).after(0.3),
    ],
    // No stun. The buffs go first, with whatever would stop the silence.
    &[
        hit(circle(3.0), &[purge()]),
        hit(circle(3.0), &[damage(85.0), inflict(Silenced.lasting(1.7))]).after(0.3),
    ]
);
