//! The tabs of the vault: what moves in and out of them, who may, what they
//! weigh and what they cost.

mod common;

use bevy::prelude::*;
use bevy_replicon::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::{Position, player::PlayerCommand},
    config::{STACK, TAB_WEIGHT},
    gold::{Gold, GoldReason, Ledger},
    guilds::{Access, Guild, GuildId, GuildMember, Guilds, LogEvent, RoleId},
    items::{
        catalog::{ItemId, Slot},
        inventory::{BesideMut, Inventory, Item, MoveRefusal, Place, store, weight_of},
        rarity::Rarity,
        tabs::{LastShown, OpenTab, OwnTabs, Tab, TabId, TabList, TabLook, VaultCommand, WhichTab},
        vault::AtVault,
    },
    net::Controller,
    world::grid::Map,
};

const GUILD: GuildId = GuildId(1);
const TAB: TabId = TabId(100);
const LEADER: u64 = 1;
const RECRUIT: u64 = 2;

fn stone(count: u8) -> Item {
    Item::stack(ItemId::Limestone, count)
}

fn sword(rarity: Rarity) -> Item {
    let mut sword = Item::new(ItemId::RunicSabre);
    sword.rarity = rarity;
    sword
}

/// What a person at the vault has in a game with a city.
fn visitor(game: &mut Game, id: u64) -> Entity {
    let city = game.resource::<Map>().city.expect("a city");
    let vault = city.nearest_vault(START).expect("a vault");
    let guest = game.guest(id, vault);
    game.set(guest, Inventory::empty());
    game.set(guest, AtVault);
    game.set(guest, Position(vault));
    game.steps(2);
    guest
}

/// A leader and a recruit at the vault, with the free tab of their guild open.
fn guild_at_the_vault() -> (Game, Entity, Entity) {
    let mut game = Game::with_city();
    let leader = visitor(&mut game, LEADER);
    let recruit = visitor(&mut game, RECRUIT);
    let person = |id| GuildMember::new(id, format!("Ospite {id}"), RoleId::LEADER, 0);
    let mut guild =
        Guild::new(GUILD, "Lupi", 0, ItemId::RunicSabre, person(LEADER), 0).expect("valid");
    guild.join(person(RECRUIT), "Ospite 1").expect("room");
    let mut tab = Tab::new(TAB, TabLook::new("Per tutti", ItemId::LightWood, 0));
    tab.access = guild.first_access();
    guild.tabs.push(tab);
    game.resource_mut::<Guilds>().insert(guild);
    for player in [leader, recruit] {
        order(
            &mut game,
            player,
            PlayerCommand::OpenTab(WhichTab::Guild(TAB)),
        );
    }
    (game, leader, recruit)
}

fn order(game: &mut Game, player: Entity, command: PlayerCommand) {
    game.command_from(player, command);
    game.steps(2);
}

fn ask(game: &mut Game, player: Entity, message: VaultCommand) {
    let client_id = game.get::<Controller>(player).0.expect("someone plays");
    game.app
        .world_mut()
        .write_message(FromClient { client_id, message });
    game.steps(2);
}

fn tab_items(game: &Game) -> Vec<Option<Item>> {
    let guild = game.resource::<Guilds>().get(GUILD).expect("the guild");
    guild.tab(TAB).expect("the tab").items.clone()
}

fn fill(game: &mut Game, slot: usize, item: Item) {
    let mut guilds = game.resource_mut::<Guilds>();
    let guild = guilds.get_mut(GUILD).expect("the guild");
    guild.tab_mut(TAB).expect("the tab").items[slot] = Some(item);
}

fn give(game: &mut Game, player: Entity, slot: usize, item: Item) {
    assert!(game.inventory(player).put(Place::Bag(slot), item));
}

fn bag(game: &mut Game, player: Entity, slot: usize) -> Option<Item> {
    game.inventory(player).carried(Place::Bag(slot))
}

fn log(game: &mut Game) -> Vec<LogEvent> {
    let (lines, _) = game.resource_mut::<Guilds>().log_page(GUILD, None);
    lines.into_iter().rev().map(|line| line.what).collect()
}

