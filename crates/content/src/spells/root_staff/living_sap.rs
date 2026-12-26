use drago_macros::spell;

#[spell(
    key = "living_sap",
    name = "Linfa viva",
    cooldown = 12.0,
    cast_time = QUICK,
    mana = 25.0,
    targeting = Unit(Allied),
    range = 8.0,
    look = Leaf,
    steps = [hit(
        Shape::Unit,
        &[
            grant(Regenerating.healing(18.0).lasting(6.0)),
            grant(Tailwind.lasting(6.0)),
        ],
    )],
)]
pub struct LivingSap {}
