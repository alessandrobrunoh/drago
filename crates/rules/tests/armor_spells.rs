//! The spells of the helmet, the armour and the shoes.

mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::{ActorKind, player::PlayerCommand},
    combat::{
        cast::{Aim, Channeling, Cooldowns},
        definition::{Dose, EffectKind},
        spells::{SpellId, StatusId},
        stats::Stat,
        status::Statuses,
    },
    items::{
        catalog::{ItemId, Slot},
        inventory::{Item, Place},
    },
    social::Party,
};

/// Someone in the party of the player, who stands still.
fn friend(game: &mut Game, id: u64, at: Vec2) -> Entity {
    let player = game.player();
    let friend = game.guest(id, at);
    game.set(player, Party(1));
    game.set(friend, Party(1));
    game.steps(1);
    friend
}

fn afflict(game: &mut Game, author: Entity, who: Entity, statuses: &[StatusId]) {
    for status in statuses {
        game.affect(author, who, EffectKind::Apply(Dose::new(status.def())));
    }
}

fn has_debuffs(game: &Game, who: Entity) -> bool {
    let statuses = game.get::<Statuses>(who);
    statuses.iter().any(|active| active.def.is_debuff)
}

fn is_stunned(game: &Game, who: Entity) -> bool {
    game.get::<Statuses>(who).is_stunned()
}

fn shield(game: &Game, who: Entity) -> f32 {
    game.get::<Statuses>(who).shield()
}

/// How fast someone walks, compared to usual.
fn haste(game: &Game, who: Entity) -> f32 {
    game.get::<Statuses>(who).multiplier(Stat::Speed)
}

fn wait_of(game: &Game, who: Entity, spell: SpellId) -> f32 {
    game.get::<Cooldowns>(who).remaining(spell)
}

/// Health that a blow takes away.
fn loss(game: &mut Game, author: Entity, who: Entity) -> f32 {
    let before = game.health(who);
    game.hit(author, SpellId::Slash, &[who], 100.0);
    before - game.health(who)
}

#[track_caller]
fn assert_near(value: f32, expected: f32, margin: f32) {
    assert!((value - expected).abs() < margin, "{value}, not {expected}");
}

#[test]
fn the_vital_shield_is_half_of_the_health_whoever_casts_it() {
    let shield_with = |prepare: fn(&mut Game, Entity)| {
        let mut game = Game::new();
        let player = game.player();
        prepare(&mut game, player);
        game.steps(2);
        game.cast(player, SpellId::VitalShield, START, None);
        game.steps(2);
        let full = game.full_health(player);
        assert_near(shield(&game, player), full / 2.0, 0.1);
        full
    };
    let usual = shield_with(|_, _| {});
    assert_eq!(usual, 1500.0);
    // Who heals more does not get a bigger one.
    let stronger = shield_with(|game, player| {
        game.apply(player, StatusId::ArcaneSurge.def());
    });
    assert_eq!(stronger, usual);
    // Who has more health does.
    let fed = shield_with(|game, player| {
        game.apply(player, StatusId::SoupFed.def());
    });
    assert!(fed > usual);
    let armoured = shield_with(|game, player| {
        let place = Place::Equipped(Slot::Armor);
        let mut inventory = game.inventory(player);
        assert!(inventory.discard(place, ItemId::PlateArmor));
        assert!(inventory.put(place, Item::new(ItemId::PlateArmor3)));
    });
    assert!(armoured > usual);
}

#[test]
fn the_vital_shield_takes_the_blows_for_five_seconds() {
    let mut game = Game::new();
    let player = game.player();
    let goblin = game.dummy(ActorKind::Goblin, START + Vec2::X * 2.0);
    game.steps(1);
    game.cast(player, SpellId::VitalShield, START, None);
    game.steps(1);
    let whole = shield(&game, player);
    assert_eq!(loss(&mut game, goblin, player), 0.0);
    let left = shield(&game, player);
    assert!(left > 0.0 && left < whole, "{left} of {whole}");
    game.seconds(4.8);
    assert_eq!(shield(&game, player), left);
    game.seconds(0.4);
    assert_eq!(shield(&game, player), 0.0);
    assert!(loss(&mut game, goblin, player) > 0.0);
}

