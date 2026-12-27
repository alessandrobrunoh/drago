use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_flank",
    name = "Fianco runico",
    cooldown = 14.0,
    cast_time = INSTANT,
    mana = 20.0,
    school = Physical,
    range = 0.0,
    targeting = Direction,
    look = Slash,
    motion = dash(4.0, 0.2),
    max_targets = 5,
    steps = [hit(Shape::Path { length: 4.0, width: 1.0 }, &[damage(12.0)])],
)]
pub struct RunicFlank {}

runic_variants!(
    RunicFlank,
    &[hit(
        Shape::Path {
            length: 4.0,
            width: 1.0
        },
        &[damage(110.0), inflict(RunicBurning)]
    )],
    &[hit(
        Shape::Path {
            length: 4.0,
            width: 1.0
        },
        &[
            damage(70.0),
            inflict(Staggered),
            to_caster(Warded.shielding(60.0).lasting(3.0))
        ]
    )],
    &[hit(
        Shape::Path {
            length: 4.0,
            width: 1.0
        },
        &[heal(60.0), grant(Tailwind.lasting(2.0))]
    )]
);
