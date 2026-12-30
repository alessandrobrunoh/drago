//! Bag, equipment, vault and the rules to move items around, chest included.

use std::sync::LazyLock;

use bevy::{platform::collections::HashMap, prelude::*};
use serde::{Deserialize, Serialize};

use super::{
    catalog::{ItemDef, ItemId, MOST_GROUPS, Rune, Slot},
    chest::Chest,
    durability::{FULL, RUNE_BREAKS},
    rarity::Rarity,
    worn_piece::WornPiece,
};
use crate::{
    actors::ActorKind,
    combat::{
        attack::Arms,
        damage::Health,
        definition::AttackDef,
        mana::Mana,
        spells::{SpellId, StatusId},
        stats::{Sheet, Stats},
    },
    config::{BAG_SLOTS, CHEST_SLOTS, STACK, VAULT_SLOTS},
    mounts::Riding,
};

/// Name of who crafted an item. Empty in single player, where nobody has a name.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Signature([u8; Self::LONGEST]);

impl Signature {
    /// Letters in the longest name of a character.
    pub const LONGEST: usize = 16;

    /// Nothing for a name that no character can have.
    pub fn new(name: &str) -> Option<Self> {
        let is_plain = name.bytes().all(|letter| letter.is_ascii_graphic());
        if name.len() > Self::LONGEST || !is_plain {
            return None;
        }
        let mut letters = [0; Self::LONGEST];
        letters[..name.len()].copy_from_slice(name.as_bytes());
        Some(Self(letters))
    }

    pub fn name(&self) -> &str {
        let end = self.0.iter().position(|letter| *letter == 0);
        let letters = &self.0[..end.unwrap_or(Self::LONGEST)];
        std::str::from_utf8(letters).unwrap_or_default()
    }
}

impl std::fmt::Debug for Signature {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Signature({:?})", self.name())
    }
}

/// An item owned by someone, with the spells chosen by its owners: they go with
/// it when it changes hands. Materials are many pieces in one place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub id: ItemId,
    /// Rune permanently set in this individual item. Only runic weapons accept one.
    #[serde(default)]
    pub rune: Option<Rune>,
    /// The rune of the weapon is destroyed: repairing does not bring it back.
    #[serde(default)]
    pub rune_broken: bool,
    /// Drawn when the item was made. Only weapons and clothes are not Normal.
    #[serde(default)]
    pub rarity: Rarity,
    /// Hundredths of a percentage, from [`SPENT`](super::durability::SPENT) to
    /// [`FULL`].
    #[serde(default = "full")]
    pub durability: u16,
    /// From 1 to [`STACK`]. Always 1 for what does not stack.
    pub count: u8,
    /// Who crafted it, if somebody did. Materials have none.
    pub created_by: Option<Signature>,
    /// Place of the chosen spell in each group.
    chosen: [u8; MOST_GROUPS],
    /// Number that no other item has, given by the server when the item is
    /// saved for the first time. It follows the item from owner to owner.
    #[serde(skip)]
    pub serial: Option<u128>,
}

impl Item {
    pub fn new(id: ItemId) -> Self {
        Self {
            id,
            rune: None,
            rune_broken: false,
            rarity: Rarity::Normal,
            durability: FULL,
            count: 1,
            created_by: None,
            chosen: [0; MOST_GROUPS],
            serial: None,
        }
    }

    /// Many pieces of a material.
    pub fn stack(id: ItemId, count: u8) -> Self {
        debug_assert!(id.def().stacks() && (1..=STACK).contains(&count));
        Self {
            count,
            ..Self::new(id)
        }
    }

