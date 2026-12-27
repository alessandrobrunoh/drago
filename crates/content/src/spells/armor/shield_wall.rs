use drago_macros::spell;

/// Whoever stands behind is safe from arrows.
#[spell(
    key = "shield_wall",
    name = "Muraglia",
    cooldown = 30.0,
    cast_time = INSTANT,
    mana = 25.0,
    targeting = Caster,
    look = Stone,
    steps = [hit(Shape::Unit, &[grant(ShieldRaised)])],
)]
pub struct ShieldWall {}
