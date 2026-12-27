use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_sky_rain",
    name = "Frecce dal cielo runiche",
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
        hit(circle(3.0), &[damage(12.0)]),
        hit(circle(3.0), &[damage(12.0)]).after(0.5),
        hit(circle(3.0), &[damage(12.0)]).after(1.0),
        hit(circle(3.0), &[damage(12.0)]).after(1.5),
        hit(circle(3.0), &[damage(12.0)]).after(2.0),
        hit(circle(3.0), &[damage(12.0)]).after(2.5),
        hit(circle(3.0), &[damage(12.0)]).after(3.0),
        hit(circle(3.0), &[damage(12.0)]).after(3.5),
    ],
)]
pub struct RunicSkyRain {}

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
        hit(circle(3.0), &[damage(20.0), inflict(Hampered)]),
        hit(circle(3.0), &[damage(20.0), inflict(Hampered)]).after(0.5),
        hit(circle(3.0), &[damage(20.0), inflict(Hampered)]).after(1.0),
        hit(circle(3.0), &[damage(20.0), inflict(Hampered)]).after(1.5),
        hit(circle(3.0), &[damage(20.0), inflict(Hampered)]).after(2.0),
        hit(circle(3.0), &[damage(20.0), inflict(Hampered)]).after(2.5),
        hit(circle(3.0), &[damage(20.0), inflict(Hampered)]).after(3.0),
        hit(circle(3.0), &[damage(20.0), inflict(Hampered)]).after(3.5),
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
    ]
);
