//! Login, and characters that survive the end of the server.

use std::net::{Ipv4Addr, SocketAddr};

use bevy::prelude::*;
use drago_client::{
    actors::{Position, player::PlayerCommand},
    battle::Team,
    combat::{
        damage::{Dead, Health},
        fight::InCombat,
        spells::{SpellId, StatusId},
        status::Statuses,
    },
    config::START_GOLD,
    fame::Fame,
    gold::Gold,
    items::{
        catalog::{ItemId, Slot},
        chest::Chest,
        inventory::{Inventory, Item, Place, Signature, SpellKey},
        pile::{self, GoldPile},
        sack::{AtSack, Fallen, Sack, SackContent, Taking},
    },
    net::Controller,
    online::{ConnectionProblem, Entrance, ServerAddress, log_in},
    siege::{Banner, Phase, Side, Territory},
    state::AppState,
    world::{grid::Map, island::ISLAND, territory::CORE_HEALTH},
};
use drago_server::records::{Records, RecordsPlugin};

use crate::{
    network::{Network, START, find, only},
    postgres::Database,
    state, take_bow,
    territory::{
        ATTACKERS, DEFENDERS, all_follow, break_core, conquer, give, lead, leader, plot, raise_all,
        raise_banner, territory,
    },
};

const PASSWORD: &str = "una password lunga & strana";

fn serve(database: &Database) -> Network {
    let anywhere = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
    let records = Records::open(&database.url(), anywhere).expect("the database answers");
    Network::with(|server| {
        server.insert_resource(records).add_plugins(RecordsPlugin);
    })
}

/// The same with the city around the start.
pub fn serve_in_city(database: &Database) -> Network {
    let anywhere = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
    let records = Records::open(&database.url(), anywhere).expect("the database answers");
    Network::in_city_with(|server| {
        server.insert_resource(records).add_plugins(RecordsPlugin);
    })
}

/// Closes the server like `Ctrl+C` does.
pub fn close(mut net: Network) {
    net.server.world_mut().write_message(AppExit::Success);
    net.server.update();
}

fn ask(net: &mut Network, entrance: Entrance, name: &str, password: &str) -> usize {
    let http = net.server.world().resource::<Records>().http();
    let mut person = net.newcomer();
    let world = person.0.world_mut();
    let server = ServerAddress(format!("http://{http}"));
    log_in(
        &mut world.commands(),
        &server,
        entrance,
        name.to_owned(),
        password.to_owned(),
    );
    world.flush();
    net.people.push(person);
    net.people.len() - 1
}

pub fn enter(net: &mut Network, entrance: Entrance, name: &str) -> usize {
    let person = ask(net, entrance, name, PASSWORD);
    net.until("the login ends in the world", |net| {
        net.people[person].me().is_some()
    });
    person
}

fn problem(net: &Network, person: usize) -> Option<String> {
    let world = net.people[person].0.world();
    world.resource::<ConnectionProblem>().0.clone()
}

/// What the person sees of their own character.
fn own(net: &mut Network, person: usize) -> (Vec2, f32, Inventory) {
    let me = net.people[person].me().expect("in the world");
    let person = &net.people[person];
    (
        person.get::<Position>(me).unwrap().0,
        person.get::<Health>(me).unwrap().current,
        person.get::<Inventory>(me).unwrap().clone(),
    )
}

/// Sets the health on the server. In combat it does not come back by itself.
fn wound(net: &mut Network, id: u64, health: f32) {
    let player = find(&mut net.server, id).unwrap();
    let mut player = net.server.world_mut().entity_mut(player);
    player.insert(InCombat::default());
    player.get_mut::<Health>().unwrap().current = health;
}

/// Dead for good, as if another player had done it: a monster only knocks out.
fn kill(net: &mut Network, id: u64) {
    wound(net, id, 0.0);
    let player = find(&mut net.server, id).unwrap();
    net.server.world_mut().entity_mut(player).insert(Dead);
}

