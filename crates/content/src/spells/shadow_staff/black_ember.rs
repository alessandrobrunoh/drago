use drago_macros::spell;

#[spell(
    key = "black_ember",
    name = "Tizzone nero",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Magic,
    delivery = projectile(14.0, 0.4),
    targeting = Direction,
    range = 9.0,
    look = Dark,
    steps = [hit(Shape::Unit, &[damage(78.0)])],
)]
pub struct BlackEmber {}