#[test]
fn purification_frees_the_friends_within_three_metres_even_while_stunned() {
    let mut game = Game::new();
    let player = game.player();
    let near = friend(&mut game, 7, START + Vec2::X * 2.5);
    let far = friend(&mut game, 8, START - Vec2::Y * 4.0);
    let stranger = game.guest(9, START - Vec2::X * 2.0);
    let goblin = game.dummy(ActorKind::Goblin, START + Vec2::Y * 2.0);
    let helmet = Place::Equipped(Slot::Helmet);
    game.inventory(player)
        .choose_spell(helmet, SpellId::Purification);
    game.steps(2);

    let pains = [
        StatusId::Stunned,
        StatusId::Cursed,
        StatusId::Hampered,
        StatusId::RunicBurning,
        StatusId::RunicWeakened,
    ];
    for who in [player, near, far, stranger] {
        afflict(&mut game, goblin, who, &pains);
    }
    afflict(&mut game, stranger, goblin, &pains);
    let ties = [StatusId::Silenced, StatusId::Rooted];
    afflict(&mut game, goblin, near, &ties);
    for who in [player, near, far, stranger, goblin] {
        assert!(is_stunned(&game, who));
    }

    // As who presses the key: a stun stops every other spell there.
    game.command(PlayerCommand::Cast {
        spell: SpellId::Purification,
        aim: Aim {
            point: START,
            second_point: None,
            unit: None,
        },
    });
    game.steps(2);
    for who in [player, near] {
        assert!(!is_stunned(&game, who));
        assert!(!has_debuffs(&game, who));
    }
    for who in [far, stranger, goblin] {
        assert!(is_stunned(&game, who));
        for pain in pains {
            assert!(game.has_status(who, pain.def()), "{pain:?}");
        }
    }
}

/// Someone who has used the last spell of the sword and waits for it, with
/// thirty seconds left.
fn waiting() -> (Game, Entity) {
    let mut game = Game::new();
    let player = game.player();
    game.cast(player, SpellId::RunicHush, START + Vec2::X, None);
    game.seconds(5.0);
    assert_near(wait_of(&game, player, SpellId::RunicHush), 30.0, 0.1);
    (game, player)
}

#[test]
fn a_whole_concentration_takes_ten_seconds_away_from_the_others() {
    let (mut game, player) = waiting();
    game.cast(player, SpellId::Concentration, START, None);
    game.steps(2);
    assert!(game.has::<Channeling>(player));
    game.seconds(1.8);
    assert!(game.has::<Channeling>(player));
    game.seconds(0.3);
    assert!(!game.has::<Channeling>(player));
    assert_near(wait_of(&game, player, SpellId::RunicHush), 20.0, 0.5);
}

#[test]
fn a_step_a_stun_or_a_stop_ends_the_concentration() {
    /// The last pulse still lasts this long.
    const TAIL: f64 = 0.3;
    let walk = |game: &mut Game, _| {
        game.command(PlayerCommand::MoveTo(START + Vec2::X * 3.0));
    };
    let stun = |game: &mut Game, player| {
        let goblin = game.dummy(ActorKind::Goblin, START + Vec2::Y * 5.0);
        game.steps(1);
        afflict(game, goblin, player, &[StatusId::Stunned]);
    };
    let stop = |game: &mut Game, _| game.command(PlayerCommand::Stop);
    let ends: [(&str, fn(&mut Game, Entity)); 3] = [("walk", walk), ("stun", stun), ("stop", stop)];
    for (name, end) in ends {
        let (mut game, player) = waiting();
        game.cast(player, SpellId::Concentration, START, None);
        game.seconds(1.0);
        assert!(game.has::<Channeling>(player), "{name}");
        end(&mut game, player);
        game.steps(2);
        assert!(!game.has::<Channeling>(player), "{name}");

        game.seconds(TAIL);
        let before = wait_of(&game, player, SpellId::RunicHush);
        assert!(before > 22.0, "{name}: {before}");
        game.seconds(1.0);
        let passed = before - wait_of(&game, player, SpellId::RunicHush);
        assert_near(passed, 1.0, 0.05);
    }
}

#[test]
fn the_bubble_protects_the_friends_inside_and_nobody_else() {
    let mut game = Game::new();
    let player = game.player();
    let inside = friend(&mut game, 7, START + Vec2::X * 4.5);
    let outside = friend(&mut game, 8, START + Vec2::Y * 7.0);
    let stranger = game.guest(9, START - Vec2::X * 2.0);
    let goblin = game.dummy(ActorKind::Goblin, START - Vec2::Y * 3.0);
    game.steps(1);
    game.cast(player, SpellId::Bubble, START, None);
    game.steps(3);
    let sheltered = StatusId::Sheltered.def();
    assert!(game.has_status(player, sheltered));
    assert!(game.has_status(inside, sheltered));
    for who in [outside, stranger, goblin] {
        assert!(!game.has_status(who, sheltered));
    }
    let bare = loss(&mut game, goblin, outside);
    let covered = loss(&mut game, goblin, inside);
    assert!(covered > 0.0 && covered < bare, "{covered} and {bare}");
    assert_near(loss(&mut game, goblin, stranger), bare, 0.01);
}

