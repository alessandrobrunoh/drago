//! The dragon's chest, closed while the dragon lives and refilled at every
//! victory, and those of the dungeons. Their content is the same for everybody:
//! who comes first, takes.

use bevy::{ecs::system::SystemParam, prelude::*};
use drago_content::items::TIERS;
use serde::{Deserialize, Serialize};

use super::{
    catalog::{ItemId, Source},
    inventory::Item,
};
use crate::{
    actors::{
        Position,
        dragon::{DragonPhase, DragonState},
    },
    config::{
        CHEST_SLOTS, CUB_CHANCE, DUNGEON_PIECES, DUNGEON_WOLF, SCALES, SMALL_LUCK, SMALL_PIECES,
        WALK_AWAY,
    },
    world::{grid::Map, random::Rng},
};

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chest {
    pub items: [Option<Item>; CHEST_SLOTS],
    pub is_unlocked: bool,
}

/// The chest of a dungeon: the dragon's is the resource.
#[derive(Component, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DungeonChest(pub Chest);

/// The player is looking into the chest in this place. It stays usable even if
/// the dragon comes back, until the player closes it or walks away.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AtChest(pub Vec2);

/// Every chest that there is around here.
#[derive(SystemParam)]
pub struct Chests<'w, 's> {
    dragon: Res<'w, Chest>,
    dungeons: Query<'w, 's, (&'static Position, &'static DungeonChest)>,
}

impl Chests<'_, '_> {
    /// The chest that a player has in front, or else the dragon's.
    pub fn open(&self, at: Option<&AtChest>) -> &Chest {
        at.and_then(|at| {
            let mut chests = self.dungeons.iter();
            chests.find(|(position, _)| position.0 == at.0)
        })
        .map_or(&*self.dragon, |(_, chest)| &chest.0)
    }
}

impl Chest {
    /// The scales for a Dragon Spear, two random pieces and, rarely, a cub of
    /// Vharok replace whatever was left.
    pub fn refill(&mut self, rng: &mut Rng) {
        self.items = [None; CHEST_SLOTS];
        self.items[0] = Some(Item::stack(ItemId::DragonScale, SCALES));
        for slot in &mut self.items[1..3] {
            *slot = Some(Item::new(rng.pick(&ItemId::PIECES)));
        }
        if rng.unit() < CUB_CHANCE {
            self.items[3] = Some(Item::new(ItemId::VharokCub));
        }
    }

    /// Two random pieces of the second tier, a material of the last one and,
    /// rarely, a frost wolf.
    pub fn fill_for_a_dungeon(&mut self, rng: &mut Rng) {
        self.items = [None; CHEST_SLOTS];
        for slot in &mut self.items[..2] {
            *slot = rng.pick(&ItemId::PIECES).tiers().nth(1).map(Item::new);
        }
        let source = rng.pick(&Source::ALL);
        self.items[2] = ItemId::material(source, TIERS).map(|id| Item::stack(id, DUNGEON_PIECES));
        if rng.unit() < DUNGEON_WOLF {
            self.items[3] = Some(Item::new(ItemId::FrostWolf));
        }
    }

    /// Some material of the second tier and, with some luck, a piece of it.
    pub fn fill_a_small_one(&mut self, rng: &mut Rng) {
        self.items = [None; CHEST_SLOTS];
        let source = rng.pick(&Source::ALL);
        self.items[0] = ItemId::material(source, 2).map(|id| Item::stack(id, SMALL_PIECES));
        if rng.unit() < SMALL_LUCK {
            self.items[1] = rng.pick(&ItemId::PIECES).tiers().nth(1).map(Item::new);
        }
    }

    /// Some material of the second tier and, with some luck, a piece of it.
    pub fn fill_a_small_one(&mut self, rng: &mut Rng) {
        self.items = [None; CHEST_SLOTS];
        let source = rng.pick(&Source::ALL);
        self.items[0] = ItemId::material(source, 2).map(|id| Item::stack(id, SMALL_PIECES));
        if rng.unit() < SMALL_LUCK {
            self.items[1] = rng.pick(&ItemId::PIECES).tiers().nth(1).map(Item::new);
        }
    }
}

pub(super) fn follow_dragon(
    dragon: Res<DragonState>,
    mut last: Local<DragonPhase>,
    mut chest: ResMut<Chest>,
    mut rng: ResMut<Rng>,
) {
    if *last == dragon.phase {
        return;
    }
    match dragon.phase {
        DragonPhase::Gone => {
            chest.refill(&mut rng);
            chest.is_unlocked = true;
        }
        DragonPhase::Alive => chest.is_unlocked = false,
        DragonPhase::Dying | DragonPhase::Warning => {}
    }
    *last = dragon.phase;
}

pub(super) fn close_when_far(
    mut commands: Commands,
    map: Res<Map>,
    chests: Query<&Position, With<DungeonChest>>,
    players: Query<(Entity, &Position, &AtChest)>,
) {
    for (entity, position, chest) in &players {
        let is_there = chest.0 == map.arena.chest || chests.iter().any(|at| at.0 == chest.0);
        if !is_there || position.0.distance(chest.0) > WALK_AWAY {
            commands.entity(entity).remove::<AtChest>();
        }
    }
}
