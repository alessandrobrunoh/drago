use drago_macros::spell;

#[spell(
    key = "quick_hand",
    name = "Mano veloce",
    cooldown = 18.0,
    cast_time = INSTANT,
    mana = 20.0,
    targeting = Caster,
    look = Rage,
    steps = [hit(Shape::Unit, &[grant(Nimble)])],
)]
pub struct QuickHand {}
