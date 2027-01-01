use drago_macros::spell;

#[spell(
    key = "fireball",
    name = "Palla di fuoco",
    cooldown = ENEMY_RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Magic,
    delivery = projectile(12.0, 0.5),
    targeting = Direction,
    range = 9.0,
    look = Fire,
    steps = [hit(Shape::Unit, &[damage(60.0), inflict(Burning)])],
)]
pub struct Fireball {}
