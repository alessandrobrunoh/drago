//! Login, and characters that survive the end of the server.

use std::net::{Ipv4Addr, SocketAddr};

use bevy::prelude::*;
use drago::{
    actors::{Position, player::PlayerCommand},
    combat::damage::Health,
    items::{
        catalog::{ItemId, Slot},
        chest::Chest,
        drops::GroundItem,
        inventory::{Inventory, Item, Place},
    },
    online::{ConnectionProblem, Entrance, ServerAddress, log_in},
    state::AppState,
};
use drago_server::records::{Records, RecordsPlugin};

use crate::{
    network::{Network, Person, START, find},
    postgres::Database,
    state, take_bow,
};

const PASSWORD: &str = "una password lunga & strana";

fn serve(database: &Database) -> Network {
    let anywhere = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
    let records = Records::open(&database.url(), anywhere).expect("the database answers");
    Network::with(|server| {
        server.insert_resource(records).add_plugins(RecordsPlugin);
    })
}

/// Closes the server like `Ctrl+C` does.
fn close(mut net: Network) {
    net.server.world_mut().write_message(AppExit::Success);
    net.server.update();
}

fn ask(net: &mut Network, entrance: Entrance, name: &str, password: &str) -> usize {
    let http = net.server.world().resource::<Records>().http();
    let mut person = Person::new();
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

fn enter(net: &mut Network, entrance: Entrance, name: &str) -> usize {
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

#[test]
fn everything_is_found_again_after_a_restart() {
    let database = Database::new();
    let mut net = serve(&database);
    let anna = enter(&mut net, Entrance::Register, "Anna");
    let id = net.people[anna].own_id();

    // Another weapon, another spell, a wound, an item found on the ground.
    let spot = START + Vec2::new(7.0, 3.0);
    net.server
        .world_mut()
        .spawn((GroundItem(Item::new(ItemId::PlateHelmet)), Position(spot)));
    net.people[anna].order(take_bow());
    net.people[anna].order(PlayerCommand::ChooseSpell {
        place: Place::Equipped(Slot::Helmet),
        choice: 1,
    });
    let player = find(&mut net.server, id).unwrap();
    net.server
        .world_mut()
        .get_mut::<Health>(player)
        .unwrap()
        .current = 500.0;
    let world = net.server.world_mut();
    let item = world
        .query_filtered::<Entity, With<GroundItem>>()
        .single(world)
        .unwrap();
    world
        .entity_mut(item)
        .insert(bevy_replicon::prelude::Replicated);
    net.until("the item is on the screen", |net| {
        net.people[anna].only::<GroundItem>().is_some()
    });
    let item = net.people[anna].only::<GroundItem>().unwrap();
    net.people[anna].order(PlayerCommand::PickUp(item));
    net.until("the item is in the bag", |net| {
        let (_, _, inventory) = own(net, anna);
        inventory
            .get(Place::Bag(2), &Chest::default())
            .is_some_and(|item| item.id == ItemId::PlateHelmet)
    });
    net.seconds(0.3);
    let before = own(&mut net, anna);
    assert!(before.0.distance(START) > 4.0);
    assert_eq!(before.1, 500.0);
    assert_eq!(before.2.weapon(), Some(ItemId::Bow));
    close(net);

    let mut net = serve(&database);
    let anna = enter(&mut net, Entrance::Login, "anna");
    let after = own(&mut net, anna);
    assert_eq!(after, before);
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
        own(net, anna).2.weapon() == Some(ItemId::Bow)
    });
    net.seconds(1.0);
    database.start();
    close(net);

    let mut net = serve(&database);
    let anna = enter(&mut net, Entrance::Login, "Anna");
    assert_eq!(own(&mut net, anna).2.weapon(), Some(ItemId::Bow));
}
