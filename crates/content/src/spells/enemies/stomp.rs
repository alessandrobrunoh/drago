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
    threat = 400.0,
    steps = [hit(circle(3.5), &[damage(130.0), inflict(Rooted)])],
)]
pub struct Stomp {}
