use drago_macros::spell;

#[spell(
    key = "double_tip",
    name = "Doppia punta",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Physical,
    targeting = Direction,
    look = Slash,
    steps = [
        hit(line(2.5, 0.6), &[damage(16.0)]),
        hit(line(4.5, 0.6), &[damage(18.0)]).after(0.25),
    ],
)]
pub struct DoubleTip {}