    pub fn def(&self) -> &'static ItemDef {
        self.id.def()
    }

    /// Chooses a spell in place of the other of its group. Returns false when
    /// the item does not have it.
    pub fn choose(&mut self, spell: SpellId) -> bool {
        for (group, chosen) in self.def().spells.iter().zip(&mut self.chosen) {
            if let Some(place) = group.iter().position(|other| *other == spell) {
                *chosen = place as u8;
                return true;
            }
        }
        false
    }

    /// The chosen spell of a group.
    pub fn spell(&self, group: usize) -> Option<SpellId> {
        let spells = self.def().spells.get(group)?;
        let chosen = usize::from(*self.chosen.get(group)?);
        spells.get(chosen).or(spells.first()).copied()
    }

    /// The chosen spells, one for each group.
    pub fn spells(&self) -> impl Iterator<Item = SpellId> {
        (0..self.def().spells.len()).filter_map(|group| self.spell(group))
    }
}

/// Durability of what was saved without it.
fn full() -> u16 {
    FULL
}

/// A place that can hold an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Place {
    Bag(usize),
    Equipped(Slot),
    Chest(usize),
    /// Only for who stands at the vault: who moves items must check it.
    Vault(usize),
}

impl Place {
    pub fn is_in_chest(self) -> bool {
        matches!(self, Self::Chest(_))
    }

    pub fn is_in_vault(self) -> bool {
        matches!(self, Self::Vault(_))
    }
}

/// Keys that cast spells, in the order shown on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpellKey {
    Q,
    W,
    E,
    R,
    D,
    F,
}

impl SpellKey {
    pub const ALL: [Self; 6] = [Self::Q, Self::W, Self::E, Self::R, Self::D, Self::F];

    pub fn label(self) -> &'static str {
        match self {
            Self::Q => "Q",
            Self::W => "W",
            Self::E => "E",
            Self::R => "R",
            Self::D => "D",
            Self::F => "F",
        }
    }

    /// Item that gives the spell of this key, and group of its spells.
    pub fn source(self) -> (Slot, usize) {
        match self {
            Self::Q => (Slot::Weapon, 0),
            Self::W => (Slot::Weapon, 1),
            Self::E => (Slot::Weapon, 2),
            Self::R => (Slot::Helmet, 0),
            Self::D => (Slot::Armor, 0),
            Self::F => (Slot::Shoes, 0),
        }
    }
}

/// Item that gives a spell to a player, and group of its spells: always the same
/// ones, whatever the item. `None` for the spells that no item has.
pub fn source_of(spell: SpellId) -> Option<(Slot, u8)> {
    static SOURCES: LazyLock<HashMap<SpellId, (Slot, u8)>> = LazyLock::new(|| {
        let mut sources = HashMap::default();
        for item in ItemId::ALL {
            let def = item.def();
            let Some(slot) = def.slot else {
                continue;
            };
            for (group, spells) in (0..).zip(def.spells) {
                sources.extend(spells.iter().map(|spell| (*spell, (slot, group))));
            }
        }
        sources
    });
    SOURCES.get(&spell).copied()
}

/// What a player owns.
#[derive(Component, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inventory {
    bag: [Option<Item>; BAG_SLOTS],
    equipped: [Option<Item>; WORN],
    /// Always [`VAULT_SLOTS`] long. Here, and not on its own, so that an item
    /// that moves is sent and saved in one go.
    vault: Vec<Option<Item>>,
}

/// Pieces that can be equipped together.
const WORN: usize = Slot::ALL.len();

impl Default for Inventory {
    /// Leather set, sabre in hand, a horse, the other weapons in the bag.
    fn default() -> Self {
        let armed = |id, rune| Item {
            rune: Some(rune),
            ..Item::new(id)
        };
        let mut bag = [None; BAG_SLOTS];
        bag[0] = Some(armed(ItemId::RunicRecurve, Rune::Fire));
        bag[1] = Some(armed(ItemId::RunicCrook, Rune::Holy));
        let equipped = [
            armed(ItemId::RunicSabre, Rune::Fire),
            Item::new(ItemId::LeatherHelmet),
            Item::new(ItemId::LeatherJacket),
            Item::new(ItemId::LeatherBoots),
            Item::new(ItemId::Horse),
        ];
        let mut worn = [None; WORN];
        for (slot, item) in worn.iter_mut().zip(equipped) {
            *slot = Some(item);
        }
        Self {
            bag,
            equipped: worn,
            ..Self::empty()
        }
    }
}

