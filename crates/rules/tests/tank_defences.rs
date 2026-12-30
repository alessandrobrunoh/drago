//! What keeps people standing through an engage: the aura, the circles, the
//! phalanx and the block of ice.

mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::{ActorKind, Position, player::PlayerCommand},
    combat::{
        cast::{Channeling, Cooldowns},
        damage::Health,
        definition::{Dose, EffectKind},
        shove::Shove,
        spells::{SpellId, StatusId},
        status::{Given, Statuses},
    },
    items::{
        catalog::{ItemId, Slot},
        inventory::{Inventory, Item, Place},
    },
    social::Party,
};

/// Puts on an item, and nothing else, with one of its spells on its key.
fn wear(game: &mut Game, who: Entity, slot: Slot, item: ItemId, spell: SpellId) {
    let place = Place::Equipped(slot);
    let mut inventory = game.inventory(who);
    *inventory = Inventory::empty();
    assert!(inventory.put(place, Item::new(item)));
    inventory.choose_spell(place, spell);
    game.steps(2);
}

/// The single player with the plate helmet and the aura on its key.
fn aura_tank() -> (Game, Entity) {
    let mut game = Game::new();
    let player = game.player();
    wear(
        &mut game,
        player,
        Slot::Helmet,
        ItemId::PlateHelmet,
        SpellId::DauntingAura,
    );
    (game, player)
}

fn press(game: &mut Game, who: Entity, spell: SpellId, point: Vec2) {
    game.cast(who, spell, point, None);
    game.steps(2);
}

/// A character of the players' own party, without a will of its own.
fn ally(game: &mut Game, position: Vec2) -> Entity {
    let ally = game.dummy(ActorKind::Player, position);
    game.set(ally, Party(1));
    game.steps(1);
    ally
}

/// A goblin that nothing here can kill.
fn goblin(game: &mut Game, position: Vec2) -> Entity {
    let goblin = game.dummy(ActorKind::Goblin, position);
    game.steps(1);
    let mut health = game.get::<Health>(goblin);
    health.max = 10_000.0;
    health.current = 10_000.0;
    game.set(goblin, health);
    goblin
}

/// Health that one blow of `author` takes from `target`, which gets it back.
fn blow(game: &mut Game, author: Entity, target: Entity) -> f32 {
    let before = game.health(target);
    game.hit(author, SpellId::Slash, &[target], 40.0);
    let lost = before - game.health(target);
    game.set_health(target, before);
    lost
}

fn level(game: &Game, who: Entity, status: StatusId) -> u8 {
    game.get::<Statuses>(who).level_of(status.def())
}

fn cooldown(game: &Game, who: Entity, spell: SpellId) -> f32 {
    game.get::<Cooldowns>(who).remaining(spell)
}

fn is_on(game: &Game, who: Entity, spell: SpellId) -> bool {
    game.get::<Cooldowns>(who).is_on(spell)
}

#[test]
fn enemies_in_the_aura_deal_half_the_damage_and_those_outside_do_not() {
    let (mut game, player) = aura_tank();
    let near = goblin(&mut game, START + Vec2::X * 2.0);
    let far = goblin(&mut game, START + Vec2::X * 8.0);
    let full = blow(&mut game, near, player);
    assert!(full > 0.0);

    press(&mut game, player, SpellId::DauntingAura, START);
    assert!((blow(&mut game, near, player) - full / 2.0).abs() < 0.01);
    assert!((blow(&mut game, far, player) - full).abs() < 0.01);
}

#[test]
fn two_auras_do_not_add_up() {
    let (mut game, player) = aura_tank();
    game.set(player, Party(1));
    let other = game.guest(7, START + Vec2::X * 2.0);
    game.set(other, Party(1));
    game.steps(2);
    wear(
        &mut game,
        other,
        Slot::Helmet,
        ItemId::PlateHelmet,
        SpellId::DauntingAura,
    );
    let enemy = goblin(&mut game, START + Vec2::X);
    let full = blow(&mut game, enemy, player);
    press(&mut game, player, SpellId::DauntingAura, START);
    press(&mut game, other, SpellId::DauntingAura, START);
    game.seconds(1.0);
    assert_eq!(level(&game, enemy, StatusId::Cowed), 1);
    assert!((blow(&mut game, enemy, player) - full / 2.0).abs() < 0.01);
}

