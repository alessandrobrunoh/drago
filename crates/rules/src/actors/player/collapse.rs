use bevy::prelude::*;

use super::{Order, Queue, still::still};
use crate::{
    actors::Mover,
    combat::{fight::Fight, knocked_out::KnockedOut, status::Statuses},
    mounts::Calling,
};

type Collapsing<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut Statuses,
        &'static mut Mover,
        &'static mut Order,
        &'static mut Queue,
        &'static mut Fight,
    ),
    Added<KnockedOut>,
>;

/// Who is knocked out loses every effect and stops, but keeps every item.
pub(crate) fn collapse(mut commands: Commands, mut players: Collapsing) {
    for (entity, mut statuses, mut mover, mut order, mut queue, mut fight) in &mut players {
        statuses.clear();
        mover.stop();
        *order = Order::None;
        *queue = Queue::default();
        *fight = Fight::default();
        let mut player = commands.entity(entity);
        still(&mut player);
        player.remove::<Calling>();
    }
}
