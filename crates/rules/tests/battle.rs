//! Capture the points, from the queue to the return home.

mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::{ActorKind, Mover, Position, player::PlayerCommand, player::Respawning},
    battle::{Battle, Lobby, Phase, Queued, ReturnPoint, Score, Team},
    combat::{
        cast::{Casting, Cooldowns},
        damage::{Dead, Health, Shielded},
        fight::InCombat,
        spells::{SpellId, StatusId},
    },
    config::{
        BASE_RADIUS, BATTLE_POINTS, BATTLE_RESPAWN, COUNTDOWN_TIME, DEATH_POINTS, RESULT_TIME,
        TEAM_SIZE,
    },
    items::{inventory::Inventory, sack::Sack},
    mounts::Riding,
    social::SocialCommand,
    world::island::{ISLAND, is_in_the_sky},
};

/// People in the open world, some steps apart, who enter the room of the battles.
fn room(count: u64) -> (Game, Vec<Entity>) {
    let mut game = Game::new();
    let people: Vec<Entity> = (1..=count).map(|id| game.guest(id, home(id))).collect();
    game.steps(2);
    for person in &people {
        game.ask(*person, SocialCommand::JoinBattle);
    }
    game.steps(2);
    (game, people)
}

fn say_ready(game: &mut Game, people: &[Entity], is_ready: bool) {
    for person in people {
        game.ask(*person, SocialCommand::GetReady { is_ready });
    }
    game.steps(2);
}

/// Everybody is in the room and ready.
fn queue(count: u64) -> (Game, Vec<Entity>) {
    let (mut game, people) = room(count);
    say_ready(&mut game, &people, true);
    (game, people)
}

fn home(id: u64) -> Vec2 {
    START + Vec2::new(id as f32 * 8.0, 10.0)
}

/// The battle has just started.
fn fight(count: u64) -> (Game, Vec<Entity>) {
    let (mut game, people) = queue(count);
    game.seconds(f64::from(COUNTDOWN_TIME) + 0.1);
    assert_eq!(phase(&game), Phase::Fighting);
    (game, people)
}

fn phase(game: &Game) -> Phase {
    game.resource::<Battle>().phase
}

fn points(game: &Game) -> [u16; 2] {
    game.resource::<Battle>().points
}

/// One person for each team, blue first.
fn rivals(game: &Game, people: &[Entity]) -> (Entity, Entity) {
    let first = |team: Team| {
        *people
            .iter()
            .find(|person| game.get::<Team>(**person) == team)
            .expect("nobody in the team")
    };
    (first(Team::Blue), first(Team::Red))
}

fn at(game: &Game, player: Entity) -> Vec2 {
    game.get::<Position>(player).0
}

#[test]
fn two_people_are_taken_to_their_bases() {
    let (mut game, people) = queue(2);
    assert_eq!(phase(&game), Phase::Starting);
    game.set_health(people[0], 100.0);
    let cooldowns = |game: &mut Game| {
        let mut entity = game.app.world_mut().entity_mut(people[0]);
        entity
            .get_mut::<Cooldowns>()
            .unwrap()
            .start(SpellId::Slash, None);
    };
    cooldowns(&mut game);
    assert!(at(&game, people[0]) == home(1), "not yet");

    game.seconds(f64::from(COUNTDOWN_TIME) + 0.1);
    let (blue, red) = rivals(&game, &people);
    for (player, team) in [(blue, Team::Blue), (red, Team::Red)] {
        assert!(at(&game, player).distance(team.base()) < BASE_RADIUS);
        assert_eq!(game.get::<Health>(player).fraction(), 1.0);
        assert!(game.get::<Cooldowns>(player).is_ready(SpellId::Slash));
        assert!(!game.has::<Queued>(player));
    }
    assert_eq!(points(&game), [BATTLE_POINTS; 2]);
}

