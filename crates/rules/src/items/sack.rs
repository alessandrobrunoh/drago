//! What the fallen leave on the ground: a sack that anybody can empty, until
//! its time is over. Who comes first, takes. Nobody can put anything inside.

use bevy::prelude::*;
use bevy_replicon::prelude::Replicated;
use serde::{Deserialize, Serialize};

use super::inventory::{Inventory, Item};
use crate::{
    actors::Position,
    combat::damage::Dead,
    config::{SACK_TIME, WALK_AWAY},
    gold::{Gold, GoldReason, Ledger},
    state::AppState,
    world::grid::{Map, tile_of},
};

/// Sacks closer than this would hide each other.
const GAP: f32 = 0.8;
/// How many times [`GAP`] a new sack can move away to find a free place.
const RINGS: usize = 8;

/// A sack on the ground. Who is near sees only this.
#[derive(Component, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sack {
    /// Who left it.
    pub name: String,
}

/// Something in a sack. The number is worth only in that sack, where it is
/// never used again: who asks for it cannot get another item by mistake.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    pub number: u32,
    pub item: Item,
}

/// What is inside a sack. Clients receive only a copy, once they open it: see
/// [`AtSack`].
#[derive(Component, Clone, Debug)]
pub struct SackContent {
    gold: u64,
    items: Vec<Kept>,
    /// Seconds before everything is lost.
    left: f32,
    /// Who took each number: asking twice is not being late.
    taken: Vec<(u32, u64)>,
}

impl SackContent {
    pub fn gold(&self) -> u64 {
        self.gold
    }

    pub fn left(&self) -> f32 {
        self.left
    }

    pub fn items(&self) -> impl Iterator<Item = Item> {
        self.items.iter().map(|kept| kept.item)
    }

    pub fn items_mut(&mut self) -> impl Iterator<Item = &mut Item> {
        self.items.iter_mut().map(|kept| &mut kept.item)
    }

    pub fn is_empty(&self) -> bool {
        self.gold == 0 && self.items.is_empty()
    }

    /// The sack cannot be reached any more: it goes away in this same step.
    pub(crate) fn expire(&mut self) {
        self.left = 0.0;
    }

    pub(crate) fn numbers(&self) -> Vec<u32> {
        self.items.iter().map(|kept| kept.number).collect()
    }

    pub(crate) fn find(&self, number: u32) -> Option<Item> {
        let kept = self.items.iter().find(|kept| kept.number == number)?;
        Some(kept.item)
    }

    pub(crate) fn was_taken_by(&self, number: u32, player: u64) -> bool {
        self.taken.contains(&(number, player))
    }

    /// Moves an item to the bag of a player, when there is room for all of it.
    pub(crate) fn give(&mut self, number: u32, player: u64, inventory: &mut Inventory) -> bool {
        let is_given = self.find(number).is_some_and(|item| inventory.add(item));
        if is_given {
            self.items.retain(|kept| kept.number != number);
            self.taken.push((number, player));
        }
        is_given
    }

    pub(crate) fn give_gold(&mut self, gold: &mut Gold) {
        gold.add(std::mem::take(&mut self.gold));
    }
}

/// What a player asks from the open sack.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Taking {
    /// The item with this number.
    Item(u32),
    Gold,
    /// Gold, and every item that fits in the bag.
    All,
}

/// Somebody fell, and this is what they leave. It becomes a sack before the end
/// of the step.
#[derive(Message, Clone, Debug, PartialEq)]
pub struct Fallen {
    pub name: String,
    pub position: Vec2,
    pub gold: u64,
    pub items: Vec<Item>,
}

impl Fallen {
    pub fn is_empty(&self) -> bool {
        self.gold == 0 && self.items.is_empty()
    }

    /// A sack that lasts this many seconds.
    pub fn into_bundle(self, left: f32) -> impl Bundle {
        let items = (0..).zip(self.items);
        (
            Sack { name: self.name },
            SackContent {
                gold: self.gold,
                items: items.map(|(number, item)| Kept { number, item }).collect(),
                left,
                taken: Vec::new(),
            },
            Position(self.position),
            Replicated,
            DespawnOnExit(AppState::Playing),
        )
    }
}

