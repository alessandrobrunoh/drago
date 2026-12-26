use drago_macros::spell;

#[spell(
    key = "vault",
    name = "Salto con l'asta",
    cooldown = 12.0,
    cast_time = INSTANT,
    motion = dash(5.0, 0.3),
    mana = 25.0,
    school = Physical,
    targeting = Direction,
    look = Stone,
    // On landing.
    steps = [hit(circle(2.0), &[damage(85.0)]).after(0.3)],
)]
pub struct Vault {}
