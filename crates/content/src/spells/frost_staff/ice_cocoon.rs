use drago_macros::spell;

#[spell(
    key = "ice_cocoon",
    name = "Bozzolo",
    cooldown = 14.0,
    cast_time = QUICK,
    mana = 25.0,
    targeting = Unit(Allied),
    range = 7.0,
    look = Frost,
    steps = [hit(Shape::Unit, &[grant(Warded.shielding(105.0))])],
)]
pub struct IceCocoon {}
