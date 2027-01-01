use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

/// Each arrow leaves holes in the armour of everybody it goes through.
#[spell(
    key = "runic_arrow",
    name = "Freccia perforante",
    cooldown = RHYTHM,
    cast_time = INSTANT,
    mana = 0.0,
    school = Physical,
    range = 9.0,
    targeting = Direction,
    look = Arrow,
    delivery = piercing(22.0, 0.5),
    is_arrow = true,
    steps = [hit(Shape::Unit, &[damage(70.0), inflict(Riddled)])],
)]
pub struct RunicArrow {}

runic_variants!(
    RunicArrow,
    &[hit(
        Shape::Unit,
        &[damage(185.0), inflict(Riddled), inflict(RunicBurning)]
    )],
    &[hit(
        Shape::Unit,
        &[
            damage(70.0),
            inflict(Riddled),
            inflict(RunicWeakened.lasting(3.0)),
            to_caster(Stoneguard)
        ]
    )],
    &[hit(
        Shape::Unit,
        &[damage(55.0), inflict(Riddled), heal(200.0)]
    )],
    &[hit(
        Shape::Unit,
        &[
            damage(65.0),
            inflict(Riddled),
            inflict(ArcaneMark.lasting(3.0))
        ]
    )],
    stone { threat: 200.0 },
    holy {
        cooldown: 2.0,
        cast_time: NORMAL,
        mana: 6.0
    }
);