/// Puts a sack on the ground of the server.
fn leave_sack(net: &mut Network, position: Vec2, items: Vec<Item>) {
    let fallen = Fallen {
        name: "Luca".to_owned(),
        position,
        gold: 0,
        items,
    };
    net.server.world_mut().spawn(fallen.into_sack(100.0));
}

/// The person walks to the only sack in sight and looks inside.
fn open_sack(net: &mut Network, person: usize) {
    net.until("the sack is on the screen", |net| {
        net.people[person].only::<Sack>().is_some()
    });
    let sack = net.people[person].only::<Sack>().unwrap();
    net.people[person].order(PlayerCommand::OpenSack(sack));
    net.until("the sack is open", |net| {
        let me = net.people[person].me().unwrap();
        net.people[person].get::<AtSack>(me).is_some()
    });
}

#[test]
fn everything_is_found_again_after_a_restart() {
    let database = Database::new();
    let mut net = serve(&database);
    let anna = enter(&mut net, Entrance::Register, "Anna");
    let id = net.people[anna].own_id();

    // Another weapon, another spell, a wound, an item found on the ground.
    let spot = START + Vec2::new(7.0, 3.0);
    leave_sack(&mut net, spot, vec![Item::new(ItemId::PlateHelmet)]);
    net.people[anna].order(take_bow());
    for (slot, spell) in [
        (Slot::Helmet, SpellId::Purify),
        (Slot::Weapon, SpellId::RunicRunningShot),
        (Slot::Weapon, SpellId::RunicExplosiveArrows),
    ] {
        net.people[anna].order(PlayerCommand::ChooseSpell {
            place: Place::Equipped(slot),
            spell,
        });
    }
    net.until("weapon and spells have changed", |net| {
        let (_, _, inventory) = own(net, anna);
        inventory.weapon() == Some(ItemId::RunicRecurve)
            && inventory.spell(SpellKey::R, false) == Some(SpellId::Purify)
            && inventory.spell(SpellKey::Q, false) == Some(SpellId::RunicRunningShot)
            && inventory.spell(SpellKey::W, false) == Some(SpellId::RunicExplosiveArrows)
    });
    wound(&mut net, id, 500.0);
    open_sack(&mut net, anna);
    net.people[anna].order(PlayerCommand::Take(Taking::All));
    net.until("the item is in the bag", |net| {
        let (_, _, inventory) = own(net, anna);
        inventory
            .get(Place::Bag(2), &Chest::default())
            .is_some_and(|item| item.id == ItemId::PlateHelmet)
    });
    // A pile of a material, and something that Anna crafted.
    let mut hood = Item::new(ItemId::ClothHood);
    hood.created_by = Signature::new("Anna");
    let player = find(&mut net.server, id).unwrap();
    let mut bag = net.server.world_mut().get_mut::<Inventory>(player).unwrap();
    assert!(bag.add(Item::stack(ItemId::LightWood, 7)) && bag.add(hood));
    net.until("both are on the screen", |net| {
        own(net, anna).2.count(ItemId::ClothHood) == 1
    });
    net.seconds(0.3);
    let before = own(&mut net, anna);
    assert!(before.0.distance(START) > 4.0);
    assert_eq!(before.1, 500.0);
    assert_eq!(before.2.weapon(), Some(ItemId::RunicRecurve));
    close(net);

    let mut net = serve(&database);
    let anna = enter(&mut net, Entrance::Login, "anna");
    let after = own(&mut net, anna);
    let spell = |key| after.2.spell(key, false);
    assert_eq!(spell(SpellKey::Q), Some(SpellId::RunicRunningShot));
    assert_eq!(spell(SpellKey::W), Some(SpellId::RunicExplosiveArrows));
    assert_eq!(after.2.count(ItemId::LightWood), 7);
    let is_signed = |item: Item| item.created_by == Signature::new("Anna");
    assert_eq!(after.2.items().filter(|(_, it)| is_signed(*it)).count(), 1);
    assert_eq!(after, before);
}

