use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_tidal_pull",
    name = "Mareggiata",
    cooldown = 35.0,
    cast_time = HEAVY,
    mana = 50.0,
    school = Physical,
    range = 0.0,
    targeting = Direction,
    look = Slash,
    walk = Still,
    max_targets = 20,
    escalation = Escalation::Area { starts_at: 3, per_target: 0.05, max_bonus: 0.25 },
    steps = [
        hit(cone(5.0, 120.0), &[pull_to_point(2.0)]),
        hit(cone(5.0, 120.0), &[damage(90.0)]).after(0.3),
    ],
)]
pub struct RunicTidalPull {}

runic_variants!(
    RunicTidalPull,
    &[
        hit(cone(5.0, 120.0), &[pull_to_point(2.0)]),
        hit(cone(5.0, 120.0), &[damage(240.0), inflict(RunicBurning)]).after(0.3),
    ],
    &[
        hit(cone(5.0, 120.0), &[pull_to_point(2.0)]),
        hit(
            cone(5.0, 120.0),
            &[damage(100.0), inflict(Rooted.lasting(1.0))]
        )
        .after(0.3),
    ],
    &[
        hit(cone(5.0, 120.0), &[pull_to_point(2.0)]),
        hit(cone(5.0, 120.0), &[damage(60.0), heal(160.0)]).after(0.3),
    ],
    &[
        hit(cone(5.0, 120.0), &[pull_to_point(2.0)]),
        hit(
            cone(5.0, 120.0),
            &[damage(70.0), inflict(Silenced.lasting(1.2))]
        )
        .after(0.3),
    ]
);
