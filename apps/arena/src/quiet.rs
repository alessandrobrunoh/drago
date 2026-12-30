//! A page has no clock for `SystemTime`: asking it what day it is stops the
//! game. Two systems of the rules do, for markets and guilds, which no battle
//! has. They are private, so they are found by name.

use bevy::{
    ecs::{
        schedule::{InternedSystemSet, ScheduleCleanupPolicy},
        system::System,
    },
    prelude::*,
};

/// The systems of the rules that ask for the date.
const DATED: [&str; 2] = ["::watch_presence", "::end_old_orders"];

/// Removes them, before the first step. It fails at once if the rules have
/// changed, instead of a minute into a battle.
pub fn stop_the_clocks(app: &mut App) {
    let sets = DATED.map(|name| set_of(app, name));
    for (name, set) in DATED.into_iter().zip(sets) {
        let removed =
            app.remove_systems_in_set(FixedUpdate, set, ScheduleCleanupPolicy::RemoveSystemsOnly);
        assert!(
            matches!(removed, Ok(1)),
            "{name} is still there: {removed:?}"
        );
    }
}

/// The set that holds only the system with this name. The names can be read as
/// long as the schedule has never run.
fn set_of(app: &App, name: &str) -> InternedSystemSet {
    let schedule = app
        .get_schedule(FixedUpdate)
        .expect("the rules run at a fixed pace");
    schedule
        .graph()
        .systems
        .iter()
        .find(|(_, system, _)| system.name().ends_with(name))
        .and_then(|(_, system, _)| system.default_system_sets().first().copied())
        .unwrap_or_else(|| panic!("the rules have no system {name}"))
}