#[test]
fn fame_is_private_and_its_elixir_goes_on_after_a_restart() {
    let database = Database::new();
    let mut net = serve(&database);
    let anna = enter(&mut net, Entrance::Register, "Anna");
    let bruno = enter(&mut net, Entrance::Register, "Bruno");
    let id = net.people[anna].own_id();
    let player = find(&mut net.server, id).unwrap();
    let mut player = net.server.world_mut().entity_mut(player);
    assert_eq!(*player.get::<Fame>().unwrap(), Fame(0));
    player.get_mut::<Fame>().unwrap().add(1234);
    let mut bag = player.get_mut::<Inventory>().unwrap();
    assert!(bag.add(Item::new(ItemId::FameElixir)));

    /// What a person sees of a character: its fame and the time of the elixir.
    fn seen(net: &mut Network, person: usize, id: u64) -> (Option<Fame>, Option<f32>) {
        let Some(who) = find(&mut net.people[person].0, id) else {
            return (None, None);
        };
        let person = &net.people[person];
        let statuses = person.get::<Statuses>(who);
        let left = statuses.and_then(|statuses| statuses.lasting().next());
        (person.get::<Fame>(who).copied(), left.map(|(_, left)| left))
    }
    net.until("the elixir is in the bag", |net| {
        own(net, anna).2.count(ItemId::FameElixir) == 1
    });
    let elixir = |item: &(Place, Item)| item.1.id == ItemId::FameElixir;
    let (place, _) = own(&mut net, anna).2.items().find(elixir).unwrap();
    net.people[anna].order(PlayerCommand::Consume {
        place,
        item: ItemId::FameElixir,
    });
    net.until("Anna sees her fame and what she drank", |net| {
        matches!(seen(net, anna, id), (Some(Fame(1234)), Some(_)))
    });
    net.until("Bruno sees Anna", |net| {
        find(&mut net.people[bruno].0, id).is_some()
    });
    net.seconds(1.0);
    assert_eq!(seen(&mut net, bruno, id).0, None, "it is not for him");
    let own_fame = |net: &mut Network, person: usize| {
        let id = net.people[person].own_id();
        seen(net, person, id).0
    };
    assert_eq!(own_fame(&mut net, bruno), Some(Fame(0)));
    let before = net.on_server::<Statuses>(id).unwrap();
    let (_, before) = before.lasting().next().unwrap();
    close(net);

    let mut net = serve(&database);
    let anna = enter(&mut net, Entrance::Login, "Anna");
    assert_eq!(own_fame(&mut net, anna), Some(Fame(1234)));
    assert_eq!(own(&mut net, anna).2.count(ItemId::FameElixir), 0);
    let after = net.on_server::<Statuses>(id).unwrap();
    let (status, after) = after.lasting().next().expect("it goes on");
    assert_eq!(status, StatusId::Renowned);
    assert!(before - after < 20.0 && after <= before && after < 3600.0);
}

