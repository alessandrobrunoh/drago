use drago_macros::spell;

/// It pierces the defences, not the characters: it stops at the first.
#[spell(
    key = "piercing_arrow",
    name = "Freccia perforante",
    cooldown = ENEMY_RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Physical,
    delivery = projectile(16.0, 0.4),
    is_arrow = true,
    targeting = Direction,
    range = 8.5,
    look = Arrow,
    steps = [hit(Shape::Unit, &[damage(65.0), inflict(Pierced)])],
)]
pub struct PiercingArrow {}
