use bevy::prelude::*;

use super::{
    DamageRecap, RecapRow, RecapSpell, RecapTotals, ledger_foe::LedgerFoe,
    ledger_spell::LedgerSpell,
};
use crate::{
    combat::effects::Cause,
    config::{RECAP_MEMORY, RECAP_PAUSE, RECAP_ROWS},
};

/// The totals of the current fight of a player. Only on the server.
#[derive(Component, Clone, Debug, Default)]
pub struct DamageLedger {
    /// Time of the last blow given or taken.
    last_blow: f64,
    foes: Vec<LedgerFoe>,
    /// Sums of each second.
    totals: Vec<(u32, RecapTotals)>,
    /// Who took the last health, and with what.
    fatal: Option<(Entity, Cause)>,
}

impl DamageLedger {
    pub(crate) fn fatal_author(&self) -> Option<Entity> {
        self.fatal.map(|(author, _)| author)
    }

    /// Whether the last health was taken by another player.
    pub fn killed_by_player(&self) -> bool {
        self.fatal.is_some_and(|(author, _)| {
            self.foes
                .iter()
                .any(|foe| foe.author == author && foe.is_player)
        })
    }

    /// A blow given or taken: after a long pause it starts a new fight.
    fn open(&mut self, now: f64) -> &mut RecapTotals {
        if now - self.last_blow > RECAP_PAUSE {
            *self = Self::default();
        }
        self.last_blow = now;
        self.forget_old(now);
        self.second(now)
    }

    fn second(&mut self, now: f64) -> &mut RecapTotals {
        let second = now as u32;
        if self.totals.last().is_none_or(|(last, _)| *last != second) {
            self.totals.push((second, RecapTotals::default()));
        }
        let last = self.totals.len() - 1;
        &mut self.totals[last].1
    }

    fn forget_old(&mut self, now: f64) {
        let oldest = (now - RECAP_MEMORY).max(0.0) as u32;
        self.totals.retain(|(second, _)| *second >= oldest);
        for foe in &mut self.foes {
            for spell in &mut foe.spells {
                spell.seconds.retain(|(second, ..)| *second >= oldest);
            }
            foe.spells.retain(|spell| !spell.seconds.is_empty());
        }
        self.foes.retain(|foe| !foe.spells.is_empty());
    }

    pub(super) fn dealt(&mut self, now: f64, amount: f32) {
        self.open(now).dealt += amount;
    }

    /// Healing alone does not start a fight, and does not keep one going.
    pub(super) fn healed(&mut self, now: f64, amount: f32) {
        if now - self.last_blow <= RECAP_PAUSE {
            self.second(now).healed += amount;
        }
    }

    /// `is_player` is missing when the author is no longer there: then what was
    /// known about them stays.
    pub(super) fn suffered(
        &mut self,
        now: f64,
        author: Entity,
        name: impl FnOnce() -> String,
        is_player: Option<bool>,
        cause: Cause,
        sums: RecapTotals,
        is_fatal: bool,
    ) {
        self.open(now).add(&sums);
        let index = match self.foes.iter().position(|foe| foe.author == author) {
            Some(index) => index,
            None => {
                self.foes.push(LedgerFoe {
                    author,
                    name: name(),
                    is_player: is_player.unwrap_or(false),
                    spells: Vec::new(),
                });
                self.foes.len() - 1
            }
        };
        let foe = &mut self.foes[index];
        foe.is_player = is_player.unwrap_or(foe.is_player);
        let spell = match foe.spells.iter().position(|spell| spell.cause == cause) {
            Some(spell) => spell,
            None => {
                foe.spells.push(LedgerSpell {
                    cause,
                    seconds: Vec::new(),
                });
                foe.spells.len() - 1
            }
        };
        foe.spells[spell].add(now as u32, sums.taken);
        if is_fatal {
            self.fatal = Some((author, cause));
        }
    }

    /// What to tell to who fell now.
    pub(super) fn recap(&self, now: f64) -> DamageRecap {
        let second = now as u32;
        let mut foes: Vec<(Entity, RecapRow)> = self
            .foes
            .iter()
            .map(|foe| {
                let mut spells: Vec<RecapSpell> = foe
                    .spells
                    .iter()
                    .map(|spell| RecapSpell {
                        cause: spell.cause,
                        total: spell.seconds.iter().map(|(_, amount, _)| amount).sum(),
                        hits: spell
                            .seconds
                            .iter()
                            .fold(0, |sum, (.., hits)| sum.saturating_add(*hits)),
                        moments: spell
                            .seconds
                            .iter()
                            .map(|(at, _, hits)| (second.saturating_sub(*at).min(255) as u8, *hits))
                            .collect(),
                    })
                    .collect();
                spells.sort_by(|a, b| b.total.total_cmp(&a.total));
                let row = RecapRow {
                    name: foe.name.clone(),
                    total: spells.iter().map(|spell| spell.total).sum(),
                    spells,
                };
                (foe.author, row)
            })
            .collect();
        foes.sort_by(|a, b| b.1.total.total_cmp(&a.1.total));
        // Who gave the last blow has a row, whatever they did before it.
        let fatal_place = self
            .fatal
            .and_then(|(author, _)| foes.iter().position(|(other, _)| *other == author));
        if let Some(place) = fatal_place.filter(|place| *place >= RECAP_ROWS) {
            foes.swap(RECAP_ROWS - 1, place);
        }
        let others = foes.iter().skip(RECAP_ROWS).map(|(_, row)| row.total).sum();
        foes.truncate(RECAP_ROWS);
        let last_blow = self.fatal.and_then(|(author, cause)| {
            let row = foes.iter().position(|(other, _)| *other == author)?;
            Some((row as u8, cause))
        });
        let mut totals = RecapTotals::default();
        for (_, sums) in &self.totals {
            totals.add(sums);
        }
        DamageRecap {
            rows: foes.into_iter().map(|(_, row)| row).collect(),
            others,
            totals,
            last_blow,
            finisher: None,
        }
    }
}