#[test]
fn a_sack_is_still_there_after_a_restart() {
    let database = Database::new();
    let mut net = serve(&database);
    let anna = enter(&mut net, Entrance::Register, "Anna");
    let spot = START + Vec2::new(4.0, 0.0);
    let items = vec![
        Item::new(ItemId::PlateHelmet),
        Item::stack(ItemId::LightWood, 12),
    ];
    leave_sack(&mut net, spot, items);
    open_sack(&mut net, anna);
    // Half of it is taken before the end.
    net.people[anna].order(PlayerCommand::Take(Taking::Item(1)));
    net.until("the wood is in the bag", |net| {
        own(net, anna).2.count(ItemId::LightWood) == 12
    });
    close(net);

    let mut net = serve(&database);
    let sack = only::<Sack>(&mut net.server).expect("only one sack");
    let content = net.server.world().get::<SackContent>(sack).unwrap();
    let inside: Vec<ItemId> = content.items().map(|item| item.id).collect();
    assert_eq!(inside, vec![ItemId::PlateHelmet]);
    assert!(content.left() < 100.0 && content.left() > 60.0);

    let anna = enter(&mut net, Entrance::Login, "Anna");
    assert_eq!(own(&mut net, anna).2.count(ItemId::LightWood), 12);
    open_sack(&mut net, anna);
    net.people[anna].order(PlayerCommand::Take(Taking::All));
    net.until("the sack is gone", |net| {
        only::<Sack>(&mut net.server).is_none()
    });
    close(net);

    // Empty, it does not come back.
    let mut net = serve(&database);
    assert!(only::<Sack>(&mut net.server).is_none());
    let anna = enter(&mut net, Entrance::Login, "Anna");
    assert_eq!(own(&mut net, anna).2.count(ItemId::PlateHelmet), 1);
}

/// The Gold of the only pile of the server.
fn lying(net: &mut Network) -> Option<u64> {
    let pile = only::<GoldPile>(&mut net.server)?;
    Some(net.server.world().get::<GoldPile>(pile)?.amount)
}

#[test]
fn a_pile_is_found_again_and_picked_up_once() {
    let database = Database::new();
    let mut net = serve(&database);
    enter(&mut net, Entrance::Register, "Anna");
    let spot = START + Vec2::new(6.0, 0.0);
    net.server.world_mut().spawn(pile::bundle(40, spot, 100.0));
    net.seconds(0.3);
    close(net);

    let mut net = serve(&database);
    assert_eq!(lying(&mut net), Some(40));
    let anna = enter(&mut net, Entrance::Login, "Anna");
    let id = net.people[anna].own_id();
    net.place(id, spot);
    net.until("the Gold is picked up", |net| {
        net.on_server::<Gold>(id) == Some(Gold(START_GOLD + 40))
    });
    net.seconds(0.3);
    close(net);

    let mut net = serve(&database);
    assert_eq!(lying(&mut net), None);
    let anna = enter(&mut net, Entrance::Login, "Anna");
    let id = net.people[anna].own_id();
    assert_eq!(net.on_server::<Gold>(id), Some(Gold(START_GOLD + 40)));
}

#[test]
fn an_old_sack_with_gold_becomes_a_sack_and_a_pile() {
    let database = Database::new();
    let mut net = serve(&database);
    let spot = START + Vec2::new(6.0, 0.0);
    leave_sack(&mut net, spot, vec![Item::new(ItemId::PlateHelmet)]);
    net.seconds(0.3);
    close(net);
    // As a sack was saved when the Gold was inside it.
    database.execute("UPDATE sacks SET gold = 40");

    // Twice: the second time the two are already apart.
    for _ in 0..2 {
        let mut net = serve(&database);
        assert_eq!(lying(&mut net), Some(40));
        let sack = only::<Sack>(&mut net.server).expect("one sack");
        let content = net.server.world().get::<SackContent>(sack).unwrap();
        assert_eq!(content.items().count(), 1);
        net.seconds(0.3);
        close(net);
    }
}

