//! Field banners: who keeps one raised and who feels its aura.

use bevy::prelude::*;

use super::{Banner, Side};
use crate::{
    actors::{Player, Position},
    battle::{Queued, Team},
    combat::{damage::Dead, spells::StatusId, status::Statuses},
    dungeons::Inside,
    items::{catalog::ItemId, inventory::Inventory},
    mounts::Riding,
    world::grid::Map,
};

/// Tiles around a banner where its aura is felt.
const AURA: f32 = 8.0;

/// Battles and dungeons have nothing to do with the siege.
type Besieging = (Without<Team>, Without<Queued>, Without<Inside>);

/// A banner ends with death, in the saddle, out of the bag, without a side and
/// wherever the siege does not reach.
pub(super) fn lower_banners(
    mut commands: Commands,
    map: Res<Map>,
    carriers: Query<
        (
            Entity,
            &Inventory,
            Has<Side>,
            Has<Dead>,
            Has<Riding>,
            Has<Team>,
            Has<Queued>,
            Has<Inside>,
        ),
        With<Banner>,
    >,
) {
    for (entity, inventory, has_guild, is_dead, is_riding, team, queued, inside) in &carriers {
        let is_gone = map.plot.is_none()
            || !has_guild
            || is_dead
            || is_riding
            || team
            || queued
            || inside
            || inventory.count(ItemId::FieldBanner) == 0;
        if is_gone {
            commands.entity(entity).remove::<Banner>();
        }
    }
}

/// Each member of a side has one level for each banner of the side nearby, up
/// to what the status allows.
pub(super) fn give_auras(
    map: Res<Map>,
    carriers: Query<(&Position, &Side), (With<Banner>, Without<Dead>, Besieging)>,
    mut players: Query<
        (
            Entity,
            &Position,
            Option<&Side>,
            &mut Statuses,
            Has<Dead>,
            Has<Team>,
            Has<Queued>,
            Has<Inside>,
        ),
        With<Player>,
    >,
) {
    if map.plot.is_none() {
        return;
    }
    let banners: Vec<_> = carriers
        .iter()
        .map(|(position, side)| (position.0, side.id))
        .collect();
    let def = StatusId::Bannered.def();
    for (entity, position, side, mut statuses, is_dead, team, queued, inside) in &mut players {
        let near = side
            .filter(|_| !(is_dead || team || queued || inside))
            .map_or(0, |side| {
                banners
                    .iter()
                    .filter(|(at, id)| *id == side.id && at.distance(position.0) <= AURA)
                    .count()
            });
        let levels = near.min(usize::from(def.max_stacks)) as u8;
        // Untouched statuses are not sent again.
        if statuses.level_of(def) != levels {
            statuses.set_levels(def, levels, entity);
        }
    }
}
