mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::{ActorKind, Position, player::PlayerCommand},
    combat::{
        damage::Health,
        definition::{Dose, EffectKind, StatusDef},
        spells::{SpellId, StatusId},
        stats::{Sheet, Stat},
        status::Statuses,
    },
    world::iso::to_screen,
};

fn close(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 0.001, "{actual} != {expected}");
}

#[test]
fn defence_depends_on_the_school_and_applies_to_ticks() {
    let mut game = Game::new();
    let player = game.player();
    let target = game.dummy(ActorKind::Goblin, START + Vec2::X);
    game.set(target, Health::full(600.0));
    // The plate gives +4% damage. The goblin has 30 physical defence and 10
    // magic defence.
    game.hit(player, SpellId::Slash, &[target], 130.0);
    close(game.health(target), 600.0 - 104.0);
    game.hit(player, SpellId::Fireball, &[target], 110.0);
    close(game.health(target), 392.0);
    let burn = Dose::new(StatusId::Burning.def()).dealing(11.0);
    game.give(target, player, burn, 1);
    game.seconds(1.0);
    close(game.health(target), 382.0);
}

#[test]
fn the_first_shield_to_expire_is_spent_first() {
    static SHORT: StatusDef = StatusDef {
        name: "Scudo breve",
        duration: 1.0,
        shield: 30.0,
        ..*StatusId::Warded.def()
    };
    let mut game = Game::new();
    let target = game.player();
    let author = game.dummy(ActorKind::Player, START + Vec2::X);
    game.apply(target, StatusId::Warded.def());
    game.apply(target, &SHORT);
    let full = game.health(target);
    game.hit(author, SpellId::Slash, &[target], 61.0);
    assert!(!game.has_status(target, &SHORT));
    // The defence works only on what gets past the shields.
    close(game.get::<Statuses>(target).shield(), 69.0);
    close(game.health(target), full);
    let defence = game.get::<Sheet>(target).0.physical_defence;
    game.hit(author, SpellId::Slash, &[target], 122.0);
    let lost = (122.0 - 69.0) * 100.0 / (100.0 + defence);
    close(game.health(target), full - lost);
    assert!(!game.has_status(target, StatusId::Warded.def()));
}

#[test]
fn healing_uses_both_sides_and_the_authors_sheet() {
    static HEALER: StatusDef = StatusDef {
        heal_dealt: 0.25,
        ..*StatusId::Furious.def()
    };
    let mut game = Game::new();
    let target = game.player();
    let healer = game.dummy(ActorKind::Shaman, START + Vec2::X);
    game.apply(healer, &HEALER);
    game.apply(target, StatusId::Wounded.def());
    game.apply(target, StatusId::Blessed.def());
    game.set_health(target, 500.0);
    game.affect(healer, target, EffectKind::Heal(100.0));
    let healing = ActorKind::Shaman.def().stats.healing;
    close(game.health(target), 500.0 + 100.0 * healing * 1.25 * 0.8);
}

#[test]
fn reflection_neither_reflects_nor_steals_health() {
    static THORNY: StatusDef = StatusDef {
        name: "Spine",
        reflect: 0.3,
        ..*StatusId::Called.def()
    };
    static BLOODTHIRSTY: StatusDef = StatusDef {
        name: "Sete di sangue",
        lifesteal: 0.2,
        ..*StatusId::Called.def()
    };
    let mut game = Game::new();
    let target = game.player();
    let author = game.dummy(ActorKind::Player, START + Vec2::X);
    for who in [author, target] {
        game.set_health(who, 500.0);
        game.apply(who, &THORNY);
        game.apply(who, &BLOODTHIRSTY);
    }
    // The target has 28 defence: 10 of its own and 18 of the plate.
    game.hit(author, SpellId::Slash, &[target], 128.0);
    close(game.health(target), 400.0);
    close(game.health(author), 500.0 + 20.0 - 30.0);
}

#[test]
fn a_walk_looks_alike_in_every_direction() {
    let mut game = Game::new();
    let player = game.player();
    let speed = game.get::<Sheet>(player).0.speed;
    // From side to side of the screen, along a tile, and up the screen.
    let looks = [Vec2::new(1.0, -1.0), Vec2::X, -Vec2::ONE].map(|way| {
        game.place(player, START);
        game.command(PlayerCommand::MoveTo(START + way * 15.0));
        game.seconds(0.2);
        let from = game.get::<Position>(player).0;
        game.seconds(1.0);
        let walked = game.get::<Position>(player).0 - from;
        if way == Vec2::X {
            assert!((walked.length() - speed).abs() < 0.01, "{walked}");
        }
        to_screen(walked).length()
    });
    let [side, along, up] = looks;
    assert!(side > along && along > up, "{looks:?}");
    assert!((up / side - 0.8).abs() < 0.01, "{looks:?}");
}

#[test]
fn changes_add_up_before_the_limits_apply() {
    static EXTREME: StatusDef = StatusDef {
        dealt: 9.0,
        taken: -0.9,
        heal_taken: -1.0,
        heal_dealt: 4.0,
        ..*StatusId::Furious.def()
    };
    let mut game = Game::new();
    let player = game.player();
    game.apply(player, StatusId::Furious.def());
    game.apply(player, StatusId::Weakened.def());
    let sheet = game.get::<Sheet>(player);
    let statuses = game.get::<Statuses>(player);
    close(Stat::Damage.now(&sheet, &statuses), 1.04 * 1.35);
    game.apply(player, &EXTREME);
    let statuses = game.get::<Statuses>(player);
    close(statuses.multiplier(Stat::Damage), 3.0);
    close(statuses.multiplier(Stat::Healing), 3.0);
    close(statuses.taken_multiplier(), 0.25);
    close(statuses.heal_taken_multiplier(), 0.25);
}
