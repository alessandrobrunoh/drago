use drago_macros::spell;

#[spell(
    key = "brambles",
    name = "Rovi",
    cooldown = 16.0,
    cast_time = NORMAL,
    mana = 25.0,
    school = Magic,
    targeting = Ground,
    range = 7.0,
    look = Leaf,
    steps = [hit(wall(6.0, 1.2), &[damage(40.0), inflict(Rooted)])],
)]
pub struct Brambles {}
