//! The spells of the three weapons, with and without a rune.

mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::{ActorKind, Position, player::PlayerCommand},
    combat::{
        cast::{Channeling, Cooldowns},
        damage::Health,
        definition::{Dose, Targeting},
        spells::{SpellId, StatusId},
        stats::{Sheet, Stat},
        status::{Given, Statuses},
    },
    items::{
        catalog::{ItemId, Rune, Slot},
        inventory::{Inventory, Item, Place},
    },
    net::Controller,
    social::Party,
};

const SWORD: ItemId = ItemId::RunicSabre;
const BOW: ItemId = ItemId::RunicLongbow;
const STAFF: ItemId = ItemId::RunicRod;

/// Puts a runic weapon in hand, with the spell chosen on its key.
fn arm(game: &mut Game, who: Entity, weapon: ItemId, rune: Option<Rune>, spell: SpellId) {
    let mut item = Item::new(weapon);
    item.rune = rune;
    let hand = Place::Equipped(Slot::Weapon);
    let mut inventory = game.inventory(who);
    *inventory = Inventory::empty();
    assert!(inventory.put(hand, item));
    inventory.choose_spell(hand, spell);
    game.steps(2);
}

fn armed(weapon: ItemId, rune: Option<Rune>, spell: SpellId) -> (Game, Entity) {
    let mut game = Game::new();
    let player = game.player();
    arm(&mut game, player, weapon, rune, spell);
    (game, player)
}

/// A goblin without defence that nothing here can kill, east of the start.
fn target(game: &mut Game, east: f32, north: f32) -> Entity {
    let goblin = game.dummy(ActorKind::Goblin, START + Vec2::new(east, north));
    game.steps(1);
    let mut sheet = game.get::<Sheet>(goblin);
    sheet.0.physical_defence = 0.0;
    sheet.0.magic_defence = 0.0;
    game.set(goblin, sheet);
    let mut health = game.get::<Health>(goblin);
    health.max = 10_000.0;
    health.current = 10_000.0;
    game.set(goblin, health);
    goblin
}

/// Someone in the party of the player, without a will of their own.
fn ally(game: &mut Game, player: Entity, east: f32, north: f32) -> Entity {
    let ally = game.dummy(ActorKind::Player, START + Vec2::new(east, north));
    // Only who can be led by somebody counts as a member.
    game.set(ally, Controller(None));
    game.set(player, Party(1));
    game.set(ally, Party(1));
    game.steps(1);
    ally
}

/// Casts on a character, chosen or only in the way, whatever the spell asks.
fn cast_on(game: &mut Game, caster: Entity, rune: Option<Rune>, spell: SpellId, who: Entity) {
    let point = game.get::<Position>(who).0;
    let is_unit = matches!(spell.runic_def(rune).targeting, Targeting::Unit(_));
    game.cast(caster, spell, point, is_unit.then_some(who));
}

fn has(game: &Game, who: Entity, status: StatusId) -> bool {
    game.has_status(who, status.def())
}

fn lost(game: &Game, who: Entity) -> f32 {
    game.full_health(who) - game.health(who)
}

fn shield(game: &Game, who: Entity) -> f32 {
    game.get::<Statuses>(who).shield()
}

#[track_caller]
fn assert_close(value: f32, expected: f32) {
    assert!((value - expected).abs() < 0.5, "{value}, not {expected}");
}

/// Health that a goblin loses to one spell, without a rune.
fn dealt(weapon: ItemId, spell: SpellId, east: f32) -> f32 {
    let (mut game, player) = armed(weapon, None, spell);
    let goblin = target(&mut game, east, 0.0);
    cast_on(&mut game, player, None, spell, goblin);
    game.seconds(7.0);
    lost(&game, goblin)
}

