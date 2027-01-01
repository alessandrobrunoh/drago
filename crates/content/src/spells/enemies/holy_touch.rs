use drago_macros::spell;

/// The only primary spell with a cost: for free, who heals would cancel forever
/// the damage of one enemy.
#[spell(
    key = "holy_touch",
    name = "Tocco di luce",
    cooldown = ENEMY_RHYTHM,
    cast_time = QUICK,
    mana = 4.0,
    targeting = Unit(Allied),
    range = 8.0,
    look = Light,
    steps = [hit(Shape::Unit, &[heal(24.0)])],
)]
pub struct HolyTouch {}
