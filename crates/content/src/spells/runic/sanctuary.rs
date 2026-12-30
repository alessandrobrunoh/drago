use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

/// A place where nobody is stunned or moved. It does the same with every rune,
/// only its look changes.
#[spell(
    key = "runic_sanctuary",
    name = "Santuario",
    cooldown = 20.0,
    cast_time = INSTANT,
    mana = 30.0,
    range = 7.0,
    targeting = Ground,
    look = Leaf,
    max_targets = 10,
    area_duration = 5.0,
    steps = repeat::<10>(0.5, circle(3.0), &[grant(Steadfast)]),
)]
pub struct RunicSanctuary {}

runic_variants!(
    RunicSanctuary,
    &repeat::<10>(0.5, circle(3.0), &[grant(Steadfast)]),
    &repeat::<10>(0.5, circle(3.0), &[grant(Steadfast)]),
    &repeat::<10>(0.5, circle(3.0), &[grant(Steadfast)]),
    &repeat::<10>(0.5, circle(3.0), &[grant(Steadfast)])
);
