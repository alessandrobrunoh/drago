use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

/// What `RunicFireArt` opens on the ground. No item has it: nobody casts it by
/// hand. Those of the same person add up, so standing still is a mistake.
#[spell(
    key = "runic_art_circle",
    name = "Cerchio di Fire Art",
    cooldown = 0.0,
    cast_time = INSTANT,
    mana = 0.0,
    school = Magic,
    range = 9.0,
    targeting = Ground,
    look = Light,
    area_duration = 3.0,
    steps = repeat::<3>(1.0, circle(3.0), &[damage(16.0)]),
)]
pub struct RunicArtCircle {}

runic_variants!(
    RunicArtCircle,
    &repeat::<3>(1.0, circle(3.0), &[damage(45.0)]),
    &repeat::<3>(
        1.0,
        circle(3.0),
        &[damage(18.0), inflict(Hampered.lasting(1.2))]
    ),
    &repeat::<3>(1.0, circle(3.5), &[heal(50.0)]),
    &repeat::<3>(
        1.0,
        circle(3.0),
        &[damage(20.0), grant(ArcaneSurge.lasting(1.2))]
    )
);
