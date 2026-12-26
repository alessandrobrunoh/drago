use drago_macros::spell;

#[spell(
    key = "bile",
    name = "Bile ardente",
    cooldown = 5.0,
    cast_time = HEAVY,
    mana = 10.0,
    school = Magic,
    targeting = Ground,
    range = 7.0,
    look = Fire,
    steps = [hit(circle(1.5), &[damage(140.0), inflict(Burning)]).after(0.8)],
)]
pub struct Bile {}
