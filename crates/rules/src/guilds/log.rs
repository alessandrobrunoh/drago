//! What was done in a guild: who, what and when.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::{
    config::{GUILD_LOG_JOIN, GUILD_LOG_LINES, GUILD_LOG_TIME},
    items::catalog::ItemId,
};

/// Names are those of when it happened.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogLine {
    /// Grows with time, among all the guilds.
    pub number: u64,
    /// Seconds from 1970.
    pub at: u64,
    pub who: String,
    pub what: LogEvent,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LogEvent {
    Created,
    Joined {
        by: String,
    },
    Left,
    Expelled {
        who: String,
    },
    RoleChanged {
        who: String,
        role: String,
    },
    CommandGiven {
        who: String,
    },
    RoleAdded {
        role: String,
    },
    RoleEdited {
        role: String,
    },
    RoleRemoved {
        role: String,
    },
    MessageChanged,
    LookChanged,
    TabBought {
        tab: String,
        gold: u64,
    },
    TabEdited {
        tab: String,
    },
    AccessChanged {
        tab: String,
        role: String,
    },
    Put {
        tab: String,
        item: ItemId,
        count: u32,
    },
    Took {
        tab: String,
        item: ItemId,
        count: u32,
    },
    GoldTransferred {
        gold: u64,
        withdrew: bool,
    },
}

impl LogEvent {
    /// What happened, to be written after the name of who did it.
    pub fn text(&self) -> String {
        match self {
            Self::Created => "crea la gilda".to_owned(),
            Self::Joined { by } => format!("entra nella gilda, su invito di {by}"),
            Self::Left => "lascia la gilda".to_owned(),
            Self::Expelled { who } => format!("espelle {who}"),
            Self::RoleChanged { who, role } => format!("dà a {who} il ruolo {role}"),
            Self::CommandGiven { who } => format!("passa il comando a {who}"),
            Self::RoleAdded { role } => format!("crea il ruolo {role}"),
            Self::RoleEdited { role } => format!("modifica il ruolo {role}"),
            Self::RoleRemoved { role } => format!("cancella il ruolo {role}"),
            Self::MessageChanged => "cambia il messaggio della gilda".to_owned(),
            Self::LookChanged => "cambia colore e stemma della gilda".to_owned(),
            Self::TabBought { tab, gold } => format!("compra la scheda {tab} per {gold} Gold"),
            Self::TabEdited { tab } => format!("modifica la scheda {tab}"),
            Self::AccessChanged { tab, role } => {
                format!("cambia che cosa può fare {role} nella scheda {tab}")
            }
            Self::Put { tab, item, count } => {
                format!("mette {count} × {} in {tab}", item.def().full_name())
            }
            Self::Took { tab, item, count } => {
                format!("prende {count} × {} da {tab}", item.def().full_name())
            }
            Self::GoldTransferred {
                gold,
                withdrew: true,
            } => format!("preleva {gold} Gold"),
            Self::GoldTransferred {
                gold,
                withdrew: false,
            } => format!("deposita {gold} Gold"),
        }
    }

    pub fn is_about_tabs(&self) -> bool {
        matches!(
            self,
            Self::TabBought { .. }
                | Self::TabEdited { .. }
                | Self::AccessChanged { .. }
                | Self::Put { .. }
                | Self::Took { .. }
        )
    }

    /// Adds the pieces of `next` to these, when both move the same item of the
    /// same tab in the same way.
    fn join(&mut self, next: &Self) -> bool {
        match (self, next) {
            (
                Self::Put { tab, item, count },
                Self::Put {
                    tab: other_tab,
                    item: other,
                    count: more,
                },
            )
            | (
                Self::Took { tab, item, count },
                Self::Took {
                    tab: other_tab,
                    item: other,
                    count: more,
                },
            ) if tab == other_tab && item == other => {
                *count = count.saturating_add(*more);
                true
            }
            _ => false,
        }
    }
}

/// The lines of one guild, the oldest first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Log(VecDeque<LogLine>);

impl Log {
    /// Adds a line, or joins it to the last one. Returns the line to save, which
    /// has the number of the one that it joined.
    pub fn add(&mut self, line: LogLine) -> LogLine {
        self.trim(line.at);
        let joined = self.0.back_mut().and_then(|last| {
            let is_near = line.at.saturating_sub(last.at) <= GUILD_LOG_JOIN;
            (is_near && last.who == line.who && last.what.join(&line.what)).then(|| {
                last.at = line.at;
                last.clone()
            })
        });
        joined.unwrap_or_else(|| {
            self.0.push_back(line.clone());
            if self.0.len() > GUILD_LOG_LINES {
                self.0.pop_front();
            }
            line
        })
    }

    /// Forgets the lines that are too old.
    pub fn trim(&mut self, now: u64) {
        while self
            .0
            .front()
            .is_some_and(|line| now.saturating_sub(line.at) > GUILD_LOG_TIME)
        {
            self.0.pop_front();
        }
    }

    /// Up to `most` lines older than the number `before`, the newest first, and
    /// whether there is nothing older.
    pub fn page(&self, before: Option<u64>, most: usize) -> (Vec<LogLine>, bool) {
        let mut older = self
            .0
            .iter()
            .rev()
            .filter(|line| before.is_none_or(|before| line.number < before));
        let lines = older.by_ref().take(most).cloned().collect();
        (lines, older.next().is_none())
    }
}
