use bevy::prelude::*;

use super::{DamageLedger, RecapTotals, Tally};
use crate::{
    actors::{ActorKind, Faction, Player},
    dungeons::masquerade::Guise,
};

type Names<'w, 's> = Query<
    'w,
    's,
    (
        &'static ActorKind,
        Option<&'static Player>,
        Option<&'static Guise>,
    ),
>;

/// The name as everybody reads it: that of the mask, for who wears one.
fn name_of(names: &Names, who: Entity) -> String {
    let Ok((kind, player, guise)) = names.get(who) else {
        return "Sconosciuto".to_owned();
    };
    match (guise, player) {
        (Some(guise), _) => guise.0.clone(),
        (_, Some(player)) if !player.name.is_empty() => player.name.clone(),
        _ => {
            let name = kind.def().name;
            name.split(',').next().unwrap_or(name).to_owned()
        }
    }
}

/// Writes the blows of this step in the ledgers of the players.
pub(crate) fn record_tallies(
    time: Res<Time>,
    mut tallies: MessageReader<Tally>,
    mut ledgers: Query<&mut DamageLedger>,
    names: Names,
    factions: Query<&Faction>,
) {
    let now = time.elapsed_secs_f64();
    for tally in tallies.read() {
        match *tally {
            Tally::Heal { target, amount } => {
                if let Ok(mut ledger) = ledgers.get_mut(target) {
                    ledger.healed(now, amount);
                }
            }
            Tally::Damage {
                author,
                target,
                cause,
                shielded,
                stopped,
                taken,
                is_fatal,
            } => {
                if author != target
                    && let Ok(mut ledger) = ledgers.get_mut(author)
                {
                    ledger.dealt(now, taken);
                }
                if let Ok(mut ledger) = ledgers.get_mut(target) {
                    let is_player = factions
                        .get(author)
                        .ok()
                        .map(|faction| author != target && *faction == Faction::Player);
                    let sums = RecapTotals {
                        taken,
                        shielded,
                        stopped,
                        ..RecapTotals::default()
                    };
                    ledger.suffered(
                        now,
                        author,
                        || name_of(&names, author),
                        is_player,
                        cause,
                        sums,
                        is_fatal,
                    );
                }
            }
        }
    }
}
