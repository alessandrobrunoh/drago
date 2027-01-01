use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

/// A wide slash that leaves nobody in front with a voice.
#[spell(
    key = "runic_hush",
    name = "Taglio del silenzio",
    cooldown = 35.0,
    cast_time = INSTANT,
    mana = 45.0,
    school = Physical,
    targeting = Direction,
    look = Slash,
    steps = [hit(cone(5.0, 110.0), &[damage(240.0), inflict(Silenced.lasting(2.0))])],
)]
pub struct RunicHush {}

runic_variants!(
    RunicHush,
    &[hit(
        cone(5.0, 110.0),
        &[
            damage(700.0),
            inflict(Silenced.lasting(1.2)),
            inflict(RunicBurning)
        ]
    )],
    &[hit(
        cone(5.0, 110.0),
        &[
            damage(250.0),
            inflict(Silenced.lasting(2.5)),
            inflict(RunicWeakened.lasting(4.0))
        ]
    )],
    &[
        hit(cone(5.0, 110.0), &[damage(160.0)]),
        hit(circle(5.0), &[heal(420.0)])
    ],
    &[
        hit(
            cone(5.0, 110.0),
            &[damage(190.0), purge(), inflict(ArcaneMark.lasting(5.0))]
        ),
        hit(circle(5.0), &[grant(ArcaneWard.shielding(280.0))])
    ],
    stone { threat: 400.0 }
);
