use bevy::prelude::*;

use super::DamageLedger;
use crate::combat::damage::Dead;

/// Who just fell, on the ground or for good, receives the recap.
pub(crate) fn write_recaps(
    mut commands: Commands,
    time: Res<Time>,
    fallen: Query<(Entity, &DamageLedger), Added<Dead>>,
) {
    for (entity, ledger) in &fallen {
        commands
            .entity(entity)
            .insert(ledger.recap(time.elapsed_secs_f64()));
    }
}
