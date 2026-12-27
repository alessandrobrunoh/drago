//! Where the copies of the dungeons are: at fixed places of the same map, in the
//! void beyond the open world. Each floor of a copy has a square of its own. They
//! are too far from each other, and from everything else, for anybody to see the
//! next one.

use bevy::prelude::*;
use drago_content::{
    ActorKind, DungeonId,
    definition::{MAP_SIDE, MapDef, SECRETS},
};
use serde::{Deserialize, Serialize};

use crate::{
    config::{FAME_RANGE, MAP_SEED, WORLD_SIZE},
    world::{
        grid::{Ground, Map, Prop, Tile, tile_center, tile_of},
        random::cell,
    },
};

/// Copies that exist at the same time, each one with its portal.
pub const SLOTS: usize = 12;

/// Tiles from a square to the next: three chunks are always in between.
const PITCH: i32 = 112;
/// First column, or row, of the squares beyond the open world.
const EDGE: i32 = WORLD_SIZE as i32 + 48;
/// Lines of squares beside the open world, and then those beyond it.
const BESIDE: i32 = 6;
const BEYOND: i32 = 3;
const LINES: i32 = BESIDE + BEYOND;
/// Squares beside the island too, which has the last corner for itself.
const SQUARES: usize = (LINES * LINES - BESIDE * BESIDE - 1) as usize;

/// Floors of all the dungeons before one. After the last, of all of them.
const fn floors_before(dungeon: usize) -> usize {
    let mut count = 0;
    let mut index = 0;
    while index < dungeon {
        count += DungeonId::ALL[index].def().floors.len();
        index += 1;
    }
    count
}

/// Different floors that there are in the whole game.
pub const FLOORS: usize = floors_before(DungeonId::ALL.len());

const _: () = assert!(
    FLOORS * SLOTS.div_ceil(DungeonId::ALL.len()) <= SQUARES,
    "too many floors for the map: raise `MAP_SIZE` and the lines of squares"
);

const _: () = assert!(
    FAME_RANGE < (PITCH - MAP_SIDE as i32) as f32,
    "a party would share the Fame of another floor"
);

/// Look of the furniture, from `1` to `9`: what can be walked through is last.
const FURNITURE: [Prop; 9] = [
    Prop::Pillar,
    Prop::Boulder,
    Prop::Crystal,
    Prop::DeadTree,
    Prop::Stump,
    Prop::Bush,
    Prop::Fern,
    Prop::Bones,
    Prop::Pebbles,
];

/// A copy, with all its floors.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Slot(u8);

/// A floor of a copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Storey {
    pub slot: Slot,
    /// From zero, where the portal leads.
    pub level: u8,
}

/// What there is only in the last floor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lair {
    pub boss: Vec2,
    pub chest: Vec2,
    /// Portal that appears when the boss dies.
    pub exit: Vec2,
}

/// Fixed points of a floor, on the ground.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub arrival: Vec2,
    pub back: Vec2,
    /// Way to the next floor.
    pub on: Option<Vec2>,
    pub hole: Option<Vec2>,
    /// Where one lands from the hole of the floor before.
    pub landing: Option<Vec2>,
    pub shortcut: Vec2,
    /// The two ends of each secret passage.
    pub secrets: Vec<[Vec2; 2]>,
    pub small_chests: Vec<Vec2>,
    pub lair: Option<Lair>,
    pub mobs: Vec<(ActorKind, Vec2)>,
}

impl Slot {
    pub fn all() -> impl Iterator<Item = Self> {
        (0..SLOTS as u8).map(Self)
    }

    pub fn index(self) -> usize {
        self.0.into()
    }

    /// The copy that holds a position, void around it included.
    pub fn at(position: Vec2) -> Option<Self> {
        Storey::at(position).map(|storey| storey.slot)
    }

    pub fn contains(self, position: Vec2) -> bool {
        Self::at(position) == Some(self)
    }

    /// The same slot is always the same dungeon.
    pub fn dungeon(self) -> DungeonId {
        DungeonId::ALL[self.index() % DungeonId::ALL.len()]
    }

    /// Its floors, from the first to the one of the boss.
    pub fn storeys(self) -> impl DoubleEndedIterator<Item = Storey> {
        let count = self.dungeon().def().floors.len() as u8;
        (0..count).map(move |level| Storey { slot: self, level })
    }