/// Pieces of each item with its rarity, wherever they are.
fn pieces(inventory: &Inventory, tab: &[Option<Item>]) -> Vec<(ItemId, Rarity)> {
    let owned = inventory.items().map(|(_, item)| item);
    let mut pieces: Vec<_> = owned
        .chain(tab.iter().flatten().copied())
        .flat_map(|item| std::iter::repeat_n((item.id, item.rarity), item.count.into()))
        .collect();
    pieces.sort_unstable_by_key(|(id, rarity)| (*id as u16, *rarity as u8));
    pieces
}

#[test]
fn no_move_between_a_person_and_a_tab_makes_or_loses_anything() {
    let wooden = Item::new(ItemId::WoodenSword);
    let contents = [
        None,
        Some(stone(10)),
        Some(stone(STACK)),
        Some(Item::stack(ItemId::LightWood, 5)),
        Some(sword(Rarity::Normal)),
        Some(sword(Rarity::Excellent)),
    ];
    let hand = Place::Equipped(Slot::Weapon);
    let places = [
        Place::Bag(0),
        hand,
        Place::Vault(0),
        Place::Tab(0),
        Place::Tab(1),
    ];
    // Empty, one pile short of the limit, and over it.
    for ballast in [0, 9, 11] {
        for (first, second) in contents
            .iter()
            .flat_map(|first| contents.iter().map(move |second| (*first, *second)))
        {
            for (from, to) in places
                .iter()
                .flat_map(|from| places.iter().map(move |to| (*from, *to)))
            {
                for (can_put, can_take) in
                    [(false, false), (true, false), (false, true), (true, true)]
                {
                    let mut inventory = Inventory::empty();
                    let mut tab = vec![None; 48];
                    for slot in tab.iter_mut().skip(2).take(ballast) {
                        *slot = Some(stone(STACK));
                    }
                    let mut set = |place, item: Option<Item>| {
                        let Some(item) = item else {
                            return;
                        };
                        match place {
                            Place::Tab(index) => tab[index] = Some(item),
                            // What does not suit the hand stays out.
                            _ => _ = inventory.put(place, item),
                        }
                    };
                    set(from, first);
                    set(to, second);
                    // The bound sword of who has none, in hand.
                    if inventory.carried(hand).is_none() {
                        assert!(inventory.put(hand, wooden));
                    }
                    let before = pieces(&inventory, &tab);
                    let (old_inventory, old_tab) = (inventory.clone(), tab.clone());
                    let done = inventory.try_swap(
                        from,
                        to,
                        BesideMut::Tab {
                            items: &mut tab,
                            can_put,
                            can_take,
                        },
                    );
                    if done.is_err() {
                        assert_eq!((&inventory, &tab), (&old_inventory, &old_tab));
                        continue;
                    }
                    let mut after = pieces(&inventory, &tab);
                    // A bound item that is replaced disappears, and only that.
                    if to == hand && old_inventory.carried(hand) == Some(wooden) {
                        after.push((ItemId::WoodenSword, Rarity::Normal));
                        after.sort_unstable_by_key(|(id, r)| (*id as u16, *r as u8));
                    }
                    assert_eq!(before, after, "{first:?} {from:?} -> {second:?} {to:?}");
                    let count = |slots: &[Option<Item>]| pieces(&Inventory::empty(), slots);
                    let (old, new) = (count(&old_tab), count(&tab));
                    let lost = old.iter().any(|piece| {
                        let of = |all: &[(ItemId, Rarity)]| {
                            all.iter().filter(|other| *other == piece).count()
                        };
                        of(&new) < of(&old)
                    });
                    assert!(can_take || !lost, "taken without the right");
                    assert!(can_put || new.len() <= old.len(), "put without the right");
                    if weight_of(&tab) > TAB_WEIGHT {
                        assert!(weight_of(&tab) <= weight_of(&old_tab));
                    }
                }
            }
        }
    }
}

