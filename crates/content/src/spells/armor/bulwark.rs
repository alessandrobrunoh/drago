use drago_macros::spell;

/// It can also be cast on oneself, so it is slower to come back than
/// [`StoneSkin`](super::stone_skin::StoneSkin).
#[spell(
    key = "bulwark",
    name = "Scudo umano",
    cooldown = 30.0,
    cast_time = INSTANT,
    mana = 25.0,
    targeting = Unit(Allied),
    range = 7.0,
    look = Stone,
    steps = [hit(Shape::Unit, &[grant(Hardened)])],
)]
pub struct Bulwark {}
