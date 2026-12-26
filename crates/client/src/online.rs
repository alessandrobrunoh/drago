//! The connection to a server, and which of the players is ours.

use std::{
    net::{Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket},
    sync::{
        Mutex,
        mpsc::{Receiver, TryRecvError, channel},
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use bevy::prelude::*;
use bevy_replicon::prelude::*;
use bevy_replicon_renet::{
    RenetChannelsExt, RenetClient, RepliconRenetClientPlugin,
    netcode::{ClientAuthentication, ConnectToken, NetcodeClientTransport},
    renet::ConnectionConfig,
};
use drago_rules::{config::SERVER_PORT, net::Online};

use crate::{actors::Player, render::DrawSet, state::AppState};

/// The player of the person in front of this screen.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct LocalPlayer;

/// Number of our character. Zero in single player.
#[derive(Resource, Clone, Copy, Debug, Default)]
struct OwnId(u64);

/// Why the last connection ended, shown on the starting screen.
#[derive(Resource, Clone, Debug, Default)]
pub struct ConnectionProblem(pub Option<String>);

/// The person wants to go back to the starting screen.
#[derive(Message, Clone, Copy, Debug)]
pub struct LeaveGame;

/// The connection is about to close because the person asked for it.
#[derive(Resource)]
struct Goodbye;

pub struct OnlinePlugin;

impl Plugin for OnlinePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(RepliconRenetClientPlugin)
            .init_resource::<OwnId>()
            .init_resource::<ConnectionProblem>()
            .init_resource::<ServerAddress>()
            .add_message::<LeaveGame>()
            .add_systems(Update, finish_login.run_if(resource_exists::<Waiting>))
            .add_systems(
                Update,
                leave_game
                    .run_if(on_message::<LeaveGame>)
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(OnEnter(ClientState::Connected), enter_world)
            .add_systems(
                OnEnter(ClientState::Disconnected),
                leave_world.run_if(resource_exists::<Online>),
            )
            .add_systems(OnExit(AppState::Playing), forget_world)
            .add_systems(OnEnter(AppState::Menu), go_offline)
            .add_systems(
                Update,
                find_own_player
                    .before(DrawSet::Dress)
                    .run_if(in_state(AppState::Playing)),
            )
            .add_observer(explain_mismatch);
    }
}

/// Address of the login service.
#[derive(Resource, Clone, Debug)]
pub struct ServerAddress(pub String);

impl Default for ServerAddress {
    /// `DRAGO_SERVER` when the game starts, or else when it was built: that is
    /// how the copies for the players know the server. Otherwise this computer.
    fn default() -> Self {
        Self(
            std::env::var("DRAGO_SERVER")
                .ok()
                .or(option_env!("DRAGO_SERVER").map(str::to_owned))
                .unwrap_or_else(|| format!("http://127.0.0.1:{SERVER_PORT}")),
        )
    }
}

/// Whether a password can travel to this address without being read by others.
fn is_private(server: &str) -> bool {
    let Ok(address) = server.parse::<ureq::http::Uri>() else {
        return false;
    };
    address.scheme_str() == Some("https")
        || matches!(address.host(), Some("127.0.0.1" | "localhost" | "[::1]"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entrance {
    Login,
    /// Creates the account first.
    Register,
}

type LoginAnswer = Result<Box<ConnectToken>, String>;

/// The login service has not answered yet.
#[derive(Resource)]
pub struct Waiting(Mutex<Receiver<LoginAnswer>>);

/// Asks for a ticket on another thread, because the answer takes time.
pub fn log_in(
    commands: &mut Commands,
    server: &ServerAddress,
    entrance: Entrance,
    name: String,
    password: String,
) {
    let (answer, waiting) = channel();
    let server = server.0.clone();
    std::thread::spawn(move || {
        // Nobody listens any more if the game was closed.
        let _ = answer.send(ask_ticket(&server, entrance, &name, &password));
    });
    commands.insert_resource(Waiting(Mutex::new(waiting)));
    commands.insert_resource(ConnectionProblem::default());
}

fn ask_ticket(server: &str, entrance: Entrance, name: &str, password: &str) -> LoginAnswer {
    let page = match entrance {
        Entrance::Login => "login",
        Entrance::Register => "register",
    };
    if !is_private(server) {
        return Err("L'indirizzo del server deve iniziare con https://".to_owned());
    }
    let silence = || "Il server non risponde".to_owned();
    let unreachable = |_| silence();
    let mut answer = ureq::post(format!("{server}/{page}"))
        .config()
        // The text of a refusal explains it.
        .http_status_as_error(false)
        // Following one could take the password somewhere else.
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(20)))
        .build()
        .send_form([("name", name), ("password", password)])
        .map_err(unreachable)?;
    if !answer.status().is_success() {
        let reason = answer.body_mut().read_to_string().map_err(unreachable)?;
        // The proxy in front (Traefik) answers without words when the game
        // server is off, with a line like "503 Service Unavailable", and an
        // address that is not ours with a whole page. Our refusals are short
        // phrases.
        let is_status_line = reason
            .get(..4)
            .is_some_and(|s| s.as_bytes()[..3].iter().all(u8::is_ascii_digit) && &s[3..] == " ");
        let is_ours =
            (1..200).contains(&reason.len()) && !reason.starts_with('<') && !is_status_line;
        return Err(if is_ours { reason } else { silence() });
    }
    let bytes = answer.body_mut().read_to_vec().map_err(unreachable)?;
    ConnectToken::read(&mut bytes.as_slice())
        .map(Box::new)
        .map_err(|_| "Il server usa un'altra versione del gioco".to_owned())
}

fn finish_login(world: &mut World) {
    let waiting = world.resource_mut::<Waiting>();
    let answer = waiting
        .0
        .lock()
        .map_or(Err(TryRecvError::Disconnected), |waiting| {
            waiting.try_recv()
        });
    let answer = match answer {
        Ok(answer) => answer,
        Err(TryRecvError::Empty) => return,
        Err(TryRecvError::Disconnected) => Err("Il server non risponde".to_owned()),
    };
    world.remove_resource::<Waiting>();
    let result =
        answer.and_then(|ticket| connect(world, *ticket).map_err(|problem| problem.to_string()));
    if let Err(problem) = result {
        world.resource_mut::<ConnectionProblem>().0 = Some(problem);
    }
}

/// Starts to connect with the ticket received at login.
pub fn connect(world: &mut World, ticket: ConnectToken) -> Result<(), BevyError> {
    let channels = world.resource::<RepliconChannels>();
    let client = RenetClient::new(ConnectionConfig {
        server_channels_config: channels.server_configs(),
        client_channels_config: channels.client_configs(),
        ..default()
    });
    let is_v6 = ticket.server_addresses[0].is_some_and(|address| address.is_ipv6());
    let here: SocketAddr = if is_v6 {
        (Ipv6Addr::UNSPECIFIED, 0).into()
    } else {
        (Ipv4Addr::UNSPECIFIED, 0).into()
    };
    let id = ticket.client_id;
    let transport = NetcodeClientTransport::new(
        SystemTime::now().duration_since(UNIX_EPOCH)?,
        ClientAuthentication::Secure {
            connect_token: ticket,
        },
        UdpSocket::bind(here)?,
    )?;
    world.insert_resource(Online);
    world.insert_resource(OwnId(id));
    world.insert_resource(ConnectionProblem::default());
    world.insert_resource(client);
    world.insert_resource(transport);
    Ok(())
}

fn enter_world(mut next: ResMut<NextState<AppState>>) {
    // Late joins get ActiveSpell and Channeling with elapsed time intact.
    // Rules advance both clocks; drawing must not depend on a Released event.
    next.set(AppState::Playing);
}

/// With a server the menu comes after the goodbye: see [`leave_world`].
fn leave_game(
    mut commands: Commands,
    client: Option<ResMut<RenetClient>>,
    mut next: ResMut<NextState<AppState>>,
) {
    if let Some(mut client) = client {
        client.disconnect();
        commands.insert_resource(Goodbye);
    } else {
        next.set(AppState::Menu);
    }
}

/// Also runs when the server never answered.
fn leave_world(
    mut commands: Commands,
    state: Res<State<AppState>>,
    transport: Option<Res<NetcodeClientTransport>>,
    goodbye: Option<Res<Goodbye>>,
    mut problem: ResMut<ConnectionProblem>,
    mut next: ResMut<NextState<AppState>>,
) {
    commands.remove_resource::<Goodbye>();
    if problem.0.is_none() && goodbye.is_none() {
        let reason = transport.and_then(|transport| transport.disconnect_reason());
        problem.0 = Some(match reason {
            Some(reason) => format!("Connessione chiusa: {reason}"),
            None => "Connessione chiusa".to_owned(),
        });
    }
    commands.remove_resource::<RenetClient>();
    commands.remove_resource::<NetcodeClientTransport>();
    if *state.get() == AppState::Menu {
        commands.remove_resource::<Online>();
    } else {
        // Until the menu appears the world must stay still: see `go_offline`.
        next.set(AppState::Menu);
    }
}

fn go_offline(mut commands: Commands) {
    commands.remove_resource::<Online>();
    commands.insert_resource(OwnId::default());
}

fn forget_world(mut commands: Commands, remote: Query<Entity, With<Remote>>) {
    for entity in &remote {
        commands.entity(entity).despawn();
    }
}

fn find_own_player(
    mut commands: Commands,
    own: Res<OwnId>,
    players: Query<(Entity, &Player), Without<LocalPlayer>>,
) {
    for (entity, player) in &players {
        if player.id == own.0 {
            commands.entity(entity).insert(LocalPlayer);
        }
    }
}

fn explain_mismatch(_: On<ProtocolMismatch>, mut problem: ResMut<ConnectionProblem>) {
    problem.0 = Some("Il server usa un'altra versione del gioco".to_owned());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passwords_never_travel_in_clear() {
        for server in [
            "https://gioco.example.it",
            "http://127.0.0.1:4700",
            "http://localhost:4700",
            "http://[::1]:4700",
        ] {
            assert!(is_private(server), "{server}");
        }
        for server in [
            "http://gioco.example.it",
            "http://127.0.0.1.example.it",
            "http://localhost@example.it",
            "gioco.example.it",
            "",
        ] {
            assert!(!is_private(server), "{server}");
        }
    }
}