impl Inventory {
    /// Puts an item in the bag: first on the pieces of the same material, then
    /// in the first free slot. When it does not fit whole it returns false, and
    /// nothing changes.
    pub fn add(&mut self, item: Item) -> bool {
        self.has_room(item) && self.add_some(item).is_none()
    }

    /// Like [`Self::add`], but takes the pieces that fit and gives back the
    /// others.
    pub fn add_some(&mut self, item: Item) -> Option<Item> {
        let left = join(self.bag.iter_mut().flatten(), item)?;
        match self.bag.iter_mut().find(|slot| slot.is_none()) {
            Some(slot) => {
                *slot = Some(left);
                None
            }
            None => Some(left),
        }
    }

    /// Whether [`Self::add`] would take this item.
    pub fn has_room(&self, item: Item) -> bool {
        let room = |pile: &Item| u32::from(STACK.saturating_sub(pile.count));
        self.first_free().is_some()
            || item.def().stacks()
                && self
                    .piles(item.id)
                    .map(|(_, pile)| room(&pile))
                    .sum::<u32>()
                    >= u32::from(item.count)
    }

    /// Where a dragged item would go without a choice: on the pieces of the same
    /// material that have room, or in the first free slot.
    pub fn place_for(&self, item: Item) -> Option<Place> {
        find_room(&self.bag, item).map(Place::Bag)
    }

    /// Like [`Self::place_for`], but in the vault.
    pub fn vault_place_for(&self, item: Item) -> Option<Place> {
        find_room(&self.vault, item).map(Place::Vault)
    }

    /// Moves the materials of the bag to the vault. What does not fit stays in
    /// the bag, and then it returns false.
    pub fn deposit_materials(&mut self) -> bool {
        // All the piles first, so that no material takes a free slot while there
        // is room for another one on its pile.
        for fills_piles in [true, false] {
            for index in 0..BAG_SLOTS {
                while let Some(item) = self.bag[index].filter(|item| item.def().is_material())
                    && let Some(slot) = find_room(&self.vault, item)
                    && (self.vault[slot].is_some() || !fills_piles)
                {
                    self.swap(Place::Bag(index), Place::Vault(slot), None);
                }
            }
        }
        !self
            .bag
            .iter()
            .flatten()
            .any(|item| item.def().is_material())
    }

    /// Slots of the vault that hold something.
    pub fn vault_used(&self) -> usize {
        self.vault.iter().flatten().count()
    }

    /// Everything in the bag that is this item.
    fn piles(&self, id: ItemId) -> impl Iterator<Item = (Place, Item)> {
        let bag = (0..).map(Place::Bag).zip(self.bag);
        bag.filter_map(move |(place, item)| Some((place, item.filter(|item| item.id == id)?)))
    }

    /// Pieces in the bag. What is worn does not count.
    pub fn count(&self, id: ItemId) -> u32 {
        self.piles(id).map(|(_, pile)| u32::from(pile.count)).sum()
    }

    /// Removes pieces from the bag. If there are not enough it returns false, and
    /// nothing changes.
    pub fn take(&mut self, id: ItemId, count: u32) -> bool {
        self.take_pieces(id, count).is_some()
    }

    /// Like [`Self::take`], for who puts the pieces somewhere else.
    pub fn take_pieces(&mut self, id: ItemId, count: u32) -> Option<Vec<Item>> {
        if self.count(id) < count {
            return None;
        }
        let mut left = count;
        let mut taken = Vec::new();
        // The last ones first: the piles at the start stay full.
        for slot in self.bag.iter_mut().rev() {
            if left == 0 {
                break;
            }
            let is_right = slot.is_some_and(|pile| pile.id == id);
            if is_right && let Some(pieces) = split(slot, left) {
                left -= u32::from(pieces.count);
                taken.push(pieces);
            }
        }
        Some(taken)
    }

