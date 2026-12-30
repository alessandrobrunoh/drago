use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_backflip",
    name = "Salto indietro",
    cooldown = 14.0,
    cast_time = INSTANT,
    mana = 20.0,
    school = Physical,
    range = 0.0,
    targeting = Direction,
    look = Arrow,
    motion = Motion::Dodge {
        distance: 4.0,
        direction: DodgeDirection::Back,
    },
    walk = Free,
    max_targets = 5,
    steps = [hit(circle(2.0), &[damage(45.0)]).forward(4.0)],
)]
pub struct RunicBackflip {}

runic_variants!(
    RunicBackflip,
    &[hit(circle(2.0), &[damage(110.0), inflict(RunicBurning)]).forward(4.0)],
    &[hit(circle(2.0), &[damage(50.0), inflict(Rooted.lasting(1.4))]).forward(4.0)],
    &[hit(circle(2.0), &[heal(70.0), heal_caster(40.0)]).forward(4.0)],
    &[hit(circle(2.0), &[damage(40.0), inflict(Silenced.lasting(0.8))]).forward(4.0)]
);
