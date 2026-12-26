use drago_macros::spell;

#[spell(
    key = "ice_sheet",
    name = "Lastra",
    cooldown = 14.0,
    cast_time = NORMAL,
    mana = 25.0,
    school = Magic,
    targeting = Direction,
    look = Frost,
    steps = [hit(line(7.0, 1.6), &[damage(100.0), inflict(Rooted)])],
)]
pub struct IceSheet {}
