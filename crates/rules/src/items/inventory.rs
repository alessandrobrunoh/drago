//! Bag, equipment, vault and the rules to move items around, chest included.

use std::{cmp::Reverse, sync::LazyLock};

use bevy::{platform::collections::HashMap, prelude::*};
use serde::{Deserialize, Serialize};

use super::{
    catalog::{ItemDef, ItemId, MOST_GROUPS, Rune, Slot},
    chest::Chest,
    durability::{FULL, RUNE_BREAKS},
    rarity::Rarity,
    tabs::OpenTab,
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
        stats::{Sheet, Stat, Stats},
        status::Statuses,
    },
    config::{
        BAG_SLOTS, BURDEN_PER_KILO, CARRY_ON_FOOT, CHEST_SLOTS, MOST_BURDEN, STACK, TAB_WEIGHT,
        VAULT_SLOTS, WORN_STACK,
    },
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

    /// Kilograms of all its pieces.
    pub fn weight(&self) -> f32 {
        f32::from(self.count) * self.def().weight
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
    /// A slot of the tab on the screen, when it is not Principale: see
    /// [`tabs`](super::tabs). Only for who stands at the vault, too.
    Tab(usize),
}

impl Place {
    pub fn is_in_chest(self) -> bool {
        matches!(self, Self::Chest(_))
    }

    pub fn is_in_vault(self) -> bool {
        matches!(self, Self::Vault(_))
    }

    pub fn is_in_tab(self) -> bool {
        matches!(self, Self::Tab(_))
    }

    /// Whether only who stands at the vault reaches it.
    pub fn needs_vault(self) -> bool {
        self.is_in_vault() || self.is_in_tab()
    }
}

/// What is open next to the inventory, for the items that move between them.
#[derive(Clone, Copy, Default)]
pub enum Beside<'a> {
    #[default]
    Nothing,
    Chest(&'a Chest),
    /// A tab of the vault, with what may be done with it.
    Tab {
        items: &'a [Option<Item>],
        can_put: bool,
        can_take: bool,
    },
}

impl<'a> From<Option<&'a Chest>> for Beside<'a> {
    fn from(chest: Option<&'a Chest>) -> Self {
        chest.map_or(Self::Nothing, Self::Chest)
    }
}

impl<'a> From<&'a OpenTab> for Beside<'a> {
    fn from(tab: &'a OpenTab) -> Self {
        Self::Tab {
            items: &tab.items,
            can_put: tab.can_put,
            can_take: tab.can_take,
        }
    }
}

/// Like [`Beside`], to move items.
#[derive(Default)]
pub enum BesideMut<'a> {
    #[default]
    Nothing,
    Chest(&'a mut Chest),
    Tab {
        items: &'a mut [Option<Item>],
        can_put: bool,
        can_take: bool,
    },
}

impl<'a> From<Option<&'a mut Chest>> for BesideMut<'a> {
    fn from(chest: Option<&'a mut Chest>) -> Self {
        chest.map_or(Self::Nothing, Self::Chest)
    }
}

impl BesideMut<'_> {
    fn as_beside(&self) -> Beside<'_> {
        match self {
            Self::Nothing => Beside::Nothing,
            Self::Chest(chest) => Beside::Chest(chest),
            Self::Tab {
                items,
                can_put,
                can_take,
            } => Beside::Tab {
                items,
                can_put: *can_put,
                can_take: *can_take,
            },
        }
    }
}

/// Why an item does not move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveRefusal {
    /// The places are not there, or the item does not suit them.
    Impossible,
    /// The role of this person does not allow it on this tab of the guild.
    NotAllowed,
    /// The tab would weigh more than it holds.
    TooHeavy,
    /// A swap would wear more pieces than a place of the equipment holds.
    TooMany,
}