    /// Takes away what is in a place of the bag or worn, if it is still the item
    /// that the player saw there. What is bound stays.
    pub fn take_from(&mut self, place: Place, id: ItemId) -> Option<Item> {
        let slot = match place {
            Place::Bag(index) => self.bag.get_mut(index),
            Place::Equipped(slot) => self.equipped.get_mut(slot as usize),
            Place::Chest(_) | Place::Vault(_) => None,
        };
        slot?.take_if(|item| item.id == id && !item.def().bound)
    }

    /// Uses up one piece of what is in a place of the bag, if it is still the
    /// item that the player saw there. Returns the status that it leaves.
    pub fn use_one(&mut self, place: Place, id: ItemId) -> Option<StatusId> {
        let Place::Bag(index) = place else {
            return None;
        };
        let slot = self.bag.get_mut(index)?;
        let status = slot.filter(|item| item.id == id)?.def().gives?;
        split(slot, 1);
        Some(status)
    }

    /// Empties equipment and bag, for who dies. The vault is not touched, and
    /// what is bound stays in hand.
    pub fn lose_all(&mut self) -> Vec<Item> {
        let carried = self.equipped.iter_mut().chain(&mut self.bag);
        carried
            .filter_map(|slot| slot.take_if(|item| !item.def().bound))
            .collect()
    }

    /// Puts a wooden sword in the hand of who has no weapon left, neither there
    /// nor in the bag. Returns whether it was needed.
    pub fn arm(&mut self) -> bool {
        let mut carried = self.equipped.iter().chain(&self.bag).flatten();
        if carried.any(|item| item.def().slot == Some(Slot::Weapon)) {
            return false;
        }
        self.equipped[Slot::Weapon as usize] = Some(Item::new(ItemId::WoodenSword));
        true
    }

    /// Destroys an item: see [`Self::take_from`].
    pub fn discard(&mut self, place: Place, id: ItemId) -> bool {
        self.take_from(place, id).is_some()
    }

    pub fn first_free(&self) -> Option<Place> {
        self.bag.iter().position(Option::is_none).map(Place::Bag)
    }

    /// What makes gathering faster, if it is worn.
    pub fn tool(&self) -> Option<ItemId> {
        self.equipped(Slot::Tool).map(|item| item.id)
    }

    pub fn equipped(&self, slot: Slot) -> Option<Item> {
        self.equipped[slot as usize]
    }

    /// Item in an equipment slot, without copying its state.
    pub fn equipped_item(&self, slot: Slot) -> Option<&Item> {
        self.equipped[slot as usize].as_ref()
    }

    pub fn weapon(&self) -> Option<ItemId> {
        self.equipped(Slot::Weapon).map(|item| item.id)
    }

    /// The weapon in hand, if any.
    pub fn weapon_item(&self) -> Option<&Item> {
        self.equipped_item(Slot::Weapon)
    }

    /// Rune of the weapon actually used on foot. Mounts do not carry runes.
    pub fn weapon_rune(&self, is_riding: bool) -> Option<Rune> {
        if is_riding {
            return None;
        }
        self.weapon_item().and_then(Item::active_rune)
    }

    /// The item carried or worn in a place. Not what is in the chest or vault.
    pub fn carried(&self, place: Place) -> Option<Item> {
        match place {
            Place::Bag(index) => self.bag.get(index).copied().flatten(),
            Place::Equipped(slot) => self.equipped(slot),
            Place::Chest(_) | Place::Vault(_) => None,
        }
    }

    /// Wears the items worn in these slots.
    pub(crate) fn wear(&mut self, slots: &[Slot], amount: u16) {
        for slot in slots {
            if let Some(item) = &mut self.equipped[*slot as usize] {
                item.wear(amount);
            }
        }
    }

