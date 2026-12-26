use drago_macros::spell;

/// The braziers in its area go out: this part is in the rules of the
/// lighthouse. Nothing stops it, so the long cast is all the warning there is.
#[spell(
    key = "snuffing_wings",
    name = "Ali che spengono",
    cooldown = 8.0,
    cast_time = 1.6,
    interruptible = false,
    mana = 0.0,
    school = Physical,
    targeting = Caster,
    look = Dark,
    steps = [hit(circle(4.0), &[damage(140.0), push(2.0)])],
)]
pub struct SnuffingWings {}
