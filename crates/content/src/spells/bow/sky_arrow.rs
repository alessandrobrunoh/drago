use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

/// The arrow comes down as soon as it is asked, just late enough to be seen.
#[spell(
    key = "runic_sky_arrow",
    name = "Freccia dal cielo",
    cooldown = 18.0,
    cast_time = INSTANT,
    mana = 30.0,
    school = Physical,
    range = 9.0,
    targeting = Ground,
    look = Arrow,
    is_arrow = true,
    steps = [hit(circle(3.0), &[damage(160.0), inflict(Stunned.lasting(2.0))]).after(0.2)],
)]
pub struct RunicSkyArrow {}

runic_variants!(
    RunicSkyArrow,
    &[hit(circle(3.0), &[damage(430.0), inflict(Stunned.lasting(1.0))]).after(0.2)],
    &[hit(circle(3.0), &[damage(150.0), inflict(Stunned.lasting(2.0))]).after(0.2)],
    &[hit(circle(3.0), &[damage(100.0), heal(330.0), cleanse_one()]).after(0.2)],
    &[hit(
        circle(3.0),
        &[damage(120.0), grant(ArcaneWard.shielding(200.0))]
    )
    .after(0.2)],
    stone { threat: 400.0 }
);
