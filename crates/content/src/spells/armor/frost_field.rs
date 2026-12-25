use drago_macros::spell;

#[spell(
    key = "frost_field",
    name = "Campo di gelo",
    cooldown = 18.0,
    cast_time = INSTANT,
    targeting = Caster,
    look = Frost,
    steps = [hit(circle(3.0), &[inflict(Chilled)])],
)]
pub struct FrostField {}