    pub fn storey(self, level: u8) -> Option<Storey> {
        self.storeys().nth(level.into())
    }

    pub fn first(self) -> Storey {
        Storey {
            slot: self,
            level: 0,
        }
    }

    pub fn last(self) -> Storey {
        self.storeys().next_back().unwrap_or(self.first())
    }

    /// Where the boss, its chest and the way out are.
    pub fn lair(self) -> Lair {
        let lair = self.last().layout().lair;
        lair.expect("the build checks the letters of every map")
    }
}

/// Tile where a line of squares begins.
const fn line_start(line: i32) -> i32 {
    if line < BESIDE {
        line * PITCH
    } else {
        EDGE + (line - BESIDE) * PITCH
    }
}

/// Line of squares on which a column, or a row, is.
fn line_at(along: i32) -> Option<i32> {
    let line = if along >= EDGE {
        BESIDE + (along - EDGE) / PITCH
    } else {
        along.div_euclid(PITCH)
    };
    let is_there = (0..LINES).contains(&line)
        && (line >= BESIDE) == (along >= EDGE)
        && along - line_start(line) < MAP_SIDE as i32;
    is_there.then_some(line)
}

/// Lines of a square, column first. The first ones are in the columns beside the
/// open world, down to the corner, and the others in the rows below it.
fn lines_of(square: i32) -> IVec2 {
    let beside = BEYOND * LINES - 1;
    if square < beside {
        IVec2::new(BESIDE + square / LINES, square % LINES)
    } else {
        let square = square - beside;
        IVec2::new(square % BESIDE, BESIDE + square / BESIDE)
    }
}

fn square_on(lines: IVec2) -> Option<i32> {
    let is_the_island = lines == IVec2::splat(LINES - 1);
    if is_the_island || lines.max_element() < BESIDE {
        None
    } else if lines.x >= BESIDE {
        Some((lines.x - BESIDE) * LINES + lines.y)
    } else {
        Some(BEYOND * LINES - 1 + (lines.y - BESIDE) * BESIDE + lines.x)
    }
}

impl Storey {
    /// The floor that holds a position, void around it included.
    pub fn at(position: Vec2) -> Option<Self> {
        let tile = tile_of(position);
        let lines = IVec2::new(line_at(tile.x)?, line_at(tile.y)?);
        let square = square_on(lines)? as usize;
        let (copy, floor) = (square / FLOORS, square % FLOORS);
        let dungeons = DungeonId::ALL.len();
        let dungeon = (0..dungeons).rfind(|index| floors_before(*index) <= floor)?;
        let slot = copy * dungeons + dungeon;
        (slot < SLOTS).then(|| Self {
            slot: Slot(slot as u8),
            level: (floor - floors_before(dungeon)) as u8,
        })
    }

    /// Place of its map among all the different ones: see [`FLOORS`].
    pub fn floor(self) -> usize {
        floors_before(self.slot.dungeon() as usize) + usize::from(self.level)
    }

    /// First tile of its square, which has a side of [`MAP_SIDE`].
    pub fn corner(self) -> IVec2 {
        let copy = self.slot.index() / DungeonId::ALL.len();
        let lines = lines_of((copy * FLOORS + self.floor()) as i32);
        IVec2::new(line_start(lines.x), line_start(lines.y))
    }

    pub fn is_last(self) -> bool {
        self == self.slot.last()
    }

    pub fn next(self) -> Option<Self> {
        self.slot.storey(self.level + 1)
    }

    pub fn previous(self) -> Option<Self> {
        self.slot.storey(self.level.checked_sub(1)?)
    }

