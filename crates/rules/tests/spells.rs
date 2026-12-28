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
        damage::Health,
        definition::{EffectKind, Side, Targeting},
        mana::Mana,
        spells::{SpellId, StatusId},
        stats::Sheet,
    },
    items::{catalog::Slot, inventory::Place},
};

#[test]
fn area_spells_pay_once_and_deal_their_full_damage() {
    use SpellId::*;

    // Include the first burn and any ticks up to the end of the spell.
    for (spell, cost, cooldown, damage) in [
        (Thrust, 0.0, 1.2, 95.0),
        (Slash, 0.0, 1.2, 85.0),
        (Cleave, 15.0, 10.0, 215.0),
        (FuriousBlade, 35.0, 25.0, 0.0),
        (SkyArrow, 20.0, 12.0, 200.0),
        (ExplosiveArrows, 25.0, 20.0, 0.0),
        (QuickHand, 20.0, 18.0, 0.0),
        (ArrowRain, 40.0, 25.0, 750.0),
        (FirePool, 0.0, 4.0, 160.0 + 5.0 + 12.0),
        (FireTongue, 30.0, 12.0, 300.0 + 5.0 + 12.0),
        (Meteor, 45.0, 28.0, 755.0),
        (HolyTouch, 4.0, 1.2, 0.0),
        (Light, 0.0, 1.2, 75.0),
        (HolyCircle, 35.0, 14.0, 0.0),
        (HolyShield, 25.0, 10.0, 0.0),
        (Miracle, 60.0, 35.0, 0.0),
        (HeavyBlow, 0.0, 1.2, 60.0),
        (Stomp, 25.0, 14.0, 130.0),
        (Earthquake, 50.0, 35.0, 320.0),
        (ArcaneShield, -40.0, 25.0, 0.0),
        (Taunt, 15.0, 18.0, 0.0),
        (BattleRoar, 25.0, 25.0, 0.0),
        (WarCry, 20.0, 25.0, 0.0),
        (Purify, 20.0, 35.0, 0.0),
        (Purity, 30.0, 25.0, 0.0),
        (Inspiration, -50.0, 40.0, 0.0),
        (ProtectionCircle, 30.0, 35.0, 0.0),
        (StoneSkin, 20.0, 25.0, 0.0),
        (Spikes, 20.0, 25.0, 0.0),
        (Bloodthirst, 25.0, 28.0, 0.0),
        (Adrenaline, 20.0, 22.0, 0.0),
        (Regeneration, 25.0, 25.0, 0.0),
        (Barrier, 30.0, 28.0, 0.0),
        (Sprint, 10.0, 15.0, 0.0),
        (HeavyStep, 15.0, 30.0, 0.0),
        (FrostField, 20.0, 18.0, 0.0),
        (Tailwind, 20.0, 22.0, 0.0),
        (Claw, 0.0, 1.6, 75.0),
        (Scales, 15.0, 14.0, 0.0),
        (FireBreath, 40.0, 25.0, 440.0 + 5.0 + 6.0),
        (Arrow, 0.0, 1.2, 70.0),
        (Curse, 15.0, 6.0, 100.0),
        (Heal, 20.0, 10.0, 0.0),
        (StunningBlow, 15.0, 10.0, 140.0),
        (TailSweep, 20.0, 12.0, 260.0),
        (MeteorRain, 40.0, 18.0, 170.0),
        (Roar, 20.0, 10.0, 200.0),
    ] {
        let mut game = Game::new();
        let from = START + Vec2::X * 30.0;
        let point = from + Vec2::X * 2.0;
        let caster = game.dummy(ActorKind::Player, from);
        let target = game.dummy(ActorKind::Goblin, point);
        let mut sheet = game.get::<Sheet>(caster);
        sheet.0.mana_regen = 0.0;
        game.set(caster, sheet);
        game.set(
            caster,
            Mana {
                current: 100.0,
                max: 200.0,
            },
        );
        let mut sheet = game.get::<Sheet>(target);
        sheet.0.physical_defence = 0.0;
        sheet.0.magic_defence = 0.0;
        game.set(target, sheet);
        game.set(target, Health::full(1000.0));
        let unit = match spell.def().targeting {
            Targeting::Unit(Side::Allied) => Some(caster),
            Targeting::Unit(Side::Hostile) => Some(target),
            _ => None,
        };
        game.cast(caster, spell, point, unit);
        game.seconds(f64::from(spell.def().cast_time) + 0.05);
        let left = game.get::<Cooldowns>(caster).remaining(spell);
        assert!((cooldown - left).abs() < 0.1, "{spell:?}: {left}");
        assert_eq!(game.get::<Mana>(caster).current, 100.0 - cost, "{spell:?}");
        game.seconds(f64::from(spell.def().duration()) + 0.05);
        assert_eq!(game.health(target), 1000.0 - damage, "{spell:?}");
    }
}

#[test]
fn arrow_rain_stays_put_but_uses_the_casters_current_damage() {
    let mut game = Game::new();
    let caster = game.dummy(ActorKind::Player, START + Vec2::X * 5.0);
    let enemy = game.dummy(ActorKind::Goblin, START + Vec2::X * 9.0);
    game.cast(caster, SpellId::ArrowRain, START + Vec2::X * 9.0, None);
    game.seconds(0.5);
    let first = game.full_health(enemy) - game.health(enemy);
    assert!(first > 0.0);
    game.place(caster, START + Vec2::Y * 10.0);
    game.cast(caster, SpellId::WarCry, START, None);
    game.seconds(0.4);
    let second = game.full_health(enemy) - game.health(enemy) - first;
    assert!((second - first * 1.25).abs() < 0.01);
}

