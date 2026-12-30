use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_spark",
    name = "Scintilla",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Magic,
    range = 6.0,
    targeting = Ground,
    look = Light,
    walk = Still,
    max_targets = 1,
    steps = [hit(circle(0.5), &[damage(22.0)])],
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
        ]
    )],
    &[hit(
        circle(0.5),
        &[damage(31.0), to_caster(Warded.shielding(24.0).lasting(2.0))]
    )],
    &[hit(circle(0.5), &[damage(24.0), heal(28.0)])],
    &[hit(
        circle(0.5),
        &[
            damage(28.0),
            inflict(ArcaneMark.lasting(3.0)),
            grant(ArcaneSurge.lasting(3.0)),
        ]
    )],
    holy { mana: 4.0 },
    arcane { mana: 4.0 }
);
