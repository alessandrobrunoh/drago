use super::Faction;
use crate::{ActorKind, MapId};

/// Longest side of the drawing of a dungeon, in tiles.
pub const MAP_SIDE: usize = 80;

/// The plan of a dungeon, drawn with letters. Each letter is a tile: the columns
/// go down to the right of the screen, the rows down to the left.
///
/// | Letter  | Tile                                                            |
/// |---------|-----------------------------------------------------------------|
/// | space   | nothing at all                                                  |
/// | `.` `,` | the two floors of the dungeon                                   |
/// | `#`     | a wall, which joins those next to it                            |
/// | `1`-`5` | furniture to walk around: the dungeon says how it looks         |
/// | `6`-`9` | furniture to walk through                                       |
/// | `@`     | where people arrive                                             |
/// | `<`     | the portal to go back                                           |
/// | `B`     | the place of the boss                                           |
/// | `C`     | the chest                                                       |
/// | others  | an enemy, as `mobs` says                                        |
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapDef {
    /// All of the same length.
    pub rows: &'static [&'static str],
    /// The enemy behind each letter.
    pub mobs: &'static [(char, ActorKind)],
}

impl MapDef {
    pub(crate) const PLAIN: Self = Self {
        rows: &[],
        mobs: &[],
    };

    /// Letter of a tile, if the drawing gets there.
    pub fn letter(&self, column: usize, row: usize) -> Option<char> {
        let row = self.rows.get(row)?.as_bytes();
        row.get(column).copied().map(char::from)
    }

    /// Every letter with its column and its row.
    pub fn letters(&self) -> impl Iterator<Item = (usize, usize, char)> {
        self.rows.iter().enumerate().flat_map(|(y, row)| {
            row.bytes()
                .enumerate()
                .map(move |(x, letter)| (x, y, char::from(letter)))
        })
    }

    /// The enemy behind a letter.
    pub fn mob(&self, letter: char) -> Option<ActorKind> {
        let mob = self.mobs.iter().find(|(other, _)| *other == letter);
        mob.map(|(_, kind)| *kind)
    }

    const fn is_known(&self, letter: u8) -> bool {
        if matches!(
            letter,
            b' ' | b'.' | b',' | b'#' | b'@' | b'<' | b'B' | b'C' | b'1'..=b'9'
        ) {
            return true;
        }
        let mut index = 0;
        while index < self.mobs.len() {
            if self.mobs[index].0 as u32 == letter as u32 {
                return true;
            }
            index += 1;
        }
        false
    }

    pub(crate) const fn check(&self) {
        assert!(!self.rows.is_empty(), "the map is empty");
        assert!(self.rows.len() <= MAP_SIDE, "the map has too many rows");
        let width = self.rows[0].len();
        assert!(width <= MAP_SIDE, "the rows of the map are too long");
        // Arrival, portal, boss and chest.
        let mut found = [0; 4];
        let mut y = 0;
        while y < self.rows.len() {
            let row = self.rows[y].as_bytes();
            assert!(
                row.len() == width,
                "the rows of the map must be equally long"
            );
            let mut x = 0;
            while x < width {
                assert!(
                    self.is_known(row[x]),
                    "a letter of the map means nothing: add it to `mobs`"
                );
                match row[x] {
                    b'@' => found[0] += 1,
                    b'<' => found[1] += 1,
                    b'B' => found[2] += 1,
                    b'C' => found[3] += 1,
                    _ => {}
                }
                x += 1;
            }
            y += 1;
        }
        assert!(found[0] == 1, "the map needs one `@`, where people arrive");
        assert!(
            found[1] == 1,
            "the map needs one `<`, the portal to go back"
        );
        assert!(found[2] == 1, "the map needs one `B`, for the boss");
        assert!(found[3] == 1, "the map needs one `C`, for the chest");
    }
}

/// A place apart from the world, reached through its portals. Behind each portal
/// there is a copy of it, the same for whoever goes through.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DungeonDef {
    pub name: &'static str,
    /// Read while it loads.
    pub hint: &'static str,
    pub map: MapId,
    /// It fights after everybody else is dead, and guards the chest.
    pub boss: ActorKind,
    /// Distance from the place of the boss at which its room ends. The boss
    /// fights only while somebody is there.
    pub arena: f32,
}

impl DungeonDef {
    pub(crate) const PLAIN: Self = Self {
        name: "",
        hint: "",
        map: MapId::ALL[0],
        boss: ActorKind::ALL[0],
        arena: 10.0,
    };

    pub(crate) const fn check(&self) {
        assert!(!self.name.is_empty(), "the name is empty");
        assert!(!self.hint.is_empty(), "the hint is empty");
        assert!(self.arena > 0.0, "the room of the boss has no size");
        assert!(
            matches!(self.boss.def().faction, Faction::Enemies),
            "the boss must be an enemy"
        );
    }
}
