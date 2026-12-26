//! The character chosen with a click, to keep an eye on it. It is only for who
//! looks: the rules and the server know nothing about it.

use bevy::prelude::*;

use crate::{
    actors::ActorKind,
    combat::damage::Dead,
    render::{DrawSet, dungeons::Unseen},
    state::AppState,
};

/// Never the player of this screen.
#[derive(Resource, Default, Debug)]
pub struct Selection(pub Option<Entity>);

pub struct SelectionPlugin;

impl Plugin for SelectionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Selection>()
            .add_systems(
                Update,
                drop_lost.after(DrawSet::Input).before(DrawSet::Effects),
            )
            .add_systems(OnExit(AppState::Playing), forget);
    }
}

fn forget(mut selection: ResMut<Selection>) {
    selection.0 = None;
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
