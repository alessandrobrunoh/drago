use drago_macros::spell;

#[spell(
    key = "battle_roar",
    name = "Ruggito",
    cooldown = 25.0,
    cast_time = INSTANT,
    mana = 25.0,
    targeting = Caster,
    look = Rage,
    max_targets = 10,
    steps = [hit(circle(4.0), &[purge(), inflict(Silenced)])],
)]
pub struct BattleRoar {}