    /// Brings an item back to 100%. A broken rune stays broken.
    pub(super) fn restore(&mut self, place: Place) {
        if let Some(item) = self.item_mut(place) {
            item.durability = FULL;
        }
    }

    /// Permanently sets a rune on a runic weapon, consuming one rune item from
    /// the bag. Replacement is explicit so callers can authorize it separately.
    pub fn set_rune(&mut self, weapon: Place, rune: Place, replace: bool) -> bool {
        let Place::Bag(rune_index) = rune else {
            return false;
        };
        let Some(rune_item) = self.bag.get(rune_index).copied().flatten() else {
            return false;
        };
        let Some(rune) = Rune::from_item(rune_item.id) else {
            return false;
        };
        let Some(weapon_item) = self.item_mut(weapon) else {
            return false;
        };
        if !weapon_item.id.is_runic()
            || weapon_item.rune.is_some() != replace
            // It would break at once.
            || weapon_item.durability < RUNE_BREAKS
        {
            return false;
        }
        weapon_item.rune = Some(rune);
        weapon_item.rune_broken = false;
        if rune_item.count == 1 {
            self.bag[rune_index] = None;
        } else {
            self.bag[rune_index].as_mut().unwrap().count -= 1;
        }
        true
    }

    fn item_mut(&mut self, place: Place) -> Option<&mut Item> {
        match place {
            Place::Bag(index) => self.bag.get_mut(index)?.as_mut(),
            Place::Equipped(slot) => self.equipped.get_mut(slot as usize)?.as_mut(),
            Place::Chest(_) | Place::Vault(_) => None,
        }
    }

    /// The animal that comes when it is called.
    pub fn mount(&self) -> Option<ItemId> {
        self.equipped(Slot::Mount).map(|item| item.id)
    }

    /// In the saddle only the animal has spells, as if nothing else was worn.
    pub fn spell(&self, key: SpellKey, is_riding: bool) -> Option<SpellId> {
        let (slot, group) = match (key.source(), is_riding) {
            ((Slot::Weapon, group), true) => (Slot::Mount, group),
            (_, true) => return None,
            (source, false) => source,
        };
        self.equipped_item(slot)
            .filter(|item| !item.is_spent())?
            .spell(group)
    }

    /// Auto attack of the weapon in hand, or of the animal in the saddle.
    pub fn attack(&self, is_riding: bool) -> Option<AttackDef> {
        let slot = if is_riding { Slot::Mount } else { Slot::Weapon };
        self.equipped_item(slot)?.attack()
    }

    /// Whether the player can cast a spell right now, on foot or in the saddle.
    pub fn knows(&self, spell: SpellId, is_riding: bool) -> bool {
        SpellKey::ALL
            .iter()
            .any(|key| self.spell(*key, is_riding) == Some(spell))
    }

    pub fn get(&self, place: Place, chest: &Chest) -> Option<Item> {
        match place {
            Place::Bag(index) => self.bag.get(index).copied().flatten(),
            Place::Equipped(slot) => self.equipped(slot),
            Place::Chest(index) => chest.items.get(index).copied().flatten(),
            Place::Vault(index) => self.vault.get(index).copied().flatten(),
        }
    }

    /// Chooses one of the spells of an item. Nothing changes if it is not there.
    pub fn choose_spell(&mut self, place: Place, spell: SpellId) {
        let slot = match place {
            Place::Bag(index) => self.bag.get_mut(index),
            Place::Equipped(slot) => self.equipped.get_mut(slot as usize),
            Place::Chest(_) | Place::Vault(_) => None,
        };
        if let Some(Some(item)) = slot {
            item.choose(spell);
        }
    }

    pub fn empty() -> Self {
        Self {
            bag: [None; BAG_SLOTS],
            equipped: [None; WORN],
            vault: vec![None; VAULT_SLOTS],
        }
    }

