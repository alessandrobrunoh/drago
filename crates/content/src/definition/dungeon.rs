use super::Faction;
use crate::{ActorKind, MapId};

/// Longest side of the drawing of a floor, in tiles.
pub const MAP_SIDE: usize = 80;
/// Floors of a dungeon, at most.
pub const MOST_FLOORS: usize = 5;
/// Letters of the secret passages. Each one joins two places of a floor.
pub const SECRETS: [char; 3] = ['X', 'Y', 'Z'];

/// The plan of a floor of a dungeon, drawn with letters. Each letter is a tile:
/// the columns go down to the right of the screen, the rows down to the left.
///
/// | Letter      | Tile                                                        |
/// |-------------|-------------------------------------------------------------|
/// | space       | nothing at all                                              |
/// | `.` `,`     | the two grounds of the dungeon                              |
/// | `#`         | a wall, which joins those next to it                        |
/// | `1`-`5`     | furniture to walk around: the dungeon says how it looks     |
/// | `6`-`9`     | furniture to walk through                                   |
/// | `@`         | where people arrive                                         |
/// | `<`         | the way back: out of the first floor, to the one before     |
/// | `>`         | the way to the next floor. Not in the last one              |
/// | `O`         | a hole, to the `o` of the next floor                        |
/// | `o`         | where one lands from the hole of the floor before           |
/// | `X` `Y` `Z` | a secret passage between two places with the same letter    |
/// | `S`         | the shortcut between the first floor and the others         |
/// | `c`         | a small chest                                               |
/// | `B`         | the place of the boss, in the last floor                    |
/// | `C`         | its chest                                                   |
/// | `E`         | the portal that lets out who has killed it                  |
/// | others      | an enemy, as `mobs` says                                    |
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

    /// How many times a letter is in the drawing.
    const fn count(&self, letter: u8) -> usize {
        let mut found = 0;
        let mut y = 0;
        while y < self.rows.len() {
            let row = self.rows[y].as_bytes();
            let mut x = 0;
            while x < row.len() {
                if row[x] == letter {
                    found += 1;
                }
                x += 1;
            }
            y += 1;
        }
        found
    }

    const fn is_known(&self, letter: u8) -> bool {
        if matches!(
            letter,
            b' ' | b'.' | b',' | b'#' | b'@' | b'<' | b'>' | b'O' | b'o' | b'X'
                ..=b'Z' | b'S' | b'c' | b'B' | b'C' | b'E' | b'1'..=b'9'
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
                x += 1;
            }
            y += 1;
        }
        assert!(
            self.count(b'@') == 1,
            "the map needs one `@`, where people arrive"
        );
        assert!(self.count(b'<') == 1, "the map needs one `<`, the way back");
        assert!(self.count(b'S') == 1, "the map needs one `S`, the shortcut");
        let mut index = 0;
        while index < SECRETS.len() {
            assert!(
                matches!(self.count(SECRETS[index] as u8), 0 | 2),
                "a secret passage needs its letter twice"
            );
            index += 1;
        }
    }

    /// What depends on the place of the floor in its dungeon.
    const fn check_place(&self, is_first: bool, is_last: bool) {
        let last = is_last as usize;
        assert!(
            self.count(b'>') == 1 - last,
            "every floor but the last needs one `>`, the way to the next"
        );
        assert!(
            self.count(b'B') == last,
            "only the last floor needs one `B`, for the boss"
        );
        assert!(
            self.count(b'C') == last,
            "only the last floor needs one `C`, for the chest"
        );
        assert!(
            self.count(b'E') == last,
            "only the last floor needs one `E`, to get out after the boss"
        );
        assert!(
            !is_first || self.count(b'o') == 0,
            "nobody falls into the first floor"
        );
    }
}

/// A place apart from the world, reached through its portals. Behind each portal
/// there is a copy of it, the same for whoever goes through.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DungeonDef {
    pub name: &'static str,
    /// Read while it loads.
    pub hint: &'static str,
    /// From the first to the one of the boss. The way to the next one opens when
    /// nobody is left alive.
    pub floors: &'static [MapId],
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
        floors: &[],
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
        let count = self.floors.len();
        assert!(count > 0, "a dungeon needs a floor");
        assert!(count <= MOST_FLOORS, "the dungeon has too many floors");
        let mut index = 0;
        while index < count {
            let map = self.floors[index].def();
            let is_last = index + 1 == count;
            map.check_place(index == 0, is_last);
            let landings = if is_last {
                0
            } else {
                self.floors[index + 1].def().count(b'o')
            };
            let holes = map.count(b'O');
            assert!(holes <= 1, "a floor can have one hole");
            assert!(
                holes == landings,
                "a hole `O` needs an `o` in the next floor, and the other way round"
            );
            index += 1;
        }
    }
}
