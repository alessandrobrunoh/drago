//! What the server does with the tabs: who may open one, how items go in and
//! out, what is told to its owner and what is bought, renamed and reordered.
//! Everything that a person asks is checked here again, whatever their window
//! showed.

use std::collections::VecDeque;

use bevy::{ecs::system::SystemParam, platform::collections::HashMap, prelude::*};
use bevy_replicon::prelude::*;

use super::{
    LastShown, LastTab, OpenTab, OwnTabs, Tab, TabChanges, TabId, TabInfo, TabList, TabLook,
    TabOwner, VaultCommand, WhichTab, guild_price,
};
use crate::{
    actors::Player,
    config::VAULT_REQUESTS,
    gold::{Gold, GoldReason, Ledger},
    guilds::{Deed, Guild, GuildId, GuildRefusal, Guilds, LogEvent},
    items::{
        catalog::ItemId,
        inventory::{
            Beside, BesideMut, Inventory, Item, MoveRefusal, Place, TOO_HEAVY, divide,
            is_too_heavy_for, store, weight_of,
        },
        vault::AtVault,
    },
    net::Controller,
    social::tell,
};

/// Told when a tab has no free place left.
const FULL_TAB: &str = "La scheda è piena";
const FULL_BAG: &str = "La borsa è piena";

/// Sends a line of the game to a person at the end of the step.
fn notify(commands: &mut Commands, to: Entity, text: impl Into<String>) {
    let text = text.into();
    commands.queue(move |world: &mut World| tell(world, to, text));
}

/// Whether this person may put and take in a tab. `None` when they may not even
/// see it, or it is not there any more.
fn rights(
    own: &OwnTabs,
    guild: Option<&Guild>,
    person: u64,
    which: WhichTab,
) -> Option<(bool, bool)> {
    match which {
        WhichTab::Main => Some((true, true)),
        WhichTab::Own(id) => own.get(id).map(|_| (true, true)),
        WhichTab::Guild(id) => {
            let access = guild?.access(person, id);
            access.see.then_some((access.put, access.take))
        }
    }
}

/// The items of a tab that is not Principale.
fn slots<'a>(
    own: &'a OwnTabs,
    guild: Option<&'a Guild>,
    which: WhichTab,
) -> Option<&'a [Option<Item>]> {
    let tab = match which {
        WhichTab::Main => return None,
        WhichTab::Own(id) => own.get(id),
        WhichTab::Guild(id) => guild?.tab(id),
    };
    tab.map(|tab| &tab.items[..])
}

/// Pieces of each item in some slots.
fn counts(slots: &[Option<Item>]) -> HashMap<ItemId, u32> {
    let mut counts = HashMap::default();
    for item in slots.iter().flatten() {
        *counts.entry(item.id).or_default() += u32::from(item.count);
    }
    counts
}

/// The tabs, for who obeys the orders that move items.
#[derive(SystemParam)]
pub(crate) struct Desk<'w, 's> {
    people: Query<'w, 's, (&'static mut OwnTabs, &'static mut LastShown)>,
    guilds: ResMut<'w, Guilds>,
    changes: ResMut<'w, TabChanges>,
}

impl Desk<'_, '_> {
    /// The tab on the screen of a person at the vault: Principale when the last
    /// one cannot be seen any more.
    fn shown(&self, entity: Entity, person: u64) -> WhichTab {
        let Ok((own, shown)) = self.people.get(entity) else {
            return WhichTab::Main;
        };
        let guild = self.guilds.of_member(person);
        rights(&own, guild, person, shown.0).map_or(WhichTab::Main, |_| shown.0)
    }

    /// Shows another tab, if it can be seen.
    pub(crate) fn open(&mut self, entity: Entity, person: u64, which: WhichTab) {
        let guild = self.guilds.of_member(person);
        if let Ok((own, mut shown)) = self.people.get_mut(entity)
            && rights(&own, guild, person, which).is_some()
        {
            shown.set_if_neq(LastShown(which));
        }
    }

    /// Writes over the items of a tab, which must be there, and notes what to
    /// save and what to write in the log of the guild.
    fn write(&mut self, entity: Entity, person: &Player, which: WhichTab, items: &[Option<Item>]) {
        match which {
            WhichTab::Main => {}
            WhichTab::Own(id) => {
                let Ok((mut own, _)) = self.people.get_mut(entity) else {
                    return;
                };
                if let Some(tab) = own.get_mut(id)
                    && tab.items != items
                {
                    tab.items.clone_from_slice(items);
                    let owner = TabOwner::Character(person.id);
                    self.changes.tabs.insert((owner, id));
                }
            }
            WhichTab::Guild(id) => self.write_guild(person, id, items),
        }
    }

