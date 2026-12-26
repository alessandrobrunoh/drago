use drago_macros::{dungeon, map};

/// Dark but for its braziers. The light is a help and a danger.
#[dungeon(
    key = "lighthouse",
    name = "Il Faro Spento",
    hint = "Chi sta nella luce vede. E viene visto.",
    map = LampRoom,
    boss = Archer,
    arena = 9.0,
)]
pub struct Lighthouse {}

#[map(
    key = "lamp_room",
    rows = [
        "##############                ",
        "#............#                ",
        "#.@..........#################",
        "#<......a....,,,,,...........#",
        "#............,,,,,...........#",
        "#.......a....#######.........#",
        "#............#     #..B......#",
        "##############     #.........#",
        "                   #.........#",
        "                   #........C#",
        "                   #.........#",
        "                   ###########",
    ],
    mobs = [('a', Archer)],
)]
pub struct LampRoom {}
