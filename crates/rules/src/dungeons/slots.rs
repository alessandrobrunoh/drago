//! Where the copies of the dungeons are: at fixed places of the same map, in the
//! void beyond the open world. They are too far from each other, and from
//! everything else, for anybody to see the next one.

use bevy::prelude::*;
use drago_content::{
    ActorKind, DungeonId,
    definition::{MAP_SIDE, MapDef},
};
use serde::{Deserialize, Serialize};

use crate::{
    config::{MAP_SEED, WORLD_SIZE},
    world::{
        grid::{Ground, Map, Prop, Tile, tile_center, tile_of},
        random::cell,
    },
};

/// Copies that exist at the same time, each one with its portal.
pub const SLOTS: usize = 12;
/// Half of them are in a column beside the open world, half in a row below it.
const LINE: i32 = SLOTS as i32 / 2;
/// Tiles from the first one of a line to the next.
const PITCH: i32 = 112;
/// First column, or row, of a line.
const EDGE: i32 = WORLD_SIZE as i32 + 48;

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

/// The place of a copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Slot(u8);

/// Fixed points of a copy, on the ground.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub arrival: Vec2,
    pub exit: Vec2,
    pub boss: Vec2,
    pub chest: Vec2,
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
        if position.max_element() < EDGE as f32 {
            return None;
        }
        Self::all().find(|slot| slot.contains(position))
    }

    /// First tile of its square, which has a side of [`MAP_SIDE`].
    pub fn corner(self) -> IVec2 {
        let index = i32::from(self.0);
        let along = index % LINE * PITCH;
        if index < LINE {
            IVec2::new(EDGE, along)
        } else {
            IVec2::new(along, EDGE)
        }
    }

    pub fn contains(self, position: Vec2) -> bool {
        let local = tile_of(position) - self.corner();
        local.min_element() >= 0 && local.max_element() < MAP_SIDE as i32
    }

    /// The same slot is always the same dungeon.
    pub fn dungeon(self) -> DungeonId {
        DungeonId::ALL[self.index() % DungeonId::ALL.len()]
    }

    fn plan(self) -> &'static MapDef {
        self.dungeon().def().map.def()
    }

    /// Tiles of the copy that have a certain letter in the drawing.
    pub fn tiles_with(self, letter: char) -> impl Iterator<Item = IVec2> {
        let corner = self.corner();
        self.plan()
            .letters()
            .filter(move |(.., other)| *other == letter)
            .map(move |(x, y, _)| corner + IVec2::new(x as i32, y as i32))
    }

    pub fn layout(self) -> Layout {
        let one = |letter| {
            let tile = self.tiles_with(letter).next();
            tile_center(tile.expect("the build checks the letters of every map"))
        };
        let plan = self.plan();
        let corner = self.corner();
        Layout {
            arrival: one('@'),
            exit: one('<'),
            boss: one('B'),
            chest: one('C'),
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
    for slot in Slot::all() {
        for (x, y, letter) in slot.plan().letters() {
            // The same look in every copy: the variants depend on the drawing.
            let local = IVec2::new(x as i32, y as i32);
            if let Some(tile) = map.tile_mut(slot.corner() + local) {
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
        // People stand around them.
        'C' | '<' => tile.block(),
        '1'..='9' => {
            let index = letter as usize - '1' as usize;
            tile.set_prop(Some(FURNITURE[index]));
        }
        _ => {}
    }
    tile
}
