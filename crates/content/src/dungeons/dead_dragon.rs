use drago_macros::{dungeon, map};

/// Inside the mother of Vharok, dead for a long time. Not all of her is.
#[dungeon(
    key = "dead_dragon",
    name = "Dentro il drago morto",
    hint = "Qualcosa, qui dentro, batte ancora.",
    map = Carcass,
    boss = Goblin,
    arena = 9.0,
)]
pub struct DeadDragon {}

#[map(
    key = "carcass",
    rows = [
        "##############                ",
        "#............#                ",
        "#.@..........#################",
        "#<......g....,,,,,...........#",
        "#............,,,,,...........#",
        "#.......g....#######.........#",
        "#............#     #..B......#",
        "##############     #.........#",
        "                   #.........#",
        "                   #........C#",
        "                   #.........#",
        "                   ###########",
    ],
    mobs = [('g', Goblin)],
)]
pub struct Carcass {}
