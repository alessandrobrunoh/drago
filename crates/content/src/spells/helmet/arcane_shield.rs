use drago_macros::spell;

#[spell(
    key = "arcane_shield",
    name = "Scudo arcano",
    cooldown = 25.0,
    cast_time = INSTANT,
    mana = 0.0,
    targeting = Caster,
    look = Frost,
    steps = [hit(
        Shape::Unit,
        &[
            grant(Warded.shielding(120.0).lasting(4.0)),
            restore_mana(40.0),
        ],
    )],
)]
pub struct ArcaneShield {}