    fn write_guild(&mut self, person: &Player, id: TabId, items: &[Option<Item>]) {
        let Some(guild) = self.guilds.id_of(person.id) else {
            return;
        };
        let old = self.guilds.get(guild).and_then(|guild| guild.tab(id));
        if old.is_none_or(|tab| tab.items == items) {
            return;
        }
        let Some(tab) = self
            .guilds
            .get_mut(guild)
            .and_then(|guild| guild.tab_mut(id))
        else {
            return;
        };
        let before = counts(&tab.items);
        tab.items.clone_from_slice(items);
        let name = tab.look.name.clone();
        self.changes.tabs.insert((TabOwner::Guild(guild), id));
        // What changed hands, item by item: moving things around is not news.
        let after = counts(items);
        for item in ItemId::ALL {
            let old = before.get(&item).copied().unwrap_or(0);
            let new = after.get(&item).copied().unwrap_or(0);
            let tab = name.clone();
            let what = if new > old {
                let count = new - old;
                LogEvent::Put { tab, item, count }
            } else if old > new {
                let count = old - new;
                LogEvent::Took { tab, item, count }
            } else {
                continue;
            };
            self.guilds.log(guild, &person.name, what);
        }
    }

    /// Moves an item between the inventory and the tab on the screen.
    /// Returns whether some pieces stayed behind because of the weight.
    pub(crate) fn swap(
        &mut self,
        entity: Entity,
        person: &Player,
        inventory: &mut Mut<Inventory>,
        from: Place,
        to: Place,
    ) -> Result<bool, MoveRefusal> {
        let which = self.shown(entity, person.id);
        let Ok((own, _)) = self.people.get(entity) else {
            return Err(MoveRefusal::Impossible);
        };
        let guild = self.guilds.of_member(person.id);
        let (Some((can_put, can_take)), Some(items)) = (
            rights(&own, guild, person.id, which),
            slots(&own, guild, which),
        ) else {
            return Err(MoveRefusal::Impossible);
        };
        let mut items = items.to_vec();
        let mut after = Inventory::clone(inventory);
        let done = after.try_swap(
            from,
            to,
            BesideMut::Tab {
                items: &mut items,
                can_put,
                can_take,
            },
        )?;
        // The same items in the other tab of a swap that changes nothing of it
        // are still two different ones: the log tells both.
        if let (WhichTab::Guild(id), Some(into), Some(out)) =
            (which, done.into_tab, done.out_of_tab)
            && into.0 == out.0
        {
            self.log_exchange(person, id, into, out);
        }
        inventory.set_if_neq(after);
        self.write(entity, person, which, &items);
        Ok(done.is_cut)
    }

    /// Two items of the same kind that changed places between a person and a tab
    /// of the guild: the count of the tab does not show it.
    fn log_exchange(
        &mut self,
        person: &Player,
        id: TabId,
        into: (ItemId, u32),
        out: (ItemId, u32),
    ) {
        // When the pieces differ the difference is written by `write_guild`.
        if into.1 != out.1 {
            return;
        }
        let Some(guild) = self.guilds.id_of(person.id) else {
            return;
        };
        let Some(tab) = self.guilds.get(guild).and_then(|guild| guild.tab(id)) else {
            return;
        };
        let (tab, item, count) = (tab.look.name.clone(), into.0, into.1);
        let took = LogEvent::Took {
            tab: tab.clone(),
            item,
            count,
        };
        self.guilds.log(guild, &person.name, took);
        self.guilds
            .log(guild, &person.name, LogEvent::Put { tab, item, count });
    }