impl MoveRefusal {
    pub const fn message(self) -> &'static str {
        match self {
            Self::Impossible => "Qui non ci può stare",
            Self::NotAllowed => "Il tuo ruolo non lo permette",
            Self::TooHeavy => TOO_HEAVY,
            Self::TooMany => "Lì ne stanno al massimo 10: non si può scambiare",
        }
    }
}

/// Told when a tab takes only a part of what is put in it, or nothing.
pub const TOO_HEAVY: &str = "La scheda è troppo pesante";

/// What a move does: the two places after it, and what goes into the open tab
/// and out of it, with its pieces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    from: Option<Item>,
    to: Option<Item>,
    pub into_tab: Option<(ItemId, u32)>,
    pub out_of_tab: Option<(ItemId, u32)>,
    /// Some pieces stayed behind because of the weight.
    pub is_cut: bool,
}

/// Kilograms of what these slots hold.
pub fn weight_of(slots: &[Option<Item>]) -> f32 {
    slots.iter().flatten().map(Item::weight).sum()
}

/// Pieces of `unit` kilograms that a tab still takes when it weighs `weight`.
fn pieces_that_fit(weight: f32, unit: f32) -> u32 {
    // Weights are not all exact in binary: a hair over is still within.
    ((TAB_WEIGHT - weight + 0.001) / unit).max(0.0) as u32
}

/// Whether not even one piece of this item fits in these slots by weight.
pub fn is_too_heavy_for(slots: &[Option<Item>], item: Item) -> bool {
    pieces_that_fit(weight_of(slots), item.def().weight) == 0
}

/// Moves what fits of the pile in `source` onto the piles of the same material
/// in `slots`, and then, unless `only_piles`, into the first free slot. Returns
/// the pieces moved.
pub fn store(source: &mut Option<Item>, slots: &mut [Option<Item>], only_piles: bool) -> u32 {
    let Some(mut item) = *source else {
        return 0;
    };
    if item.def().bound {
        return 0;
    }
    let fit = pieces_that_fit(weight_of(slots), item.def().weight);
    let mut left = u32::from(item.count).min(fit) as u8;
    let start = left;
    if item.def().stacks() {
        for pile in slots.iter_mut().flatten().filter(|pile| pile.id == item.id) {
            let moved = left.min(STACK.saturating_sub(pile.count));
            pile.count += moved;
            left -= moved;
        }
    }
    item.count -= start - left;
    if left > 0
        && !only_piles
        && let Some(slot) = slots.iter_mut().find(|slot| slot.is_none())
    {
        item.count -= left;
        // A pile that is split leaves its number to the pieces that stay.
        let serial = item.serial.filter(|_| item.count == 0);
        *slot = Some(Item {
            count: left,
            serial,
            ..item
        });
        left = 0;
    }
    *source = (item.count > 0).then_some(item);
    u32::from(start - left)
}

/// Share of the speed left to who carries `weight` kilograms and can carry
/// `limit` without slowing down.
pub fn burden(weight: f32, limit: f32) -> f32 {
    1.0 - ((weight - limit).max(0.0) * BURDEN_PER_KILO).min(MOST_BURDEN)
}

