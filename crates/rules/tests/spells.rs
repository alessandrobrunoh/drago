//! One spell, one code, whoever casts it.

mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::{
        ActorKind, Faction, Position,
        player::{Order, PlayerCommand},
    },
    combat::{
        cast::{Aim, Casting, Cooldowns},
        damage::{Health, Power},
        definition::{EffectKind, Side, Targeting},
        spells::{SpellId, StatusId},
    },
};

/// Damage that a Fire Breath aimed to the right deals to targets placed around
/// the caster.
fn breath(caster_kind: ActorKind, caster_side: Faction, target_side: Faction) -> (Vec<f32>, f32) {
    let mut game = Game::new();
    let from = START + Vec2::new(40.0, 0.0);
    let caster = game.dummy(caster_kind, from);
    game.set(caster, caster_side);
    let offsets = [
        Vec2::new(2.0, 0.0),
        Vec2::new(7.5, 0.0),
        Vec2::new(5.0, 2.4),
        Vec2::new(5.0, -2.4),
        Vec2::new(5.0, 4.5),
        Vec2::new(9.5, 0.0),
        Vec2::new(-2.0, 0.0),
    ];
    let targets: Vec<Entity> = offsets
        .iter()
        .map(|offset| {
            let target = game.dummy(ActorKind::Goblin, from + *offset);
            game.set(target, target_side);
            game.set(target, Health::full(100_000.0));
            target
        })
        .collect();
    game.cast(caster, SpellId::FireBreath, from + Vec2::X * 5.0, None);
    game.seconds(4.0);
    let damage = targets
        .iter()
        .map(|target| 100_000.0 - game.health(*target))
        .collect();
    (damage, game.get::<Power>(caster).0)
}

#[test]
fn dragon_and_player_share_the_same_breath() {
    let (from_dragon, dragon_power) = breath(ActorKind::Dragon, Faction::Enemies, Faction::Player);
    let (from_player, player_power) = breath(ActorKind::Player, Faction::Player, Faction::Enemies);

    assert!(from_player[..4].iter().all(|damage| *damage > 0.0));
    assert!(from_player[4..].iter().all(|damage| *damage == 0.0));
    for (dragon, player) in from_dragon.iter().zip(&from_player) {
        // Same area and same steps: only the power changes.
        let expected = player * dragon_power / player_power;
        assert!((dragon - expected).abs() < 0.5, "{dragon} {expected}");
    }
}

#[test]
fn breath_hits_harder_step_after_step() {
    let (damage, power) = breath(ActorKind::Player, Faction::Player, Faction::Enemies);
    // Four steps of 90: the burn of the first one raises the other three by 10%.
    let expected = 90.0 * power * (1.0 + 3.0 * 1.1);
    assert!((damage[0] - expected).abs() < 0.5, "{}", damage[0]);
}

#[test]
fn nobody_is_hit_by_an_ally() {
    let (damage, _) = breath(ActorKind::Dragon, Faction::Enemies, Faction::Enemies);
    assert!(damage.iter().all(|damage| *damage == 0.0));
}

#[test]
fn a_unit_out_of_range_cannot_be_hit() {
    let mut game = Game::new();
    let player = game.player();
    let far = game.dummy(ActorKind::Goblin, START + Vec2::X * 12.0);
    game.cast(player, SpellId::Arrow, START, Some(far));
    game.seconds(1.0);
    assert_eq!(game.health(far), 250.0);
    assert!(game.get::<Cooldowns>(player).is_ready(SpellId::Arrow));
}

#[test]
fn the_player_walks_close_enough_to_cast() {
    let mut game = Game::new();
    let player = game.player();
    let far = game.dummy(ActorKind::Goblin, START + Vec2::X * 12.0);
    // The bow is the first item in the bag.
    game.wield(player, 0);
    game.command(PlayerCommand::Cast {
        spell: SpellId::Arrow,
        aim: Aim {
            point: START,
            unit: Some(far),
        },
    });
    game.seconds(3.0);
    assert!(game.health(far) < 250.0);
    let walked = game.get::<Position>(player).0.distance(START);
    assert!((3.0..6.0).contains(&walked), "{walked}");
}

#[test]
fn walking_cancels_a_cast_without_cooldown() {
    let mut game = Game::new();
    let player = game.player();
    game.cast(player, SpellId::FireBreath, START + Vec2::X, None);
    game.seconds(0.3);
    assert!(game.has::<Casting>(player));
    game.command(PlayerCommand::MoveTo(START + Vec2::Y * 3.0));
    game.seconds(0.2);
    assert!(!game.has::<Casting>(player));
    assert!(game.get::<Cooldowns>(player).is_ready(SpellId::FireBreath));
}

