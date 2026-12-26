use drago_macros::spell;

#[spell(
    key = "rune_lining",
    name = "Fodera di rune",
    cooldown = 28.0,
    cast_time = INSTANT,
    mana = 10.0,
    targeting = Caster,
    look = Frost,
    steps = [
        hit(Shape::Unit, &[grant(Runic)]),
        hit(Shape::Unit, &[restore_mana(12.0)]).after(1.0),
        hit(Shape::Unit, &[restore_mana(12.0)]).after(2.0),
        hit(Shape::Unit, &[restore_mana(12.0)]).after(3.0),
        hit(Shape::Unit, &[restore_mana(12.0)]).after(4.0),
    ],
)]
pub struct RuneLining {}
