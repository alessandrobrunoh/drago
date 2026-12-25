//! The game server: the rules of the game, a network port, a login service and a
//! database. No graphics.

use bevy::prelude::*;
use bevy_replicon_renet::RepliconRenetServerPlugin;
use drago_rules::state::AppState;

pub mod accounts;
pub mod door;
mod limits;
pub mod people;
pub mod records;
pub mod storage;

/// Lets one person enter with one character, once.
pub use bevy_replicon_renet::netcode::ConnectToken as Ticket;

/// The world and its door. Needs `RulesPlugin`. Without `RecordsPlugin` nothing
/// is kept, and only `people::admit` lets somebody in.
pub struct GameServerPlugin {
    pub address: door::Address,
}

impl Plugin for GameServerPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(RepliconRenetServerPlugin)
            .insert_resource(self.address)
            .init_resource::<people::Expected>()
            .add_message::<people::Left>()
            .add_systems(Startup, (door::open, start))
            .add_systems(
                Update,
                (
                    people::remember_fights,
                    people::welcome,
                    people::notice_lost,
                    people::leave,
                )
                    .chain(),
            );
    }
}

/// The world is always on.
fn start(mut next: ResMut<NextState<AppState>>) {
    next.set(AppState::Playing);
}