#[test]
fn the_bubble_stays_where_it_was_opened() {
    let mut game = Game::new();
    let player = game.player();
    let inside = friend(&mut game, 7, START + Vec2::X * 2.0);
    let late = friend(&mut game, 8, START + Vec2::Y * 12.0);
    game.cast(player, SpellId::Bubble, START, None);
    game.seconds(0.5);
    game.place(player, START + Vec2::X * 15.0);
    game.seconds(1.0);
    let sheltered = StatusId::Sheltered.def();
    assert!(game.has_status(inside, sheltered));
    assert!(!game.has_status(player, sheltered));
    assert!(!game.has_status(late, sheltered));

    game.place(late, START - Vec2::X * 2.0);
    game.seconds(4.0);
    for who in [inside, late] {
        assert!(game.has_status(who, sheltered));
    }
    game.seconds(1.5);
    for who in [inside, late] {
        assert!(!game.has_status(who, sheltered));
    }
}

#[test]
fn nothing_of_the_enemies_reaches_who_is_rolling() {
    let mut game = Game::new();
    let player = game.player();
    let goblin = game.dummy(ActorKind::Goblin, START + Vec2::Y * 2.0);
    game.steps(1);
    let pains = [StatusId::Stunned, StatusId::Cursed];
    game.cast(player, SpellId::Roll, START + Vec2::X, None);
    game.steps(1);
    for _ in 0..4 {
        game.seconds(0.1);
        assert_eq!(loss(&mut game, goblin, player), 0.0);
        afflict(&mut game, goblin, player, &pains);
        assert!(!has_debuffs(&game, player));
    }
    // On foot again.
    game.seconds(0.2);
    assert!(loss(&mut game, goblin, player) > 0.0);
    afflict(&mut game, goblin, player, &pains);
    assert!(is_stunned(&game, player));
    assert!(game.has_status(player, StatusId::Cursed.def()));
}

#[test]
fn a_roll_goes_through_the_fire_that_is_already_on_the_ground() {
    let mut game = Game::new();
    let player = game.player();
    let still = game.guest(9, START + Vec2::new(2.5, 1.0));
    let goblin = game.dummy(ActorKind::Goblin, START + Vec2::X * 7.5);
    game.steps(1);
    game.cast(goblin, SpellId::FirePool, START + Vec2::X * 2.5, None);
    game.seconds(0.6);
    let before = game.health(still);
    assert!(before < game.full_health(still), "the fire is burning");

    // The second pulse comes while the player is in the middle.
    game.cast(player, SpellId::Roll, START + Vec2::X * 5.0, None);
    game.seconds(0.45);
    assert!(game.health(still) < before);
    assert_eq!(game.health(player), game.full_health(player));
    assert!(!game.has_status(player, StatusId::Burning.def()));
}

#[test]
fn a_roll_avoids_the_blow_of_a_weapon() {
    let mut game = Game::new();
    let player = game.player();
    let rival = game.guest(9, START + Vec2::Y * 4.0);
    game.steps(2);
    // The bow, which strikes once a second.
    game.wield(rival, 0);
    let full = game.health(player);
    game.command_from(rival, PlayerCommand::Attack(player));
    for _ in 0..60 {
        game.steps(1);
        if game.health(player) < full {
            break;
        }
    }
    let before = game.health(player);
    assert!(before < full, "the first arrow");

    game.seconds(0.8);
    game.cast(player, SpellId::Roll, START + Vec2::X, None);
    game.seconds(0.4);
    assert_eq!(game.health(player), before);
    // It was ready all the time.
    game.seconds(0.2);
    assert!(game.health(player) < before);
}

#[test]
fn who_has_rolled_runs_faster_for_five_seconds() {
    let mut game = Game::new();
    let player = game.player();
    game.cast(player, SpellId::Roll, START + Vec2::X, None);
    game.seconds(0.6);
    assert_near(haste(&game, player), 1.3, 0.001);
    game.seconds(4.7);
    assert_near(haste(&game, player), 1.3, 0.001);
    game.seconds(0.5);
    assert_near(haste(&game, player), 1.0, 0.001);
}

#[test]
fn a_rush_gives_speed_and_a_third_off_the_waits_for_five_seconds() {
    let mut game = Game::new();
    let player = game.player();
    game.cast(player, SpellId::RunicHush, START + Vec2::X, None);
    game.steps(2);
    game.cast(player, SpellId::Rush, START, None);
    game.steps(2);
    assert_near(haste(&game, player), 1.8, 0.001);
    let before = wait_of(&game, player, SpellId::RunicHush);
    game.seconds(4.0);
    let passed = before - wait_of(&game, player, SpellId::RunicHush);
    assert_near(passed, 4.0 / 0.67, 0.05);

    game.seconds(1.2);
    assert_near(haste(&game, player), 1.0, 0.001);
    let before = wait_of(&game, player, SpellId::RunicHush);
    game.seconds(1.0);
    let passed = before - wait_of(&game, player, SpellId::RunicHush);
    assert_near(passed, 1.0, 0.05);
}