#[test]
fn without_a_rune_swords_only_hurt() {
    assert_close(dealt(SWORD, SpellId::RunicStrike, 2.0), 90.0);
    assert_close(dealt(SWORD, SpellId::RunicSpin, 2.0), 55.0);
    assert_close(dealt(SWORD, SpellId::RunicOverhead, 2.0), 170.0);
    assert_close(dealt(SWORD, SpellId::RunicHush, 3.0), 240.0);
}

#[test]
fn without_a_rune_bows_only_hurt() {
    assert_close(dealt(BOW, SpellId::RunicFan, 4.0), 60.0);
    assert_close(dealt(BOW, SpellId::RunicArrow, 4.0), 70.0);
    assert_close(dealt(BOW, SpellId::RunicSkyArrow, 4.0), 160.0);
    assert_close(dealt(BOW, SpellId::RunicDemonArrow, 4.0), 230.0);
}

#[test]
fn without_a_rune_staffs_only_hurt() {
    assert_close(dealt(STAFF, SpellId::RunicOrb, 4.0), 85.0);
    // 30 for each of its four seconds.
    assert_close(dealt(STAFF, SpellId::RunicCircle, 4.0), 120.0);
    assert_close(dealt(STAFF, SpellId::RunicBarrier, 1.5), 130.0);
    assert_close(dealt(STAFF, SpellId::RunicMeteor, 4.0), 280.0);
    // Three blows of 25, and three circles that strike three times for 16.
    assert_close(dealt(STAFF, SpellId::RunicFireArt, 4.0), 219.0);
}

#[test]
fn bows_and_swords_never_make_one_wait() {
    use SpellId::*;
    for spell in [
        RunicStrike,
        RunicSpin,
        RunicOverhead,
        RunicDance,
        RunicHush,
        RunicFan,
        RunicArrow,
        RunicSkyArrow,
        RunicExplosiveArrows,
        RunicDemonArrow,
    ] {
        assert_eq!(spell.runic_def(None).cast_time, 0.0, "{spell:?}");
        // Only a Q that heals takes its time: it comes back sooner.
        let holy = spell.runic_def(Some(Rune::Holy));
        let is_q = spell.runic_def(None).mana == 0.0;
        assert!(holy.cast_time == 0.0 || is_q, "{spell:?}");
    }
}

#[test]
fn only_a_q_that_helps_allies_costs_mana() {
    use SpellId::*;
    for (spell, arcane) in [
        (RunicStrike, 4.0),
        (RunicSpin, 4.0),
        (RunicFan, 4.0),
        (RunicArrow, 0.0),
        (RunicOrb, 4.0),
    ] {
        assert_eq!(spell.runic_def(Some(Rune::Arcane)).mana, arcane);
        assert_eq!(spell.runic_def(Some(Rune::Holy)).mana, 6.0);
        assert_eq!(spell.runic_def(Some(Rune::Fire)).mana, 0.0);
        assert_eq!(spell.runic_def(Some(Rune::Stone)).mana, 0.0);
        assert_eq!(spell.runic_def(None).mana, 0.0);
    }
}

/// The healer, the tank and the support leave the damage to the fire.
#[test]
fn fire_hurts_more_than_every_other_rune() {
    let damage = |spell: SpellId, rune| -> f32 {
        let def = spell.runic_def(Some(rune));
        def.effects()
            .filter_map(|effect| match effect.kind {
                drago_rules::combat::definition::EffectKind::Damage(damage) => Some(damage),
                _ => None,
            })
            .sum()
    };
    for &spell in SpellId::ALL.iter().filter(|spell| spell.is_runic()) {
        let fire = damage(spell, Rune::Fire);
        for rune in [Rune::Stone, Rune::Holy, Rune::Arcane] {
            let other = damage(spell, rune);
            assert!(other <= fire / 2.0, "{spell:?} {rune:?}: {other} of {fire}");
        }
    }
}

