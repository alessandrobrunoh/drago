use drago_macros::spell;

#[spell(
    key = "frost_field",
    name = "Campo di gelo",
    cooldown = 18.0,
    cast_time = INSTANT,
    mana = 20.0,
    targeting = Caster,
    look = Frost,
    steps = [hit(circle(3.0), &[inflict(Chilled)])],
)]
pub struct FrostField {}