#[test]
fn a_tab_takes_only_what_it_can_weigh() {
    let mut tab = vec![None; 48];
    for slot in tab.iter_mut().take(10) {
        *slot = Some(stone(STACK));
    }
    // 990 kg: ten pieces of the pile fit, and the others stay.
    let mut source = Some(stone(STACK));
    assert_eq!(store(&mut source, &mut tab, false), 10);
    assert_eq!(source, Some(stone(89)));
    assert_eq!(weight_of(&tab), TAB_WEIGHT);
    assert_eq!(store(&mut source, &mut tab, false), 0);

    tab[10] = None;
    let mut inventory = Inventory::empty();
    assert!(inventory.put(Place::Bag(0), stone(STACK)));
    let done = inventory.try_swap(
        Place::Bag(0),
        Place::Tab(10),
        BesideMut::Tab {
            items: &mut tab,
            can_put: true,
            can_take: true,
        },
    );
    assert!(done.expect("a part fits").is_cut);
    assert_eq!(tab[10], Some(stone(10)));
    assert_eq!(inventory.carried(Place::Bag(0)), Some(stone(89)));
}

#[test]
fn who_is_over_the_limit_can_only_take_away() {
    let mut inventory = Inventory::empty();
    for slot in 0..11 {
        assert!(inventory.put(Place::Vault(slot), stone(STACK)));
    }
    assert!(inventory.put(Place::Bag(0), Item::new(ItemId::RunicLongbow)));
    assert!(inventory.put(Place::Bag(1), stone(1)));
    for from in [0, 1] {
        let done = inventory.try_swap(Place::Bag(from), Place::Vault(20), None);
        assert_eq!(done, Err(MoveRefusal::TooHeavy));
    }
    assert!(!inventory.deposit_materials());
    assert_eq!(inventory.vault_weight(), 1089.0);
    assert!(inventory.swap(Place::Vault(0), Place::Bag(5), None));
    // Inside the same tab things still move.
    assert!(inventory.swap(Place::Vault(1), Place::Vault(30), None));
    assert_eq!(inventory.vault_weight(), 990.0);
}

#[test]
fn a_recruit_puts_and_does_not_take_nor_swap() {
    let (mut game, _, recruit) = guild_at_the_vault();
    fill(&mut game, 0, sword(Rarity::Excellent));
    give(&mut game, recruit, 0, Item::new(ItemId::RunicLongbow));
    give(&mut game, recruit, 1, stone(30));

    let swap = PlayerCommand::MoveItem {
        from: Place::Bag(0),
        to: Place::Tab(0),
    };
    order(&mut game, recruit, swap);
    let take = PlayerCommand::MoveItem {
        from: Place::Tab(0),
        to: Place::Bag(5),
    };
    order(&mut game, recruit, take);
    assert_eq!(tab_items(&game)[0], Some(sword(Rarity::Excellent)));
    assert_eq!(
        bag(&mut game, recruit, 0),
        Some(Item::new(ItemId::RunicLongbow))
    );
    assert_eq!(bag(&mut game, recruit, 5), None);

    let put = PlayerCommand::MoveToTab {
        from: Place::Bag(1),
        to: WhichTab::Guild(TAB),
    };
    order(&mut game, recruit, put);
    assert_eq!(tab_items(&game)[1], Some(stone(30)));
    let home = PlayerCommand::MoveToTab {
        from: Place::Tab(0),
        to: WhichTab::Main,
    };
    order(&mut game, recruit, home);
    assert_eq!(tab_items(&game)[0], Some(sword(Rarity::Excellent)));
    let expected = LogEvent::Put {
        tab: "Per tutti".to_owned(),
        item: ItemId::Limestone,
        count: 30,
    };
    assert_eq!(log(&mut game), [expected]);
}

#[test]
fn of_two_who_take_the_same_item_only_the_first_gets_it() {
    let (mut game, leader, recruit) = guild_at_the_vault();
    game.resource_mut::<Guilds>()
        .change(GUILD, |guild| {
            guild.set_access(LEADER, TAB, RoleId::RECRUIT, Access::ALL)
        })
        .expect("the leader may");
    fill(&mut game, 0, sword(Rarity::Excellent));
    game.steps(2);
    let take = PlayerCommand::MoveItem {
        from: Place::Tab(0),
        to: Place::Bag(0),
    };
    game.command_from(leader, take);
    game.command_from(recruit, take);
    game.steps(2);
    let owners = [leader, recruit]
        .into_iter()
        .filter(|&who| bag(&mut game, who, 0).is_some())
        .count();
    assert_eq!(owners, 1);
    assert_eq!(tab_items(&game)[0], None);
    assert_eq!(game.get::<OpenTab>(recruit).items[0], None);
}

