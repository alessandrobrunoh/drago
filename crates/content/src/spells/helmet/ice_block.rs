use drago_macros::spell;

/// Out of the fight for a while: nothing touches the caster, and the caster can
/// do nothing.
#[spell(
    key = "ice_block",
    name = "Blocco di ghiaccio",
    cooldown = 45.0,
    cast_time = INSTANT,
    mana = 20.0,
    range = 0.0,
    targeting = Caster,
    look = Frost,
    channel = 4.0,
    walk = Still,
    interruptible = false,
    steps = [hit(Shape::Unit, &[grant(IceBound)])],
)]
pub struct IceBlock {}
