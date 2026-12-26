use drago_macros::dungeon;

pub mod heart_hall;
pub mod stomach;
pub mod throat;

/// Inside the mother of Vharok, dead for a long time. Not all of her is.
#[dungeon(
    key = "dead_dragon",
    name = "Dentro il drago morto",
    hint = "Qualcosa, qui dentro, batte ancora. Quando si gonfia, mettiti dietro una costola.",
    floors = [Throat, Stomach, HeartHall],
    boss = Heart,
    arena = 11.5,
)]
pub struct DeadDragon {}
