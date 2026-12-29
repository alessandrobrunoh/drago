//! The tabs of the vault. The first one of a person, "Principale", is the vault
//! of the [`Inventory`](super::inventory::Inventory) and is always sent with it.
//! All the others are [`Tab`]s: those of a person are in [`OwnTabs`], those of a
//! guild in the guild. A client receives the list, and the items of the one tab
//! that is on the screen.

mod desk;

pub(crate) use desk::Desk;
pub(super) use desk::{answer_requests, show_tabs};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{
    catalog::ItemId,
    inventory::{self, Item},
};
use crate::{
    config::{GUILD_TAB_PRICE, OWN_TAB_PRICE, TAB_COLOR_COUNT, TAB_NAME, VAULT_SLOTS},
    guilds::{Access, GuildId, RoleId},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct TabId(pub u64);

/// The number of the last tab: no two tabs ever have the same. The server crate
/// restores it.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LastTab(pub u64);

impl LastTab {
    /// A number that no tab has.
    pub fn take(&mut self) -> TabId {
        self.0 += 1;
        TabId(self.0)
    }
}

/// How a tab is shown in the list.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabLook {
    /// From 1 to [`TAB_NAME`] characters.
    pub name: String,
    /// The item whose icon is shown.
    pub icon: ItemId,
    /// From 0 to [`TAB_COLOR_COUNT`].
    pub color: u8,
}

impl TabLook {
    pub fn new(name: impl Into<String>, icon: ItemId, color: u8) -> Self {
        let name = name.into();
        Self { name, icon, color }
    }

    /// The look of the first tab, until its owner changes it.
    pub fn main() -> Self {
        Self::new("Principale", ItemId::LightWood, 0)
    }

    /// What the server accepts: it can come from a changed program.
    pub fn is_valid(&self) -> bool {
        // Bytes first: a huge text is not worth counting.
        self.name.len() <= TAB_NAME * 4
            && (1..=TAB_NAME).contains(&self.name.chars().count())
            && self.name.trim() == self.name
            && !self.name.chars().any(char::is_control)
            && self.color < TAB_COLOR_COUNT
    }
}

/// A tab that is not Principale.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tab {
    pub id: TabId,
    pub look: TabLook,
    /// Always [`VAULT_SLOTS`] long.
    pub items: Vec<Option<Item>>,
    /// Only for the tabs of a guild: what each role may do.
    pub access: Vec<(RoleId, Access)>,
}

impl Tab {
    pub fn new(id: TabId, look: TabLook) -> Self {
        Self {
            id,
            look,
            items: vec![None; VAULT_SLOTS],
            access: Vec::new(),
        }
    }

    /// Slots that hold something.
    pub fn used(&self) -> usize {
        self.items.iter().flatten().count()
    }

    pub fn weight(&self) -> f32 {
        inventory::weight_of(&self.items)
    }

    pub fn is_empty(&self) -> bool {
        self.items.iter().all(Option::is_none)
    }

    /// What a role may do here. The leader may do everything, and a role that
    /// nobody has written here may only look.
    pub fn access_of(&self, role: RoleId) -> Access {
        if role == RoleId::LEADER {
            return Access::ALL;
        }
        let written = self.access.iter().find(|(other, _)| *other == role);
        written.map_or(Access::SEE, |(_, access)| *access)
    }
}

/// Tabs bought by a person, in order, and the look of the first one. On the
/// player, server only.
#[derive(Component, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnTabs {
    /// `None` until the owner changes the look of Principale.
    pub main: Option<TabLook>,
    pub tabs: Vec<Tab>,
}

impl OwnTabs {
    pub fn main_look(&self) -> TabLook {
        self.main.clone().unwrap_or_else(TabLook::main)
    }

    pub fn get(&self, id: TabId) -> Option<&Tab> {
        self.tabs.iter().find(|tab| tab.id == id)
    }

    pub fn get_mut(&mut self, id: TabId) -> Option<&mut Tab> {
        self.tabs.iter_mut().find(|tab| tab.id == id)
    }

    /// Price of the next one: Principale counts.
    pub fn price(&self) -> u64 {
        OWN_TAB_PRICE * (self.tabs.len() as u64 + 1)
    }
}

/// Price of the next tab of a guild that has so many.
pub fn guild_price(tabs: usize) -> u64 {
    GUILD_TAB_PRICE * tabs as u64
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WhichTab {
    #[default]
    Main,
    Own(TabId),
    Guild(TabId),
}

/// A row of the list of the tabs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TabInfo {
    pub id: WhichTab,
    pub look: TabLook,
    pub used: u8,
    pub weight: f32,
    pub can_put: bool,
    pub can_take: bool,
}

/// The tabs that a person can see, and what the next ones cost. Sent only to its
/// owner.
#[derive(Component, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TabList {
    /// The first one is Principale.
    pub own: Vec<TabInfo>,
    pub guild: Vec<TabInfo>,
    pub own_price: u64,
    /// Only for who may buy a tab of the guild.
    pub guild_price: Option<u64>,
}

/// The tab on the screen, when it is not Principale. Sent only to its owner.
#[derive(Component, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenTab {
    pub id: WhichTab,
    pub items: Vec<Option<Item>>,
    pub can_put: bool,
    pub can_take: bool,
}

/// The tab that a person looked into last: it is on the screen while they are
/// at the vault. Server only; the client learns it from [`OpenTab`].
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LastShown(pub WhichTab);

/// Whose tab it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TabOwner {
    Character(u64),
    Guild(GuildId),
}

/// Tabs to save, taken by the server in the same `Changes` as the inventories.
/// The place of a tab in the list of its owner can have changed too.
#[derive(Resource, Debug, Default)]
pub struct TabChanges {
    pub tabs: bevy::platform::collections::HashSet<(TabOwner, TabId)>,
    /// Characters whose look of Principale changed.
    pub looks: bevy::platform::collections::HashSet<u64>,
}

/// What a person asks about the tabs themselves. On a server it can contain
/// anything, so every value is checked.
#[derive(Message, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VaultCommand {
    /// Nothing happens, and the new price is told, when `price` is not the
    /// current one.
    Buy {
        is_guild: bool,
        look: TabLook,
        price: u64,
    },
    Edit {
        tab: WhichTab,
        look: TabLook,
    },
    /// One place up or down among those of the same owner. Principale stays
    /// first.
    Reorder {
        tab: WhichTab,
        up: bool,
    },
}