#[test]
fn a_toggle_ends_with_its_time_and_its_cooldown_starts_then() {
    let (mut game, player) = aura_tank();
    press(&mut game, player, SpellId::DauntingAura, START);
    game.seconds(5.7);
    assert!(is_on(&game, player, SpellId::DauntingAura));
    assert_eq!(cooldown(&game, player, SpellId::DauntingAura), 0.0);
    game.seconds(0.5);
    assert!(!is_on(&game, player, SpellId::DauntingAura));
    assert!(cooldown(&game, player, SpellId::DauntingAura) > 24.5);
}

#[test]
fn the_aura_of_a_helmet_survives_a_change_of_weapon() {
    let (mut game, player) = aura_tank();
    press(&mut game, player, SpellId::DauntingAura, START);
    let hand = Place::Equipped(Slot::Weapon);
    assert!(
        game.inventory(player)
            .put(hand, Item::new(ItemId::WoodenSword))
    );
    game.seconds(1.0);
    assert!(is_on(&game, player, SpellId::DauntingAura));
}

#[test]
fn the_consecrated_ground_stays_where_it_was_put() {
    let mut game = Game::new();
    let caster = ally(&mut game, START);
    let friend = ally(&mut game, START + Vec2::X * 2.0);
    press(&mut game, caster, SpellId::HallowedGround, START);
    assert_eq!(level(&game, friend, StatusId::Consecrated), 1);

    game.place(caster, START + Vec2::Y * 15.0);
    game.seconds(2.0);
    assert_eq!(level(&game, friend, StatusId::Consecrated), 1);
    assert_eq!(level(&game, caster, StatusId::Consecrated), 0);

    game.seconds(5.0);
    assert_eq!(level(&game, friend, StatusId::Consecrated), 0);
}

#[test]
fn one_caster_gives_one_stack_of_the_phalanx_and_four_give_three() {
    let mut game = Game::new();
    let friend = ally(&mut game, START);
    let casters: Vec<_> = [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y]
        .into_iter()
        .map(|side| ally(&mut game, START + side * 2.0))
        .collect();
    press(&mut game, casters[0], SpellId::Phalanx, START);
    game.seconds(1.6);
    assert_eq!(level(&game, friend, StatusId::PhalanxGuard), 1);

    for &caster in &casters[1..] {
        press(&mut game, caster, SpellId::Phalanx, START);
    }
    game.seconds(1.0);
    assert_eq!(level(&game, friend, StatusId::PhalanxGuard), 3);
}

#[test]
fn a_stack_of_the_phalanx_goes_away_with_its_caster() {
    let mut game = Game::new();
    let friend = ally(&mut game, START);
    let first = ally(&mut game, START + Vec2::X * 2.0);
    let second = ally(&mut game, START - Vec2::X * 2.0);
    press(&mut game, first, SpellId::Phalanx, START);
    press(&mut game, second, SpellId::Phalanx, START);
    game.seconds(1.0);
    assert_eq!(level(&game, friend, StatusId::PhalanxGuard), 2);

    game.apply(second, StatusId::Stunned.def());
    game.seconds(0.8);
    assert_eq!(level(&game, friend, StatusId::PhalanxGuard), 1);
}

#[test]
fn the_phalanx_moves_with_its_caster_and_waits_from_the_press() {
    let mut game = Game::new();
    let caster = ally(&mut game, START);
    let friend = ally(&mut game, START + Vec2::Y * 12.0);
    press(&mut game, caster, SpellId::Phalanx, START);
    assert!(game.has::<Channeling>(caster));
    assert!(cooldown(&game, caster, SpellId::Phalanx) > 29.9);
    assert_eq!(level(&game, friend, StatusId::PhalanxGuard), 0);

    game.place(caster, START + Vec2::Y * 11.0);
    game.seconds(0.6);
    assert_eq!(level(&game, friend, StatusId::PhalanxGuard), 1);

    game.seconds(4.6);
    assert!(!game.has::<Channeling>(caster));
    assert!(cooldown(&game, caster, SpellId::Phalanx) < 25.0);
}

