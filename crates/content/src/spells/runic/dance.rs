use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_dance",
    name = "Danza",
    cooldown = 14.0,
    cast_time = INSTANT,
    mana = 15.0,
    school = Physical,
    range = 0.0,
    targeting = Direction,
    look = Slash,
    motion = dash(3.0, 0.15),
    max_targets = 3,
    escalation = Escalation::Area { starts_at: 3, per_target: 0.05, max_bonus: 0.25 },
    recast = Recast { within: 4.0, count: 3, cooldowns: &[14.0, 22.0, 30.0] },
    steps = [hit(Shape::Path { length: 3.0, width: 1.0 }, &[damage(50.0)])],
)]
pub struct RunicDance {}

runic_variants!(
    RunicDance,
    &[hit(
        Shape::Path {
            length: 3.0,
            width: 1.0
        },
        &[damage(130.0)]
    )],
    &[hit(
        Shape::Path {
            length: 3.0,
            width: 1.0
        },
        &[
            damage(60.0),
            to_caster(Warded.shielding(70.0)),
            inflict_on_recast(Stunned.lasting(1.0), 3),
        ]
    )],
    &[hit(
        Shape::Path {
            length: 3.0,
            width: 1.0
        },
        &[heal(80.0), cleanse_one()]
    )],
    &[hit(
        Shape::Path {
            length: 3.0,
            width: 1.0
        },
        &[
            damage(45.0),
            grant(ArcaneSurge),
            inflict_on_recast(Silenced.lasting(1.0), 3),
        ]
    )]
);