#[test]
fn who_waits_does_nothing_and_suffers_nothing() {
    let mut game = Game::new();
    let person = game.guest(1, home(1));
    let foe = game.guest(2, home(1) + Vec2::X);
    game.steps(2);
    // The walk waits for the end of the cast, which the room interrupts.
    game.cast(person, SpellId::Cleave, home(1) - Vec2::X, None);
    game.steps(1);
    assert!(game.has::<Casting>(person));
    let away = home(1) + Vec2::Y * 6.0;
    game.command_from(person, PlayerCommand::KeepMoving(away));
    game.ask(person, SocialCommand::JoinBattle);
    game.seconds(1.0);
    assert!(!game.has::<Casting>(person));
    assert!(!game.get::<Mover>(person).is_moving());

    let place = at(&game, person);
    game.command_from(person, PlayerCommand::MoveTo(away));
    game.command_from(person, PlayerCommand::Mount);
    game.cast(foe, SpellId::Cleave, place, None);
    game.seconds(4.0);
    assert_eq!(at(&game, person), place);
    assert!(!game.has::<Riding>(person));
    assert_eq!(game.get::<Health>(person).fraction(), 1.0);

    // Outside everything is as before.
    game.ask(person, SocialCommand::LeaveBattle);
    game.steps(2);
    assert!(!game.has::<Queued>(person) && !game.has::<Shielded>(person));
    game.command_from(person, PlayerCommand::MoveTo(away));
    game.seconds(1.0);
    assert_ne!(at(&game, person), place);
}

#[test]
fn the_battle_starts_when_everybody_is_ready() {
    let wait = f64::from(COUNTDOWN_TIME);
    let (mut game, people) = room(3);
    let names = |game: &Game| -> Vec<(String, bool)> {
        let seats = &game.resource::<Lobby>().0;
        seats
            .iter()
            .map(|seat| (seat.name.clone(), seat.is_ready))
            .collect()
    };
    say_ready(&mut game, &people[..2], true);
    game.seconds(wait + 1.0);
    assert_eq!(phase(&game), Phase::Empty);
    let expected = [("Ospite 1", true), ("Ospite 2", true), ("Ospite 3", false)];
    assert_eq!(
        names(&game),
        expected.map(|(name, ready)| (name.to_owned(), ready))
    );

    say_ready(&mut game, &people[2..], true);
    assert_eq!(phase(&game), Phase::Starting);
    game.seconds(wait - 1.0);
    // Whoever changes their mind stops the count, which then starts again.
    say_ready(&mut game, &people[..1], false);
    assert_eq!(phase(&game), Phase::Empty);
    say_ready(&mut game, &people[..1], true);
    game.seconds(wait - 1.0);
    assert_eq!(phase(&game), Phase::Starting);

    // So does whoever arrives, until they are ready too.
    let late = game.guest(4, home(4));
    game.steps(1);
    game.ask(late, SocialCommand::JoinBattle);
    game.steps(2);
    assert_eq!(phase(&game), Phase::Empty);
    say_ready(&mut game, &[late], true);
    game.seconds(wait + 0.1);
    assert_eq!(phase(&game), Phase::Fighting);
    assert!(game.has::<Team>(late));
    assert!(game.resource::<Lobby>().0.is_empty());
}

#[test]
fn everybody_chooses_their_team() {
    let (mut game, people) = queue(2);
    let team = |game: &Game, index: usize| game.get::<Queued>(people[index]).team;
    assert_ne!(team(&game, 0), team(&game, 1));

    // Who changes team must say again that they are ready.
    let other = team(&game, 1);
    game.ask(people[0], SocialCommand::ChooseTeam(other));
    game.steps(2);
    assert_eq!(team(&game, 0), other);
    assert!(!game.get::<Queued>(people[0]).is_ready);

    // Without opponents nothing starts.
    say_ready(&mut game, &people, true);
    game.seconds(f64::from(COUNTDOWN_TIME) + 1.0);
    assert_eq!(phase(&game), Phase::Empty);

    game.ask(people[1], SocialCommand::ChooseTeam(other.other()));
    game.steps(2);
    say_ready(&mut game, &people, true);
    game.seconds(f64::from(COUNTDOWN_TIME) + 0.1);
    assert_eq!(phase(&game), Phase::Fighting);
    assert_eq!(game.get::<Team>(people[0]), other);
    assert_eq!(game.get::<Team>(people[1]), other.other());
}