#[test]
fn nobody_stuns_or_pulls_who_stands_in_the_sanctuary() {
    let mut game = Game::new();
    let caster = ally(&mut game, START);
    let point = START + Vec2::X * 5.0;
    let friend = ally(&mut game, point);
    let enemy = goblin(&mut game, point + Vec2::Y * 4.0);
    press(&mut game, caster, SpellId::RunicSanctuary, point);
    game.seconds(0.6);
    assert_eq!(level(&game, friend, StatusId::Steadfast), 1);

    assert_eq!(game.apply(friend, StatusId::Stunned.def()), Given::Refused);
    game.affect(enemy, friend, EffectKind::Pull(2.0));
    game.steps(5);
    assert!(!game.has::<Shove>(friend));
    assert_eq!(game.get::<Position>(friend).0, point);
}

#[test]
fn the_sanctuary_holds_ten_at_most() {
    let mut game = Game::new();
    let caster = ally(&mut game, START);
    let point = START + Vec2::X * 6.0;
    let friends: Vec<_> = (0..12)
        .map(|index| {
            let side = Vec2::from_angle(index as f32 * 0.5);
            ally(&mut game, point + side * 2.0)
        })
        .collect();
    press(&mut game, caster, SpellId::RunicSanctuary, point);
    game.seconds(1.6);
    let held = friends
        .iter()
        .filter(|&&who| level(&game, who, StatusId::Steadfast) > 0)
        .count();
    assert_eq!(held, 10);
}

#[test]
fn nothing_hurts_heals_or_holds_who_is_in_the_ice() {
    let mut game = Game::new();
    let caster = ally(&mut game, START);
    let friend = ally(&mut game, START + Vec2::X * 2.0);
    let enemy = goblin(&mut game, START + Vec2::Y * 3.0);
    game.set_health(caster, game.full_health(caster) - 30.0);
    press(&mut game, caster, SpellId::IceBlock, START);
    assert_eq!(level(&game, caster, StatusId::IceBound), 1);
    let health = game.health(caster);

    assert_eq!(blow(&mut game, enemy, caster), 0.0);
    game.affect(friend, caster, EffectKind::Heal(20.0));
    assert_eq!(game.health(caster), health);
    for status in [StatusId::Stunned, StatusId::Consecrated, StatusId::Burning] {
        assert_eq!(game.apply(caster, status.def()), Given::Refused);
    }
    game.affect(enemy, caster, EffectKind::Pull(2.0));
    game.steps(5);
    assert!(!game.has::<Shove>(caster));
    assert_eq!(game.get::<Position>(caster).0, START);
}

#[test]
fn what_already_burned_does_nothing_in_the_ice() {
    let mut game = Game::new();
    let player = game.player();
    let enemy = goblin(&mut game, START + Vec2::X * 2.0);
    game.give(enemy, player, Dose::new(StatusId::Burning.def()), 1);
    game.seconds(1.1);
    assert!(game.health(enemy) < game.full_health(enemy));

    game.apply(enemy, StatusId::IceBound.def());
    let health = game.health(enemy);
    game.seconds(2.0);
    assert!(game.health(enemy) >= health);
}

#[test]
fn who_is_in_the_ice_takes_no_orders_until_it_melts() {
    let mut game = Game::new();
    let player = game.player();
    wear(
        &mut game,
        player,
        Slot::Helmet,
        ItemId::IceHelmet,
        SpellId::IceBlock,
    );
    let at = game.get::<Position>(player).0;
    press(&mut game, player, SpellId::IceBlock, at);
    assert!(game.has::<Channeling>(player));

    game.command(PlayerCommand::MoveTo(START + Vec2::X * 5.0));
    game.command(PlayerCommand::Stop);
    press(&mut game, player, SpellId::Sprint, START);
    game.seconds(1.0);
    assert!(game.has::<Channeling>(player));
    assert_eq!(game.get::<Position>(player).0, at);
    assert_eq!(cooldown(&game, player, SpellId::Sprint), 0.0);

    game.seconds(3.2);
    assert!(!game.has::<Channeling>(player));
    assert_eq!(level(&game, player, StatusId::IceBound), 0);
    game.command(PlayerCommand::MoveTo(START + Vec2::X * 5.0));
    game.seconds(1.0);
    assert!(game.get::<Position>(player).0.x > START.x + 1.0);
}