    /// Moves what fits of an item to the first free places of a tab, which need
    /// not be the one on the screen.
    pub(crate) fn move_to(
        &mut self,
        commands: &mut Commands,
        entity: Entity,
        person: &Player,
        inventory: &mut Mut<Inventory>,
        from: Place,
        to: WhichTab,
    ) {
        let shown = self.shown(entity, person.id);
        let source = match from {
            Place::Vault(_) => WhichTab::Main,
            Place::Tab(_) => shown,
            _ if from.is_in_chest() => return,
            // The bag and what is worn are in no tab.
            _ => {
                if let Some(item) = inventory.carried(from) {
                    self.put_in(
                        commands, entity, person, inventory, item, item.count, from, to,
                    );
                }
                return;
            }
        };
        // Already there.
        if source == to || (from.is_in_tab() && shown == WhichTab::Main) {
            return;
        }
        let Ok((own, _)) = self.people.get(entity) else {
            return;
        };
        let guild = self.guilds.of_member(person.id);
        let item = match from {
            Place::Tab(index) => {
                slots(&own, guild, source).and_then(|items| items.get(index).copied().flatten())
            }
            _ => inventory.get_beside(from, Beside::Nothing),
        };
        let Some(item) = item else {
            return;
        };
        if !rights(&own, guild, person.id, source).is_some_and(|(_, can_take)| can_take) {
            notify(commands, entity, MoveRefusal::NotAllowed.message());
            return;
        }
        self.put_in(
            commands, entity, person, inventory, item, item.count, from, to,
        );
    }

    /// The second half of [`Self::move_to`], with `amount` pieces of the item:
    /// what is left stays where it was.
    fn put_in(
        &mut self,
        commands: &mut Commands,
        entity: Entity,
        person: &Player,
        inventory: &mut Mut<Inventory>,
        item: Item,
        amount: u8,
        from: Place,
        to: WhichTab,
    ) {
        let shown = self.shown(entity, person.id);
        let Ok((own, _)) = self.people.get(entity) else {
            return;
        };
        let guild = self.guilds.of_member(person.id);
        let Some((can_put, _)) = rights(&own, guild, person.id, to) else {
            return;
        };
        if !can_put {
            notify(commands, entity, MoveRefusal::NotAllowed.message());
            return;
        }
        let mut after = Inventory::clone(inventory);
        let mut part = item;
        if amount < item.count {
            part.count = amount;
            // A pile that is split leaves its number to the pieces that stay.
            part.serial = None;
        }
        let mut left = Some(part);
        let (moved, is_heavy) = match slots(&own, guild, to) {
            Some(items) => {
                let mut items = items.to_vec();
                let moved = store(&mut left, &mut items, false);
                let is_heavy = left.is_some_and(|left| is_too_heavy_for(&items, left));
                self.write(entity, person, to, &items);
                (moved, is_heavy)
            }
            None => {
                let moved = store(&mut left, after.vault_mut(), false);
                let is_heavy = left.is_some_and(|left| is_too_heavy_for(after.vault(), left));
                (moved, is_heavy)
            }
        };
        if left.is_some() && !item.def().bound {
            notify(
                commands,
                entity,
                if is_heavy { TOO_HEAVY } else { FULL_TAB },
            );
        }
        if moved == 0 {
            return;
        }
        let stays = u32::from(item.count).saturating_sub(moved) as u8;
        let mut rest = item;
        rest.count = stays;
        let left = (stays > 0).then_some(rest);
        match from {
            Place::Tab(index) => {
                let Ok((own, _)) = self.people.get(entity) else {
                    return;
                };
                let guild = self.guilds.of_member(person.id);
                let Some(items) = slots(&own, guild, shown) else {
                    return;
                };
                let mut items = items.to_vec();
                items[index] = left;
                self.write(entity, person, shown, &items);
            }
            _ => {
                if let Some(slot) = after.slot_mut(from) {
                    *slot = left;
                }
            }
        }
        inventory.set_if_neq(after);
    }