#[test]
fn holding_the_button_never_cancels_a_cast() {
    let mut game = Game::new();
    let player = game.player();
    game.cast(player, SpellId::FireBreath, START + Vec2::X, None);
    game.steps(2);
    for _ in 0..12 {
        game.command(PlayerCommand::KeepMoving(START + Vec2::Y * 5.0));
        game.seconds(0.05);
    }
    assert!(game.has::<Casting>(player));
    assert_eq!(game.get::<Position>(player).0, START);
    // The walk starts by itself as soon as the spell is out.
    game.seconds(1.0);
    assert!(!game.get::<Cooldowns>(player).is_ready(SpellId::FireBreath));
    assert!(game.get::<Position>(player).0.distance(START) > 1.0);
}

#[test]
fn a_click_at_the_end_of_a_cast_waits_for_it() {
    let mut game = Game::new();
    let player = game.player();
    game.cast(player, SpellId::FireBreath, START + Vec2::X, None);
    game.seconds(0.9);
    game.command(PlayerCommand::MoveTo(START + Vec2::Y * 5.0));
    game.seconds(0.5);
    assert!(!game.get::<Cooldowns>(player).is_ready(SpellId::FireBreath));
    assert!(game.get::<Position>(player).0.distance(START) > 0.5);
}

#[test]
fn stopping_drops_the_cast_and_the_walk() {
    let mut game = Game::new();
    let player = game.player();
    game.cast(player, SpellId::FireBreath, START + Vec2::X, None);
    game.seconds(0.9);
    game.command(PlayerCommand::KeepMoving(START + Vec2::Y * 5.0));
    game.command(PlayerCommand::Stop);
    game.seconds(0.5);
    assert!(game.get::<Cooldowns>(player).is_ready(SpellId::FireBreath));
    assert_eq!(game.get::<Position>(player).0, START);
}

#[test]
fn buffs_on_oneself_do_not_stop_the_walk() {
    let mut game = Game::new();
    let player = game.player();
    game.command(PlayerCommand::MoveTo(START + Vec2::X * 10.0));
    game.seconds(0.3);
    let before = game.get::<Position>(player).0;
    game.cast(player, SpellId::StoneSkin, START, None);
    game.steps(3);
    assert!(!game.has::<Casting>(player));
    assert!(game.has_status(player, StatusId::Hardened.def()));
    assert!(!game.get::<Cooldowns>(player).is_ready(SpellId::StoneSkin));
    let walked = game.get::<Position>(player).0.distance(before);
    assert!(walked > 0.15, "{walked}");
}

#[test]
fn a_buff_can_start_in_the_middle_of_a_cast() {
    let mut game = Game::new();
    let player = game.player();
    game.cast(player, SpellId::FireBreath, START + Vec2::X, None);
    game.seconds(0.3);
    game.command(PlayerCommand::Cast {
        spell: SpellId::Sprint,
        aim: Aim {
            point: START,
            unit: None,
        },
    });
    game.steps(3);
    assert!(game.has_status(player, StatusId::Hasted.def()));
    assert_eq!(
        game.get::<Casting>(player).spell,
        SpellId::FireBreath,
        "the breath goes on"
    );
}

#[test]
fn a_spell_asked_a_little_early_starts_when_it_can() {
    let mut game = Game::new();
    let player = game.player();
    let slash = PlayerCommand::Cast {
        spell: SpellId::Slash,
        aim: Aim {
            point: START + Vec2::X,
            unit: None,
        },
    };
    game.command(slash);
    let def = SpellId::Slash.def();
    let ready = f64::from(def.cast_time + def.cooldown);
    game.seconds(ready - 0.3);
    let left = game.get::<Cooldowns>(player).remaining(SpellId::Slash);
    assert!((0.1..0.45).contains(&left), "{left}");
    game.command(slash);
    game.seconds(0.65);
    let left = game.get::<Cooldowns>(player).remaining(SpellId::Slash);
    assert!(left > 0.8, "it was cast again: {left}");

    // Asked much too early it is forgotten.
    game.command(slash);
    game.seconds(2.0);
    assert!(game.get::<Cooldowns>(player).is_ready(SpellId::Slash));
}

