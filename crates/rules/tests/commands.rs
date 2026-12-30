//! The lines of the chat that start with `/`.

mod common;

use bevy::prelude::*;
use bevy_replicon::prelude::{SendTargets, ToClients};
use common::{Game, START};
use drago_rules::{
    GameSet,
    actors::{
        Position,
        enemies::{Called, Fleeting},
        player::PlayerCommand,
    },
    battle::Team,
    combat::{
        damage::{Dead, Health, Shielded},
        fight::InCombat,
    },
    config::{MESSAGES, MESSAGES_TIME, MOST_SUMMONED, SUMMONED_TIME},
    items::{pile::GoldPile, sack::Sack},
    net::Controller,
    social::{ChatLine, Party, SocialCommand, TestCommands},
};

/// Everything the game told, and to whom.
#[derive(Resource, Default)]
struct Told(Vec<ToClients<ChatLine>>);

fn start(mut game: Game) -> Game {
    game.app.init_resource::<Told>().add_systems(
        // Later they are already on their way, and gone from here.
        Update,
        |mut lines: MessageReader<ToClients<ChatLine>>, mut told: ResMut<Told>| {
            told.0.extend(lines.read().cloned());
        },
    );
    game
}

/// What the game answers to a line. Then enough time passes to write again.
fn write(game: &mut Game, player: Entity, text: &str) -> String {
    game.resource_mut::<Told>().0.clear();
    let text = text.to_owned();
    game.ask(player, SocialCommand::Run { text });
    game.steps(3);
    let told = game.resource::<Told>().0.iter();
    let lines: Vec<_> = told.map(|line| line.message.text.clone()).collect();
    game.seconds(f64::from(MESSAGES_TIME) / MESSAGES as f64);
    lines.join("\n")
}

fn alive(game: &mut Game) -> usize {
    let world = game.app.world_mut();
    world
        .query_filtered::<(), (With<Called>, Without<Dead>)>()
        .iter(world)
        .count()
}

#[test]
fn a_server_allows_the_tests_only_if_it_says_so() {
    let mut game = start(Game::new());
    let guest = game.guest(7, START + Vec2::X * 40.0);
    game.steps(2);
    let answer = write(&mut game, guest, "/spawn goblin");
    assert_eq!(answer, "Comando di prova, spento su questo server");
    assert_eq!(alive(&mut game), 0);
    let help = write(&mut game, guest, "/aiuto");
    assert!(help.contains("/invite Nome: "), "{help}");
    assert!(!help.contains("/spawn"), "{help}");

    game.app.insert_resource(TestCommands);
    let help = write(&mut game, guest, "/HELP");
    assert!(help.contains("/spawn"), "{help}");
    assert_eq!(write(&mut game, guest, "/spawn goblin"), "Goblin creati: 1");
    // Only who writes reads the answer.
    let client = game.get::<Controller>(guest).0.expect("someone plays");
    let told = &game.resource::<Told>().0;
    let is_theirs = |line: &ToClients<ChatLine>| matches!(line.targets, SendTargets::Single(to) if to == client);
    assert!(!told.is_empty() && told.iter().all(is_theirs));
}