#[test]
fn the_fan_takes_everybody_in_front_and_slows_them() {
    let spell = SpellId::RunicFan;
    let (mut game, player) = armed(BOW, None, spell);
    let front = [(4.0, 0.0), (5.0, 1.5), (5.0, -1.5)].map(|(x, y)| target(&mut game, x, y));
    let behind = target(&mut game, -3.0, 0.0);
    game.cast(player, spell, START + Vec2::X * 5.0, None);
    game.steps(3);
    for goblin in front {
        assert_close(lost(&game, goblin), 60.0);
        let speed = game.get::<Statuses>(goblin).multiplier(Stat::Speed);
        assert!((speed - 0.7).abs() < 0.01);
    }
    assert_eq!(lost(&game, behind), 0.0);
    game.seconds(1.1);
    assert!(!has(&game, front[0], StatusId::Hampered));
}

#[test]
fn a_piercing_arrow_goes_through_and_opens_the_armour_three_times() {
    let spell = SpellId::RunicArrow;
    let (mut game, player) = armed(BOW, None, spell);
    let near = target(&mut game, 3.0, 0.0);
    let far = target(&mut game, 6.0, 0.0);
    let riddled = StatusId::Riddled.def();
    for expected in [1, 2, 3] {
        game.cast(player, spell, START + Vec2::X * 5.0, None);
        game.seconds(0.5);
        for goblin in [near, far] {
            let level = game.get::<Statuses>(goblin).level_of(riddled);
            assert_eq!(level, expected);
        }
        game.set(player, Cooldowns::of_keys());
    }
    game.cast(player, spell, START + Vec2::X * 5.0, None);
    game.seconds(0.5);
    let statuses = game.get::<Statuses>(near);
    assert_eq!(statuses.level_of(riddled), 3);
    for school in [
        drago_rules::combat::definition::School::Physical,
        drago_rules::combat::definition::School::Magic,
    ] {
        assert!((statuses.defence_multiplier(school) - 0.91).abs() < 0.001);
    }
    game.seconds(5.0);
    assert!(!has(&game, near, StatusId::Riddled));
}

#[test]
fn the_sky_arrow_stuns_around_the_point_for_two_seconds() {
    let spell = SpellId::RunicSkyArrow;
    let (mut game, player) = armed(BOW, None, spell);
    let under = target(&mut game, 5.0, 0.0);
    let beside = target(&mut game, 5.0, 2.5);
    let outside = target(&mut game, 5.0, 5.0);
    game.cast(player, spell, START + Vec2::X * 5.0, None);
    game.seconds(0.3);
    for goblin in [under, beside] {
        assert_close(lost(&game, goblin), 160.0);
        assert!(game.get::<Statuses>(goblin).is_stunned());
    }
    assert_eq!(lost(&game, outside), 0.0);
    game.seconds(1.7);
    assert!(game.get::<Statuses>(under).is_stunned());
    game.seconds(0.4);
    assert!(!game.get::<Statuses>(under).is_stunned());
}

#[test]
fn explosive_arrows_burst_ten_times() {
    let (mut game, player) = armed(BOW, None, SpellId::RunicExplosiveArrows);
    let struck = target(&mut game, 4.0, 0.0);
    // Out of the cone of the arrows, near who they strike.
    let near = target(&mut game, 4.0, 4.5);
    game.cast(player, SpellId::RunicExplosiveArrows, START, None);
    game.steps(3);
    for shot in 1..=11 {
        // Fresh keys, but the arrows stay the same.
        game.set(player, Cooldowns::of_keys());
        game.cast(player, SpellId::RunicFan, START + Vec2::X * 4.0, None);
        game.seconds(0.7);
        assert_close(lost(&game, near), 20.0 * shot.min(10) as f32);
    }
    assert!(lost(&game, struck) > lost(&game, near));
    assert!(!has(&game, player, StatusId::RunicPlainExplosive));
}

