use drago_macros::spell;

#[spell(
    key = "first_song",
    name = "Primo canto",
    cooldown = 32.0,
    cast_time = NORMAL,
    mana = 50.0,
    targeting = Caster,
    look = Light,
    steps = repeat::<5>(0.8, circle(4.5), &[heal(42.0)]),
)]
pub struct FirstSong {}
