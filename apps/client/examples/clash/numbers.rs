//! Only the rules, as fast as the computer goes: who wins, how long it takes and
//! what the steps cost.

use std::time::{Duration, Instant};

use bevy::{prelude::*, state::app::StatesPlugin, time::TimeUpdateStrategy};
use drago_client::{
    RulesPlugin, battle::Team, config::TICKS_PER_SECOND, state::AppState, world::grid::Map,
};

use crate::{
    army::Army,
    battle::{BattlePlugin, Clash, set_up},
    field::Field,
    roster::Role,
    tally::{Cost, LIMIT, Tally},
};

#[derive(Default)]
struct Totals {
    wins: [u32; 2],
    draws: u32,
    seconds: f32,
    engages: usize,
    /// Damage and healing by role.
    work: [(f32, f32); 4],
    steps: Vec<f32>,
    /// What all the engages cost who took them.
    cost: Cost,
    one_shots: [u32; 4],
    deaths: u32,
}

pub fn run(map: Map, field: Field, size: usize, first_seed: u64, battles: u64) {
    let mut totals = Totals::default();
    println!("{size} contro {size}, {battles} battaglie");
    for battle in 0..battles {
        fight(&map, field, size, first_seed + battle, &mut totals);
    }
    let count = battles as f32;
    println!(
        "vittorie: Azzurri {}, Rossi {}, pari {}",
        totals.wins[0], totals.wins[1], totals.draws
    );
    println!(
        "durata media {:.0} s, ingaggi in media {:.1}",
        totals.seconds / count,
        totals.engages as f32 / count
    );
    println!("per ruolo, in media a battaglia (danni, cure):");
    for role in Role::ALL {
        let (damage, healing) = totals.work[role as usize];
        println!(
            "  {:9} {:8.0} {:8.0}",
            role.name(),
            damage / count,
            healing / count
        );
    }
    engage_averages(&totals, count);
    totals.steps.sort_by(f32::total_cmp);
    let steps = &totals.steps;
    println!(
        "passo: media {:.2} ms, 99% sotto {:.2} ms",
        steps.iter().sum::<f32>() / steps.len() as f32,
        steps[steps.len() * 99 / 100]
    );
}

/// "tank 1, mischia 2, distanza 0, cure 0".
fn by_role(values: [u32; 4], times: f32) -> String {
    let words: Vec<String> = Role::ALL
        .iter()
        .map(|role| {
            let value = values[*role as usize] as f32 / times;
            let name = role.name().to_lowercase();
            if times == 1.0 {
                format!("{name} {value}")
            } else {
                format!("{name} {value:.2}")
            }
        })
        .collect();
    words.join(", ")
}

fn total(values: [u32; 4]) -> u32 {
    values.iter().sum()
}

fn engage_averages(totals: &Totals, battles: f32) {
    let engages = totals.engages.max(1) as f32;
    let cost = &totals.cost;
    println!(
        "in media a ingaggio, per chi lo subisce ({} ingaggi):",
        totals.engages
    );
    println!(
        "  presi {:.2} ({})",
        total(cost.caught) as f32 / engages,
        by_role(cost.caught, engages)
    );
    println!(
        "  morti entro 4 s {:.2} ({})",
        total(cost.deaths) as f32 / engages,
        by_role(cost.deaths, engages)
    );
    println!(
        "  one-shot {:.2} ({})",
        total(cost.one_shots) as f32 / engages,
        by_role(cost.one_shots, engages)
    );
    println!(
        "  danni subiti {:.0}, fermati dagli scudi {:.0}, da difese e armature {:.0}, curati {:.0}",
        cost.taken / engages,
        cost.shielded / engages,
        cost.stopped / engages,
        cost.healed / engages
    );
    println!(
        "in tutta la battaglia: morti {:.1}, di cui one-shot {:.1} ({})",
        totals.deaths as f32 / battles,
        total(totals.one_shots) as f32 / battles,
        by_role(totals.one_shots, battles)
    );
}

fn fight(map: &Map, field: Field, size: usize, seed: u64, totals: &mut Totals) {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        RulesPlugin {
            map: map.clone(),
            luck: seed,
        },
        BattlePlugin,
    ))
    .insert_resource(field)
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        1.0 / TICKS_PER_SECOND,
    )));
    app.finish();
    app.cleanup();
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Playing);
    app.update();
    set_up(app.world_mut(), Clash::new(size, seed));

    let most = ((LIMIT + 5.0) * TICKS_PER_SECOND as f32) as u32;
    for _ in 0..most {
        let start = Instant::now();
        app.update();
        totals.steps.push(start.elapsed().as_secs_f32() * 1000.0);
        if app.world().resource::<Tally>().over.is_some() {
            break;
        }
    }

    let world = app.world();
    let tally = world.resource::<Tally>();
    let army = world.resource::<Army>();
    let (winner, seconds) = tally.over.unwrap_or((None, LIMIT));
    match winner {
        Some(side) => totals.wins[side as usize] += 1,
        None => totals.draws += 1,
    }
    totals.seconds += seconds;
    totals.engages += tally.engages.len();
    for (mind, stat) in army.minds.iter().zip(&tally.stats) {
        let work = &mut totals.work[mind.role() as usize];
        work.0 += stat.damage;
        work.1 += stat.healing;
    }
    for (number, engage) in tally.engages.iter().enumerate() {
        let cost = &engage.cost;
        totals.cost.add(cost);
        println!(
            "    {:2}. {:7} {:5.1} s: presi {:2} ({}), morti {} ({}), one-shot {}; subiti {:5.0}, scudi {:4.0}, difese {:5.0}, curati {:5.0}",
            number + 1,
            engage.side.name(),
            engage.started,
            total(cost.caught),
            by_role(cost.caught, 1.0),
            total(cost.deaths),
            by_role(cost.deaths, 1.0),
            total(cost.one_shots),
            cost.taken,
            cost.shielded,
            cost.stopped,
            cost.healed,
        );
    }
    for role in 0..4 {
        totals.one_shots[role] += tally.one_shots[role];
    }
    totals.deaths += tally.deaths[0] + tally.deaths[1];
    let caught: usize = tally.engages.iter().map(|engage| engage.caught.len()).sum();
    println!(
        "  seme {seed}: {} in {seconds:.0} s, primo contatto {:.0} s, {} ingaggi ({:.1} presi), caduti {} Azzurri {} Rossi",
        winner.map_or("pari", Team::name),
        tally.first_contact.unwrap_or(0.0),
        tally.engages.len(),
        caught as f32 / tally.engages.len().max(1) as f32,
        tally.deaths[0],
        tally.deaths[1],
    );
}
