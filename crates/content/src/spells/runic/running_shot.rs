use drago_macros::spell;

use crate::spells::runic_support::runic_variants;

#[spell(
    key = "runic_running_shot",
    name = "Tiro in corsa runico",
    cooldown = 4.0,
    cast_time = INSTANT,
    mana = 0.0,
    school = Physical,
    range = 6.0,
    targeting = Direction,
    look = Arrow,
    delivery = projectile(20.0, 0.5),
    walk = Free,
    motion = Motion::Dodge {
        distance: 2.0,
        direction: DodgeDirection::BackOrSide,
    },
    is_arrow = true,
    max_targets = 1,
    steps = [hit(Shape::Unit, &[damage(12.0)])],
)]
pub struct RunicRunningShot {}

runic_variants!(
    RunicRunningShot,
    &[hit(Shape::Unit, &[damage(110.0), inflict(RunicBurning)])],
    &[hit(
        Shape::Unit,
        &[damage(80.0), inflict(Hampered.lasting(1.5))]
    )],
    &[hit(Shape::Unit, &[damage(80.0), heal(45.0)])]
);
