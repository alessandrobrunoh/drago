use drago_macros::dungeon;

pub mod ballroom;
pub mod foyer;
pub mod mirror_maze;

/// A palace where a masked ball never ended, and everybody looks like somebody
/// else.
///
/// In its maps: 1 column, 2 laid table, 3 mirror, 4 candelabrum, 5 armchair, 6
/// cushions and curtains, 7 toppled goblets, 8 broken masks, 9 confetti. All that
/// is not `,` stands on marble, so nothing is on the carpets.
#[dungeon(
    key = "masquerade",
    name = "La Corte delle Maschere",
    hint = "Non fidarti di una faccia che conosci.",
    floors = [Foyer, MirrorMaze, Ballroom],
    boss = Faceless,
    arena = 12.5,
)]
pub struct Masquerade {}
