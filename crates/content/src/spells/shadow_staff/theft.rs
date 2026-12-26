use drago_macros::spell;

#[spell(
    key = "theft",
    name = "Furto",
    cooldown = 16.0,
    cast_time = QUICK,
    mana = 25.0,
    school = Magic,
    targeting = Unit(Hostile),
    range = 7.0,
    look = Dark,
    // The buffs go first, or their shield would take the damage.
    steps = [hit(
        Shape::Unit,
        &[purge(), damage(85.0), to_caster(Warded.shielding(70.0))],
    )],
)]
pub struct Theft {}