#[test]
fn a_full_team_accepts_nobody() {
    let (mut game, people) = room(12);
    for person in &people {
        game.ask(*person, SocialCommand::ChooseTeam(Team::Red));
    }
    game.steps(2);
    let lobby = game.resource::<Lobby>();
    assert_eq!(lobby.count(Team::Red), TEAM_SIZE);
    assert_eq!(lobby.count(Team::Blue), 2);
}

#[test]
fn nobody_leaves_alone_or_while_fighting() {
    let (mut game, people) = queue(1);
    game.seconds(f64::from(COUNTDOWN_TIME) + 1.0);
    assert_eq!(phase(&game), Phase::Empty);
    assert!(game.has::<Queued>(people[0]));

    // Who is fighting, or dead, does not run away with a battle.
    let other = game.guest(2, home(2));
    game.steps(1);
    game.set(other, InCombat::default());
    game.ask(other, SocialCommand::JoinBattle);
    game.steps(3);
    assert!(!game.has::<Queued>(other));
    game.app.world_mut().entity_mut(other).remove::<InCombat>();
    game.set_health(other, 0.0);
    game.steps(2);
    game.ask(other, SocialCommand::JoinBattle);
    game.steps(3);
    assert!(!game.has::<Queued>(other));

    // And one can change their mind.
    game.ask(people[0], SocialCommand::LeaveBattle);
    game.steps(2);
    assert!(!game.has::<Queued>(people[0]));
}

#[test]
fn twenty_people_make_two_full_teams() {
    let (game, people) = fight(21);
    let count = |team: Team| {
        people
            .iter()
            .filter(|person| game.has::<Team>(**person) && game.get::<Team>(**person) == team)
            .count()
    };
    assert_eq!((count(Team::Blue), count(Team::Red)), (10, 10));
    // There was no place in the room for the last one.
    assert!(!game.has::<Queued>(people[20]) && !game.has::<Team>(people[20]));
    for person in &people[..20] {
        let team = game.get::<Team>(*person);
        assert!(at(&game, *person).distance(team.base()) < BASE_RADIUS);
    }
}

#[test]
fn who_arrives_goes_next_to_their_party() {
    let mut game = Game::new();
    let people: Vec<Entity> = (1..=4).map(|id| game.guest(id, home(id))).collect();
    game.steps(2);
    let name = "Ospite 4".to_owned();
    game.ask(people[0], SocialCommand::Invite { name });
    game.steps(1);
    game.ask(people[3], SocialCommand::Answer { accepts: true });
    game.steps(1);
    for person in &people {
        game.ask(*person, SocialCommand::JoinBattle);
    }
    game.steps(2);
    let team = |index: usize| game.get::<Queued>(people[index]).team;
    // The others go where there are fewer people.
    assert_ne!(team(0), team(1));
    assert_eq!(team(0), team(3));
}

#[test]
fn the_base_protects_and_stays_closed() {
    let (mut game, people) = fight(2);
    let (blue, red) = rivals(&game, &people);
    let base = Team::Blue.base();
    let way = (ISLAND.center - base).normalize();
    game.place(red, base + way * (BASE_RADIUS + 1.0));
    game.place(blue, base + way * (BASE_RADIUS - 0.5));
    game.steps(2);
    assert!(game.has::<Shielded>(blue) && !game.has::<Shielded>(red));

    // Nothing gets in and nothing gets out.
    let full = game.health(blue);
    game.cast(red, SpellId::Slash, base, None);
    game.command_from(
        blue,
        PlayerCommand::Cast {
            spell: SpellId::RunicOverhead,
            aim: drago_rules::combat::cast::Aim {
                point: at(&game, red),
                second_point: None,
                unit: None,
            },
        },
    );
    game.steps(3);
    let cooldowns = game.get::<Cooldowns>(blue);
    assert!(cooldowns.is_ready(SpellId::RunicOverhead));
    game.seconds(1.0);
    assert_eq!(game.health(blue), full);
    assert_eq!(game.get::<Health>(red).fraction(), 1.0);

    // Opponents stop at the edge.
    game.command_from(red, PlayerCommand::MoveTo(base));
    game.seconds(3.0);
    assert!(at(&game, red).distance(base) >= BASE_RADIUS);

    // Outside there is no protection.
    game.place(blue, base + way * (BASE_RADIUS + 1.0));
    game.steps(2);
    assert!(!game.has::<Shielded>(blue));
    game.cast(red, SpellId::Stomp, base, None);
    game.seconds(1.0);
    assert!(game.health(blue) < full);
}