#[test]
fn who_was_here_before_the_horses_gets_one() {
    let database = Database::new();
    let mut net = serve(&database);
    enter(&mut net, Entrance::Register, "Anna");
    close(net);
    // As the tables were when nobody could ride.
    database.execute("DELETE FROM items WHERE worn = 'mount'");
    database.execute("DELETE FROM item_log WHERE kind = 'horse'");
    database.execute(
        "ALTER TABLE items DROP COLUMN spells, DROP COLUMN quantity, DROP COLUMN created_by,
         DROP COLUMN vault, DROP COLUMN vault_city, DROP COLUMN sack, DROP COLUMN market_order,
         DROP COLUMN collector, DROP COLUMN collect_market, DROP COLUMN rune,
         DROP COLUMN rarity, DROP COLUMN durability, DROP COLUMN rune_broken,
         DROP COLUMN tab, DROP COLUMN tab_slot,
         ALTER COLUMN owner SET NOT NULL,
         ADD CONSTRAINT items_check CHECK (num_nonnulls(bag, worn) = 1),
         ADD COLUMN choice smallint NOT NULL DEFAULT 0",
    );
    database.execute("ALTER TABLE items ALTER COLUMN choice DROP DEFAULT");
    database.execute(
        "ALTER TABLE characters DROP COLUMN gold, DROP COLUMN fame, DROP COLUMN main_tab_name,
         DROP COLUMN main_tab_icon, DROP COLUMN main_tab_color",
    );
    database.execute(
        "DROP TABLE sacks, gold_totals, market_orders, trades, last_addition, character_statuses",
    );
    database.execute(
        "DROP TABLE tab_access, vault_tabs, guild_log, guild_expelled, guild_people,
         guild_roles, guilds",
    );
    database.execute("DROP TABLE siege_sides, territory_pieces, territories");
    database.execute("DROP TABLE combat_history, mailbox, friendships, web_sessions");
    database.execute("DELETE FROM _sqlx_migrations WHERE version >= 2");

    let mut serials = Vec::new();
    for _ in 0..2 {
        let mut net = serve(&database);
        let anna = enter(&mut net, Entrance::Login, "Anna");
        let (_, _, inventory) = own(&mut net, anna);
        assert_eq!(inventory.mount(), Some(ItemId::Horse));
        let horses = inventory.items().filter(|(_, it)| it.id == ItemId::Horse);
        assert_eq!(horses.count(), 1);
        let id = net.people[anna].own_id();
        let saved = net.on_server::<Inventory>(id).unwrap();
        serials.push(saved.equipped(Slot::Mount).unwrap().serial);
        close(net);
    }
    assert!(serials[0].is_some() && serials[0] == serials[1]);
}

#[test]
fn leaving_and_coming_back_without_a_restart() {
    let database = Database::new();
    let mut net = serve(&database);
    let anna = enter(&mut net, Entrance::Register, "Anna");
    let id = net.people[anna].own_id();
    let far = START + Vec2::Y * 20.0;
    net.place(id, far);
    net.people.clear();
    net.until("Anna is out of the world", |net| {
        find(&mut net.server, id).is_none()
    });
    let anna = enter(&mut net, Entrance::Login, "Anna");
    assert_eq!(own(&mut net, anna).0, far);
}

#[test]
fn who_dies_after_closing_the_game_loses_everything() {
    let database = Database::new();
    let mut net = serve(&database);
    let anna = enter(&mut net, Entrance::Register, "Anna");
    let id = net.people[anna].own_id();
    let carried = own(&mut net, anna).2.items().count();
    net.place(id, START + Vec2::Y * 20.0);
    wound(&mut net, id, 500.0);
    net.people.remove(anna);
    net.until("the server notices", |net| {
        net.on_server::<Controller>(id) == Some(Controller(None))
    });
    kill(&mut net, id);
    net.until("Anna is out of the world", |net| {
        find(&mut net.server, id).is_none()
    });
    let inside = |net: &mut Network| {
        let sack = only::<Sack>(&mut net.server).expect("one sack");
        let content = net.server.world().get::<SackContent>(sack).unwrap();
        content.items().count()
    };
    assert_eq!(inside(&mut net), carried);
    close(net);

    // Everything is in one place only, after a restart too.
    let mut net = serve(&database);
    assert_eq!(inside(&mut net), carried);
    let anna = enter(&mut net, Entrance::Login, "Anna");
    let (_, _, inventory) = own(&mut net, anna);
    let left: Vec<_> = inventory
        .items()
        .map(|(place, it)| (place, it.id))
        .collect();
    let hand = Place::Equipped(Slot::Weapon);
    assert_eq!(left, [(hand, ItemId::WoodenSword)]);
    let me = net.people[anna].me().unwrap();
    let gold = *net.people[anna].get::<Gold>(me).unwrap();
    assert_eq!(gold, Gold(START_GOLD));
}

