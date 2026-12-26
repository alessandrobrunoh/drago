use drago_macros::spell;

#[spell(
    key = "ice_shard",
    name = "Scheggia di ghiaccio",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Magic,
    delivery = projectile(14.0, 0.4),
    targeting = Direction,
    range = 9.0,
    look = Frost,
    steps = [hit(Shape::Unit, &[damage(32.0), inflict(Chilled)])],
)]
pub struct IceShard {}
