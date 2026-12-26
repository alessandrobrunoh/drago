use drago_macros::spell;

#[spell(
    key = "planted",
    name = "Piantato",
    cooldown = 24.0,
    cast_time = INSTANT,
    channel = 2.0,
    mana = 20.0,
    targeting = Caster,
    look = Stone,
    // The largest shield stays: each beat makes it whole again, and thicker.
    steps = [
        hit(
            Shape::Unit,
            &[
                grant(Unstoppable.lasting(2.0)),
                grant(Warded.shielding(50.0).lasting(3.0)),
            ],
        ),
        hit(Shape::Unit, &[grant(Warded.shielding(100.0).lasting(3.0))]).after(0.5),
        hit(Shape::Unit, &[grant(Warded.shielding(150.0).lasting(3.0))]).after(1.0),
        hit(Shape::Unit, &[grant(Warded.shielding(200.0).lasting(3.0))]).after(1.5),
    ],
)]
pub struct Planted {}