#[test]
fn a_spell_does_not_hurt_from_inside_the_base() {
    let (mut game, people) = fight(2);
    let (blue, red) = rivals(&game, &people);
    let base = Team::Blue.base();
    let way = (ISLAND.center - base).normalize();
    let edge = |distance: f32| base + way * (BASE_RADIUS + distance);
    game.place(red, edge(0.4));
    game.place(blue, edge(0.8));
    game.steps(2);
    let full = game.health(red);
    // It starts outside and follows who cast it: the first turn hurts, and the
    // second would still get there.
    game.cast(blue, SpellId::RunicDance, base, None);
    game.seconds(0.2);
    game.place(blue, edge(-0.4));
    game.steps(3);
    let left = game.health(red);
    assert!(left < full);
    game.seconds(3.0);
    assert_eq!(game.health(red), left);
}

#[test]
fn towers_wear_the_opponents_down() {
    let (mut game, people) = fight(2);
    let (blue, red) = rivals(&game, &people);
    let tower = ISLAND.towers[0];
    game.place(blue, tower + Vec2::X * 3.0);
    game.seconds(9.5);
    assert_eq!(game.resource::<Battle>().towers[0].owner, None);
    game.seconds(1.0);
    assert_eq!(game.resource::<Battle>().towers[0].owner, Some(Team::Blue));
    assert_eq!(game.get::<Score>(blue).towers, 1);
    game.seconds(10.0);
    let [own, other] = points(&game);
    assert_eq!(own, BATTLE_POINTS);
    assert!((4..=6).contains(&(BATTLE_POINTS - other)), "{other}");

    // The dead do not hold a tower: the other one is alone in the circle.
    game.place(red, tower - Vec2::X * 3.0);
    game.steps(2);
    assert!(game.resource::<Battle>().towers[0].is_contested);
    game.set_health(blue, 0.0);
    game.steps(3);
    let tower = game.resource::<Battle>().towers[0];
    assert!(!tower.is_contested && tower.hold < 1.0);
}

#[test]
fn from_the_saddle_nobody_takes_or_defends_a_tower() {
    let (mut game, people) = fight(2);
    let (blue, red) = rivals(&game, &people);
    let spot = ISLAND.towers[0];
    let ride = |game: &mut Game, player: Entity| {
        game.command_from(player, PlayerCommand::Mount);
        game.steps(3);
    };
    game.place(blue, spot + Vec2::X * 3.0);
    ride(&mut game, blue);
    game.seconds(3.0);
    assert!(game.has::<Riding>(blue));
    let hold = |game: &Game| game.resource::<Battle>().towers[0].hold;
    let held = hold(&game);
    game.seconds(2.0);
    assert!(hold(&game) <= held, "the rider still takes the tower");

    // On foot the wait starts again. A rider of the other team does not stop it.
    ride(&mut game, blue);
    game.place(red, spot - Vec2::X * 3.0);
    ride(&mut game, red);
    game.seconds(3.0);
    assert!(game.has::<Riding>(red));
    assert!(!game.resource::<Battle>().towers[0].is_contested);
    game.seconds(10.0);
    assert_eq!(game.resource::<Battle>().towers[0].owner, Some(Team::Blue));
    assert_eq!(game.get::<Score>(red).towers, 0);
}

