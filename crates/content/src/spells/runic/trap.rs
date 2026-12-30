use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_trap",
    name = "Trappola",
    cooldown = 14.0,
    cast_time = NORMAL,
    mana = 20.0,
    school = Physical,
    range = 5.0,
    targeting = Ground,
    look = Arrow,
    walk = Still,
    max_targets = 3,
    trigger = Trigger::FirstEligible { side: Hostile, timeout: 10.0 },
    steps = [hit(circle(1.5), &[damage(55.0)])],
)]
pub struct RunicTrap {}

runic_variants!(
    RunicTrap,
    &[hit(
        circle(1.5),
        &[damage(80.0), inflict(RunicTorch.lasting(4.0))]
    )],
    &[hit(
        circle(1.5),
        &[damage(60.0), inflict(Rooted.lasting(1.5))]
    )],
    &[hit(circle(1.5), &[heal(80.0)])],
    &[hit(
        circle(1.5),
        &[damage(45.0), inflict(Silenced), inflict(ArcaneMark)]
    )],
    holy {
        trigger: Trigger::FirstEligible {
            side: Allied,
            timeout: 10.0,
        }
    }
);
