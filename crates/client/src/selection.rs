//! The character chosen with a click, to keep an eye on it. It is only for who
//! looks: the rules and the server know nothing about it.

use bevy::prelude::*;

use crate::{
    actors::{ActorKind, Player},
    combat::damage::Dead,
    online::LocalPlayer,
    render::{DrawSet, dungeons::Unseen},
    social::Companions,
    state::AppState,
};

/// Never the player of this screen.
#[derive(Resource, Default, Debug)]
pub struct Selection(pub Option<Entity>);

/// The companion chosen by name in the window of the party. The name, because
/// who is far away does not exist on this computer.
#[derive(Resource, Default, Debug)]
pub struct Tracked {
    pub name: Option<String>,
    /// Whether it is also the selected character, when it is near enough. A click
    /// on somebody else changes only this.
    pub is_target: bool,
}

pub struct SelectionPlugin;

impl Plugin for SelectionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Selection>()
            .init_resource::<Tracked>()
            .add_systems(
                Update,
                (
                    follow_tracked.before(DrawSet::Input),
                    drop_lost.after(DrawSet::Input).before(DrawSet::Effects),
                ),
            )
            .add_systems(OnExit(AppState::Playing), forget);
    }
}

fn forget(mut selection: ResMut<Selection>, mut tracked: ResMut<Tracked>) {
    selection.0 = None;
    *tracked = Tracked::default();
}

type Standing = (Without<Dead>, Without<Unseen>, Without<LocalPlayer>);

/// The chosen companion is selected again when it comes back in sight, and
/// forgotten when it leaves the party.
fn follow_tracked(
    companions: Res<Companions>,
    people: Query<(Entity, &Player), Standing>,
    mut tracked: ResMut<Tracked>,
    mut selection: ResMut<Selection>,
) {
    let Some(name) = &tracked.name else {
        return;
    };
    if !companions.0.iter().any(|companion| companion.name == *name) {
        *tracked = Tracked::default();
        return;
    }
    if tracked.is_target && selection.0.is_none() {
        let found = people.iter().find(|(_, player)| player.name == *name);
        if let Some((entity, _)) = found {
            selection.0 = Some(entity);
        }
    }
}

/// Who falls or goes out of sight is not selected any more.
fn drop_lost(
    mut selection: ResMut<Selection>,
    standing: Query<(), (With<ActorKind>, Without<Dead>, Without<Unseen>)>,
) {
    if selection.0.is_some_and(|entity| !standing.contains(entity)) {
        selection.0 = None;
    }
}