#[test]
fn a_battle_does_not_survive_a_restart() {
    let database = Database::new();
    let mut net = serve(&database);
    let homes = [START + Vec2::Y * 20.0, START + Vec2::X * 20.0];
    let names = ["Anna", "Bruno"];
    let mut ids = Vec::new();
    for (name, home) in names.into_iter().zip(homes) {
        let person = enter(&mut net, Entrance::Register, name);
        let id = net.people[person].own_id();
        net.place(id, home);
        ids.push(id);
    }
    net.battle();
    // One is wounded, the other one is on the ground.
    for (id, spot, health) in [(ids[0], 4.0, 200.0), (ids[1], -4.0, 0.0)] {
        net.place(id, ISLAND.center + Vec2::X * spot);
        wound(&mut net, id, health);
    }
    net.until("Bruno is on the ground", |net| {
        net.on_server::<Dead>(ids[1]).is_some()
    });
    // The bag changes in the middle of the battle: this saves too.
    net.people[0].order(PlayerCommand::MoveItem {
        from: Place::Bag(0),
        to: Place::Bag(9),
    });
    net.until("the bag has changed", |net| {
        let (_, _, inventory) = own(net, 0);
        inventory.get(Place::Bag(9), &Chest::default()).is_some()
    });
    close(net);

    let mut net = serve(&database);
    for (name, home) in names.into_iter().zip(homes) {
        let person = enter(&mut net, Entrance::Login, name);
        let (position, health, _) = own(&mut net, person);
        assert_eq!(position, home, "{name}");
        let me = net.people[person].me().unwrap();
        let max = net.people[person].get::<Health>(me).unwrap().max;
        assert_eq!(health, max, "{name}");
    }
}

#[test]
fn who_does_not_come_back_to_a_battle_wakes_up_at_home() {
    let database = Database::new();
    let mut net = serve(&database);
    let anna = enter(&mut net, Entrance::Register, "Anna");
    enter(&mut net, Entrance::Register, "Bruno");
    let id = net.people[anna].own_id();
    let home = START + Vec2::Y * 20.0;
    net.place(id, home);
    net.battle();
    net.people.remove(anna);
    net.until("Anna is out of the world", |net| {
        find(&mut net.server, id).is_none()
    });
    let anna = enter(&mut net, Entrance::Login, "Anna");
    assert_eq!(own(&mut net, anna).0, home);
    assert!(net.on_server::<Team>(id).is_none());
}

#[test]
fn who_does_not_know_the_password_stays_out() {
    let database = Database::new();
    let mut net = serve(&database);
    let attempts = [
        (Entrance::Register, "Anna", "corta", "almeno 8"),
        (Entrance::Register, "un nome", PASSWORD, "da 3 a 16"),
        (Entrance::Login, "Anna", PASSWORD, "sbagliati"),
    ];
    for (entrance, name, password, expected) in attempts {
        let person = ask(&mut net, entrance, name, password);
        net.until("a refusal arrives", |net| problem(net, person).is_some());
        let text = problem(&net, person).unwrap();
        assert!(text.contains(expected), "{text}");
        assert_eq!(state(&net, person), AppState::Menu);
    }

    enter(&mut net, Entrance::Register, "Anna");
    let attempts = [
        (Entrance::Register, "ANNA", "già preso"),
        (Entrance::Login, "Anna", "sbagliati"),
    ];
    for (entrance, name, expected) in attempts {
        let person = ask(&mut net, entrance, name, "tutt'altra password");
        net.until("a refusal arrives", |net| problem(net, person).is_some());
        let text = problem(&net, person).unwrap();
        assert!(text.contains(expected), "{text}");
    }
}