/// The player is looking into a sack, and sees this. It stays open until the
/// player closes it, walks away or dies. Blows do not close it.
#[derive(Component, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AtSack {
    #[entities]
    pub sack: Entity,
    pub name: String,
    pub gold: u64,
    pub items: Vec<Kept>,
    /// Seconds before the sack disappears. Each computer counts them on its own.
    pub left: f32,
}

impl AtSack {
    pub(crate) fn new(entity: Entity, sack: &Sack, content: &SackContent) -> Self {
        Self {
            sack: entity,
            name: sack.name.clone(),
            gold: content.gold,
            items: content.items.clone(),
            left: content.left,
        }
    }
}

/// Puts on the ground what the fallen of this step left.
pub(super) fn place_sacks(
    mut commands: Commands,
    map: Res<Map>,
    mut fallen: MessageReader<Fallen>,
    sacks: Query<&Position, With<Sack>>,
) {
    if fallen.is_empty() {
        return;
    }
    let mut taken: Vec<Vec2> = sacks.iter().map(|position| position.0).collect();
    for left in fallen.read().filter(|left| !left.is_empty()) {
        let mut left = left.clone();
        left.position = free_spot(&map, left.position, &taken);
        taken.push(left.position);
        commands.spawn(left.into_bundle(SACK_TIME));
    }
}

/// The nearest place without another sack on it, on the same floor.
fn free_spot(map: &Map, wanted: Vec2, taken: &[Vec2]) -> Vec2 {
    let is_free = |spot: &Vec2| taken.iter().all(|other| other.distance(*spot) >= GAP);
    if is_free(&wanted) {
        return wanted;
    }
    (1..=RINGS)
        .flat_map(|ring| {
            let places = ring * 6;
            (0..places).map(move |place| {
                let angle = place as f32 / places as f32 * std::f32::consts::TAU;
                wanted + Vec2::from_angle(angle) * (ring as f32 * GAP)
            })
        })
        .find(|spot| {
            is_free(spot) && map.is_walkable(tile_of(*spot)) && !map.has_barrier(wanted, *spot)
        })
        .unwrap_or(wanted)
}

/// Sacks last the same wherever they are, with or without people around.
pub(super) fn pass_time(
    mut commands: Commands,
    time: Res<Time>,
    mut ledger: ResMut<Ledger>,
    mut sacks: Query<(Entity, &mut SackContent)>,
    mut open: Query<&mut AtSack>,
) {
    for (entity, mut content) in &mut sacks {
        // The passing of time is not worth telling the clients.
        let content = content.bypass_change_detection();
        content.left -= time.delta_secs();
        let is_over = content.left <= 0.0;
        if is_over && content.gold > 0 {
            ledger.count(GoldReason::Expired, content.gold);
        }
        if is_over || content.is_empty() {
            commands.entity(entity).despawn();
        }
    }
    count_down(&time, &mut open);
}

/// On a client only the clock runs: the server says when a sack disappears.
pub(crate) fn follow_sacks(time: Res<Time>, mut open: Query<&mut AtSack>) {
    count_down(&time, &mut open);
}

fn count_down(time: &Time, open: &mut Query<&mut AtSack>) {
    for mut open in open {
        let open = open.bypass_change_detection();
        open.left = (open.left - time.delta_secs()).max(0.0);
    }
}

/// Who has a sack open sees what the others take, until it closes.
pub(super) fn show_sacks(
    mut commands: Commands,
    mut players: Query<(Entity, &Position, &mut AtSack, Has<Dead>)>,
    sacks: Query<(&Position, Ref<SackContent>)>,
) {
    for (entity, position, mut open, is_dead) in &mut players {
        let sack = sacks
            .get(open.sack)
            .ok()
            .filter(|(place, _)| !is_dead && position.0.distance(place.0) <= WALK_AWAY);
        let Some((_, content)) = sack else {
            commands.entity(entity).remove::<AtSack>();
            continue;
        };
        if content.is_changed() {
            open.gold = content.gold;
            open.items.clone_from(&content.items);
            open.left = content.left;
        }
    }
}
