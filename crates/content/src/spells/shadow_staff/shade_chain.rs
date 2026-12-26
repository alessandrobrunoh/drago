use drago_macros::spell;

#[spell(
    key = "shade_chain",
    name = "Catena d'ombra",
    cooldown = 16.0,
    cast_time = QUICK,
    mana = 25.0,
    school = Magic,
    targeting = Unit(Hostile),
    range = 7.0,
    look = Dark,
    steps = [
        hit(Shape::Unit, &[damage(20.0), inflict(Rooted.lasting(1.5))]),
        hit(Shape::Unit, &[damage(15.0)]).after(1.0),
        hit(Shape::Unit, &[damage(15.0)]).after(2.0),
        hit(Shape::Unit, &[damage(15.0)]).after(3.0),
    ],
)]
pub struct ShadeChain {}
