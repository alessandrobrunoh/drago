use drago_macros::spell;

#[spell(
    key = "tether_arrow",
    name = "Freccia laccio",
    cooldown = 14.0,
    cast_time = NORMAL,
    mana = 25.0,
    school = Physical,
    delivery = projectile(15.0, 0.45),
    is_arrow = true,
    targeting = Direction,
    range = 8.5,
    look = Arrow,
    steps = [hit(Shape::Unit, &[damage(100.0), inflict(Rooted.lasting(1.2))])],
)]
pub struct TetherArrow {}
