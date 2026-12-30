//! One guild and what changes it. Each change checks by itself who asks, and
//! returns what to write in the log.

use drago_content::ItemId;
use serde::{Deserialize, Serialize};

use super::{
    GuildId,
    log::LogEvent,
    refusal::GuildRefusal,
    roles::{Access, Deed, Permission, Permissions, Role, RoleId, permit, rank, role_of},
};
use crate::{
    config::{
        GUILD_ABSENCE, GUILD_MEMBERS, GUILD_MESSAGE, GUILD_NAME, GUILD_ROLES, ROLE_NAME,
        TAB_COLOR_COUNT,
    },
    items::tabs::{Tab, TabId},
};

/// Somebody of a guild, playing or not.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildMember {
    /// Number of the character.
    pub id: u64,
    pub name: String,
    pub role: RoleId,
    /// Seconds from 1970, like the next one.
    pub joined: u64,
    pub last_seen: u64,
}

impl GuildMember {
    pub fn new(id: u64, name: impl Into<String>, role: RoleId, now: u64) -> Self {
        Self {
            id,
            name: name.into(),
            role,
            joined: now,
            last_seen: now,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Guild {
    pub id: GuildId,
    pub name: String,
    pub color: u8,
    /// The item whose icon is the emblem.
    pub emblem: ItemId,
    /// What everybody of the guild reads.
    pub message: String,
    pub created: u64,
    pub treasury: u64,
    /// Highest first: the leader, then the others, the recruit last.
    pub roles: Vec<Role>,
    pub members: Vec<GuildMember>,
    /// In the order in which they are listed.
    pub tabs: Vec<Tab>,
}

/// A name of a guild or of a role: letters, digits and single spaces. Only the
/// letters that the game can draw, so that no name looks like another one or
/// holds something that cannot be seen.
pub fn is_name(name: &str, length: std::ops::RangeInclusive<usize>) -> bool {
    let is_letter =
        |c: char| c.is_ascii_alphanumeric() || (matches!(c, 'À'..='ÿ') && c.is_alphabetic());
    // Bytes first: a huge text is not worth counting.
    name.len() <= length.end() * 2
        && length.contains(&name.chars().count())
        && name.split(' ').all(|word| !word.is_empty())
        && name.chars().all(|c| c == ' ' || is_letter(c))
}

pub fn is_guild_name(name: &str) -> bool {
    is_name(name, GUILD_NAME)
}

fn is_role_name(name: &str) -> bool {
    is_name(name, 1..=ROLE_NAME)
}

/// Punctuation is fine here; what cannot be seen, or turns the text around, is
/// not.
fn is_message(text: &str) -> bool {
    text.len() <= GUILD_MESSAGE * 4
        && text.chars().count() <= GUILD_MESSAGE
        && !text.chars().any(|c| {
            c.is_control()
                || matches!(c, '\u{AD}' | '\u{200B}'..='\u{200F}' | '\u{2028}'..='\u{202E}'
                    | '\u{2060}'..='\u{206F}' | '\u{FEFF}')
        })
}

fn check_color(color: u8) -> Result<(), GuildRefusal> {
    (color < TAB_COLOR_COUNT)
        .then_some(())
        .ok_or(GuildRefusal::BadColor)
}

/// The three roles of a new guild.
fn first_roles() -> Vec<Role> {
    let officer = Permissions::NONE
        .with(Permission::Invite)
        .with(Permission::Expel)
        .with(Permission::AssignRoles)
        .with(Permission::WriteMessage)
        .with(Permission::ReadLog);
    [
        (RoleId::LEADER, "Capo", 3, Permissions::all()),
        (RoleId::OFFICER, "Ufficiale", 5, officer),
        (RoleId::RECRUIT, "Recluta", 0, Permissions::NONE),
    ]
    .into_iter()
    .map(|(id, name, color, permissions)| Role {
        id,
        name: name.to_owned(),
        color,
        permissions,
    })
    .collect()
}

impl Guild {
    /// A new guild with its leader and no tab. The name is checked, its being
    /// free is not.
    pub fn new(
        id: GuildId,
        name: &str,
        color: u8,
        emblem: ItemId,
        leader: GuildMember,
        now: u64,
    ) -> Result<Self, GuildRefusal> {
        if !is_guild_name(name) {
            return Err(GuildRefusal::BadName);
        }
        check_color(color)?;
        Ok(Self {
            id,
            name: name.to_owned(),
            color,
            emblem,
            message: String::new(),
            created: now,
            roles: first_roles(),
            members: vec![GuildMember {
                role: RoleId::LEADER,
                ..leader
            }],
            tabs: Vec::new(),
            treasury: 0,
        })
    }

    pub fn member(&self, id: u64) -> Option<&GuildMember> {
        self.members.iter().find(|member| member.id == id)
    }

    fn member_mut(&mut self, id: u64) -> Option<&mut GuildMember> {
        self.members.iter_mut().find(|member| member.id == id)
    }

    pub fn role(&self, id: RoleId) -> Option<&Role> {
        role_of(&self.roles, id)
    }

    /// The role of a member.
    pub fn role_of(&self, person: u64) -> Option<RoleId> {
        self.member(person).map(|member| member.role)
    }

    pub fn leader(&self) -> Option<&GuildMember> {
        self.members
            .iter()
            .find(|member| member.role == RoleId::LEADER)
    }

    /// Whether this person may do something: see [`permit`].
    pub fn may(&self, person: u64, deed: Deed) -> Result<(), GuildRefusal> {
        let role = self.role_of(person).ok_or(GuildRefusal::NoGuild)?;
        permit(&self.roles, role, deed)
    }

    pub fn has(&self, person: u64, permission: Permission) -> bool {
        self.role_of(person).is_some_and(|role| {
            role == RoleId::LEADER
                || self
                    .role(role)
                    .is_some_and(|role| role.permissions.has(permission))
        })
    }

    pub fn tab(&self, id: TabId) -> Option<&Tab> {
        self.tabs.iter().find(|tab| tab.id == id)
    }

    pub fn tab_mut(&mut self, id: TabId) -> Option<&mut Tab> {
        self.tabs.iter_mut().find(|tab| tab.id == id)
    }

    /// What a person may do with a tab: nothing when either is not of the guild.
    pub fn access(&self, person: u64, tab: TabId) -> Access {
        match (self.role_of(person), self.tab(tab)) {
            (Some(role), Some(tab)) => tab.access_of(role),
            _ => Access::NONE,
        }
    }

    pub fn has_empty_tabs(&self) -> bool {
        self.tabs.iter().all(Tab::is_empty)
    }

    /// What the roles may do with a tab that has just been bought.
    pub fn first_access(&self) -> Vec<(RoleId, Access)> {
        self.roles
            .iter()
            .map(|role| {
                let access = match role.id {
                    RoleId::LEADER | RoleId::OFFICER => Access::ALL,
                    RoleId::RECRUIT => Access::PUT,
                    _ => Access::SEE,
                };
                (role.id, access)
            })
            .collect()
    }

    /// Takes in somebody who was invited.
    pub fn join(&mut self, person: GuildMember, by: &str) -> Result<LogEvent, GuildRefusal> {
        if self.member(person.id).is_some() {
            return Err(GuildRefusal::AlreadyIn);
        }
        if self.members.len() >= GUILD_MEMBERS {
            return Err(GuildRefusal::Full);
        }
        self.members.push(GuildMember {
            role: RoleId::RECRUIT,
            ..person
        });
        Ok(LogEvent::Joined { by: by.to_owned() })
    }

    /// Takes away a member who leaves. The leader gives the command to the
    /// highest role, the oldest first, who is returned. The last one cannot
    /// leave: the guild is disbanded instead.
    pub fn leave(&mut self, person: u64) -> Result<Option<u64>, GuildRefusal> {
        let is_leader = self.role_of(person).ok_or(GuildRefusal::NoGuild)? == RoleId::LEADER;
        if self.members.len() == 1 {
            return Err(GuildRefusal::NoMember);
        }
        let heir = if is_leader {
            let heir = self.heir(|member| member.id != person);
            if let Some(heir) = heir.and_then(|id| self.member_mut(id)) {
                heir.role = RoleId::LEADER;
            }
            heir
        } else {
            None
        };
        self.members.retain(|member| member.id != person);
        Ok(heir)
    }

    /// The member with the highest role among those who may take the command,
    /// the one who entered first.
    fn heir(&self, may: impl Fn(&GuildMember) -> bool) -> Option<u64> {
        self.members
            .iter()
            .filter(|member| may(member))
            .min_by_key(|member| (rank(&self.roles, member.role), member.joined, member.id))
            .map(|member| member.id)
    }

    /// Takes the command away from a leader who has not played for a long time,
    /// if somebody else has. Returns who had it and who has it now.
    pub fn replace_absent_leader(
        &mut self,
        now: u64,
        is_online: impl Fn(u64) -> bool,
    ) -> Option<(u64, u64)> {
        let is_around = |member: &GuildMember| {
            is_online(member.id) || now.saturating_sub(member.last_seen) <= GUILD_ABSENCE
        };
        let leader = self.leader()?;
        if is_around(leader) {
            return None;
        }
        let old = leader.id;
        let heir = self.heir(|member| member.id != old && is_around(member))?;
        self.hand_over(old, heir);
        Some((old, heir))
    }

    /// The new leader, and the old one just below.
    fn hand_over(&mut self, from: u64, to: u64) {
        let below = self.roles.get(1).map_or(RoleId::RECRUIT, |role| role.id);
        if let Some(member) = self.member_mut(from) {
            member.role = below;
        }
        if let Some(member) = self.member_mut(to) {
            member.role = RoleId::LEADER;
        }
    }

    pub fn expel(&mut self, actor: u64, member: u64) -> Result<LogEvent, GuildRefusal> {
        let target = self.member(member).ok_or(GuildRefusal::NoMember)?;
        let who = target.name.clone();
        let deed = Deed::Expel {
            role: target.role,
            is_self: actor == member,
        };
        self.may(actor, deed)?;
        self.members.retain(|it| it.id != member);
        Ok(LogEvent::Expelled { who })
    }

    pub fn set_role(
        &mut self,
        actor: u64,
        member: u64,
        role: RoleId,
    ) -> Result<LogEvent, GuildRefusal> {
        let from = self.role_of(member).ok_or(GuildRefusal::NoMember)?;
        let is_self = actor == member;
        self.may(
            actor,
            Deed::Assign {
                from,
                to: role,
                is_self,
            },
        )?;
        let name = self.role(role).ok_or(GuildRefusal::NoRole)?.name.clone();
        let target = self.member_mut(member).ok_or(GuildRefusal::NoMember)?;
        target.role = role;
        Ok(LogEvent::RoleChanged {
            who: target.name.clone(),
            role: name,
        })
    }

    pub fn give_command(&mut self, actor: u64, member: u64) -> Result<LogEvent, GuildRefusal> {
        self.may(actor, Deed::Lead)?;
        if actor == member {
            return Err(GuildRefusal::Yourself);
        }
        let who = self
            .member(member)
            .ok_or(GuildRefusal::NoMember)?
            .name
            .clone();
        self.hand_over(actor, member);
        Ok(LogEvent::CommandGiven { who })
    }

    /// A role just above the recruit, with no permission. Who has no line on a
    /// tab can only look at it: see [`Tab::access_of`].
    pub fn add_role(
        &mut self,
        actor: u64,
        name: &str,
        color: u8,
    ) -> Result<LogEvent, GuildRefusal> {
        self.may(actor, Deed::AddRole)?;
        if self.roles.len() >= GUILD_ROLES {
            return Err(GuildRefusal::TooManyRoles);
        }
        if !is_role_name(name) {
            return Err(GuildRefusal::BadName);
        }
        check_color(color)?;
        // Never the number of the officer, which new tabs look for.
        let id = (RoleId::OFFICER.0 + 1..=u8::MAX)
            .map(RoleId)
            .find(|id| self.role(*id).is_none())
            .ok_or(GuildRefusal::TooManyRoles)?;
        let role = Role {
            id,
            name: name.to_owned(),
            color,
            permissions: Permissions::NONE,
        };
        let place = self.roles.len().saturating_sub(1);
        self.roles.insert(place, role);
        Ok(LogEvent::RoleAdded {
            role: name.to_owned(),
        })
    }

    pub fn edit_role(
        &mut self,
        actor: u64,
        role: RoleId,
        name: &str,
        color: u8,
        permissions: Permissions,
    ) -> Result<LogEvent, GuildRefusal> {
        // Bits that mean nothing are not kept.
        let permissions = Permissions(permissions.0 & Permissions::all().0);
        let old = self.role(role).map_or(0, |role| role.permissions.0);
        let changed = Permissions(old ^ permissions.0);
        self.may(actor, Deed::EditRole { role, changed })?;
        if !is_role_name(name) {
            return Err(GuildRefusal::BadName);
        }
        check_color(color)?;
        let edited = self.roles.iter_mut().find(|it| it.id == role);
        let edited = edited.ok_or(GuildRefusal::NoRole)?;
        name.clone_into(&mut edited.name);
        edited.color = color;
        edited.permissions = permissions;
        Ok(LogEvent::RoleEdited {
            role: name.to_owned(),
        })
    }

    pub fn move_role(
        &mut self,
        actor: u64,
        role: RoleId,
        up: bool,
    ) -> Result<LogEvent, GuildRefusal> {
        self.may(actor, Deed::MoveRole { role, up })?;
        let place = rank(&self.roles, role).ok_or(GuildRefusal::NoRole)?;
        let other = if up { place - 1 } else { place + 1 };
        self.roles.swap(place, other);
        Ok(LogEvent::RoleEdited {
            role: self.roles[other].name.clone(),
        })
    }

    /// Who had the role becomes a recruit.
    pub fn remove_role(&mut self, actor: u64, role: RoleId) -> Result<LogEvent, GuildRefusal> {
        self.may(actor, Deed::RemoveRole { role })?;
        let place = rank(&self.roles, role).ok_or(GuildRefusal::NoRole)?;
        let removed = self.roles.remove(place);
        for member in &mut self.members {
            if member.role == role {
                member.role = RoleId::RECRUIT;
            }
        }
        for tab in &mut self.tabs {
            tab.access.retain(|(other, _)| *other != role);
        }
        Ok(LogEvent::RoleRemoved { role: removed.name })
    }

    pub fn set_message(&mut self, actor: u64, text: &str) -> Result<LogEvent, GuildRefusal> {
        self.may(actor, Deed::WriteMessage)?;
        let text = text.trim();
        if !is_message(text) {
            return Err(GuildRefusal::BadMessage);
        }
        text.clone_into(&mut self.message);
        Ok(LogEvent::MessageChanged)
    }

    pub fn set_look(
        &mut self,
        actor: u64,
        color: u8,
        emblem: ItemId,
    ) -> Result<LogEvent, GuildRefusal> {
        self.may(actor, Deed::Lead)?;
        check_color(color)?;
        self.color = color;
        self.emblem = emblem;
        Ok(LogEvent::LookChanged)
    }

    pub fn set_access(
        &mut self,
        actor: u64,
        tab: TabId,
        role: RoleId,
        access: Access,
    ) -> Result<LogEvent, GuildRefusal> {
        let access = access.normalized();
        let actor_role = self.role_of(actor).ok_or(GuildRefusal::NoGuild)?;
        let changed = self.tab(tab).ok_or(GuildRefusal::NoTab)?;
        let deed = Deed::SetAccess {
            role,
            own: changed.access_of(actor_role),
            old: changed.access_of(role),
            new: access,
        };
        self.may(actor, deed)?;
        let role_name = self.role(role).ok_or(GuildRefusal::NoRole)?.name.clone();
        let changed = self.tab_mut(tab).ok_or(GuildRefusal::NoTab)?;
        changed.access.retain(|(other, _)| *other != role);
        changed.access.push((role, access));
        Ok(LogEvent::AccessChanged {
            tab: changed.look.name.clone(),
            role: role_name,
        })
    }
}
