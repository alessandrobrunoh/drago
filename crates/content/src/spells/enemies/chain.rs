use drago_macros::spell;

#[spell(
    key = "chain",
    name = "Catena",
    cooldown = 14.0,
    cast_time = NORMAL,
    mana = 25.0,
    school = Physical,
    delivery = projectile(14.0, 0.5),
    targeting = Direction,
    range = 8.0,
    look = Stone,
    threat = 400.0,
    steps = [hit(Shape::Unit, &[damage(120.0), pull(8.0), inflict(Pierced)])],
)]
pub struct Chain {}
