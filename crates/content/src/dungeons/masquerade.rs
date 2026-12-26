use drago_macros::{dungeon, map};

/// A palace where everybody looks like somebody else.
#[dungeon(
    key = "masquerade",
    name = "La Corte delle Maschere",
    hint = "Non fidarti di una faccia che conosci.",
    map = Palace,
    boss = Shaman,
    arena = 9.0,
)]
pub struct Masquerade {}

#[map(
    key = "palace",
    rows = [
        "##############                ",
        "#............#                ",
        "#.@..........#################",
        "#<......s....,,,,,...........#",
        "#............,,,,,...........#",
        "#.......s....#######.........#",
        "#............#     #..B......#",
        "##############     #.........#",
        "                   #.........#",
        "                   #........C#",
        "                   #.........#",
        "                   ###########",
    ],
    mobs = [('s', Shaman)],
)]
pub struct Palace {}
