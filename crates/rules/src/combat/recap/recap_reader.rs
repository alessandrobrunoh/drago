use bevy::prelude::*;
use bevy_replicon::prelude::*;

use super::DamageRecap;

/// The only client that receives the recap of a character: nobody, until the
/// network knows who plays it. A filter of its own, because that of
/// [`Controller`](crate::net::Controller) is full.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[component(immutable)]
pub(crate) struct RecapReader(pub Option<Entity>);

impl VisibilityFilter for RecapReader {
    type ClientComponent = AuthorizedClient;
    type Scope = SingleComponent<DamageRecap>;

    fn is_visible(&self, client: Entity, _: Option<&Self::ClientComponent>) -> bool {
        self.0 == Some(client)
    }
}