    /// Takes some pieces of a pile of the bag or of the vault, if it is still of
    /// this item: see [`PlayerCommand::SplitStack`](crate::actors::player::PlayerCommand).
    /// The amount comes from the network: what cannot be done changes nothing.
    pub(crate) fn split(
        &mut self,
        commands: &mut Commands,
        entity: Entity,
        person: &Player,
        inventory: &mut Mut<Inventory>,
        (place, id, amount): (Place, ItemId, u8),
        across: bool,
    ) {
        let shown = self.shown(entity, person.id);
        let Ok((own, _)) = self.people.get(entity) else {
            return;
        };
        let guild = self.guilds.of_member(person.id);
        let (pile, rights, mut items) = match place {
            Place::Tab(index) => {
                let (Some(rights), Some(items)) = (
                    rights(&own, guild, person.id, shown),
                    slots(&own, guild, shown),
                ) else {
                    return;
                };
                let pile = items.get(index).copied().flatten();
                (pile, rights, items.to_vec())
            }
            Place::Bag(_) | Place::Vault(_) => {
                let pile = inventory.get_beside(place, Beside::Nothing);
                (pile, (true, true), Vec::new())
            }
            Place::Equipped(_) | Place::Chest(_) => return,
        };
        let Some(pile) = pile.filter(|pile| {
            pile.id == id
                && pile.def().stacks()
                && !pile.def().bound
                && (1..=pile.count).contains(&amount)
        }) else {
            return;
        };
        let (can_put, can_take) = rights;
        let mut after = Inventory::clone(inventory);
        if !across {
            // Taking and putting back, as any move inside a tab.
            if !(can_put && can_take) {
                notify(commands, entity, MoveRefusal::NotAllowed.message());
                return;
            }
            // All of it would only be a move.
            if amount == pile.count {
                return;
            }
            let is_done = match place {
                Place::Tab(index) => divide(&mut items, index, amount),
                _ => after.divide(place, amount),
            };
            if !is_done {
                let is_bag = matches!(place, Place::Bag(_));
                notify(commands, entity, if is_bag { FULL_BAG } else { FULL_TAB });
                return;
            }
        } else {
            let moved = match place {
                Place::Bag(_) => {
                    self.put_in(
                        commands, entity, person, inventory, pile, amount, place, shown,
                    );
                    return;
                }
                Place::Vault(index) => after.withdraw_from_vault(index, amount),
                Place::Tab(index) => {
                    if !can_take {
                        notify(commands, entity, MoveRefusal::NotAllowed.message());
                        return;
                    }
                    after.withdraw(&mut items[index], amount)
                }
                Place::Equipped(_) | Place::Chest(_) => return,
            };
            if moved < amount {
                notify(commands, entity, FULL_BAG);
            }
            if moved == 0 {
                return;
            }
        }
        inventory.set_if_neq(after);
        if matches!(place, Place::Tab(_)) {
            self.write(entity, person, shown, &items);
        }
    }

    /// Moves the materials of the bag to the tab on the screen.
    pub(crate) fn deposit_materials(
        &mut self,
        commands: &mut Commands,
        entity: Entity,
        person: &Player,
        inventory: &mut Mut<Inventory>,
    ) {
        let which = self.shown(entity, person.id);
        let Ok((own, _)) = self.people.get(entity) else {
            return;
        };
        let guild = self.guilds.of_member(person.id);
        let mut after = Inventory::clone(inventory);
        let (is_all, is_heavy) = match slots(&own, guild, which) {
            Some(items) => {
                if !rights(&own, guild, person.id, which).is_some_and(|(can_put, _)| can_put) {
                    notify(commands, entity, MoveRefusal::NotAllowed.message());
                    return;
                }
                let mut items = items.to_vec();
                let is_all = after.deposit_materials_into(&mut items);
                let is_heavy = after.has_materials_too_heavy_for(&items);
                self.write(entity, person, which, &items);
                (is_all, is_heavy)
            }
            None => {
                let is_all = after.deposit_materials();
                let is_heavy = after.has_materials_too_heavy_for(after.vault());
                (is_all, is_heavy)
            }
        };
        inventory.set_if_neq(after);
        if !is_all {
            notify(
                commands,
                entity,
                if is_heavy { TOO_HEAVY } else { FULL_TAB },
            );
        }
    }
}

/// When the last changes to the tabs of each character were asked.
#[derive(Default)]
pub(in crate::items) struct Asked(HashMap<u64, VecDeque<f32>>);

impl Asked {
    /// Whether one more is allowed now; if so it is counted.
    fn allows(&mut self, person: u64, now: f32) -> bool {
        let times = self.0.entry(person).or_default();
        while times.front().is_some_and(|at| now - at >= 1.0) {
            times.pop_front();
        }
        let is_allowed = times.len() < VAULT_REQUESTS;
        if is_allowed {
            times.push_back(now);
        }
        is_allowed
    }
}

type Buyers<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Controller,
        &'static Player,
        &'static mut OwnTabs,
        &'static mut Gold,
        Has<AtVault>,
    ),
>;