/// Kilograms carried without slowing down, on foot or riding this animal.
pub fn carry_limit(riding: Option<ItemId>) -> f32 {
    riding
        .and_then(|animal| animal.def().mount)
        .map_or(CARRY_ON_FOOT, |mount| mount.carries)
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
    /// Always [`BAG_SLOTS`] long.
    bag: Vec<Option<Item>>,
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
        let mut bag = vec![None; BAG_SLOTS];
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
    /// the bag, and then it returns false. The field banner stays too: it is
    /// used from the bag, and leaves it only by hand.
    pub fn deposit_materials(&mut self) -> bool {
        deposit(&mut self.bag, &mut self.vault)
    }

    /// Like [`Self::deposit_materials`], but in the slots of another tab.
    pub fn deposit_materials_into(&mut self, slots: &mut [Option<Item>]) -> bool {
        deposit(&mut self.bag, slots)
    }

    /// Whether a material of the bag is there for [`Self::deposit_materials`]
    /// that is too heavy for these slots.
    pub fn has_materials_too_heavy_for(&self, slots: &[Option<Item>]) -> bool {
        let mut left = self.bag.iter().flatten().filter(|item| is_stored(item));
        left.any(|item| is_too_heavy_for(slots, *item))
    }

    /// Joins the piles of the same material and puts the bag in order, without
    /// gaps: by kind, then from the highest tier, then by name. Pieces that
    /// differ in anything but their number stay apart.
    pub fn tidy(&mut self) {
        let mut kept: Vec<Item> = Vec::new();
        for mut item in self.bag.iter().flatten().copied() {
            if item.def().stacks() {
                let joined = item;
                for pile in kept.iter_mut().filter(|pile| is_same_kind(pile, &joined)) {
                    let moved = item.count.min(STACK.saturating_sub(pile.count));
                    pile.count += moved;
                    item.count -= moved;
                }
            }
            if item.count > 0 {
                kept.push(item);
            }
        }
        // Stable: among equals the order stays, so tidying twice changes nothing.
        kept.sort_by_key(|item| {
            let def = item.def();
            (kind_rank(item.id), Reverse(def.tier), def.name)
        });
        let kept = kept.into_iter().map(Some);
        self.bag = kept
            .chain(std::iter::repeat(None))
            .take(BAG_SLOTS)
            .collect();
    }

    /// Splits a pile of the bag or of the vault: see [`divide`].
    pub fn divide(&mut self, place: Place, amount: u8) -> bool {
        match place {
            Place::Bag(index) => divide(&mut self.bag, index, amount),
            Place::Vault(index) => divide(&mut self.vault, index, amount),
            Place::Equipped(_) | Place::Chest(_) | Place::Tab(_) => false,
        }
    }

    /// Moves to the bag at most `amount` pieces of the pile in `source`, which is
    /// not in the bag. Returns how many went: the others stay where they were.
    pub fn withdraw(&mut self, source: &mut Option<Item>, amount: u8) -> u8 {
        let Some(pile) = *source else {
            return 0;
        };
        let mut part = pile;
        if amount < pile.count {
            part.count = amount;
            part.serial = None;
        }
        if part.count == 0 || part.def().bound {
            return 0;
        }
        let moved = part.count - self.add_some(part).map_or(0, |left| left.count);
        if moved > 0 {
            split(source, u32::from(moved));
        }
        moved
    }

    /// Like [`Self::withdraw`], from a slot of Principale.
    pub fn withdraw_from_vault(&mut self, index: usize, amount: u8) -> u8 {
        let Some(mut source) = self.vault.get(index).copied().flatten().map(Some) else {
            return 0;
        };
        let moved = self.withdraw(&mut source, amount);
        self.vault[index] = source;
        moved
    }

    /// Slots of the vault that hold something.
    pub fn vault_used(&self) -> usize {
        self.vault.iter().flatten().count()
    }

    /// The first tab of the vault, Principale.
    pub fn vault(&self) -> &[Option<Item>] {
        &self.vault
    }

    /// Kilograms in the first tab of the vault.
    pub fn vault_weight(&self) -> f32 {
        weight_of(&self.vault)
    }

    /// Kilograms on the person: bag, what is worn and tool. Not the animal that
    /// is equipped, which walks on its own.
    pub fn carried_weight(&self) -> f32 {
        let worn = self.equipped.iter().enumerate();
        let worn = worn
            .filter(|(slot, _)| *slot != Slot::Mount as usize)
            .filter_map(|(_, item)| *item);
        let bag = self.bag.iter().flatten().copied();
        bag.chain(worn).map(|item| item.weight()).sum()
    }

    /// The slot of a place of the inventory, for who moves what is in it.
    pub(crate) fn slot_mut(&mut self, place: Place) -> Option<&mut Option<Item>> {
        match place {
            Place::Bag(index) => self.bag.get_mut(index),
            Place::Equipped(slot) => Some(&mut self.equipped[slot as usize]),
            Place::Vault(index) => self.vault.get_mut(index),
            Place::Chest(_) | Place::Tab(_) => None,
        }
    }

    pub(crate) fn vault_mut(&mut self) -> &mut [Option<Item>] {
        &mut self.vault
    }

    /// Everything in the bag that is this item.
    fn piles(&self, id: ItemId) -> impl Iterator<Item = (Place, Item)> {
        let bag = (0..).map(Place::Bag).zip(self.bag.iter().copied());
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
            Place::Chest(_) | Place::Vault(_) | Place::Tab(_) => None,
        };
        slot?.take_if(|item| item.id == id && !item.def().bound)
    }

    /// Uses up one piece of what is in a place of the bag or worn, if it is
    /// still the item that the player saw there. Returns the status that it
    /// leaves: the potions that cast a spell leave none, see [`Self::drink`].
    pub fn use_one(&mut self, place: Place, id: ItemId) -> Option<StatusId> {
        let slot = match place {
            Place::Bag(index) => self.bag.get_mut(index)?,
            Place::Equipped(slot) => &mut self.equipped[slot as usize],
            Place::Chest(_) | Place::Vault(_) | Place::Tab(_) => return None,
        };
        let status = slot.filter(|item| item.id == id)?.def().gives?;
        split(slot, 1);
        Some(status)
    }

    /// The spell of the potion that is worn, if it casts one. Not in the saddle.
    pub fn potion_spell(&self, is_riding: bool) -> Option<SpellId> {
        let potion = self.equipped_item(Slot::Potion).filter(|_| !is_riding)?;
        potion.spell(0)
    }

    /// One piece of the worn potion is gone, once its spell leaves.
    pub(crate) fn drink(&mut self) {
        split(&mut self.equipped[Slot::Potion as usize], 1);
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
            Place::Chest(_) | Place::Vault(_) | Place::Tab(_) => None,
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
            Place::Chest(_) | Place::Vault(_) | Place::Tab(_) => None,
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
            || self.potion_spell(is_riding) == Some(spell)
    }

    pub fn get(&self, place: Place, chest: &Chest) -> Option<Item> {
        match place {
            Place::Bag(index) => self.bag.get(index).copied().flatten(),
            Place::Equipped(slot) => self.equipped(slot),
            Place::Chest(index) => chest.items.get(index).copied().flatten(),
            Place::Vault(index) => self.vault.get(index).copied().flatten(),
            Place::Tab(_) => None,
        }
    }

    /// Like [`Self::get`], with whatever is open next to the inventory.
    pub fn get_beside<'a>(&self, place: Place, beside: impl Into<Beside<'a>>) -> Option<Item> {
        let at = |items: &[Option<Item>], index| items.get(index).copied().flatten();
        match (place, beside.into()) {
            (Place::Chest(index), Beside::Chest(chest)) => at(&chest.items, index),
            (Place::Tab(index), Beside::Tab { items, .. }) => at(items, index),
            (Place::Chest(_) | Place::Tab(_), _) => None,
            _ => self.get(place, &Chest::default()),
        }
    }

    /// Chooses one of the spells of an item. Nothing changes if it is not there.
    pub fn choose_spell(&mut self, place: Place, spell: SpellId) {
        let slot = match place {
            Place::Bag(index) => self.bag.get_mut(index),
            Place::Equipped(slot) => self.equipped.get_mut(slot as usize),
            Place::Chest(_) | Place::Vault(_) | Place::Tab(_) => None,
        };
        if let Some(Some(item)) = slot {
            item.choose(spell);
        }
    }

    pub fn empty() -> Self {
        Self {
            bag: vec![None; BAG_SLOTS],
            equipped: [None; WORN],
            vault: vec![None; VAULT_SLOTS],
        }
    }

    /// Everything the player owns, vault included, each thing with its place.
    pub fn items(&self) -> impl Iterator<Item = (Place, Item)> {
        let bag = (0..).map(Place::Bag).zip(self.bag.iter().copied());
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
        let is_refused = place.is_in_chest()
            || place.is_in_tab()
            || !fits(Some(item), place)
            || item.count > most_in(place);
        if !is_free || is_refused {
            return false;
        }
        match place {
            Place::Bag(index) => self.bag[index] = Some(item),
            Place::Equipped(slot) => self.equipped[slot as usize] = Some(item),
            Place::Vault(index) => self.vault[index] = Some(item),
            Place::Chest(_) | Place::Tab(_) => unreachable!("refused above"),
        }
        true
    }

    /// Whether an item can move, swapping place with the one already there.
    /// `beside` is what is open next to the inventory, a chest or a tab: see
    /// [`Beside`].
    pub fn can_swap<'a>(&self, from: Place, to: Place, beside: impl Into<Beside<'a>>) -> bool {
        self.plan_swap(from, to, beside).is_ok()
    }

    /// Moves an item, swapping it with the one already there. Pieces of the same
    /// material join instead, and those that do not fit stay behind. Nothing
    /// changes and false is returned when [`Self::can_swap`] says no.
    pub fn swap<'a>(&mut self, from: Place, to: Place, beside: impl Into<BesideMut<'a>>) -> bool {
        self.try_swap(from, to, beside).is_ok()
    }

    /// Like [`Self::swap`], and tells what happened.
    pub fn try_swap<'a>(
        &mut self,
        from: Place,
        to: Place,
        beside: impl Into<BesideMut<'a>>,
    ) -> Result<Move, MoveRefusal> {
        let mut beside = beside.into();
        let plan = self.plan_swap(from, to, beside.as_beside())?;
        for (place, item) in [(from, plan.from), (to, plan.to)] {
            match (place, &mut beside) {
                (Place::Bag(index), _) => self.bag[index] = item,
                (Place::Equipped(slot), _) => self.equipped[slot as usize] = item,
                (Place::Vault(index), _) => self.vault[index] = item,
                (Place::Chest(index), BesideMut::Chest(chest)) => chest.items[index] = item,
                (Place::Tab(index), BesideMut::Tab { items, .. }) => items[index] = item,
                (Place::Chest(_) | Place::Tab(_), _) => unreachable!("checked by plan_swap"),
            }
        }
        Ok(plan)
    }

    /// What [`Self::swap`] would do. A bound item at the destination is not
    /// there: it has nowhere to go, so it disappears.
    pub fn plan_swap<'a>(
        &self,
        from: Place,
        to: Place,
        beside: impl Into<Beside<'a>>,
    ) -> Result<Move, MoveRefusal> {
        use MoveRefusal::{Impossible, NotAllowed, TooHeavy, TooMany};
        let beside = beside.into();
        let is_missing = |place| match place {
            Place::Chest(_) => !matches!(beside, Beside::Chest(_)),
            Place::Tab(index) => {
                !matches!(beside, Beside::Tab { items, .. } if index < items.len())
            }
            _ => false,
        };
        if from == to || is_missing(from) || is_missing(to) {
            return Err(Impossible);
        }
        let item = self.get_beside(from, beside).ok_or(Impossible)?;
        let other = self.get_beside(to, beside);
        let other = other.filter(|other| !other.def().bound);
        if !(fits(Some(item), to) && fits(other, from)) {
            return Err(Impossible);
        }

        let pile = other.filter(|pile| pile.id == item.id && item.def().stacks());
        // What goes into a place, and what goes out of the tab, if it is one of
        // the two and the other is not.
        let is_across = from.is_in_tab() != to.is_in_tab();
        let enters_tab = is_across && (to.is_in_tab() || (pile.is_none() && other.is_some()));
        let leaves_tab = is_across && (from.is_in_tab() || (pile.is_none() && other.is_some()));
        if let Beside::Tab {
            can_put, can_take, ..
        } = beside
        {
            // Moving things around inside a tab is taking and putting back.
            let is_within = from.is_in_tab() && to.is_in_tab();
            let needs_put = enters_tab || is_within;
            let needs_take = leaves_tab || is_within;
            if (needs_put && !can_put) || (needs_take && !can_take) {
                return Err(NotAllowed);
            }
        }

        // The weight of the tab that a place is in, and none when the pieces
        // that move were already in the same one.
        let is_same_tab =
            (from.is_in_tab() && to.is_in_tab()) || (from.is_in_vault() && to.is_in_vault());
        let weighed = |place| match (place, beside) {
            _ if is_same_tab => None,
            (Place::Vault(_), _) => Some(self.vault_weight()),
            (Place::Tab(_), Beside::Tab { items, .. }) => Some(weight_of(items)),
            _ => None,
        };
        let unit = item.def().weight;
        // A place of the equipment holds less than one of the bag.
        let most = most_in(to);

        let (new_from, new_to, moved, is_cut) = if let Some(pile) = pile {
            let room = u32::from(item.count.min(most.saturating_sub(pile.count)));
            let fit = weighed(to).map_or(room, |weight| room.min(pieces_that_fit(weight, unit)));
            if fit == 0 && room > 0 {
                return Err(TooHeavy);
            }
            let moved = fit as u8;
            let left = item.count - moved;
            let new_from = (left > 0).then_some(Item {
                count: left,
                ..item
            });
            let new_to = Item {
                count: pile.count + moved,
                ..pile
            };
            (new_from, new_to, moved, fit < room)
        } else {
            // On an empty place only what it holds moves. A swap moves it all,
            // and is refused below when it does not fit.
            let wanted = match other {
                Some(_) => item.count,
                None => item.count.min(most),
            };
            let mut moved = wanted;
            if let Some(weight) = weighed(to) {
                let gone = other.map_or(0.0, |other| other.weight());
                if other.is_none() {
                    moved = u32::from(moved).min(pieces_that_fit(weight, unit)) as u8;
                } else if pieces_that_fit(weight - gone, item.weight()) == 0 {
                    moved = 0;
                }
                if moved == 0 {
                    return Err(TooHeavy);
                }
            }
            if let (Some(weight), Some(other)) = (weighed(from), other)
                && pieces_that_fit(weight - item.weight(), other.weight()) == 0
            {
                return Err(TooHeavy);
            }
            let left = item.count - moved;
            let (new_from, new_to) = if left > 0 {
                // A pile that is split leaves its number to the pieces that stay.
                let rest = Item {
                    count: left,
                    ..item
                };
                let part = Item {
                    count: moved,
                    serial: None,
                    ..item
                };
                (Some(rest), part)
            } else {
                (other, item)
            };
            (new_from, new_to, moved, moved < wanted)
        };
        let is_too_many =
            |item: Option<Item>, place| item.is_some_and(|item| item.count > most_in(place));
        if is_too_many(new_from, from) || is_too_many(Some(new_to), to) {
            return Err(TooMany);
        }

        let what_moved = (moved > 0).then_some((item.id, u32::from(moved)));
        let swapped = other
            .filter(|_| pile.is_none())
            .map(|other| (other.id, u32::from(other.count)));
        let (into_tab, out_of_tab) = match (is_across, to.is_in_tab()) {
            (false, _) => (None, None),
            (true, true) => (what_moved, swapped),
            (true, false) => (swapped, what_moved),
        };
        Ok(Move {
            from: new_from,
            to: Some(new_to),
            into_tab,
            out_of_tab,
            is_cut,
        })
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

/// Takes `amount` pieces of the pile in a slot and puts them in the first free
/// one. Nothing changes, and it returns false, when some pieces would not stay
/// behind or there is no free slot.
pub fn divide(slots: &mut [Option<Item>], index: usize, amount: u8) -> bool {
    let Some(free) = slots.iter().position(Option::is_none) else {
        return false;
    };
    let Some(slot) = slots.get_mut(index) else {
        return false;
    };
    if !slot.is_some_and(|pile| pile.def().stacks() && (1..pile.count).contains(&amount)) {
        return false;
    }
    slots[free] = split(&mut slots[index], u32::from(amount));
    true
}

/// Whether two piles differ only in how many pieces they are.
fn is_same_kind(pile: &Item, other: &Item) -> bool {
    let like = Item {
        count: other.count,
        serial: other.serial,
        ..*pile
    };
    like == *other
}

/// Whether an item is used up, one piece at a time.
pub fn is_consumable(id: ItemId) -> bool {
    id.def().is_consumable()
}

/// Where [`Inventory::tidy`] puts each kind: weapons, armour, tools, mounts,
/// consumables, runes and materials.
fn kind_rank(id: ItemId) -> u8 {
    if is_consumable(id) {
        return 4;
    }
    match id.def().slot {
        Some(Slot::Weapon) => 0,
        Some(Slot::Helmet | Slot::Armor | Slot::Shoes) => 1,
        Some(Slot::Tool) => 2,
        Some(Slot::Mount) => 3,
        _ if Rune::from_item(id).is_some() => 5,
        _ => 6,
    }
}

/// What [`Inventory::deposit_materials`] moves.
fn is_stored(item: &Item) -> bool {
    item.def().is_material() && item.id != ItemId::FieldBanner
}

fn deposit(bag: &mut [Option<Item>], slots: &mut [Option<Item>]) -> bool {
    // All the piles first, so that no material takes a free slot while there is
    // room for another one on its pile.
    for only_piles in [true, false] {
        for slot in bag.iter_mut() {
            if slot.as_ref().is_some_and(is_stored) {
                store(slot, slots, only_piles);
            }
        }
    }
    !bag.iter().flatten().any(is_stored)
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

/// Pieces that one place holds, at most.
fn most_in(place: Place) -> u8 {
    match place {
        Place::Equipped(_) => WORN_STACK,
        Place::Bag(_) | Place::Chest(_) | Place::Vault(_) | Place::Tab(_) => STACK,
    }
}

fn fits(item: Option<Item>, place: Place) -> bool {
    let is_real = match place {
        Place::Bag(index) => index < BAG_SLOTS,
        Place::Vault(index) => index < VAULT_SLOTS,
        Place::Chest(index) => index < CHEST_SLOTS,
        Place::Tab(index) => index < VAULT_SLOTS,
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

impl Worn {
    /// The rune of what is in the hands, if it still works.
    pub fn rune_of(&self, held: &Held) -> Option<Rune> {
        let held = held.0.filter(|id| id.is_runic())?;
        let piece = self.0.iter().find(|piece| piece.id == held)?;
        piece.rune.filter(|_| !piece.is_rune_broken)
    }
}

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
    &'static Statuses,
    &'static mut Sheet,
    &'static mut Health,
    &'static mut Mana,
    &'static mut Arms,
    &'static mut Held,
    Has<Riding>,
);

/// Values and weapon in hand follow the equipment and the saddle, and the
/// health a food too. Only what is different is written, because it is sent to
/// the clients.
pub(crate) fn apply_equipment(mut players: Query<Dressed>) {
    for (inventory, statuses, mut sheet, mut health, mut mana, mut arms, mut held, is_riding) in
        &mut players
    {
        let stats = inventory.stats(is_riding);
        sheet.set_if_neq(Sheet(stats));
        let max = stats.health * statuses.multiplier(Stat::Health);
        if health.max != max {
            health.set_max(max);
        }
        if mana.max != stats.mana {
            mana.set_max(stats.mana);
        }
        arms.set_if_neq(Arms(inventory.attack(is_riding)));
        held.set_if_neq(Held(inventory.weapon()));
    }
}