#[test]
fn enemies_have_limits_and_leave_nothing() {
    let mut game = start(Game::new());
    let player = game.player();
    // Nobody hurts who only wants to write.
    game.set(player, Shielded);
    for wrong in ["drago", "dragon", "heart", "faceless", "player"] {
        let answer = write(&mut game, player, &format!("/spawn {wrong}"));
        assert!(answer.contains("goblin, "), "{wrong}: {answer}");
        assert!(!answer.contains("dragon"), "{wrong}: {answer}");
    }
    for wrong in ["0", "11", "-1", "tanti"] {
        let answer = write(&mut game, player, &format!("/spawn goblin {wrong}"));
        assert_eq!(answer, "Ne puoi creare da 1 a 10 per volta", "{wrong}");
    }
    assert_eq!(alive(&mut game), 0);

    for _ in 0..3 {
        let answer = write(&mut game, player, "/spawn goblin 10");
        assert_eq!(answer, "Goblin creati: 10");
    }
    assert_eq!(alive(&mut game), MOST_SUMMONED);
    let answer = write(&mut game, player, "/spawn archer");
    assert!(answer.contains("ne hai già 30"), "{answer}");

    let world = game.app.world_mut();
    let called: Vec<Entity> = world
        .query_filtered::<Entity, With<Called>>()
        .iter(world)
        .collect();
    // Apply lethal damage after the idle AI resets health, just as combat does.
    game.app.add_systems(
        FixedUpdate,
        (move |mut health: Query<&mut Health>| {
            for &enemy in &called[..20] {
                health.get_mut(enemy).unwrap().current = 0.0;
            }
        })
        .after(GameSet::Decide)
        .before(GameSet::Combat)
        .run_if(run_once),
    );
    game.seconds(2.0);
    assert_eq!(alive(&mut game), 10);
    let world = game.app.world_mut();
    let sacks = world.query::<&Sack>().iter(world).count();
    let piles = world.query::<&GoldPile>().iter(world).count();
    let left = sacks + piles;
    assert_eq!(left, 0, "or they would be a mine of Gold and items");

    // The others go away on their own.
    let mut fleeting = world.query::<&mut Fleeting>();
    for mut fleeting in fleeting.iter_mut(world) {
        assert!(fleeting.0 > SUMMONED_TIME - 60.0);
        fleeting.0 = 0.5;
    }
    game.seconds(1.0);
    assert_eq!(alive(&mut game), 0);
}

#[test]
fn alone_it_goes_back_to_the_start() {
    let mut game = start(Game::with_city());
    let player = game.player();
    let answer = write(&mut game, player, "/spawn goblin");
    assert!(answer.starts_with("In città"), "{answer}");

    let far = START + Vec2::X * 80.0;
    game.place(player, far);
    game.command(PlayerCommand::MoveTo(far + Vec2::X * 5.0));
    game.set(player, InCombat::default());
    assert_eq!(write(&mut game, player, "/spawn"), "Non in combattimento");
    assert!(game.get::<Position>(player).0.distance(START) > 50.0);

    game.app.world_mut().entity_mut(player).remove::<InCombat>();
    assert_eq!(write(&mut game, player, "/spawn"), "");
    assert_eq!(game.get::<Position>(player).0, START, "it stands still");

    game.place(player, far);
    game.set(player, Team::Red);
    for text in ["/spawn", "/spawn goblin"] {
        let answer = write(&mut game, player, text);
        assert_eq!(answer, "Non durante una battaglia");
    }
    assert_eq!(alive(&mut game), 0);
}

#[test]
fn parties_are_made_with_words_too() {
    let mut game = start(Game::new());
    let host = game.guest(1, START);
    let guest = game.guest(2, START + Vec2::X * 3.0);
    game.steps(2);
    for text in ["/invita Nessuno", "/invite"] {
        let answer = write(&mut game, host, text);
        assert_eq!(answer, "Nessuno con questo nome sta giocando");
    }
    let answer = write(&mut game, host, "/invita ospite 2");
    assert_eq!(answer, "Hai invitato Ospite 2");
    game.ask(guest, SocialCommand::Answer { accepts: true });
    game.steps(3);
    assert!(game.has::<Party>(host) && game.has::<Party>(guest));
    write(&mut game, guest, "/esci");
    assert!(!game.has::<Party>(guest));
}

#[test]
fn commands_count_as_messages() {
    let mut game = start(Game::new());
    let guest = game.guest(7, START + Vec2::X * 40.0);
    game.steps(2);
    for _ in 0..MESSAGES + 2 {
        let text = "/boh".to_owned();
        game.ask(guest, SocialCommand::Run { text });
    }
    game.steps(3);
    let told = game.resource::<Told>().0.iter();
    let unknown = told
        .filter(|line| line.message.text.contains("non esiste"))
        .count();
    assert_eq!(unknown, MESSAGES);
    let long = "/".to_owned() + &"a".repeat(500);
    game.seconds(f64::from(MESSAGES_TIME) + 1.0);
    assert_eq!(write(&mut game, guest, &long), "Messaggio non valido");
}
