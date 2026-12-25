//! `DATABASE_URL=postgres://... cargo run -p drago-server`

use std::{
    env,
    net::{Ipv4Addr, SocketAddr},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use bevy::{
    app::{ScheduleRunnerPlugin, TerminalCtrlCHandlerPlugin},
    log::LogPlugin,
    prelude::*,
    state::app::StatesPlugin,
};
use drago_rules::{
    RulesPlugin,
    config::{MAP_SEED, SERVER_PORT, TICKS_PER_SECOND},
    world::generate::generate,
};
use drago_server::{
    GameServerPlugin,
    door::Address,
    records::{Records, RecordsPlugin},
};

fn main() -> Result<AppExit, BevyError> {
    let database = env::var("DATABASE_URL")
        .map_err(|_| "DATABASE_URL manca: indica il database PostgreSQL da usare")?;
    // Logins are not encrypted yet: nobody outside this computer can connect.
    // The same number works twice: logins use TCP, the game uses UDP.
    let here = SocketAddr::from((Ipv4Addr::LOCALHOST, SERVER_PORT));
    // The map is always the same, chests and drops are not.
    let luck = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_nanos() as u64);
    let step = Duration::from_secs_f64(1.0 / TICKS_PER_SECOND);

    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins.set(ScheduleRunnerPlugin::run_loop(step)),
        LogPlugin::default(),
        StatesPlugin,
        TerminalCtrlCHandlerPlugin,
    ))
    .insert_resource(Records::open(&database, here)?)
    .add_plugins((
        RulesPlugin {
            map: generate(MAP_SEED),
            luck,
        },
        GameServerPlugin {
            address: Address {
                listen: here,
                public: None,
                most_players: 200,
            },
        },
        RecordsPlugin,
    ));
    Ok(app.run())
}
