use drago_macros::spell;

#[spell(
    key = "snare",
    name = "Tagliola",
    cooldown = 16.0,
    cast_time = NORMAL,
    mana = 25.0,
    school = Physical,
    targeting = Ground,
    range = 7.0,
    look = Stone,
    steps = [hit(circle(1.8), &[damage(95.0), inflict(Rooted)]).after(0.35)],
)]
pub struct Snare {}
