mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::{ActorKind, Position, player::PlayerCommand},
    combat::{
        cast::{Casting, Cooldowns},
        damage::Health,
        definition::{Dose, EffectKind},
        mana::Mana,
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

fn has(game: &Game, who: Entity, status: StatusId) -> bool {
    game.has_status(who, status.def())
}

fn lost(game: &Game, who: Entity) -> f32 {
    (game.full_health(who) - game.health(who)).round()
}

fn cooldown(game: &Game, who: Entity, spell: SpellId) -> f32 {
    game.get::<Cooldowns>(who).remaining(spell)
}

fn mana(game: &Game, who: Entity) -> f32 {
    game.get::<Mana>(who).current
}

fn set_mana(game: &mut Game, who: Entity, current: f32) {
    let mut mana = game.get::<Mana>(who);
    mana.current = current;
    game.set(who, mana);
}

/// Health that a goblin loses to one spell.
fn dealt(weapon: ItemId, rune: Option<Rune>, spell: SpellId, east: f32) -> f32 {
    let (mut game, player) = armed(weapon, rune, spell);
    let goblin = target(&mut game, east, 0.0);
    game.cast(player, spell, START + Vec2::X * east, None);
    game.seconds(6.0);
    lost(&game, goblin)
}

#[test]
fn without_a_rune_swords_only_hurt() {
    let sabre = ItemId::RunicSabre;
    assert_eq!(dealt(sabre, None, SpellId::RunicSlice, 2.0), 30.0);
    assert_eq!(dealt(sabre, None, SpellId::RunicThrust, 3.0), 50.0);
    assert_eq!(dealt(sabre, None, SpellId::RunicOverhead, 2.0), 90.0);
}

#[test]
fn without_a_rune_bows_only_hurt() {
    let bow = ItemId::RunicRecurve;
    assert_eq!(dealt(bow, None, SpellId::RunicArrow, 4.0), 22.0);
    assert_eq!(dealt(bow, None, SpellId::RunicFan, 4.0), 48.0);
    assert_eq!(dealt(bow, None, SpellId::RunicDragonArrow, 4.0), 125.0);
}

#[test]
fn without_a_rune_staffs_only_hurt() {
    let rod = ItemId::RunicRod;
    assert_eq!(dealt(rod, None, SpellId::RunicOrb, 4.0), 25.0);
    // 17 for each of its five seconds.
    assert_eq!(dealt(rod, None, SpellId::RunicCircle, 4.0), 85.0);
    assert_eq!(
        dealt(ItemId::RunicCrook, None, SpellId::RunicGrip, 4.0),
        130.0
    );
}

#[test]
fn only_a_normal_q_that_helps_allies_costs_mana() {
    for (spell, arcane) in [
        (SpellId::RunicSlice, 0.0),
        (SpellId::RunicArrow, 0.0),
        (SpellId::RunicOrb, 4.0),
        (SpellId::RunicSpark, 4.0),
    ] {
        assert_eq!(spell.runic_def(Some(Rune::Arcane)).mana, arcane);
        assert_eq!(spell.runic_def(Some(Rune::Holy)).mana, 4.0);
        assert_eq!(spell.runic_def(Some(Rune::Fire)).mana, 0.0);
        assert_eq!(spell.runic_def(Some(Rune::Stone)).mana, 0.0);
        assert_eq!(spell.runic_def(None).mana, 0.0);
    }
}

#[test]
fn an_arcane_wave_takes_the_buffs_away() {
    for (rune, damage, is_kept) in [(Rune::Arcane, 55.0, false), (Rune::Fire, 170.0, true)] {
        let spell = SpellId::RunicWave;
        let (mut game, player) = armed(ItemId::RunicSabre, Some(rune), spell);
        let goblin = target(&mut game, 3.0, 0.0);
        game.apply(goblin, StatusId::Hasted.def());
        game.cast(player, spell, START + Vec2::X * 3.0, None);
        game.seconds(0.5);
        assert_eq!(lost(&game, goblin), damage);
        assert_eq!(has(&game, goblin, StatusId::Hasted), is_kept, "{rune:?}");
    }
}

#[test]
fn an_arcane_grip_silences_and_never_stuns() {
    let spell = SpellId::RunicGrip;
    let (mut game, player) = armed(ItemId::RunicCrook, Some(Rune::Arcane), spell);
    let goblin = target(&mut game, 4.0, 0.0);
    game.apply(goblin, StatusId::Hasted.def());
    game.cast(player, spell, START + Vec2::X * 4.0, None);
    let mut silenced = 0;
    for step in 0..240 {
        game.steps(1);
        let statuses = game.get::<Statuses>(goblin);
        assert!(!statuses.is_stunned());
        silenced += usize::from(statuses.is_silenced());
        // Well before it would end by itself.
        if step == 90 {
            assert!(!has(&game, goblin, StatusId::Hasted));
        }
    }
    // 1.7 seconds.
    assert!((100..=104).contains(&silenced), "{silenced} steps");
    assert_eq!(lost(&game, goblin), 85.0);
}

#[test]
fn an_arcane_corridor_speeds_allies_and_slows_enemies() {
    let spell = SpellId::RunicCataclysm;
    let (mut game, player) = armed(ItemId::RunicRod, Some(Rune::Arcane), spell);
    let goblin = target(&mut game, 5.0, 0.0);
    let friend = ally(&mut game, player, 7.0, 0.0);
    let speed = |game: &Game, who| game.get::<Statuses>(who).multiplier(Stat::Speed);
    game.cast(player, spell, START + Vec2::X * 3.0, None);
    // The blow comes 1.1 s after the order, the first pulse half a second later.
    game.seconds(1.4);
    assert_eq!(lost(&game, goblin), 80.0);
    assert_eq!(lost(&game, friend), 0.0);
    // The second look is after the three seconds of the other runes.
    for wait in [0.6, 4.0] {
        game.seconds(wait);
        assert!((speed(&game, friend) - 1.35).abs() < 0.01);
        assert!((speed(&game, goblin) - 0.7).abs() < 0.01);
        assert!(!has(&game, friend, StatusId::ArcaneDrag));
        assert!(!has(&game, goblin, StatusId::ArcaneCurrent));
    }
    // It pulses until 7.1 s, and the last pulse lasts for 1.2 more.
    game.seconds(3.0);
    assert_eq!(speed(&game, friend), 1.0);
    assert_eq!(speed(&game, goblin), 1.0);
}

#[test]
fn an_arcane_barrier_works_on_both_sides() {
    let spell = SpellId::RunicBarrier;
    let (mut game, player) = armed(ItemId::RunicRod, Some(Rune::Arcane), spell);
    let goblin = target(&mut game, 1.0, -2.0);
    let friend = ally(&mut game, player, 1.0, 2.0);
    for who in [goblin, friend] {
        game.apply(who, StatusId::Hasted.def());
    }
    game.cast(player, spell, START + Vec2::X * 3.0, None);
    game.seconds(0.8);
    assert!(has(&game, friend, StatusId::ArcaneSurge));
    assert!(has(&game, friend, StatusId::Hasted));
    assert_eq!(game.get::<Statuses>(friend).shield(), 60.0);
    assert!(!has(&game, goblin, StatusId::Hasted));
    assert!(!has(&game, goblin, StatusId::ArcaneSurge));
    assert_eq!(lost(&game, goblin), 0.0);
}

#[test]
fn an_arcane_spark_marks_an_enemy_and_strengthens_an_ally() {
    let spell = SpellId::RunicSpark;
    let (mut game, player) = armed(ItemId::RunicRod, Some(Rune::Arcane), spell);
    let goblin = target(&mut game, 4.0, 0.0);
    let friend = ally(&mut game, player, 0.0, 4.0);
    game.cast(player, spell, START + Vec2::X * 4.0, None);
    game.seconds(1.7);
    game.cast(player, spell, START + Vec2::Y * 4.0, None);
    game.seconds(0.5);
    assert_eq!(lost(&game, goblin), 28.0);
    assert_eq!(lost(&game, friend), 0.0);
    assert!(has(&game, goblin, StatusId::ArcaneMark));
    assert!(!has(&game, goblin, StatusId::ArcaneSurge));
    assert!(has(&game, friend, StatusId::ArcaneSurge));
    assert!(!has(&game, friend, StatusId::ArcaneMark));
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

fn halo(rune: Rune) -> (Game, Entity) {
    armed(ItemId::RunicRod, Some(rune), SpellId::RunicHalo)
}

fn press_halo(game: &mut Game, who: Entity) {
    game.cast(who, SpellId::RunicHalo, START, None);
    game.steps(2);
}

fn is_on(game: &Game, who: Entity) -> bool {
    game.get::<Cooldowns>(who).is_on(SpellId::RunicHalo)
}

#[test]
fn a_halo_pulses_and_is_paid_as_it_is_switched_on() {
    let (mut game, player) = halo(Rune::Fire);
    let goblin = target(&mut game, 2.0, 0.0);
    press_halo(&mut game, player);
    assert!(is_on(&game, player));
    assert_eq!(lost(&game, goblin), 10.0);
    assert!((mana(&game, player) - 192.0).abs() < 4.0);
    game.seconds(2.0);
    assert_eq!(lost(&game, goblin), 30.0);
}

#[test]
fn a_halo_needs_the_mana_of_its_first_pulse() {
    let (mut game, player) = halo(Rune::Fire);
    set_mana(&mut game, player, 2.0);
    press_halo(&mut game, player);
    assert!(!is_on(&game, player));
}

#[test]
fn a_halo_without_mana_goes_off_with_its_cooldown() {
    let (mut game, player) = halo(Rune::Fire);
    press_halo(&mut game, player);
    // Just before the next pulse, so that nothing comes back in time.
    game.seconds(0.95);
    set_mana(&mut game, player, 0.0);
    game.steps(3);
    assert!(!is_on(&game, player));
    assert!(cooldown(&game, player, SpellId::RunicHalo) > 9.0);
}

#[test]
fn a_halo_survives_controls_and_can_be_switched_off_under_them() {
    let (mut game, player) = halo(Rune::Fire);
    let goblin = target(&mut game, 2.0, 0.0);
    press_halo(&mut game, player);
    game.apply(player, StatusId::Stunned.def());
    game.apply(player, StatusId::Silenced.def());
    game.seconds(1.1);
    assert!(is_on(&game, player));
    assert_eq!(lost(&game, goblin), 20.0);

    press_halo(&mut game, player);
    assert!(!is_on(&game, player));
    assert!(cooldown(&game, player, SpellId::RunicHalo) > 9.5);
}

#[test]
fn a_purge_does_not_take_the_halo_from_its_bearer() {
    let (mut game, player) = halo(Rune::Stone);
    let goblin = target(&mut game, 2.0, 0.0);
    press_halo(&mut game, player);
    let stone = StatusId::RunicHaloStone.def();
    assert!(game.has_status(player, stone));
    game.affect(goblin, player, EffectKind::Purge);
    game.steps(1);
    assert!(game.has_status(player, stone));
    assert!(is_on(&game, player));
}

#[test]
fn a_halo_goes_off_with_the_weapon() {
    let (mut game, player) = halo(Rune::Fire);
    press_halo(&mut game, player);
    arm(
        &mut game,
        player,
        ItemId::RunicSabre,
        None,
        SpellId::RunicDance,
    );
    assert!(!is_on(&game, player));
    assert!(cooldown(&game, player, SpellId::RunicHalo) > 9.5);
}

#[test]
fn two_equal_halos_do_not_add_up() {
    let (mut game, player) = halo(Rune::Fire);
    let other = game.guest(7, START + Vec2::X * 5.0);
    game.steps(2);
    arm(
        &mut game,
        other,
        ItemId::RunicRod,
        Some(Rune::Fire),
        SpellId::RunicHalo,
    );
    let goblin = target(&mut game, 2.5, 0.0);
    press_halo(&mut game, player);
    game.seconds(0.5);
    press_halo(&mut game, other);
    game.seconds(3.0);
    // Four pulses of one of them.
    assert_eq!(lost(&game, goblin), 40.0);
}

#[test]
fn a_stone_grip_stuns_for_a_second_and_a_half_counted_once() {
    let (mut game, player) = armed(ItemId::RunicCrook, Some(Rune::Stone), SpellId::RunicGrip);
    let goblin = target(&mut game, 4.0, 0.0);
    game.cast(player, SpellId::RunicGrip, START + Vec2::X * 4.0, None);
    let mut stunned = 0;
    for _ in 0..240 {
        game.steps(1);
        stunned += usize::from(game.get::<Statuses>(goblin).is_stunned());
    }
    assert!((88..=93).contains(&stunned), "{stunned} steps");
    let counted: Vec<_> = game.get::<Statuses>(goblin).resistance().iter().collect();
    assert_eq!(counted[0].1, 0.5);
}

#[test]
fn thrust_and_spark_hurt_more_who_burns_and_set_nobody_on_fire() {
    for (weapon, spell, east, plain, bonus) in [
        (ItemId::RunicSabre, SpellId::RunicThrust, 3.0, 120.0, 40.0),
        (ItemId::RunicRod, SpellId::RunicSpark, 4.0, 52.0, 30.0),
    ] {
        for burning in [None, Some(StatusId::Burning), Some(StatusId::RunicBurning)] {
            let (mut game, player) = armed(weapon, Some(Rune::Fire), spell);
            let goblin = target(&mut game, east, 0.0);
            if let Some(status) = burning {
                // In nobody's name, so it never ticks.
                game.apply(goblin, status.def());
            }
            let before = game.health(goblin);
            game.cast(player, spell, START + Vec2::X * east, None);
            game.seconds(0.6);
            let taken = (before - game.health(goblin)).round();
            let expected = if burning.is_some() {
                plain + bonus
            } else {
                plain
            };
            assert_eq!(taken, expected, "{spell:?} {burning:?}");
            let burns = game.has_status(goblin, StatusId::Burning.def());
            assert_eq!(burns, burning.is_some());
        }
    }
}

#[test]
fn a_stone_circle_gathers_once_and_slows_once() {
    let (mut game, player) = armed(ItemId::RunicRod, Some(Rune::Stone), SpellId::RunicCircle);
    let goblin = target(&mut game, 4.0, 2.4);
    game.cast(player, SpellId::RunicCircle, START + Vec2::X * 4.0, None);
    game.seconds(1.0);
    let slowed = StatusId::Hampered.def();
    assert!(game.has_status(goblin, slowed));
    let gathered = game.get::<Position>(goblin).0;
    assert!((gathered.y - START.y - 0.4).abs() < 0.1, "{gathered}");
    game.seconds(2.0);
    assert!(!game.has_status(goblin, slowed));
    game.seconds(3.0);
    assert_eq!(game.get::<Position>(goblin).0, gathered);
}

#[test]
fn the_cooldown_of_dance_grows_with_its_dashes() {
    for (dashes, expected) in [(1, 14.0), (2, 22.0), (3, 30.0)] {
        let spell = SpellId::RunicDance;
        let (mut game, player) = armed(ItemId::RunicSabre, Some(Rune::Fire), spell);
        for used in 1..=dashes {
            game.cast(player, spell, START + Vec2::X * 3.0, None);
            game.seconds(0.3);
            let left = game.get::<Cooldowns>(player).recast_left(spell);
            if used < 3 {
                let left = left.expect("the window is open");
                assert_eq!(left.casts, 3 - used);
                assert!(left.seconds > 2.0 && left.share < 1.0 && left.share > 0.5);
            } else {
                assert_eq!(left, None);
            }
        }
        if dashes < 3 {
            game.seconds(4.0);
        }
        let left = cooldown(&game, player, spell);
        assert!(left > expected - 1.0 && left <= expected, "{left}");
    }
}

#[test]
fn a_dragon_arrow_gains_strength_as_it_goes_through() {
    let spell = SpellId::RunicDragonArrow;
    let (mut game, player) = armed(ItemId::RunicRecurve, Some(Rune::Fire), spell);
    let line: Vec<_> = (0..6)
        .map(|place| target(&mut game, 1.5 + 1.2 * place as f32, 0.0))
        .collect();
    game.cast(player, spell, START + Vec2::X * 9.0, None);
    // Before the first tick of the burning.
    game.seconds(0.95);
    let taken: Vec<_> = line.iter().map(|&who| lost(&game, who)).collect();
    assert_eq!(taken, [320.0, 352.0, 384.0, 416.0, 320.0, 320.0]);
}

#[test]
fn a_torch_burns_the_neighbours_and_two_do_not_add_up() {
    let mut game = Game::new();
    let player = game.player();
    let first = target(&mut game, 6.0, 0.0);
    let second = target(&mut game, 7.0, 0.0);
    let near = target(&mut game, 6.5, 1.0);
    let far = target(&mut game, 10.0, 0.0);
    let torch = Dose::new(StatusId::RunicTorch.def());
    game.give(first, player, torch, 1);
    game.seconds(0.5);
    game.give(second, player, torch, 2);
    game.seconds(3.6);
    // The first one ends after its four ticks, the second goes on alone.
    for who in [first, second, near] {
        assert_eq!(lost(&game, who), 80.0);
    }
    game.seconds(1.0);
    assert_eq!(lost(&game, far), 0.0);
}

/// However short the cast is, and with the button of the walk held down.
#[test]
fn a_short_cast_stops_the_walk_and_then_lets_it_go_on() {
    for (weapon, spell) in [
        (ItemId::RunicFlamberge, SpellId::RunicSlice),
        (ItemId::RunicLongbow, SpellId::RunicArrow),
        (ItemId::RunicLongbow, SpellId::RunicFan),
        (ItemId::RunicLongbow, SpellId::RunicTrap),
        (ItemId::RunicRod, SpellId::RunicSpark),
    ] {
        let (mut game, player) = armed(weapon, None, spell);
        let goal = START + Vec2::X * 10.0;
        game.command(PlayerCommand::MoveTo(goal));
        game.seconds(0.3);
        assert!(game.get::<Position>(player).0.distance(START) > 0.3);

        game.cast(player, spell, START + Vec2::X * 3.0, None);
        game.steps(2);
        assert!(game.has::<Casting>(player), "{spell:?}");
        let stood = game.get::<Position>(player).0;
        for _ in 0..5 {
            game.command(PlayerCommand::KeepMoving(goal));
            game.steps(1);
            assert_eq!(game.get::<Position>(player).0, stood, "{spell:?}");
        }
        game.seconds(1.0);
        assert!(!game.get::<Cooldowns>(player).is_ready(spell), "{spell:?}");
        let walked = game.get::<Position>(player).0.distance(stood);
        assert!(walked > 1.0, "{spell:?}: {walked}");
    }
}
