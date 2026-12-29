//! The vault with many tabs, the dialog that buys one and who carries too much,
//! with made-up things.

use bevy::prelude::*;
use drago_client::{
    actors::{Mover, Player, Position},
    battle::{Queued, Team},
    gold::Gold,
    guilds::{GuildId, GuildTag},
    items::{
        catalog::{ItemId, Slot},
        inventory::{Inventory, Item, Place},
        tabs::{OpenTab, TabId, TabInfo, TabList, TabLook, WhichTab},
        vault::AtVault,
    },
    mounts::Riding,
    net::Online,
    ui::{
        guild::GuildWindow,
        inventory::{InventoryWindow, TabDialog, VaultWindow},
    },
    world::grid::Map,
};

const SHOWN: WhichTab = WhichTab::Guild(TabId(3));

fn me(world: &mut World) -> Entity {
    world
        .query::<(Entity, &Player)>()
        .iter(world)
        .find(|(_, player)| player.id == 0)
        .expect("the player exists")
        .0
}

fn info(
    id: WhichTab,
    name: &str,
    icon: ItemId,
    color: u8,
    used: u8,
    weight: f32,
) -> TabInfo {
    TabInfo {
        id,
        look: TabLook::new(name, icon, color),
        used,
        weight,
        can_put: true,
        can_take: true,
    }
}

fn list() -> TabList {
    let own = |number| WhichTab::Own(TabId(number));
    let guild = |number| WhichTab::Guild(TabId(number));
    TabList {
        own: vec![
            info(WhichTab::Main, "Principale", ItemId::Horse, 3, 17, 214.0),
            info(own(1), "Materiali", ItemId::Iron, 5, 40, 872.5),
        ],
        guild: vec![
            info(SHOWN, "Per tutti", ItemId::LightWood, 4, 8, 310.0),
            TabInfo {
                can_take: false,
                ..info(guild(4), "Armi", ItemId::RunicSabre, 1, 5, 35.0)
            },
            info(guild(5), "Pietre rare", ItemId::Granite, 7, 48, 996.0),
        ],
        own_price: 4000,
        guild_price: Some(12000),
    }
}

/// What is carried: 142 kg, over the 100 of who walks.
fn inventory() -> Inventory {
    let mut inventory = Inventory::empty();
    for (slot, id) in [
        (Slot::Weapon, ItemId::RunicSabre),
        (Slot::Helmet, ItemId::PlateHelmet),
        (Slot::Armor, ItemId::LeatherJacket),
        (Slot::Mount, ItemId::Horse),
        (Slot::Tool, ItemId::Pickaxe),
    ] {
        inventory.put(Place::Equipped(slot), Item::new(id));
    }
    for (index, item) in [
        Item::new(ItemId::RunicRecurve),
        Item::stack(ItemId::Granite, 66),
        Item::stack(ItemId::Granite, 20),
        Item::stack(ItemId::EmberWood, 60),
    ]
    .into_iter()
    .enumerate()
    {
        inventory.put(Place::Bag(index), item);
    }
    inventory
}

fn chest() -> OpenTab {
    let mut items = vec![None; 48];
    for (slot, item) in [
        Item::stack(ItemId::LightWood, 99),
        Item::stack(ItemId::LightWood, 99),
        Item::stack(ItemId::Granite, 40),
        Item::stack(ItemId::DragonScale, 3),
        Item::stack(ItemId::FameElixir, 5),
        Item::new(ItemId::RunicRecurve2),
        Item::new(ItemId::PlateArmor),
    ]
    .into_iter()
    .enumerate()
    {
        items[slot] = Some(item);
    }
    OpenTab {
        id: SHOWN,
        items,
        can_put: true,
        can_take: true,
    }
}

/// At a vault of the city, with the list of the tabs open.
pub fn tabs(world: &mut World) {
    world.insert_resource(Online);
    world.resource_mut::<GuildWindow>().is_open = false;
    let city = world.resource::<Map>().city.expect("there is a city");
    let place = city.vaults().next().expect("there is a vault") + Vec2::new(-1.4, 0.4);
    let player = me(world);
    world
        .entity_mut(player)
        .remove::<(Team, Queued, Riding)>()
        .insert((
            Position(place),
            Mover::default(),
            Gold(6250),
            inventory(),
            list(),
            chest(),
            AtVault,
            GuildTag {
                id: GuildId(1),
                name: "Lupi di Brina".to_owned(),
                color: 6,
                emblem: ItemId::RunicLongbow,
            },
        ));
    world.resource_mut::<VaultWindow>().is_list_open = true;
}

/// Buying one more tab of one's own.
pub fn new_tab(world: &mut World) {
    let mut vault = world.resource_mut::<VaultWindow>();
    vault.is_list_open = false;
    let mut dialog = TabDialog::buy(false, 4000);
    dialog.name = "Pozioni".to_owned();
    dialog.color = 7;
    dialog.icon = ItemId::FameElixir;
    vault.dialog = Some(dialog);
}

/// Away from the vault: the bag, the card of a pile and the effect of the
/// weight.
pub fn overweight(world: &mut World) {
    world.resource_mut::<VaultWindow>().dialog = None;
    let player = me(world);
    world.entity_mut(player).remove::<(AtVault, OpenTab)>();
    let mut window = world.resource_mut::<InventoryWindow>();
    window.is_open = true;
    window.selected = Some(Place::Bag(3));
}
