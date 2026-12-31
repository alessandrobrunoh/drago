//! Guilds: people who stay together, their roles, what each may do and what they
//! did. A guild outlives a session, so it names characters by their number and
//! not by their place in the world.
//!
//! The server keeps every guild in [`Guilds`] and answers [`GuildCommand`]s.
//! Each member receives a [`GuildView`], and everybody sees the [`GuildTag`] of
//! the others. The two sides of the siege test are something else: see
//! [`crate::siege`].

mod commands;
mod guild;
mod log;
mod news;
mod refusal;
mod roles;
mod view;

pub use guild::{Guild, GuildMember, is_guild_name, is_name};
pub use log::{LogEvent, LogLine};
pub use refusal::GuildRefusal;
pub use roles::{
    Access, Deed, Permission, Permissions, Role, RoleId, outranks, permit, rank, role_of,
};
pub use view::{
    GuildInvitation, GuildNews, GuildTabView, GuildView, MemberView, OwnGuild, hear_guild,
};

use std::collections::BTreeMap;

use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::*,
};
use drago_content::ItemId;
use serde::{Deserialize, Serialize};

use crate::{
    GameSet,
    actors::Player,
    config::GUILD_LOG_PAGE,
    items::tabs::{LastTab, TabId},
    market::now,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct GuildId(pub u64);

/// On every player in a guild, sent to everybody: the line under the name.
#[derive(Component, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildTag {
    pub id: GuildId,
    pub name: String,
    pub color: u8,
    pub emblem: ItemId,
}

/// What a person asks about guilds. On a server it can contain anything, so
/// every value is checked.
#[derive(Message, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GuildCommand {
    Create {
        name: String,
        color: u8,
        emblem: ItemId,
    },
    Invite {
        name: String,
    },
    Answer {
        accepts: bool,
    },
    Leave,
    Disband,
    Expel {
        member: u64,
    },
    SetRole {
        member: u64,
        role: RoleId,
    },
    GiveCommand {
        member: u64,
    },
    /// Just above the recruit, with no permission.
    AddRole {
        name: String,
        color: u8,
    },
    EditRole {
        role: RoleId,
        name: String,
        color: u8,
        permissions: Permissions,
    },
    MoveRole {
        role: RoleId,
        up: bool,
    },
    RemoveRole {
        role: RoleId,
    },
    SetMessage {
        text: String,
    },
    SetLook {
        color: u8,
        emblem: ItemId,
    },
    SetAccess {
        tab: TabId,
        role: RoleId,
        access: Access,
    },
    /// Lines of the log older than this number, or the newest ones.
    ReadLog {
        before: Option<u64>,
    },
    DepositGold {
        amount: u64,
    },
    WithdrawGold {
        amount: u64,
    },
}

/// What changed in the guilds since the last save.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuildChanges {
    /// Each touched guild, whole, as it is now.
    pub guilds: Vec<Guild>,
    pub removed: Vec<GuildId>,
    /// A line with the number of one already saved replaces it.
    pub lines: Vec<(GuildId, LogLine)>,
    /// All those who were put out while away and do not know yet, when the list
    /// changed: number of the character and name of the guild.
    pub expelled: Option<Vec<(u64, String)>>,
}

impl GuildChanges {
    pub fn is_empty(&self) -> bool {
        self.guilds.is_empty()
            && self.removed.is_empty()
            && self.lines.is_empty()
            && self.expelled.is_none()
    }
}

/// All the guilds, in the memory of the server.
#[derive(Resource, Clone, Debug, Default)]
pub struct Guilds {
    all: BTreeMap<GuildId, Guild>,
    logs: HashMap<GuildId, log::Log>,
    expelled: BTreeMap<u64, String>,
    last_id: u64,
    last_line: u64,
    touched: HashSet<GuildId>,
    removed: Vec<GuildId>,
    lines: Vec<(GuildId, LogLine)>,
    is_expelled_changed: bool,
}

impl Guilds {
    /// As they were saved. Nothing of this is to be saved again.
    pub fn restored(
        guilds: Vec<Guild>,
        mut lines: Vec<(GuildId, LogLine)>,
        expelled: Vec<(u64, String)>,
    ) -> Self {
        let mut restored = Self {
            last_id: guilds.iter().map(|guild| guild.id.0).max().unwrap_or(0),
            all: guilds.into_iter().map(|guild| (guild.id, guild)).collect(),
            expelled: expelled.into_iter().collect(),
            ..Self::default()
        };
        lines.sort_by_key(|(_, line)| line.number);
        let now = now();
        for (guild, line) in lines {
            restored.last_line = restored.last_line.max(line.number);
            restored.logs.entry(guild).or_default().add(line);
        }
        for log in restored.logs.values_mut() {
            log.trim(now);
        }
        restored
    }

    pub fn get(&self, id: GuildId) -> Option<&Guild> {
        self.all.get(&id)
    }

    /// Who asks for this is about to change the guild: it will be saved.
    pub fn get_mut(&mut self, id: GuildId) -> Option<&mut Guild> {
        let guild = self.all.get_mut(&id)?;
        self.touched.insert(id);
        Some(guild)
    }

    pub fn iter(&self) -> impl Iterator<Item = &Guild> {
        self.all.values()
    }

    /// The guild of a character.
    pub fn of_member(&self, person: u64) -> Option<&Guild> {
        self.all
            .values()
            .find(|guild| guild.member(person).is_some())
    }