#[test]
fn a_tab_closes_as_soon_as_the_access_goes() {
    let (mut game, _, recruit) = guild_at_the_vault();
    fill(&mut game, 0, sword(Rarity::Excellent));
    game.steps(2);
    assert_eq!(game.get::<OpenTab>(recruit).id, WhichTab::Guild(TAB));
    assert_eq!(game.get::<TabList>(recruit).guild.len(), 1);

    game.resource_mut::<Guilds>()
        .change(GUILD, |guild| guild.expel(LEADER, RECRUIT))
        .expect("the leader may");
    // The sword was being dragged.
    let take = PlayerCommand::MoveItem {
        from: Place::Tab(0),
        to: Place::Bag(0),
    };
    order(&mut game, recruit, take);
    assert!(!game.has::<OpenTab>(recruit));
    assert!(game.get::<TabList>(recruit).guild.is_empty());
    assert_eq!(game.get::<LastShown>(recruit).0, WhichTab::Main);
    assert_eq!(bag(&mut game, recruit, 0), None);
    assert_eq!(tab_items(&game)[0], Some(sword(Rarity::Excellent)));
}

#[test]
fn each_tab_costs_more_and_an_old_price_buys_nothing() {
    let (mut game, leader, recruit) = guild_at_the_vault();
    game.set(leader, Gold(20_000));
    let look = TabLook::new("Pozioni", ItemId::FameElixir, 3);
    let buy = |is_guild, price| VaultCommand::Buy {
        is_guild,
        look: look.clone(),
        price,
    };
    ask(&mut game, leader, buy(false, 2000));
    ask(&mut game, leader, buy(false, 2000));
    assert_eq!(game.get::<OwnTabs>(leader).tabs.len(), 1);
    assert_eq!(game.get::<Gold>(leader), Gold(18_000));
    ask(&mut game, leader, buy(false, 4000));
    ask(&mut game, leader, buy(true, 4000));
    assert_eq!(game.get::<TabList>(leader).guild.len(), 1);
    game.resource_mut::<Guilds>()
        .get_mut(GUILD)
        .unwrap()
        .treasury = 4000;
    ask(&mut game, leader, buy(true, 4000));
    ask(&mut game, leader, buy(true, 4000));
    assert_eq!(game.get::<Gold>(leader), Gold(14_000));
    assert_eq!(game.resource::<Guilds>().get(GUILD).unwrap().treasury, 0);
    let list = game.get::<TabList>(leader);
    assert_eq!((list.own.len(), list.own_price), (3, 6000));
    assert_eq!((list.guild.len(), list.guild_price), (2, Some(8000)));
    assert_eq!(
        game.resource::<Ledger>().total(GoldReason::VaultTabs),
        10_000
    );
    // A recruit neither buys for the guild nor is told the price.
    game.set(recruit, Gold(20_000));
    ask(&mut game, recruit, buy(true, 8000));
    assert_eq!(game.get::<Gold>(recruit), Gold(20_000));
    assert_eq!(game.get::<TabList>(recruit).guild_price, None);
    // Nor anybody with a name that cannot be read.
    let bad = VaultCommand::Buy {
        is_guild: false,
        look: TabLook::new("x".repeat(17), ItemId::RunicSabre, 0),
        price: 2000,
    };
    ask(&mut game, recruit, bad);
    assert!(game.get::<OwnTabs>(recruit).tabs.is_empty());
}