#[test]
fn who_lost_the_connection_holds_nothing() {
    let (mut game, people) = fight(2);
    let (blue, _) = rivals(&game, &people);
    game.place(blue, ISLAND.towers[1] + Vec2::X * 3.0);
    game.set(blue, drago_rules::net::Controller(None));
    game.seconds(2.0);
    assert_eq!(game.resource::<Battle>().towers[1].hold, 0.0);
}

#[test]
fn a_kill_costs_points_and_time() {
    let (mut game, people) = fight(2);
    let (blue, red) = rivals(&game, &people);
    let middle = ISLAND.center + Vec2::new(8.0, -8.0);
    game.place(blue, middle);
    game.place(red, middle + Vec2::X);
    game.steps(2);
    game.set_health(red, 20.0);
    game.cast(blue, SpellId::Slash, middle + Vec2::X, None);
    game.seconds(0.6);
    assert!(game.has::<Dead>(red));
    assert_eq!(points(&game), [BATTLE_POINTS, BATTLE_POINTS - DEATH_POINTS]);
    let (killer, victim) = (game.get::<Score>(blue), game.get::<Score>(red));
    assert_eq!((killer.kills, killer.deaths), (1, 0));
    assert_eq!((victim.kills, victim.deaths), (0, 1));
    assert_eq!(killer.damage, 20.0, "only the health that was there");

    game.seconds(f64::from(BATTLE_RESPAWN) - 1.0);
    assert!(game.has::<Respawning>(red));
    game.seconds(1.0);
    game.ask_respawn(red);
    assert!(!game.has::<Dead>(red));
    assert_eq!(at(&game, red), Team::Red.base());
    assert_eq!(game.get::<Health>(red).fraction(), 1.0);
}

#[test]
fn healing_counts_only_what_was_needed() {
    let (mut game, people) = fight(2);
    let (blue, _) = rivals(&game, &people);
    game.place(blue, ISLAND.center + Vec2::new(8.0, -8.0));
    game.steps(2);
    let max = game.get::<Health>(blue).max;
    game.set_health(blue, max - 7.0);
    game.set(blue, InCombat::default());
    game.cast(blue, SpellId::HolyTouch, ISLAND.center, Some(blue));
    game.seconds(1.0);
    assert_eq!(game.get::<Score>(blue).healing, 7.0);
}

#[test]
fn only_the_team_counts_during_a_battle() {
    let (mut game, people) = fight(4);
    let mates: Vec<Entity> = people
        .iter()
        .copied()
        .filter(|person| game.get::<Team>(*person) == Team::Blue)
        .collect();
    let (_, red) = rivals(&game, &people);
    let middle = ISLAND.center + Vec2::new(8.0, -8.0);
    game.place(mates[0], middle);
    game.place(mates[1], middle + Vec2::X);
    game.place(red, middle - Vec2::X);
    game.steps(2);
    let full = game.health(mates[1]);
    game.cast(mates[0], SpellId::Stomp, middle, None);
    game.seconds(1.0);
    assert_eq!(game.health(mates[1]), full);
    assert!(game.health(red) < full);
    assert!(!game.has::<InCombat>(mates[1]));
}

#[test]
fn at_zero_points_everybody_goes_home() {
    let (mut game, people) = fight(2);
    let (blue, red) = rivals(&game, &people);
    game.resource_mut::<Battle>().points = [BATTLE_POINTS, 1];
    game.place(red, ISLAND.center + Vec2::X * 8.0);
    game.steps(2);
    game.set_health(red, 0.0);
    game.steps(3);
    assert_eq!(phase(&game), Phase::Over(Some(Team::Blue)));
    assert!(game.has::<Shielded>(blue));

    // Even who is still dead comes back in good health.
    game.seconds(f64::from(RESULT_TIME) - 8.0);
    game.set_health(blue, 0.0);
    game.seconds(8.1);
    assert_eq!(phase(&game), Phase::Empty);
    for (index, person) in people.iter().enumerate() {
        assert_eq!(at(&game, *person), home(index as u64 + 1));
        assert_eq!(game.get::<Health>(*person).fraction(), 1.0);
        assert!(!game.has::<Dead>(*person) && !game.has::<Shielded>(*person));
        assert!(!game.has::<Team>(*person) && !game.has::<ReturnPoint>(*person));
    }

    // The island is ready for the next ones.
    for person in &people {
        game.ask(*person, SocialCommand::JoinBattle);
    }
    game.steps(2);
    say_ready(&mut game, &people, true);
    game.seconds(f64::from(COUNTDOWN_TIME) + 0.1);
    assert_eq!(phase(&game), Phase::Fighting);
    assert_eq!(points(&game), [BATTLE_POINTS; 2]);
}

