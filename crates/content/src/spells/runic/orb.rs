use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_orb",
    name = "Sfera",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Magic,
    range = 8.0,
    targeting = Direction,
    look = Light,
    delivery = projectile(18.0, 0.7),
    walk = Still,
    max_targets = 3,
    steps = [hit(circle(1.0), &[damage(25.0)])],
)]
pub struct RunicOrb {}

runic_variants!(
    RunicOrb,
    &[hit(circle(1.0), &[damage(60.0), inflict(RunicBurning)])],
    &[hit(
        circle(1.0),
        &[
            damage(55.0),
            inflict_after_hits(Rooted.lasting(1.0), 3, 5.0)
        ]
    )],
    &[hit(circle(1.0), &[damage(50.0), heal(16.0)])],
    holy_mana = 4.0
);