#[test]
fn a_demon_arrow_gains_strength_as_it_goes_through() {
    let spell = SpellId::RunicDemonArrow;
    let (mut game, player) = armed(BOW, None, spell);
    let line: Vec<_> = (0..6)
        .map(|place| target(&mut game, 1.5 + 1.2 * place as f32, 0.0))
        .collect();
    // One tile aside: the arrow is two tiles wide.
    let aside = target(&mut game, 9.0, 1.0);
    game.cast(player, spell, START + Vec2::X * 9.0, None);
    game.seconds(0.9);
    let expected = [230.0, 264.5, 299.0, 460.0, 460.0, 460.0];
    for (who, expected) in line.into_iter().zip(expected) {
        assert_close(lost(&game, who), expected);
    }
    assert_close(lost(&game, aside), 460.0);
}

#[test]
fn an_overhead_slash_stuns_everybody_it_hits() {
    let spell = SpellId::RunicOverhead;
    let (mut game, player) = armed(SWORD, None, spell);
    let hit = [target(&mut game, 1.5, 0.0), target(&mut game, 3.5, 0.0)];
    let behind = target(&mut game, -2.5, 0.0);
    game.cast(player, spell, START + Vec2::X * 3.0, None);
    game.steps(3);
    for goblin in hit {
        assert!(game.get::<Statuses>(goblin).is_stunned());
    }
    assert!(!game.get::<Statuses>(behind).is_stunned());
}

#[test]
fn the_dance_runs_forward_and_strikes_three_times() {
    let spell = SpellId::RunicDance;
    let (mut game, player) = armed(SWORD, None, spell);
    // Beside the middle of the way: each turn reaches it.
    let goblin = target(&mut game, 2.7, 1.2);
    game.cast(player, spell, START + Vec2::X * 5.0, None);
    game.seconds(0.2);
    assert!(game.has::<Channeling>(player));
    game.seconds(1.0);
    let run = game.get::<Position>(player).0.x - START.x;
    assert!((5.5..6.5).contains(&run), "{run}");
    assert!(lost(&game, goblin) >= 119.5, "{}", lost(&game, goblin));
}

#[test]
fn a_stun_stops_the_dance_and_its_run() {
    let spell = SpellId::RunicDance;
    let (mut game, player) = armed(SWORD, None, spell);
    let goblin = target(&mut game, 2.0, 1.2);
    game.cast(player, spell, START + Vec2::X * 5.0, None);
    game.seconds(0.2);
    game.apply(player, StatusId::Stunned.def());
    game.seconds(1.0);
    assert!(!game.has::<Channeling>(player));
    assert_close(lost(&game, goblin), 60.0);
    let run = game.get::<Position>(player).0.x - START.x;
    assert!(run < 2.5, "{run}");
}

#[test]
fn a_hush_silences_everybody_in_front() {
    let spell = SpellId::RunicHush;
    let (mut game, player) = armed(SWORD, None, spell);
    let hit = [target(&mut game, 3.0, 0.0), target(&mut game, 3.0, 2.5)];
    game.cast(player, spell, START + Vec2::X * 3.0, None);
    game.steps(3);
    for goblin in hit {
        assert!(game.get::<Statuses>(goblin).is_silenced());
    }
    game.seconds(2.1);
    assert!(!game.get::<Statuses>(hit[0]).is_silenced());
}

#[test]
fn the_ball_only_goes_to_who_was_chosen() {
    let spell = SpellId::RunicOrb;
    let (mut game, player) = armed(STAFF, Some(Rune::Fire), spell);
    let near = target(&mut game, 3.0, 0.0);
    let chosen = target(&mut game, 6.0, 0.0);
    cast_on(&mut game, player, Some(Rune::Fire), spell, chosen);
    game.seconds(0.9);
    assert!(lost(&game, chosen) > 200.0);
    assert_eq!(lost(&game, near), 0.0);
}

