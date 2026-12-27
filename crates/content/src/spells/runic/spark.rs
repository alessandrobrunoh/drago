use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_spark",
    name = "Scintilla runica",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Magic,
    range = 6.0,
    targeting = Ground,
    look = Light,
    walk = Slowed(0.3),
    max_targets = 1,
    steps = [hit(circle(0.5), &[damage(12.0)])],
)]
pub struct RunicSpark {}

// A small circle where one aims: it takes a single character of either side.
runic_variants!(
    RunicSpark,
    &[hit(
        circle(0.5),
        &[
            damage(52.0),
            bonus_damage_if(crate::StatusId::Burning, 30.0),
            inflict(RunicBurning),
        ]
    )],
    &[hit(
        circle(0.5),
        &[damage(50.0), to_caster(Warded.shielding(18.0).lasting(2.0))]
    )],
    &[hit(circle(0.5), &[damage(60.0), heal(24.0)])]
);
