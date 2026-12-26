use drago_macros::spell;

#[spell(
    key = "spore",
    name = "Spora",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Magic,
    delivery = projectile(11.0, 0.6),
    targeting = Direction,
    range = 8.0,
    look = Leaf,
    steps = [hit(Shape::Unit, &[damage(70.0)])],
)]
pub struct Spore {}