#[test]
fn a_spell_without_enough_mana_never_starts() {
    let mut game = Game::new();
    let player = game.player();
    game.set(player, Mana::full(1.0));
    game.cast(player, SpellId::Meteor, START, None);
    game.cast(player, SpellId::Sprint, START, None);
    game.steps(2);
    assert!(!game.has::<Casting>(player));
    assert!(game.get::<Cooldowns>(player).is_ready(SpellId::Sprint));
}

#[test]
fn light_heals_only_the_wounded_ally_nearest_the_target() {
    let mut game = Game::new();
    let caster = game.dummy(ActorKind::Goblin, START + Vec2::X * 4.0);
    let ally = game.dummy(ActorKind::Goblin, START + Vec2::Y * 2.0);
    let target = game.player();
    game.set_health(caster, 100.0);
    game.set_health(ally, 100.0);
    game.cast(caster, SpellId::Light, START, Some(target));
    game.seconds(0.5);
    assert_eq!(game.health(caster), 100.0);
    let healing = game.get::<Sheet>(caster).0.healing;
    assert_eq!(game.health(ally), 100.0 + 10.0 * healing);
}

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
    (damage, game.get::<Sheet>(caster).0.damage)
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
fn breath_only_adds_one_burn() {
    let (damage, power) = breath(ActorKind::Player, Faction::Player, Faction::Enemies);
    // The third tick may fall on the boundary of the fourth second.
    let direct = (4.0 * 110.0 + 5.0) * power / 1.1;
    assert!((10.0..17.0).contains(&(damage[0] - direct)));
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
    game.cast(player, SpellId::Thrust, START, Some(far));
    game.seconds(1.0);
    assert_eq!(game.health(far), game.full_health(far));
    assert!(game.get::<Cooldowns>(player).is_ready(SpellId::Thrust));
}

#[test]
fn the_player_walks_close_enough_to_cast() {
    let mut game = Game::new();
    let player = game.player();
    let far = game.dummy(ActorKind::Goblin, START + Vec2::X * 12.0);
    game.command(PlayerCommand::Cast {
        spell: SpellId::Thrust,
        aim: Aim {
            point: START,
            second_point: None,
            unit: Some(far),
        },
    });
    game.seconds(3.0);
    assert!(game.health(far) < game.full_health(far));
    let walked = game.get::<Position>(player).0.distance(START);
    assert!((9.0..11.0).contains(&walked), "{walked}");
}

#[test]
fn walking_cancels_a_cast_without_cooldown() {
    let mut game = Game::new();
    let player = game.player();
    let before = game.get::<Mana>(player);
    game.cast(player, SpellId::FireBreath, START + Vec2::X, None);
    game.seconds(0.3);
    assert!(game.has::<Casting>(player));
    game.command(PlayerCommand::MoveTo(START + Vec2::Y * 3.0));
    game.seconds(0.2);
    assert!(!game.has::<Casting>(player));
    assert!(game.get::<Cooldowns>(player).is_ready(SpellId::FireBreath));
    assert_eq!(game.get::<Mana>(player), before);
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
    let boots = Place::Equipped(Slot::Shoes);
    game.inventory(player).choose_spell(boots, SpellId::Sprint);
    game.cast(player, SpellId::FireBreath, START + Vec2::X, None);
    game.seconds(0.3);
    game.command(PlayerCommand::Cast {
        spell: SpellId::Sprint,
        aim: Aim {
            point: START,
            second_point: None,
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
    game.command(PlayerCommand::ChooseSpell {
        place: Place::Equipped(Slot::Weapon),
        spell: SpellId::Slash,
    });
    let slash = PlayerCommand::Cast {
        spell: SpellId::Slash,
        aim: Aim {
            point: START + Vec2::X,
            second_point: None,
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
    assert!(first < game.full_health(enemy));
    // Another spell does not make the character forget its enemy.
    game.command(PlayerCommand::Cast {
        spell: SpellId::Cleave,
        aim: Aim {
            point: START,
            second_point: None,
            unit: None,
        },
    });
    game.seconds(1.0);
    assert_eq!(game.get::<Order>(player), Order::Attack(enemy));
    game.set(enemy, Health::full(1000.0));
    game.seconds(6.0);
    assert!(game.health(enemy) < 900.0, "{}", game.health(enemy));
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
    let mana = game.get::<Mana>(player);
    assert_eq!(mana.current, mana.max);
}

#[test]
fn the_holy_circle_heals_only_allies() {
    let mut game = Game::new();
    let player = game.player();
    let enemy = game.dummy(ActorKind::Goblin, START + Vec2::X * 2.0);
    game.set_health(player, 500.0);
    game.cast(player, SpellId::HolyCircle, START + Vec2::X, None);
    game.seconds(6.0);
    assert!(game.health(player) > 500.0);
    assert_eq!(game.health(enemy), game.full_health(enemy));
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
        |kind| matches!(kind, EffectKind::Apply(status) if status.def.stun)
    ));
    assert!(any(
        |kind| matches!(kind, EffectKind::Apply(status) if status.def.taken < 0.0)
    ));
    assert!(any(
        |kind| matches!(kind, EffectKind::Apply(status) if status.def.dealt > 0.0)
    ));
}

#[test]
fn every_spell_can_be_described_and_reaches_someone() {
    for spell in SpellId::ALL {
        let def = spell.def();
        assert!(!def.name.is_empty());
        assert!(def.describe().contains("Ricarica"), "{}", def.name);
        assert!(def.cooldown > 0.0 && def.cast_time >= 0.0);
        assert!(def.steps.windows(2).all(|pair| pair[0].at <= pair[1].at));
        assert!(def.motion.is_some() || def.affects(Side::Hostile) || def.affects(Side::Allied));
    }
}