    /// Everything the player owns, vault included, each thing with its place.
    pub fn items(&self) -> impl Iterator<Item = (Place, Item)> {
        let bag = (0..).map(Place::Bag).zip(self.bag);
        let worn = Slot::ALL
            .map(Place::Equipped)
            .into_iter()
            .zip(self.equipped);
        let vault = (0..).map(Place::Vault).zip(self.vault.iter().copied());
        bag.chain(worn)
            .chain(vault)
            .filter_map(|(place, item)| Some((place, item?)))
    }

    pub fn items_mut(&mut self) -> impl Iterator<Item = &mut Item> {
        let carried = self.bag.iter_mut().chain(&mut self.equipped);
        carried.chain(&mut self.vault).flatten()
    }

    /// Puts an item in a free place where it fits. Returns false otherwise.
    pub fn put(&mut self, place: Place, item: Item) -> bool {
        let is_free = self.get(place, &Chest::default()).is_none();
        if !is_free || place.is_in_chest() || !fits(Some(item), place) {
            return false;
        }
        match place {
            Place::Bag(index) => self.bag[index] = Some(item),
            Place::Equipped(slot) => self.equipped[slot as usize] = Some(item),
            Place::Vault(index) => self.vault[index] = Some(item),
            Place::Chest(_) => unreachable!("refused above"),
        }
        true
    }

    /// Whether an item can move, swapping place with the one already there.
    /// `chest` is missing when the player is not looking into it.
    pub fn can_swap(&self, from: Place, to: Place, chest: Option<&Chest>) -> bool {
        self.find_swap(from, to, chest).is_some()
    }

    /// Moves an item, swapping it with the one already there. Pieces of the same
    /// material join instead, and those that do not fit stay behind. Nothing
    /// changes and false is returned when [`Self::can_swap`] says no.
    pub fn swap(&mut self, from: Place, to: Place, mut chest: Option<&mut Chest>) -> bool {
        let Some((mut item, mut other)) = self.find_swap(from, to, chest.as_deref()) else {
            return false;
        };
        if let Some(pile) = other
            && pile.id == item.id
            && item.def().stacks()
        {
            let moved = item.count.min(STACK.saturating_sub(pile.count));
            let left = item.count - moved;
            other = (left > 0).then_some(Item {
                count: left,
                ..item
            });
            item = Item {
                count: pile.count + moved,
                ..pile
            };
        }
        for (place, item) in [(from, other), (to, Some(item))] {
            match (place, chest.as_deref_mut()) {
                (Place::Bag(index), _) => self.bag[index] = item,
                (Place::Equipped(slot), _) => self.equipped[slot as usize] = item,
                (Place::Vault(index), _) => self.vault[index] = item,
                (Place::Chest(index), Some(chest)) => chest.items[index] = item,
                (Place::Chest(_), None) => unreachable!("checked by find_swap"),
            }
        }
        true
    }

    /// The item to move and the one it takes the place of. A bound one is not
    /// there: it has nowhere to go, so it disappears.
    fn find_swap(
        &self,
        from: Place,
        to: Place,
        chest: Option<&Chest>,
    ) -> Option<(Item, Option<Item>)> {
        if from == to || (chest.is_none() && (from.is_in_chest() || to.is_in_chest())) {
            return None;
        }
        let get = |place| match (place, chest) {
            (Place::Chest(index), Some(chest)) => chest.items.get(index).copied().flatten(),
            _ => self.get(place, &Chest::default()),
        };
        let item = get(from)?;
        let other = get(to).filter(|other| !other.def().bound);
        (fits(Some(item), to) && fits(other, from)).then_some((item, other))
    }

    /// Values of a player who wears this, without effects.
    pub fn stats(&self, is_riding: bool) -> Stats {
        let base = ActorKind::Player.def().stats;
        let worn = self.equipped.iter().flatten();
        let mut stats = worn.fold(base, |stats, item| stats.wearing(&item.stats()));
        if is_riding && let Some(mount) = self.mount().and_then(|animal| animal.def().mount) {
            stats.speed += base.speed * mount.speed;
        }
        stats
    }
}

