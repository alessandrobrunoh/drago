use drago_macros::spell;

#[spell(
    key = "flare_bolt",
    name = "Dardo razzo",
    cooldown = 14.0,
    cast_time = NORMAL,
    mana = 25.0,
    school = Physical,
    delivery = projectile(13.0, 0.5),
    is_arrow = true,
    targeting = Direction,
    range = 9.0,
    look = Fire,
    steps = [hit(Shape::Unit, &[damage(90.0), inflict(Exposed)])],
)]
pub struct FlareBolt {}