#[test]
fn materials_go_to_the_tab_on_the_screen_and_the_others_stay_closed() {
    let (mut game, leader, _) = guild_at_the_vault();
    give(&mut game, leader, 0, stone(40));
    order(&mut game, leader, PlayerCommand::DepositMaterials);
    assert_eq!(tab_items(&game)[0], Some(stone(40)));
    assert_eq!(bag(&mut game, leader, 0), None);
    // Another tab of the same person, by dragging onto the selector.
    game.set(leader, Gold(2000));
    let buy = VaultCommand::Buy {
        is_guild: false,
        look: TabLook::new("Mie", ItemId::RunicSabre, 1),
        price: 2000,
    };
    ask(&mut game, leader, buy);
    let own = WhichTab::Own(game.get::<OwnTabs>(leader).tabs[0].id);
    let drag = PlayerCommand::MoveToTab {
        from: Place::Tab(0),
        to: own,
    };
    order(&mut game, leader, drag);
    assert_eq!(tab_items(&game)[0], None);
    assert_eq!(
        game.get::<OwnTabs>(leader).tabs[0].items[0],
        Some(stone(40))
    );
}

fn split(place: Place, item: ItemId, amount: u8, across: bool) -> PlayerCommand {
    PlayerCommand::SplitStack {
        place,
        item,
        amount,
        across,
    }
}

#[test]
fn part_of_a_pile_moves_with_the_rights_and_the_log_of_the_guild() {
    let (mut game, leader, recruit) = guild_at_the_vault();
    let wood = |count| Item::stack(ItemId::Limestone, count);
    give(&mut game, recruit, 0, wood(30));

    // A recruit puts some, and can neither divide nor take what is in the tab.
    let put = split(Place::Bag(0), ItemId::Limestone, 12, true);
    order(&mut game, recruit, put);
    assert_eq!(bag(&mut game, recruit, 0), Some(wood(18)));
    assert_eq!(tab_items(&game)[0], Some(wood(12)));
    for across in [false, true] {
        let take = split(Place::Tab(0), ItemId::Limestone, 5, across);
        order(&mut game, recruit, take);
    }
    assert_eq!(tab_items(&game)[0], Some(wood(12)));

    // What the network says is not trusted.
    for wrong in [
        split(Place::Bag(0), ItemId::Limestone, 0, true),
        split(Place::Bag(0), ItemId::Limestone, 19, true),
        split(Place::Bag(0), ItemId::Iron, 3, true),
        split(Place::Bag(63), ItemId::Limestone, 3, true),
        split(Place::Bag(200), ItemId::Limestone, 3, false),
        split(Place::Tab(200), ItemId::Limestone, 3, false),
    ] {
        order(&mut game, recruit, wrong);
    }
    assert_eq!(bag(&mut game, recruit, 0), Some(wood(18)));
    assert_eq!(tab_items(&game)[0], Some(wood(12)));

    // The leader divides inside the tab, and takes a part.
    order(
        &mut game,
        leader,
        split(Place::Tab(0), ItemId::Limestone, 2, false),
    );
    assert_eq!(tab_items(&game)[..2], [Some(wood(10)), Some(wood(2))]);
    order(
        &mut game,
        leader,
        split(Place::Tab(0), ItemId::Limestone, 4, true),
    );
    assert_eq!(tab_items(&game)[0], Some(wood(6)));
    assert_eq!(bag(&mut game, leader, 0), Some(wood(4)));
    let tab = "Per tutti".to_owned();
    let item = ItemId::Limestone;
    let expected = [
        LogEvent::Put {
            tab: tab.clone(),
            item,
            count: 12,
        },
        LogEvent::Took {
            tab,
            item,
            count: 4,
        },
    ];
    assert_eq!(log(&mut game), expected);

    // Away from the vault only the bag is divided.
    game.app.world_mut().entity_mut(leader).remove::<AtVault>();
    order(
        &mut game,
        leader,
        split(Place::Bag(0), ItemId::Limestone, 1, true),
    );
    order(
        &mut game,
        leader,
        split(Place::Bag(0), ItemId::Limestone, 1, false),
    );
    assert_eq!(bag(&mut game, leader, 0), Some(wood(3)));
    assert_eq!(bag(&mut game, leader, 1), Some(wood(1)));
    assert_eq!(tab_items(&game)[0], Some(wood(6)));
}
