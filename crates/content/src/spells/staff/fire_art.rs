use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

/// One person, held by the eye for three seconds: every second a circle opens
/// under their feet, wherever they have gone. The circles are
/// [`super::art_circle::RunicArtCircle`].
#[spell(
    key = "runic_fire_art",
    name = "Fire Art",
    cooldown = 20.0,
    cast_time = HEAVY,
    channel = 3.0,
    mana = 35.0,
    school = Magic,
    range = 9.0,
    targeting = Unit(Hostile),
    look = Light,
    steps = repeat::<3>(
        1.0,
        Shape::Unit,
        &[damage(25.0), raise(crate::SpellId::RunicArtCircle)],
    ),
)]
pub struct RunicFireArt {}

runic_variants!(
    RunicFireArt,
    &repeat::<3>(
        1.0,
        Shape::Unit,
        &[damage(70.0), raise(crate::SpellId::RunicArtCircle)]
    ),
    &repeat::<3>(
        1.0,
        Shape::Unit,
        &[
            damage(30.0),
            inflict(RunicWeakened),
            raise(crate::SpellId::RunicArtCircle)
        ]
    ),
    &repeat::<3>(
        1.0,
        Shape::Unit,
        &[heal(80.0), raise_for_ally(crate::SpellId::RunicArtCircle)]
    ),
    &repeat::<3>(
        1.0,
        Shape::Unit,
        &[
            grant(ArcaneWard.shielding(180.0)),
            raise_for_ally(crate::SpellId::RunicArtCircle)
        ]
    ),
    stone { threat: 150.0 },
    holy {
        targeting: Unit(Allied)
    },
    arcane {
        targeting: Unit(Allied)
    }
);