pub(in crate::items) fn answer_requests(
    mut commands: Commands,
    mut inbox: MessageReader<FromClient<VaultCommand>>,
    time: Res<Time>,
    mut asked: Local<Asked>,
    mut players: Buyers,
    mut guilds: ResMut<Guilds>,
    mut changes: ResMut<TabChanges>,
    mut last: ResMut<LastTab>,
    mut ledger: ResMut<Ledger>,
) {
    for FromClient { client_id, message } in inbox.read() {
        let Some((entity, _, person, mut own, mut gold, is_at_vault)) = players
            .iter_mut()
            .find(|(_, controller, ..)| controller.0 == Some(*client_id))
        else {
            continue;
        };
        if !asked.allows(person.id, time.elapsed_secs()) {
            continue;
        }
        let guild = guilds.id_of(person.id);
        match message {
            VaultCommand::Buy {
                is_guild,
                look,
                price,
            } => {
                if !is_at_vault || !look.is_valid() {
                    continue;
                }
                let current = if *is_guild {
                    let Some(guild) = guild.and_then(|id| guilds.get(id)) else {
                        continue;
                    };
                    if guild.may(person.id, Deed::BuyTabs).is_err() {
                        notify(&mut commands, entity, MoveRefusal::NotAllowed.message());
                        continue;
                    }
                    guild_price(guild.tabs.len())
                } else {
                    own.price()
                };
                if *price != current {
                    let text = format!("Il prezzo è cambiato: ora è {current} Gold");
                    notify(&mut commands, entity, text);
                    continue;
                }
                let guild_owner = guild.filter(|_| *is_guild);
                if let Some(id) = guild_owner {
                    if guilds.get(id).is_none_or(|guild| guild.treasury < current) {
                        notify(&mut commands, entity, "La cassa non ha abbastanza Gold");
                        continue;
                    }
                } else if gold.0 < current {
                    notify(&mut commands, entity, "Non hai abbastanza Gold");
                    continue;
                } else {
                    gold.take(current);
                }
                ledger.count(GoldReason::VaultTabs, current);
                let mut tab = Tab::new(last.take(), look.clone());
                match guild_owner {
                    Some(id) => {
                        let Some(guild) = guilds.get_mut(id) else {
                            continue;
                        };
                        guild.treasury -= current;
                        tab.access = guild.first_access();
                        changes.tabs.insert((TabOwner::Guild(id), tab.id));
                        guild.tabs.push(tab);
                        let what = LogEvent::TabBought {
                            tab: look.name.clone(),
                            gold: current,
                        };
                        guilds.log(id, &person.name, what);
                    }
                    None => {
                        let owner = TabOwner::Character(person.id);
                        changes.tabs.insert((owner, tab.id));
                        own.tabs.push(tab);
                    }
                }
            }
            VaultCommand::Edit { tab, look } => {
                if !look.is_valid() {
                    continue;
                }
                let owner = TabOwner::Character(person.id);
                match *tab {
                    WhichTab::Main if is_at_vault && own.main_look() != *look => {
                        own.main = Some(look.clone());
                        changes.looks.insert(person.id);
                    }
                    WhichTab::Own(id) if is_at_vault => {
                        if own.get(id).is_some_and(|tab| tab.look != *look)
                            && let Some(tab) = own.get_mut(id)
                        {
                            tab.look = look.clone();
                            changes.tabs.insert((owner, id));
                        }
                    }
                    WhichTab::Guild(id) => {
                        let Some(guild) = guild else {
                            continue;
                        };
                        let target = (entity, guild, id);
                        edit_guild_tab(&mut commands, &mut guilds, &mut changes, person, target, {
                            |it| {
                                it.may(person.id, Deed::ManageTabs)?;
                                let tab = it.tab_mut(id).filter(|tab| tab.look != *look);
                                Ok(tab.map(|tab| {
                                    tab.look = look.clone();
                                    vec![id]
                                }))
                            }
                        });
                    }
                    WhichTab::Main | WhichTab::Own(_) => {}
                }
            }
            VaultCommand::Reorder { tab, up } => match *tab {
                WhichTab::Own(id) if is_at_vault => {
                    let owner = TabOwner::Character(person.id);
                    let Some((from, to)) = neighbours(&own.tabs, id, *up) else {
                        continue;
                    };
                    own.tabs.swap(from, to);
                    changes.tabs.insert((owner, own.tabs[from].id));
                    changes.tabs.insert((owner, own.tabs[to].id));
                }
                WhichTab::Guild(id) => {
                    let Some(guild) = guild else {
                        continue;
                    };
                    let target = (entity, guild, id);
                    edit_guild_tab(&mut commands, &mut guilds, &mut changes, person, target, {
                        |it| {
                            it.may(person.id, Deed::ManageTabs)?;
                            Ok(neighbours(&it.tabs, id, *up).map(|(from, to)| {
                                it.tabs.swap(from, to);
                                vec![it.tabs[from].id, it.tabs[to].id]
                            }))
                        }
                    });
                }
                WhichTab::Main | WhichTab::Own(_) => {}
            },
        }
    }
}