#[test]
fn a_holy_ball_heals_a_friend_and_never_an_enemy() {
    let (rune, spell) = (Some(Rune::Holy), SpellId::RunicOrb);
    let (mut game, player) = armed(STAFF, rune, spell);
    let friend = ally(&mut game, player, 4.0, 0.0);
    let goblin = target(&mut game, 0.0, 4.0);
    game.set_health(friend, 100.0);
    cast_on(&mut game, player, rune, spell, goblin);
    game.seconds(1.0);
    assert_eq!(lost(&game, goblin), 0.0);
    cast_on(&mut game, player, rune, spell, friend);
    game.seconds(1.0);
    assert!(game.health(friend) >= 370.0, "{}", game.health(friend));
}

#[test]
fn a_circle_stays_four_seconds_and_no_longer() {
    let spell = SpellId::RunicCircle;
    let (mut game, player) = armed(STAFF, None, spell);
    let goblin = target(&mut game, 4.0, 2.0);
    game.cast(player, spell, START + Vec2::X * 4.0, None);
    game.seconds(5.0);
    let after = lost(&game, goblin);
    assert_close(after, 120.0);
    let late = target(&mut game, 4.0, 0.0);
    game.seconds(2.0);
    assert_eq!(lost(&game, late), 0.0);
}

#[test]
fn a_holy_circle_is_larger_and_heals() {
    let reach = |rune| {
        let steps = SpellId::RunicCircle.runic_def(rune).steps;
        steps[0].shape
    };
    assert_ne!(reach(Some(Rune::Holy)), reach(None));

    let (rune, spell) = (Some(Rune::Holy), SpellId::RunicCircle);
    let (mut game, player) = armed(STAFF, rune, spell);
    // Outside of the circle of the other runes.
    let friend = ally(&mut game, player, 4.0, 3.9);
    game.set_health(friend, 100.0);
    game.cast(player, spell, START + Vec2::X * 4.0, None);
    game.seconds(5.0);
    assert!(game.health(friend) >= 440.0, "{}", game.health(friend));
}

#[test]
fn an_arcane_circle_shields_at_once_and_leaves_nothing_on_the_ground() {
    let (rune, spell) = (Some(Rune::Arcane), SpellId::RunicCircle);
    let (mut game, player) = armed(STAFF, rune, spell);
    let friend = ally(&mut game, player, 4.0, 1.0);
    let goblin = target(&mut game, 4.0, -1.0);
    game.cast(player, spell, START + Vec2::X * 4.0, None);
    game.steps(3);
    assert!(shield(&game, friend) >= 160.0);
    assert_eq!(shield(&game, goblin), 0.0);
    assert_close(lost(&game, goblin), 70.0);
    let stun = Dose::new(StatusId::Stunned.def());
    assert_eq!(game.give(friend, goblin, stun, 90), Given::Refused);

    // Who comes later finds nothing.
    let late = ally(&mut game, player, 5.0, 0.0);
    game.seconds(1.5);
    assert_eq!(shield(&game, late), 0.0);
    assert_close(lost(&game, goblin), 70.0);
    // Without the shield, stuns work again.
    game.seconds(2.0);
    assert_eq!(game.give(friend, goblin, stun, 91), Given::Added);
}

#[test]
fn a_wall_burns_who_crosses_it_only_once() {
    let spell = SpellId::RunicBarrier;
    let (mut game, player) = armed(STAFF, None, spell);
    let goblin = target(&mut game, 5.0, 0.0);
    game.cast(player, spell, START + Vec2::X * 3.0, None);
    game.seconds(1.5);
    assert_eq!(lost(&game, goblin), 0.0);
    for _ in 0..2 {
        game.place(goblin, START + Vec2::X * 1.5);
        game.seconds(0.6);
        assert_close(lost(&game, goblin), 130.0);
        game.place(goblin, START + Vec2::X * 5.0);
        game.seconds(0.3);
    }
}

