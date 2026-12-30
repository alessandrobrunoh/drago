//! The battle without a window: each update of the app is one step of the rules,
//! however long it takes. It never asks what time it is.

use std::time::Duration;

use bevy::{
    app::ScheduleRunnerPlugin, prelude::*, state::app::StatesPlugin, time::TimeUpdateStrategy,
};
use drago_rules::{RulesPlugin, config::TICKS_PER_SECOND, state::AppState, world::grid::Map};

use crate::{
    battle::{BattlePlugin, Clash, set_up},
    field::Field,
};

/// The rules and the battle, still without anybody. More can be added to it
/// before [`begin`].
pub fn app(map: Map, field: Field, luck: u64) -> App {
    let mut app = App::new();
    app.add_plugins((
        // Whoever has the app asks for the steps.
        MinimalPlugins.build().disable::<ScheduleRunnerPlugin>(),
        StatesPlugin,
        RulesPlugin { map, luck },
        BattlePlugin,
    ))
    .insert_resource(field)
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        1.0 / TICKS_PER_SECOND,
    )));
    app
}

/// Opens the world and puts the armies in it.
pub fn begin(app: &mut App, clash: Clash) {
    app.finish();
    app.cleanup();
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Playing);
    app.update();
    set_up(app.world_mut(), clash);
}
