//! `DATABASE_URL=postgres://... cargo run -p drago-server`
//!
//! Alone it accepts only players on this same computer. `deploy` shows how to
//! open it to everybody:
//! - `DRAGO_DOMAIN`: name or address where players find the game;
//! - `DRAGO_LOGINS`: where the login service listens. It does not encrypt, so
//!   only the program that answers in HTTPS must be able to reach it;
//! - `DRAGO_TEST_COMMANDS`: with `1` everybody can use the commands to try the
//!   game, such as `/spawn`.

use std::{
    env,
    net::{Ipv4Addr, SocketAddr, ToSocketAddrs},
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
    social::TestCommands,
    world::generate::generate,
};
use drago_server::{
    GameServerPlugin,
    door::Address,
    records::{Records, RecordsPlugin},
};

/// Address of the game for who is outside.
fn find(domain: &str) -> Result<SocketAddr, BevyError> {
    (domain, SERVER_PORT)
        .to_socket_addrs()
        .ok()
        .and_then(|mut addresses| addresses.find(SocketAddr::is_ipv4))
        .ok_or_else(|| format!("DRAGO_DOMAIN: {domain} non porta a nessun indirizzo IPv4").into())
}

fn main() -> Result<AppExit, BevyError> {
    let database = env::var("DATABASE_URL")
        .map_err(|_| "DATABASE_URL manca: indica il database PostgreSQL da usare")?;
    // The same number works twice: logins use TCP, the game uses UDP.
    let here = SocketAddr::from((Ipv4Addr::LOCALHOST, SERVER_PORT));
    let logins = match env::var("DRAGO_LOGINS") {
        Ok(address) => address
            .parse()
            .map_err(|_| "DRAGO_LOGINS deve essere un indirizzo con la porta")?,
        Err(_) => here,
    };
    let public = env::var("DRAGO_DOMAIN")
        .ok()
        .map(|domain| find(&domain))
        .transpose()?;
    let listen = match public {
        Some(_) => SocketAddr::from((Ipv4Addr::UNSPECIFIED, SERVER_PORT)),
        None => here,
    };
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
    .insert_resource(Records::open(&database, logins)?)
    .add_plugins((
        RulesPlugin {
            map: generate(MAP_SEED),
            luck,
        },
        GameServerPlugin {
            address: Address {
                listen,
                public,
                most_players: 200,
            },
        },
        RecordsPlugin,
    ));
    if env::var("DRAGO_TEST_COMMANDS").is_ok_and(|value| value == "1") {
        app.insert_resource(TestCommands);
    }
    Ok(app.run())
}