#[test]
fn fire_art_opens_its_circles_under_who_walks_away() {
    let spell = SpellId::RunicFireArt;
    let (mut game, player) = armed(STAFF, None, spell);
    let goblin = target(&mut game, 3.0, 0.0);
    // Never touched by the eye of the mage, only by the circles.
    let first = target(&mut game, 3.0, 2.5);
    let second = target(&mut game, 3.0, -7.0);
    cast_on(&mut game, player, None, spell, goblin);
    let cast = f64::from(spell.def().cast_time);
    game.seconds(cast + 0.3);
    assert!(game.has::<Channeling>(player));
    game.place(goblin, START + Vec2::new(3.0, -5.0));
    game.seconds(5.5);
    assert!(lost(&game, first) > 0.0, "the first circle");
    assert!(lost(&game, second) > 0.0, "the circles after it");
}

#[test]
fn a_silence_stops_fire_art_but_not_the_circles_already_open() {
    let spell = SpellId::RunicFireArt;
    let (mut game, player) = armed(STAFF, None, spell);
    let goblin = target(&mut game, 4.0, 0.0);
    cast_on(&mut game, player, None, spell, goblin);
    let cast = f64::from(spell.def().cast_time);
    game.seconds(cast + 0.3);
    game.apply(player, StatusId::Silenced.def());
    game.seconds(6.0);
    assert!(!game.has::<Channeling>(player));
    // One blow, and the three strikes of one circle.
    assert_close(lost(&game, goblin), 25.0 + 48.0);
}

#[test]
fn stone_makes_a_tank_harder_to_kill_with_each_blow() {
    let (rune, spell) = (Some(Rune::Stone), SpellId::RunicStrike);
    let (mut game, player) = armed(SWORD, rune, spell);
    let goblin = target(&mut game, 2.0, 0.0);
    cast_on(&mut game, player, rune, spell, goblin);
    game.steps(3);
    let taken = game.get::<Statuses>(player).taken_multiplier();
    assert!((taken - 0.9).abs() < 0.001, "{taken}");
    let dealt = game.get::<Statuses>(goblin).multiplier(Stat::Damage);
    assert!((dealt - 0.85).abs() < 0.001, "{dealt}");
}

#[test]
fn the_marks_of_two_casters_do_not_add_up() {
    let mut game = Game::new();
    let player = game.player();
    let other = game.guest(7, START + Vec2::X * 5.0);
    let goblin = target(&mut game, 2.0, 0.0);
    let mark = Dose::new(StatusId::ArcaneMark.def());
    assert_eq!(game.give(goblin, player, mark, 1), Given::Added);
    assert_eq!(game.give(goblin, other, mark, 2), Given::Renewed);
    let statuses = game.get::<Statuses>(goblin);
    assert_eq!(statuses.level_of(mark.def), 1);
    assert!((statuses.taken_multiplier() - 1.08).abs() < 0.001);
}

/// With the button of the walk held down.
#[test]
fn an_instant_spell_does_not_stop_the_walk() {
    for (weapon, spell) in [
        (SWORD, SpellId::RunicSpin),
        (SWORD, SpellId::RunicOverhead),
        (BOW, SpellId::RunicFan),
        (BOW, SpellId::RunicArrow),
        (BOW, SpellId::RunicSkyArrow),
    ] {
        let (mut game, player) = armed(weapon, None, spell);
        let goal = START + Vec2::X * 10.0;
        game.command(PlayerCommand::MoveTo(goal));
        game.seconds(0.3);
        let before = game.get::<Position>(player).0;
        game.cast(player, spell, START + Vec2::X * 3.0, None);
        for _ in 0..30 {
            game.command(PlayerCommand::KeepMoving(goal));
            game.steps(1);
        }
        assert!(!game.get::<Cooldowns>(player).is_ready(spell), "{spell:?}");
        let walked = game.get::<Position>(player).0.distance(before);
        assert!(walked > 1.0, "{spell:?}: {walked}");
    }
}