#[test]
fn guessing_a_password_stops_soon() {
    let database = Database::new();
    let mut net = serve(&database);
    enter(&mut net, Entrance::Register, "Anna");
    let mut last = String::new();
    for _ in 0..11 {
        let person = ask(&mut net, Entrance::Login, "Anna", "tutt'altra password");
        net.until("a refusal arrives", |net| problem(net, person).is_some());
        last = problem(&net, person).unwrap();
        net.people.pop();
    }
    assert!(last.contains("Troppi tentativi"), "{last}");
}

#[test]
fn the_world_goes_on_while_the_database_is_down() {
    let database = Database::new();
    let mut net = serve(&database);
    let anna = enter(&mut net, Entrance::Register, "Anna");
    net.seconds(0.5);
    database.stop();
    net.people[anna].order(take_bow());
    net.until("the change does not wait", |net| {
        own(net, anna).2.weapon() == Some(ItemId::RunicRecurve)
    });
    net.seconds(1.0);
    database.start();
    close(net);

    let mut net = serve(&database);
    let anna = enter(&mut net, Entrance::Login, "Anna");
    assert_eq!(own(&mut net, anna).2.weapon(), Some(ItemId::RunicRecurve));
}

#[test]
fn a_conquest_is_still_there_after_a_restart() {
    let database = Database::new();
    let serve = || {
        let anywhere = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
        let records = Records::open(&database.url(), anywhere).expect("the database answers");
        Network::with_plot(|server| {
            server.insert_resource(records).add_plugins(RecordsPlugin);
        })
    };
    let mut net = serve();
    let plot = plot(&net);
    let anna = enter(&mut net, Entrance::Register, "Anna");
    let bruno = enter(&mut net, Entrance::Register, "Bruno");
    let ids = [anna, bruno].map(|person| net.people[person].own_id());
    lead(&mut net, ids[0], DEFENDERS);
    lead(&mut net, ids[1], ATTACKERS);
    for id in ids {
        give(&mut net, id, Item::new(ItemId::FieldBanner));
    }

    // A base with a hole and a damaged wall, taken by Bruno.
    raise_all(&mut net);
    let mut state = net.server.world_mut().resource_mut::<Territory>();
    state.pieces[0] = Some(120.0);
    state.pieces[1] = None;
    break_core(&mut net);
    net.place(ids[1], plot.center - Vec2::X * 1.5);
    raise_banner(&mut net, bruno);
    conquer(&mut net, bruno);
    // Blows alone are not saved as they come: closing keeps them.
    net.server.world_mut().resource_mut::<Territory>().pieces[2] = Some(50.0);
    let pieces = territory(&net.server).pieces;
    close(net);

    let mut net = serve();
    net.step();
    let expected = Territory {
        owner: ATTACKERS,
        pieces,
        core: CORE_HEALTH,
        phase: Phase::Peace,
    };
    assert_eq!(*territory(&net.server), expected);
    let map = net.server.world().resource::<Map>();
    assert!(expected.is_raised(plot, map));

    let anna = enter(&mut net, Entrance::Login, "Anna");
    let bruno = enter(&mut net, Entrance::Login, "Bruno");
    all_follow(&mut net);
    for (person, id, guild, banners) in
        [(anna, ids[0], DEFENDERS, 1), (bruno, ids[1], ATTACKERS, 0)]
    {
        net.until("the guild is back", |net| {
            let me = net.people[person].me().unwrap();
            net.people[person].get::<Side>(me) == Some(&leader(guild))
        });
        assert_eq!(net.on_server::<Side>(id), Some(leader(guild)));
        assert_eq!(own(&mut net, person).2.count(ItemId::FieldBanner), banners);
        assert!(net.on_server::<Banner>(id).is_none());
        assert_eq!(territory(&net.people[person].0).pieces, pieces);
    }
}
