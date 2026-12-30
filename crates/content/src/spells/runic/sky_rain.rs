use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_sky_rain",
    name = "Frecce dal cielo",
    cooldown = 35.0,
    cast_time = HEAVY,
    mana = 45.0,
    school = Physical,
    range = 8.0,
    targeting = Ground,
    look = Arrow,
    walk = Still,
    is_arrow = true,
    max_targets = 15,
    escalation = Escalation::Area { starts_at: 3, per_target: 0.05, max_bonus: 0.25 },
    steps = [
        hit(circle(3.0), &[damage(18.0)]),
        hit(circle(3.0), &[damage(18.0)]).after(0.5),
        hit(circle(3.0), &[damage(18.0)]).after(1.0),
        hit(circle(3.0), &[damage(18.0)]).after(1.5),
        hit(circle(3.0), &[damage(18.0)]).after(2.0),
        hit(circle(3.0), &[damage(18.0)]).after(2.5),
        hit(circle(3.0), &[damage(18.0)]).after(3.0),
        hit(circle(3.0), &[damage(18.0)]).after(3.5),
    ],
)]
pub struct RunicSkyRain {}

// The stone slow and the arcane mark last just past the next volley: only as long
// as one stays in.
runic_variants!(
    RunicSkyRain,
    &[
        hit(circle(3.0), &[damage(60.0)]),
        hit(circle(3.0), &[damage(60.0)]).after(0.5),
        hit(circle(3.0), &[damage(60.0)]).after(1.0),
        hit(circle(3.0), &[damage(60.0)]).after(1.5),
        hit(circle(3.0), &[damage(60.0)]).after(2.0),
        hit(circle(3.0), &[damage(60.0)]).after(2.5),
        hit(circle(3.0), &[damage(60.0)]).after(3.0),
        hit(circle(3.0), &[damage(60.0)]).after(3.5),
    ],
    &[
        hit(circle(3.0), &[damage(22.0), inflict(Hampered.lasting(0.6))]),
        hit(circle(3.0), &[damage(22.0), inflict(Hampered.lasting(0.6))]).after(0.5),
        hit(circle(3.0), &[damage(22.0), inflict(Hampered.lasting(0.6))]).after(1.0),
        hit(circle(3.0), &[damage(22.0), inflict(Hampered.lasting(0.6))]).after(1.5),
        hit(circle(3.0), &[damage(22.0), inflict(Hampered.lasting(0.6))]).after(2.0),
        hit(circle(3.0), &[damage(22.0), inflict(Hampered.lasting(0.6))]).after(2.5),
        hit(circle(3.0), &[damage(22.0), inflict(Hampered.lasting(0.6))]).after(3.0),
        hit(circle(3.0), &[damage(22.0), inflict(Hampered.lasting(0.6))]).after(3.5),
    ],
    &[
        hit(circle(3.0), &[heal(30.0)]),
        hit(circle(3.0), &[heal(30.0)]).after(0.5),
        hit(circle(3.0), &[heal(30.0)]).after(1.0),
        hit(circle(3.0), &[heal(30.0)]).after(1.5),
        hit(circle(3.0), &[heal(30.0)]).after(2.0),
        hit(circle(3.0), &[heal(30.0)]).after(2.5),
        hit(circle(3.0), &[heal(30.0)]).after(3.0),
        hit(circle(3.0), &[heal(30.0)]).after(3.5),
    ],
    &repeat::<8>(
        0.5,
        circle(3.0),
        &[damage(16.0), inflict(ArcaneMark.lasting(0.6))]
    )
);
