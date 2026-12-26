use drago_macros::spell;

#[spell(
    key = "stomp",
    name = "Pestone",
    cooldown = 14.0,
    cast_time = NORMAL,
    mana = 25.0,
    school = Physical,
    targeting = Caster,
    look = Stone,
    threat = 200.0,
    steps = [hit(circle(3.5), &[damage(70.0), inflict(Rooted)])],
)]
pub struct Stomp {}