/// Puts the pieces of a material on the piles of the same one, and gives back
/// those that do not fit. Anything else comes back as it is.
pub(crate) fn join<'a>(piles: impl Iterator<Item = &'a mut Item>, mut item: Item) -> Option<Item> {
    if !item.def().stacks() {
        return Some(item);
    }
    for pile in piles.filter(|pile| pile.id == item.id) {
        let moved = item.count.min(STACK.saturating_sub(pile.count));
        pile.count += moved;
        item.count -= moved;
        if item.count == 0 {
            return None;
        }
    }
    Some(item)
}

/// Takes at most so many pieces of a pile. A pile taken whole keeps its number,
/// and one that is split leaves it to the pieces that stay.
pub(crate) fn split(slot: &mut Option<Item>, most: u32) -> Option<Item> {
    let pile = slot.as_mut()?;
    if u32::from(pile.count) <= most {
        return slot.take();
    }
    let count = most as u8;
    pile.count -= count;
    Some(Item {
        count,
        serial: None,
        ..*pile
    })
}

/// First slot with a pile of the same material that is not full, or first free
/// slot.
fn find_room(slots: &[Option<Item>], item: Item) -> Option<usize> {
    let is_open = |slot: &Option<Item>| {
        slot.is_some_and(|pile| pile.id == item.id && pile.count < STACK) && item.def().stacks()
    };
    let pile = slots.iter().position(is_open);
    pile.or_else(|| slots.iter().position(Option::is_none))
}

fn fits(item: Option<Item>, place: Place) -> bool {
    let is_real = match place {
        Place::Bag(index) => index < BAG_SLOTS,
        Place::Vault(index) => index < VAULT_SLOTS,
        Place::Chest(index) => index < CHEST_SLOTS,
        Place::Equipped(_) => true,
    };
    let suits = match (item, place) {
        (Some(item), Place::Equipped(slot)) => item.def().slot == Some(slot),
        // It would leave its owner, or fill a slot of the bag for ever.
        (Some(item), _) => !item.def().bound,
        (None, _) => true,
    };
    is_real && suits
}

/// Weapon in the hands of a player, as it is drawn.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Held(pub Option<ItemId>);

/// What a player wears, with rune, rarity and chosen spells, for who inspects
/// them. Nothing about the bag, the vault, who made the items or how worn they
/// are.
#[derive(Component, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Worn(pub Vec<WornPiece>);

impl From<&Inventory> for Worn {
    fn from(inventory: &Inventory) -> Self {
        let worn = inventory.equipped.iter().flatten();
        Self(worn.map(WornPiece::from).collect())
    }
}

pub(super) fn show_worn(mut players: Query<(&Inventory, &mut Worn), Changed<Inventory>>) {
    for (inventory, mut worn) in &mut players {
        worn.set_if_neq(inventory.into());
    }
}

type Dressed = (
    &'static Inventory,
    &'static mut Sheet,
    &'static mut Health,
    &'static mut Mana,
    &'static mut Arms,
    &'static mut Held,
    Has<Riding>,
);

/// Values and weapon in hand follow the equipment and the saddle. Only what is
/// different is written, because it is sent to the clients.
pub(crate) fn apply_equipment(mut players: Query<Dressed>) {
    for (inventory, mut sheet, mut health, mut mana, mut arms, mut held, is_riding) in &mut players
    {
        let stats = inventory.stats(is_riding);
        sheet.set_if_neq(Sheet(stats));
        if health.max != stats.health {
            health.set_max(stats.health);
        }
        if mana.max != stats.mana {
            mana.set_max(stats.mana);
        }
        arms.set_if_neq(Arms(inventory.attack(is_riding)));
        held.set_if_neq(Held(inventory.weapon()));
    }
}
