//! What a client is told about its guild, and what it keeps of it.

use bevy::prelude::*;
use drago_content::ItemId;
use serde::{Deserialize, Serialize};

use super::{
    GuildId,
    guild::Guild,
    log::LogLine,
    roles::{
        Access, Deed, Permission, Permissions, Role, RoleId, outranks, permit, rank, role_of,
    },
};
use crate::{
    config::{GUILD_ROLES, INVITATION_TIME},
    items::tabs::{TabId, TabLook},
};

/// Server -> one client.
#[derive(Message, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GuildNews {
    /// The whole guild as this member may see it, when anything in it changes
    /// and on entering. `None` once out of it.
    Own(Option<Box<GuildView>>),
    Invited {
        by: String,
        guild: String,
        color: u8,
        emblem: ItemId,
    },
    /// How the last request went.
    Answer(Result<String, String>),
    /// Lines of the log, the newest first.
    Log { lines: Vec<LogLine>, is_last: bool },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MemberView {
    pub id: u64,
    pub name: String,
    pub role: RoleId,
    pub is_online: bool,
    /// Seconds from 1970. It says nothing about who is online.
    pub last_seen: u64,
    pub joined: u64,
}

/// A tab as the guild window shows it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GuildTabView {
    pub id: TabId,
    pub look: TabLook,
    pub used: u8,
    pub weight: f32,
    /// What each role may do, in the order of the roles.
    pub access: Vec<(RoleId, Access)>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GuildView {
    pub id: GuildId,
    pub name: String,
    pub color: u8,
    pub emblem: ItemId,
    pub message: String,
    pub created: u64,
    pub treasury: u64,
    /// Highest first.
    pub roles: Vec<Role>,
    /// Number of the character of who receives this.
    pub me: u64,
    pub members: Vec<MemberView>,
    /// Those that this member may see, or all of them for who manages tabs.
    pub tabs: Vec<GuildTabView>,
}

impl GuildView {
    /// `None` when the person is not of the guild.
    pub fn of(guild: &Guild, me: u64, is_online: impl Fn(u64) -> bool) -> Option<Self> {
        let role = guild.role_of(me)?;
        let manages = guild.has(me, Permission::ManageTabs);
        let members = guild.members.iter().map(|member| MemberView {
            id: member.id,
            name: member.name.clone(),
            role: member.role,
            is_online: is_online(member.id),
            last_seen: member.last_seen,
            joined: member.joined,
        });
        let tabs = guild
            .tabs
            .iter()
            .filter(|tab| manages || tab.access_of(role).see)
            .map(|tab| GuildTabView {
                id: tab.id,
                look: tab.look.clone(),
                used: u8::try_from(tab.used()).unwrap_or(u8::MAX),
                weight: tab.weight(),
                access: guild
                    .roles
                    .iter()
                    .map(|role| (role.id, tab.access_of(role.id)))
                    .collect(),
            });
        Some(Self {
            id: guild.id,
            name: guild.name.clone(),
            color: guild.color,
            emblem: guild.emblem,
            message: guild.message.clone(),
            created: guild.created,
            treasury: guild.treasury,
            roles: guild.roles.clone(),
            me,
            members: members.collect(),
            tabs: tabs.collect(),
        })
    }

    pub fn member(&self, id: u64) -> Option<&MemberView> {
        self.members.iter().find(|member| member.id == id)
    }

    pub fn role(&self, id: RoleId) -> Option<&Role> {
        role_of(&self.roles, id)
    }

    pub fn my_role(&self) -> Option<&Role> {
        self.role(self.member(self.me)?.role)
    }

    /// Whether this member may do something: see [`permit`].
    pub fn may(&self, deed: Deed) -> bool {
        self.my_role()
            .is_some_and(|role| permit(&self.roles, role.id, deed).is_ok())
    }

    pub fn has(&self, permission: Permission) -> bool {
        self.my_role()
            .is_some_and(|role| role.id == RoleId::LEADER || role.permissions.has(permission))
    }

    pub fn is_leader(&self) -> bool {
        self.may(Deed::Lead)
    }

    pub fn may_expel(&self, member: u64) -> bool {
        self.member(member).is_some_and(|it| {
            self.may(Deed::Expel {
                role: it.role,
                is_self: member == self.me,
            })
        })
    }

