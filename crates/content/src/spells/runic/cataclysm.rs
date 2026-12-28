use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

// The trail pulses twice a second: each pulse is half of what it does in one.
#[spell(
    key = "runic_cataclysm",
    name = "Cataclisma",
    cooldown = 35.0,
    cast_time = 0.7,
    mana = 50.0,
    school = Magic,
    range = 5.0,
    targeting = TwoPoints,
    look = Light,
    walk = Still,
    max_targets = 15,
    trail = Trail {
        origin: TrailOrigin::Step(0),
        shape: line(7.0, 3.0),
        offset: (0.0, 0.0),
        follows_caster: false,
        duration: 3.0,
        every: 0.5,
        effects: &[damage(6.0)],
    },
    escalation = Escalation::Area { starts_at: 3, per_target: 0.05, max_bonus: 0.25 },
    steps = [hit(line(7.0, 3.0), &[damage(125.0)]).after(0.4)],
)]
pub struct RunicCataclysm {}

runic_variants!(
    RunicCataclysm,
    &[hit(line(7.0, 3.0), &[damage(320.0)]).after(0.4)],
    &[hit(
        line(7.0, 3.0),
        &[damage(140.0), inflict(Pierced.lasting(4.0))]
    )
    .after(0.4)],
    &[hit(line(7.0, 3.0), &[damage(60.0), heal(150.0)]).after(0.4)],
    Some(&[damage(15.0)]),
    Some(&[inflict(Hampered)]),
    Some(&[heal(12.5)])
);