/// Changes a tab of a guild, notes the tabs that the change returns and writes
/// it in the log.
fn edit_guild_tab(
    commands: &mut Commands,
    guilds: &mut Guilds,
    changes: &mut TabChanges,
    person: &Player,
    (entity, guild, id): (Entity, GuildId, TabId),
    change: impl FnOnce(&mut Guild) -> Result<Option<Vec<TabId>>, GuildRefusal>,
) {
    match guilds.change(guild, change) {
        Ok(Some(touched)) => {
            changes
                .tabs
                .extend(touched.into_iter().map(|id| (TabOwner::Guild(guild), id)));
            let tab = guilds.get(guild).and_then(|guild| guild.tab(id));
            if let Some(tab) = tab.map(|tab| tab.look.name.clone()) {
                guilds.log(guild, &person.name, LogEvent::TabEdited { tab });
            }
        }
        Ok(None) => {}
        Err(refusal) => notify(commands, entity, refusal.message()),
    }
}

/// The places of a tab and of the one above or below it, when both are there.
fn neighbours(tabs: &[Tab], id: TabId, up: bool) -> Option<(usize, usize)> {
    let from = tabs.iter().position(|tab| tab.id == id)?;
    let to = if up { from.checked_sub(1)? } else { from + 1 };
    (to < tabs.len()).then_some((from, to))
}

fn info(
    id: WhichTab,
    look: TabLook,
    items: &[Option<Item>],
    (can_put, can_take): (bool, bool),
) -> TabInfo {
    TabInfo {
        id,
        look,
        used: u8::try_from(items.iter().flatten().count()).unwrap_or(u8::MAX),
        weight: weight_of(items),
        can_put,
        can_take,
    }
}

type Viewers<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Player,
        &'static Inventory,
        &'static OwnTabs,
        &'static mut LastShown,
        &'static mut TabList,
        Option<&'static mut OpenTab>,
        Has<AtVault>,
    ),
>;

/// Tells who stands at the vault their tabs and the items of the one on the
/// screen, and closes what they may not see any more.
pub(in crate::items) fn show_tabs(
    mut commands: Commands,
    guilds: Res<Guilds>,
    mut players: Viewers,
) {
    for (entity, person, inventory, own, mut shown, mut list, open, is_at_vault) in &mut players {
        if !is_at_vault {
            list.set_if_neq(TabList::default());
            if open.is_some() {
                commands.entity(entity).remove::<OpenTab>();
            }
            continue;
        }
        let guild = guilds.of_member(person.id);
        if rights(own, guild, person.id, shown.0).is_none() {
            shown.0 = WhichTab::Main;
        }
        let main = info(
            WhichTab::Main,
            own.main_look(),
            inventory.vault(),
            (true, true),
        );
        let bought = own.tabs.iter().map(|tab| {
            let id = WhichTab::Own(tab.id);
            info(id, tab.look.clone(), &tab.items, (true, true))
        });
        let of_guild = guild.into_iter().flat_map(|guild| {
            guild.tabs.iter().filter_map(|tab| {
                let access = guild.access(person.id, tab.id);
                let id = WhichTab::Guild(tab.id);
                let rights = (access.put, access.take);
                access
                    .see
                    .then(|| info(id, tab.look.clone(), &tab.items, rights))
            })
        });
        list.set_if_neq(TabList {
            own: std::iter::once(main).chain(bought).collect(),
            guild: of_guild.collect(),
            own_price: own.price(),
            guild_price: guild
                .filter(|guild| guild.may(person.id, Deed::BuyTabs).is_ok())
                .map(|guild| guild_price(guild.tabs.len())),
        });

        let next = slots(own, guild, shown.0)
            .zip(rights(own, guild, person.id, shown.0))
            .map(|(items, (can_put, can_take))| OpenTab {
                id: shown.0,
                items: items.to_vec(),
                can_put,
                can_take,
            });
        match (next, open) {
            (Some(next), Some(mut open)) => {
                open.set_if_neq(next);
            }
            (Some(next), None) => {
                commands.entity(entity).insert(next);
            }
            (None, Some(_)) => {
                commands.entity(entity).remove::<OpenTab>();
            }
            (None, None) => {}
        }
    }
}
