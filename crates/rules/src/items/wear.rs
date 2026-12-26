//! Fighting wears the items out: a minute of blows given wears the weapon, a
//! minute of blows taken wears what is worn.

use bevy::prelude::*;

use super::{
    catalog::Slot,
    durability::{WEAR, WEAR_EVERY},
    inventory::Inventory,
};
use crate::{battle::Team, combat::definition::Side, combat::fight::Blow, mounts::Riding};

/// Seconds already paid for. Only the rules keep it.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Wear {
    weapon: f32,
    clothes: f32,
}

const CLOTHES: [Slot; 3] = [Slot::Helmet, Slot::Armor, Slot::Shoes];

type Wearer = (
    &'static mut Inventory,
    &'static mut Wear,
    Has<Riding>,
    Has<Team>,
);

pub(super) fn wear_items(
    mut commands: Commands,
    time: Res<Time>,
    mut blows: MessageReader<Blow>,
    newcomers: Query<Entity, (With<Inventory>, Without<Wear>)>,
    mut players: Query<Wearer>,
) {
    for entity in &newcomers {
        commands.entity(entity).insert(Wear::default());
    }
    for (_, mut wear, ..) in &mut players {
        wear.weapon = (wear.weapon - time.delta_secs()).max(0.0);
        wear.clothes = (wear.clothes - time.delta_secs()).max(0.0);
    }
    for blow in blows.read().filter(|blow| blow.side == Side::Hostile) {
        // Nothing wears out in the arena, and the animal strikes with its own.
        if blow.author != blow.target
            && let Ok((mut inventory, mut wear, false, false)) = players.get_mut(blow.author)
            && wear.weapon <= 0.0
        {
            wear.weapon = WEAR_EVERY;
            inventory.wear(&[Slot::Weapon], WEAR);
        }
        if let Ok((mut inventory, mut wear, _, false)) = players.get_mut(blow.target)
            && wear.clothes <= 0.0
        {
            wear.clothes = WEAR_EVERY;
            inventory.wear(&CLOTHES, WEAR);
        }
    }
}