    fn plan(self) -> &'static MapDef {
        let floors = self.slot.dungeon().def().floors;
        floors[usize::from(self.level)].def()
    }

    /// Where to stand next to something that blocks its tile. On the screen it is
    /// in front of it, if there is room.
    pub fn beside(self, at: Vec2) -> Vec2 {
        const AROUND: [IVec2; 8] = [
            IVec2::X,
            IVec2::Y,
            IVec2::ONE,
            IVec2::NEG_X,
            IVec2::NEG_Y,
            IVec2::NEG_ONE,
            IVec2::new(1, -1),
            IVec2::new(-1, 1),
        ];
        let local = tile_of(at) - self.corner();
        let free = AROUND.into_iter().find(|side| {
            let place = local + *side;
            place.min_element() >= 0
                && self
                    .plan()
                    .letter(place.x as usize, place.y as usize)
                    .is_some_and(|letter| !tile_of_letter(letter, place).is_blocked())
        });
        free.map_or(at, |side| at + side.as_vec2())
    }

    /// Tiles of the floor that have a certain letter in the drawing.
    pub fn tiles_with(self, letter: char) -> impl Iterator<Item = IVec2> {
        let corner = self.corner();
        self.plan()
            .letters()
            .filter(move |(.., other)| *other == letter)
            .map(move |(x, y, _)| corner + IVec2::new(x as i32, y as i32))
    }

    pub fn layout(self) -> Layout {
        let any = |letter| self.tiles_with(letter).next().map(tile_center);
        let one = |letter| any(letter).expect("the build checks the letters of every map");
        let plan = self.plan();
        let corner = self.corner();
        Layout {
            arrival: one('@'),
            back: one('<'),
            on: any('>'),
            hole: any('O'),
            landing: any('o'),
            shortcut: one('S'),
            secrets: SECRETS
                .into_iter()
                .filter_map(|letter| {
                    let mut ends = self.tiles_with(letter).map(tile_center);
                    Some([ends.next()?, ends.next()?])
                })
                .collect(),
            small_chests: self.tiles_with('c').map(tile_center).collect(),
            lair: any('B').map(|boss| Lair {
                boss,
                chest: one('C'),
                exit: one('E'),
            }),
            mobs: plan
                .letters()
                .filter_map(|(x, y, letter)| {
                    let at = corner + IVec2::new(x as i32, y as i32);
                    Some((plan.mob(letter)?, tile_center(at)))
                })
                .collect(),
        }
    }
}

/// Draws every copy on the map. Nothing there is ever changed again.
pub(crate) fn build(map: &mut Map) {
    for storey in Slot::all().flat_map(Slot::storeys) {
        let corner = storey.corner();
        for (x, y, letter) in storey.plan().letters() {
            // The same look in every copy: the variants depend on the drawing.
            let local = IVec2::new(x as i32, y as i32);
            if let Some(tile) = map.tile_mut(corner + local) {
                *tile = tile_of_letter(letter, local);
            }
        }
    }
}

fn tile_of_letter(letter: char, local: IVec2) -> Tile {
    if letter == ' ' {
        return Tile::VOID;
    }
    let mut tile = Tile::default();
    tile.set_variant((cell(MAP_SEED ^ 0xD6, local.x, local.y) * 4.0) as usize);
    // Neither of the two gives anything to gather.
    tile.set_ground(if letter == ',' {
        Ground::Path
    } else {
        Ground::Arena
    });
    match letter {
        '#' => tile.build_wall(),
        // People stand around them. The portal after the boss is not there yet.
        'C' | 'c' | '<' | '>' | 'O' | 'S' | 'X'..='Z' => tile.block(),
        '1'..='9' => {
            let index = letter as usize - '1' as usize;
            tile.set_prop(Some(FURNITURE[index]));
        }
        _ => {}
    }
    tile
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::island::is_in_the_sky;

    #[test]
    fn every_square_is_found_from_its_tiles() {
        for square in 0..SQUARES as i32 {
            let lines = lines_of(square);
            assert_eq!(square_on(lines), Some(square));
            let corner = IVec2::new(line_start(lines.x), line_start(lines.y));
            for tile in [corner, corner + MAP_SIDE as i32 - 1] {
                assert_eq!(line_at(tile.x), Some(lines.x));
                assert_eq!(line_at(tile.y), Some(lines.y));
                assert!(tile.max_element() < crate::config::MAP_SIZE as i32);
                assert!(!is_in_the_sky(tile_center(tile)), "{square}");
            }
            assert_eq!(line_at(corner.x - 1), None);
            assert_eq!(line_at(corner.x + MAP_SIDE as i32), None);
        }
    }

    #[test]
    fn every_floor_knows_where_it_is() {
        let storeys: Vec<Storey> = Slot::all().flat_map(Slot::storeys).collect();
        for storey in &storeys {
            assert_eq!(Storey::at(tile_center(storey.corner())), Some(*storey));
        }
        let mut corners: Vec<_> = storeys.iter().map(|one| one.corner().to_array()).collect();
        corners.sort_unstable();
        corners.dedup();
        assert_eq!(corners.len(), storeys.len());
        assert_eq!(Storey::at(Vec2::splat(300.0)), None);
    }
}
