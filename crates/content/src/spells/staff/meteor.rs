use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_meteor",
    name = "Meteorite",
    cooldown = 38.0,
    cast_time = HEAVY,
    mana = 50.0,
    school = Magic,
    range = 9.0,
    targeting = Ground,
    look = Light,
    steps = [hit(circle(4.0), &[damage(280.0)]).after(0.7)],
)]
pub struct RunicMeteor {}

runic_variants!(
    RunicMeteor,
    &[hit(circle(4.0), &[damage(820.0), inflict(RunicBurning)]).after(0.7)],
    &[hit(
        circle(4.0),
        &[
            damage(290.0),
            inflict(Stunned.lasting(1.2)),
            inflict(RunicWeakened.lasting(4.0))
        ]
    )
    .after(0.7)],
    &[hit(circle(4.5), &[damage(180.0), heal(450.0), cleanse_one()]).after(0.7)],
    &[hit(
        circle(4.0),
        &[
            damage(220.0),
            inflict(ArcaneMark.lasting(5.0)),
            grant(ArcaneWard.shielding(300.0))
        ]
    )
    .after(0.7)],
    stone { threat: 400.0 }
);