    pub fn id_of(&self, person: u64) -> Option<GuildId> {
        self.of_member(person).map(|guild| guild.id)
    }

    /// Capital letters make no difference.
    pub fn is_name_free(&self, name: &str) -> bool {
        let name = name.to_lowercase();
        self.all
            .values()
            .all(|guild| guild.name.to_lowercase() != name)
    }

    /// A number that no guild has.
    pub fn next_id(&mut self) -> GuildId {
        self.last_id += 1;
        GuildId(self.last_id)
    }

    pub fn insert(&mut self, guild: Guild) {
        self.last_id = self.last_id.max(guild.id.0);
        self.touched.insert(guild.id);
        self.all.insert(guild.id, guild);
    }

    /// Changes a guild, which is saved only when the change is accepted.
    pub fn change<T>(
        &mut self,
        id: GuildId,
        change: impl FnOnce(&mut Guild) -> Result<T, GuildRefusal>,
    ) -> Result<T, GuildRefusal> {
        let guild = self.all.get_mut(&id).ok_or(GuildRefusal::NoGuild)?;
        let result = change(guild)?;
        self.touched.insert(id);
        Ok(result)
    }

    pub fn remove(&mut self, id: GuildId) -> Option<Guild> {
        let guild = self.all.remove(&id)?;
        self.logs.remove(&id);
        self.touched.remove(&id);
        self.lines.retain(|(other, _)| *other != id);
        self.removed.push(id);
        Some(guild)
    }

    /// Writes down what somebody did.
    pub fn log(&mut self, guild: GuildId, who: &str, what: LogEvent) {
        self.log_at(guild, who, what, now());
    }

    pub fn log_at(&mut self, guild: GuildId, who: &str, what: LogEvent, at: u64) {
        if !self.all.contains_key(&guild) {
            return;
        }
        let number = self.last_line + 1;
        let line = LogLine {
            number,
            at,
            who: who.to_owned(),
            what,
        };
        let line = self.logs.entry(guild).or_default().add(line);
        self.last_line = self.last_line.max(line.number);
        let pending = self
            .lines
            .iter_mut()
            .find(|(_, other)| other.number == line.number);
        match pending {
            Some((_, pending)) => *pending = line,
            None => self.lines.push((guild, line)),
        }
    }

    /// A page of the log, the newest first, and whether nothing older is left.
    pub fn log_page(&mut self, guild: GuildId, before: Option<u64>) -> (Vec<LogLine>, bool) {
        self.log_page_at(guild, before, now())
    }

    pub fn log_page_at(
        &mut self,
        guild: GuildId,
        before: Option<u64>,
        now: u64,
    ) -> (Vec<LogLine>, bool) {
        let Some(log) = self.logs.get_mut(&guild) else {
            return (Vec::new(), true);
        };
        log.trim(now);
        log.page(before, GUILD_LOG_PAGE)
    }

    /// Notes that a character is in the world now, or just left it.
    pub fn seen(&mut self, person: u64, at: u64) {
        let Some(id) = self.id_of(person) else {
            return;
        };
        let members = self.all.get_mut(&id).map(|guild| &mut guild.members);
        let member = members.and_then(|members| members.iter_mut().find(|it| it.id == person));
        if let Some(member) = member
            && member.last_seen != at
        {
            member.last_seen = at;
            self.touched.insert(id);
        }
    }

    /// Keeps for later that somebody who is away is not of the guild any more.
    pub fn note_expelled(&mut self, person: u64, guild: &str) {
        self.expelled.insert(person, guild.to_owned());
        self.is_expelled_changed = true;
    }

    /// The guild that put this person out while away, once.
    pub fn take_expelled(&mut self, person: u64) -> Option<String> {
        let guild = self.expelled.remove(&person)?;
        self.is_expelled_changed = true;
        Some(guild)
    }

    pub fn has_changes(&self) -> bool {
        !self.touched.is_empty()
            || !self.removed.is_empty()
            || !self.lines.is_empty()
            || self.is_expelled_changed
    }

    /// Everything to save since the last time this was asked.
    pub fn take_changes(&mut self) -> GuildChanges {
        let mut touched: Vec<GuildId> = self.touched.drain().collect();
        touched.sort_unstable();
        GuildChanges {
            guilds: touched
                .iter()
                .filter_map(|id| self.all.get(id).cloned())
                .collect(),
            removed: std::mem::take(&mut self.removed),
            lines: std::mem::take(&mut self.lines),
            expelled: std::mem::take(&mut self.is_expelled_changed).then(|| {
                let expelled = self.expelled.iter();
                expelled.map(|(id, name)| (*id, name.clone())).collect()
            }),
        }
    }
}

pub(crate) struct GuildsPlugin;

impl Plugin for GuildsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Guilds>()
            .init_resource::<OwnGuild>()
            .init_resource::<LastTab>()
            .register_required_components::<Player, commands::Asking>()
            .add_systems(
                FixedUpdate,
                (
                    commands::answer_requests,
                    commands::expire_invitations,
                    news::watch_presence,
                    news::replace_absent_leaders,
                    news::wear_tags,
                )
                    .chain()
                    .in_set(GameSet::World),
            )
            .add_systems(FixedUpdate, news::tell_guilds.in_set(GameSet::Loot));
    }
}
