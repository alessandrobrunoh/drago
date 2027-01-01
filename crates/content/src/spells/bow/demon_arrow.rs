use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

/// It grows with everyone it goes through, and from the fourth on it is
/// terrible: a line of people is its best target.
#[spell(
    key = "runic_demon_arrow",
    name = "Freccia demoniaca",
    cooldown = 35.0,
    cast_time = INSTANT,
    mana = 45.0,
    school = Physical,
    range = 11.0,
    targeting = Direction,
    look = Arrow,
    delivery = piercing(24.0, 2.0),
    is_arrow = true,
    escalation = Escalation::Ordered {
        multipliers: &[1.0, 1.15, 1.3],
        default_multiplier: 2.0,
    },
    steps = [hit(Shape::Unit, &[damage(230.0)])],
)]
pub struct RunicDemonArrow {}

runic_variants!(
    RunicDemonArrow,
    &[hit(Shape::Unit, &[damage(680.0), inflict(RunicBurning)])],
    &[hit(
        Shape::Unit,
        &[
            damage(240.0),
            push(2.5),
            inflict(RunicWeakened.lasting(4.0))
        ]
    )],
    &[hit(Shape::Unit, &[damage(150.0), heal(400.0)])],
    &[hit(
        Shape::Unit,
        &[
            damage(190.0),
            purge(),
            inflict(ArcaneMark.lasting(5.0)),
            grant(ArcaneWard.shielding(260.0))
        ]
    )],
    stone { threat: 400.0 },
    // A group in line must not come back to full health.
    holy {
        escalation: Some(Escalation::Ordered {
            multipliers: &[1.0, 1.1, 1.2],
            default_multiplier: 1.3,
        })
    }
);