#[test]
fn an_attack_order_chases_and_repeats_until_the_enemy_falls() {
    let mut game = Game::new();
    let player = game.player();
    let enemy = game.dummy(ActorKind::Goblin, START + Vec2::X * 7.0);
    game.command(PlayerCommand::Attack(enemy));
    game.seconds(3.0);
    let first = game.health(enemy);
    assert!(first < 250.0);
    // Another spell does not make the character forget its enemy.
    game.command(PlayerCommand::Cast {
        spell: SpellId::Whirlwind,
        aim: Aim {
            point: START,
            unit: None,
        },
    });
    game.seconds(1.0);
    assert_eq!(game.get::<Order>(player), Order::Attack(enemy));
    game.set(enemy, Health::full(1000.0));
    game.seconds(6.0);
    assert!(game.health(enemy) < 850.0, "{}", game.health(enemy));
    game.set_health(enemy, 0.0);
    game.seconds(0.2);
    assert_eq!(game.get::<Order>(player), Order::None);
}

#[test]
fn a_stun_interrupts_a_cast_and_starts_the_cooldown() {
    let mut game = Game::new();
    let player = game.player();
    game.cast(player, SpellId::FireBreath, START + Vec2::X, None);
    game.seconds(0.3);
    game.apply(player, StatusId::Stunned.def());
    game.seconds(0.1);
    assert!(!game.has::<Casting>(player));
    assert!(!game.get::<Cooldowns>(player).is_ready(SpellId::FireBreath));
}

#[test]
fn the_holy_circle_heals_the_caster_and_hurts_enemies() {
    let mut game = Game::new();
    let player = game.player();
    let enemy = game.dummy(ActorKind::Goblin, START + Vec2::X * 2.0);
    game.set_health(player, 500.0);
    game.cast(player, SpellId::HolyCircle, START + Vec2::X, None);
    game.seconds(6.0);
    assert!(game.health(player) > 500.0);
    assert!(game.health(enemy) <= 0.0 || game.health(enemy) < 250.0);
}

#[test]
fn healing_never_goes_over_the_maximum() {
    let mut game = Game::new();
    let player = game.player();
    let max = game.get::<Health>(player).max;
    game.set_health(player, max - 10.0);
    game.cast(player, SpellId::Heal, START, Some(player));
    game.seconds(1.0);
    assert_eq!(game.health(player), max);
}

#[test]
fn meteors_fall_one_after_the_other_in_different_places() {
    let steps = SpellId::MeteorRain.def().steps;
    assert_eq!(steps.len(), 5);
    for pair in steps.windows(2) {
        assert!((pair[1].at - pair[0].at - 0.4).abs() < 1e-5);
        assert_ne!(pair[0].offset, pair[1].offset);
    }
}

#[test]
fn every_kind_of_effect_is_present() {
    let effects: Vec<_> = SpellId::ALL
        .iter()
        .flat_map(|spell| spell.def().effects())
        .collect();
    let any = |test: fn(&EffectKind) -> bool| effects.iter().any(|effect| test(&effect.kind));
    assert!(any(|kind| matches!(kind, EffectKind::Damage(_))));
    assert!(any(|kind| matches!(kind, EffectKind::Heal(_))));
    assert!(any(|kind| matches!(kind, EffectKind::Cleanse)));
    assert!(any(
        |kind| matches!(kind, EffectKind::Apply(status) if status.stun)
    ));
    assert!(any(
        |kind| matches!(kind, EffectKind::Apply(status) if status.taken < 0.0)
    ));
    assert!(any(
        |kind| matches!(kind, EffectKind::Apply(status) if status.dealt > 0.0)
    ));
}

#[test]
fn every_spell_can_be_described_and_reaches_someone() {
    for spell in SpellId::ALL {
        let def = spell.def();
        assert!(!def.name.is_empty());
        assert!(def.describe().contains("Ricarica"), "{}", def.name);
        assert!(def.cooldown > 0.0 && def.cast_time >= 0.0);
        // Only what needs no aim can start without a warning.
        assert!(!def.is_instant() || def.targeting == Targeting::Caster);
        let hurts = def
            .effects()
            .any(|effect| matches!(effect.kind, EffectKind::Damage(_)));
        assert!(!def.is_instant() || !hurts, "{}", def.name);
        assert!(def.steps.windows(2).all(|pair| pair[0].at <= pair[1].at));
        assert!(def.affects(Side::Hostile) || def.affects(Side::Allied));
    }
}
