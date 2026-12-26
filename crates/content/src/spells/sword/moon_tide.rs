use drago_macros::spell;

#[spell(
    key = "moon_tide",
    name = "Marea di luna",
    cooldown = 32.0,
    cast_time = QUICK,
    channel = 0.9,
    mana = 50.0,
    school = Physical,
    targeting = Direction,
    look = Slash,
    steps = [
        hit(cone(2.5, 95.0), &[damage(150.0)]),
        hit(cone(3.75, 95.0), &[damage(180.0)]).after(0.3),
        hit(cone(5.0, 95.0), &[damage(220.0)]).after(0.6),
    ],
)]
pub struct MoonTide {}