#[test]
fn the_time_ends_too() {
    let (mut game, _) = fight(2);
    game.resource_mut::<Battle>().points = [100, 200];
    game.resource_mut::<Battle>().clock = 0.5;
    game.seconds(0.6);
    assert_eq!(phase(&game), Phase::Over(Some(Team::Red)));
}

#[test]
fn nothing_is_lost_in_a_battle() {
    let (mut game, people) = fight(2);
    let (blue, _) = rivals(&game, &people);
    let before = game.get::<Inventory>(blue);
    game.place(blue, ISLAND.center + Vec2::X * 8.0);
    game.steps(2);
    game.set_health(blue, 0.0);
    game.steps(3);
    assert!(game.has::<Dead>(blue));
    let world = game.app.world_mut();
    assert_eq!(world.query::<&Sack>().iter(world).count(), 0);
    game.seconds(f64::from(BATTLE_RESPAWN) + 0.2);
    game.ask_respawn(blue);
    assert!(!game.has::<Dead>(blue));
    assert_eq!(game.get::<Inventory>(blue), before);
}

#[test]
fn the_elixir_lasts_through_a_battle() {
    let (renowned, rushing) = (StatusId::Renowned.def(), StatusId::Rushing.def());
    let (mut game, people) = queue(2);
    game.seconds(f64::from(COUNTDOWN_TIME) - 1.0);
    // Both would last longer than the wait.
    for status in [renowned, rushing] {
        game.apply(people[0], status);
    }
    game.seconds(1.1);
    assert_eq!(phase(&game), Phase::Fighting);
    assert!(game.has_status(people[0], renowned) && !game.has_status(people[0], rushing));

    game.resource_mut::<Battle>().clock = 0.5;
    game.seconds(0.6 + f64::from(RESULT_TIME) + 0.1);
    assert_eq!(phase(&game), Phase::Empty);
    assert!(game.has_status(people[0], renowned));
}

#[test]
fn leaving_a_battle_gives_it_to_the_others() {
    let (mut game, people) = fight(2);
    let (blue, _) = rivals(&game, &people);
    let index = people.iter().position(|person| *person == blue).unwrap();
    game.place(blue, ISLAND.center + Vec2::X * 8.0);
    game.steps(2);
    game.set_health(blue, 0.0);
    game.steps(3);
    game.ask(blue, SocialCommand::LeaveBattle);
    game.steps(3);
    assert_eq!(at(&game, blue), home(index as u64 + 1));
    assert!(!game.has::<Dead>(blue) && !game.has::<Team>(blue));
    assert_eq!(phase(&game), Phase::Over(Some(Team::Red)));
}

#[test]
fn spells_of_the_open_world_stay_there() {
    let (mut game, people) = queue(2);
    game.seconds(f64::from(COUNTDOWN_TIME) - 1.0);
    // This one lasts longer than the wait.
    game.wield(people[0], 1);
    game.cast(people[0], SpellId::HolyCircle, home(1), None);
    let witness = game.dummy(ActorKind::Goblin, home(1) + Vec2::X * 30.0);
    game.seconds(1.5);
    assert_eq!(phase(&game), Phase::Fighting);
    let world = game.app.world_mut();
    let spells = world
        .query::<&drago_rules::combat::cast::ActiveSpell>()
        .iter(world)
        .count();
    assert_eq!(spells, 0);
    assert!(is_in_the_sky(at(&game, people[0])));
    assert!(!is_in_the_sky(at(&game, witness)));
}
