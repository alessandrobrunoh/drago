//! The network port of the game, and the tickets to pass through it.
//!
//! A ticket is encrypted with a key that never leaves the server: nobody can
//! write one for a character that is not theirs.

use std::{
    net::{SocketAddr, UdpSocket},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use bevy::prelude::*;
use bevy_replicon::prelude::*;
use bevy_replicon_renet::{
    RenetChannelsExt, RenetServer,
    netcode::{
        ConnectToken, NetcodeServerTransport, ServerAuthentication, ServerConfig,
        TokenGenerationError, generate_random_bytes,
    },
    renet::ConnectionConfig,
};
use drago_rules::net::PROTOCOL;

/// Time to use a ticket after the login.
pub const TICKET_LIFE: Duration = Duration::from_secs(30);
/// Seconds of silence after which a connection is lost.
const SILENCE: i32 = 8;

/// Where to listen for players.
#[derive(Resource, Clone, Copy, Debug)]
pub struct Address {
    pub listen: SocketAddr,
    /// Address the players connect to, when it is not the same.
    pub public: Option<SocketAddr>,
    pub most_players: usize,
}

#[derive(Resource)]
pub struct Door {
    key: [u8; 32],
    listen: SocketAddr,
    public: SocketAddr,
}

impl Door {
    /// The port really in use, even if any free one was asked.
    pub fn listen(&self) -> SocketAddr {
        self.listen
    }

    pub fn ticket(&self, character: u64) -> Result<ConnectToken, TokenGenerationError> {
        ConnectToken::generate(
            now(),
            PROTOCOL,
            TICKET_LIFE.as_secs(),
            character,
            SILENCE,
            vec![self.public],
            None,
            &self.key,
        )
    }
}

fn now() -> Duration {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock is after 1970")
}

pub(super) fn open(
    mut commands: Commands,
    address: Res<Address>,
    channels: Res<RepliconChannels>,
) -> Result {
    let socket = UdpSocket::bind(address.listen)?;
    let listen = socket.local_addr()?;
    let public = address.public.unwrap_or(listen);
    let key = generate_random_bytes();
    let transport = NetcodeServerTransport::new(
        ServerConfig {
            current_time: now(),
            max_clients: address.most_players,
            protocol_id: PROTOCOL,
            public_addresses: vec![public],
            authentication: ServerAuthentication::Secure { private_key: key },
        },
        socket,
    )?;
    commands.insert_resource(RenetServer::new(ConnectionConfig {
        server_channels_config: channels.server_configs(),
        client_channels_config: channels.client_configs(),
        ..default()
    }));
    commands.insert_resource(transport);
    commands.insert_resource(Door {
        key,
        listen,
        public,
    });
    info!("i giocatori possono entrare da {public}");
    Ok(())
}