    /// Whether this member may get this role.
    pub fn may_give(&self, member: u64, role: RoleId) -> bool {
        self.member(member).is_some_and(|it| {
            self.may(Deed::Assign {
                from: it.role,
                to: role,
                is_self: member == self.me,
            })
        })
    }

    pub fn may_add_role(&self) -> bool {
        self.roles.len() < GUILD_ROLES && self.may(Deed::AddRole)
    }

    /// Whether the name and the color of a role may be changed.
    pub fn may_edit(&self, role: RoleId) -> bool {
        self.may(Deed::EditRole {
            role,
            changed: Permissions::NONE,
        })
    }

    /// Whether a permission of a role may be turned on or off.
    pub fn may_toggle(&self, role: RoleId, permission: Permission) -> bool {
        self.may(Deed::EditRole {
            role,
            changed: Permissions::NONE.with(permission),
        })
    }

    pub fn may_move(&self, role: RoleId, up: bool) -> bool {
        self.may(Deed::MoveRole { role, up })
    }

    pub fn may_remove(&self, role: RoleId) -> bool {
        self.may(Deed::RemoveRole { role })
    }

    /// Whether what a role may do with a tab may become `new`.
    pub fn may_set_access(&self, tab: TabId, role: RoleId, new: Access) -> bool {
        let Some((tab, own)) = self.tabs.iter().find(|it| it.id == tab).zip(self.my_role()) else {
            return false;
        };
        let of = |role| {
            tab.access
                .iter()
                .find(|(other, _)| *other == role)
                .map_or(Access::NONE, |(_, access)| *access)
        };
        self.may(Deed::SetAccess {
            role,
            own: of(own.id),
            old: of(role),
            new: new.normalized(),
        })
    }

    /// Whether this role stands below one's own.
    pub fn is_below(&self, role: RoleId) -> bool {
        self.my_role()
            .is_some_and(|own| outranks(&self.roles, own.id, role))
    }

    /// Position of a role, the leader being 0.
    pub fn rank(&self, role: RoleId) -> Option<usize> {
        rank(&self.roles, role)
    }
}

/// An invitation that has no answer yet.
#[derive(Clone, Debug, PartialEq)]
pub struct GuildInvitation {
    pub by: String,
    pub guild: String,
    pub color: u8,
    pub emblem: ItemId,
    /// Seconds left to answer.
    pub left: f32,
}

/// Client side: what the server said last about one's guild.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct OwnGuild {
    pub view: Option<GuildView>,
    pub invitation: Option<GuildInvitation>,
    /// The newest first.
    pub log: Vec<LogLine>,
    pub log_is_whole: bool,
    pub answer: Option<Result<String, String>>,
}

impl OwnGuild {
    pub fn hear(&mut self, news: GuildNews) {
        match news {
            GuildNews::Own(view) => {
                let view = view.map(|view| *view);
                // The log of another guild says nothing here, and who may not
                // read it keeps none.
                let is_same = self.view.as_ref().map(|it| it.id) == view.as_ref().map(|it| it.id);
                let may_read = view.as_ref().is_some_and(|it| it.has(Permission::ReadLog));
                if !is_same || !may_read {
                    self.log.clear();
                    self.log_is_whole = false;
                }
                if view.is_some() {
                    self.invitation = None;
                }
                self.view = view;
            }
            GuildNews::Invited {
                by,
                guild,
                color,
                emblem,
            } => {
                self.invitation = Some(GuildInvitation {
                    by,
                    guild,
                    color,
                    emblem,
                    left: INVITATION_TIME,
                });
            }
            GuildNews::Answer(answer) => self.answer = Some(answer),
            GuildNews::Log { lines, is_last } => {
                // Older lines follow those already here; anything else is the
                // log read again from the newest.
                let is_older = lines
                    .first()
                    .zip(self.log.last())
                    .is_some_and(|(first, last)| first.number < last.number);
                if is_older {
                    self.log.extend(lines);
                } else if !lines.is_empty() {
                    self.log = lines;
                }
                self.log_is_whole = is_last;
            }
        }
    }
}

/// On a client: keeps the last news, and lets an invitation run out.
pub fn hear_guild(
    time: Res<Time>,
    mut news: MessageReader<GuildNews>,
    mut own: ResMut<OwnGuild>,
) {
    if let Some(invitation) = &mut own.bypass_change_detection().invitation {
        invitation.left -= time.delta_secs();
        if invitation.left <= 0.0 {
            own.invitation = None;
        }
    }
    for news in news.read() {
        own.hear(news.clone());
    }
}
