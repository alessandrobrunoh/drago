//! Roles, what they allow, and who may give what to whom.

use serde::{Deserialize, Serialize};

use super::refusal::GuildRefusal;

/// A role inside a guild. It stays the same when the role moves up or down, so
/// it is never the position in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct RoleId(pub u8);

impl RoleId {
    /// Always first, and only one person has it.
    pub const LEADER: Self = Self(0);
    /// Always last: who enters has it.
    pub const RECRUIT: Self = Self(1);
    /// The third role of a new guild. It can be changed and removed, and its
    /// number is never given to another role.
    pub const OFFICER: Self = Self(2);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Permission {
    Invite,
    Expel,
    AssignRoles,
    ManageRoles,
    WriteMessage,
    ReadLog,
    BuyTabs,
    ManageTabs,
    WithdrawGold,
}

impl Permission {
    pub const ALL: [Self; 9] = [
        Self::Invite,
        Self::Expel,
        Self::AssignRoles,
        Self::ManageRoles,
        Self::WriteMessage,
        Self::ReadLog,
        Self::BuyTabs,
        Self::ManageTabs,
        Self::WithdrawGold,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Invite => "Invitare",
            Self::Expel => "Espellere",
            Self::AssignRoles => "Assegnare i ruoli",
            Self::ManageRoles => "Creare e cambiare i ruoli",
            Self::WriteMessage => "Scrivere il messaggio",
            Self::ReadLog => "Leggere il registro",
            Self::BuyTabs => "Comprare schede",
            Self::ManageTabs => "Gestire le schede",
            Self::WithdrawGold => "Prelevare Gold",
        }
    }

    /// Name for the database and the logs of the program. It must never change.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Invite => "invite",
            Self::Expel => "expel",
            Self::AssignRoles => "assign_roles",
            Self::ManageRoles => "manage_roles",
            Self::WriteMessage => "write_message",
            Self::ReadLog => "read_log",
            Self::BuyTabs => "buy_tabs",
            Self::ManageTabs => "manage_tabs",
            Self::WithdrawGold => "withdraw_gold",
        }
    }

    const fn bit(self) -> u16 {
        1 << self as u16
    }
}

/// A set of [`Permission`]s, one bit each.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Permissions(pub u16);

impl Permissions {
    pub const NONE: Self = Self(0);

    pub const fn all() -> Self {
        Self((1 << Permission::ALL.len()) - 1)
    }

    pub const fn has(self, permission: Permission) -> bool {
        self.0 & permission.bit() != 0
    }

    #[must_use]
    pub const fn with(self, permission: Permission) -> Self {
        Self(self.0 | permission.bit())
    }

    #[must_use]
    pub const fn without(self, permission: Permission) -> Self {
        Self(self.0 & !permission.bit())
    }

    pub const fn contains_all(self, other: Self) -> bool {
        other.0 & !self.0 == 0
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Role {
    pub id: RoleId,
    pub name: String,
    /// One of the 8 colors of the tabs.
    pub color: u8,
    pub permissions: Permissions,
}

/// What a role may do with a tab. To put or to take one must see.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Access {
    pub see: bool,
    pub put: bool,
    pub take: bool,
}

impl Access {
    pub const NONE: Self = Self::new(false, false, false);
    /// What a role has that nobody wrote on a tab.
    pub const SEE: Self = Self::new(true, false, false);
    pub const PUT: Self = Self::new(true, true, false);
    pub const ALL: Self = Self::new(true, true, true);

    pub const fn new(see: bool, put: bool, take: bool) -> Self {
        Self { see, put, take }
    }

    /// With `see` set when something else is.
    #[must_use]
    pub const fn normalized(self) -> Self {
        Self::new(self.see || self.put || self.take, self.put, self.take)
    }
}

/// Position in the list, the leader being 0.
pub fn rank(roles: &[Role], role: RoleId) -> Option<usize> {
    roles.iter().position(|it| it.id == role)
}

pub fn role_of(roles: &[Role], role: RoleId) -> Option<&Role> {
    roles.iter().find(|it| it.id == role)
}

/// Whether the first role stands above the second.
pub fn outranks(roles: &[Role], actor: RoleId, other: RoleId) -> bool {
    match (rank(roles, actor), rank(roles, other)) {
        (Some(actor), Some(other)) => actor < other,
        _ => false,
    }
}

/// Something that somebody wants to do in a guild.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deed {
    Invite,
    WriteMessage,
    ReadLog,
    BuyTabs,
    ManageTabs,
    /// Change color and emblem, give the command away, disband.
    Lead,
    /// Expel this person, who is somebody else or not.
    Expel {
        role: RoleId,
        is_self: bool,
    },
    /// Give a new role to this person.
    Assign {
        from: RoleId,
        to: RoleId,
        is_self: bool,
    },
    AddRole,
    /// Change name, color or permissions of a role. `changed` are the
    /// permissions turned on or off.
    EditRole {
        role: RoleId,
        changed: Permissions,
    },
    MoveRole {
        role: RoleId,
        up: bool,
    },
    RemoveRole {
        role: RoleId,
    },
    /// Change what a role may do with a tab, from `old` to `new`, by somebody
    /// who may do `own` with it.
    SetAccess {
        role: RoleId,
        own: Access,
        old: Access,
        new: Access,
    },
}

/// The one place that says who may do what. The server asks it before it changes
/// anything, and the windows before they show a button.
///
/// The four rules: one acts only on who is below, gives only roles below the
/// own, manages only roles below the own, and turns on or off only what one has.
pub fn permit(roles: &[Role], actor: RoleId, deed: Deed) -> Result<(), GuildRefusal> {
    let own = role_of(roles, actor).ok_or(GuildRefusal::NotAllowed)?;
    let needs = |permission| {
        if actor == RoleId::LEADER || own.permissions.has(permission) {
            Ok(())
        } else {
            Err(GuildRefusal::NotAllowed)
        }
    };
    let below = |role| {
        if role_of(roles, role).is_none() {
            Err(GuildRefusal::NoRole)
        } else if outranks(roles, actor, role) {
            Ok(())
        } else {
            Err(GuildRefusal::NotBelow)
        }
    };
    let has_all = |changed| {
        if actor == RoleId::LEADER || own.permissions.contains_all(changed) {
            Ok(())
        } else {
            Err(GuildRefusal::NotYours)
        }
    };
    match deed {
        Deed::Invite => needs(Permission::Invite),
        Deed::WriteMessage => needs(Permission::WriteMessage),
        Deed::ReadLog => needs(Permission::ReadLog),
        Deed::BuyTabs => needs(Permission::BuyTabs),
        Deed::ManageTabs => needs(Permission::ManageTabs),
        Deed::Lead if actor == RoleId::LEADER => Ok(()),
        Deed::Lead => Err(GuildRefusal::NotLeader),
        Deed::Expel { is_self: true, .. } | Deed::Assign { is_self: true, .. } => {
            Err(GuildRefusal::Yourself)
        }
        Deed::Expel { role, .. } => {
            needs(Permission::Expel)?;
            below(role)
        }
        Deed::Assign { from, to, .. } => {
            needs(Permission::AssignRoles)?;
            below(from)?;
            below(to)
        }
        // A new role stands just above the recruit: who adds it must stand
        // above that place.
        Deed::AddRole => {
            needs(Permission::ManageRoles)?;
            below(RoleId::RECRUIT)
        }
        Deed::EditRole { role, changed } => {
            needs(Permission::ManageRoles)?;
            below(role)?;
            has_all(changed)
        }
        Deed::MoveRole { role, up } => {
            needs(Permission::ManageRoles)?;
            below(role)?;
            let place = rank(roles, role).ok_or(GuildRefusal::NoRole)?;
            let other = if up {
                place.checked_sub(1)
            } else {
                Some(place + 1)
            };
            // The leader stays first and the recruit last.
            let other = other
                .and_then(|other| roles.get(other))
                .filter(|other| other.id != RoleId::RECRUIT && role != RoleId::RECRUIT)
                .ok_or(GuildRefusal::CannotMove)?;
            below(other.id)
        }
        Deed::RemoveRole { role } => {
            needs(Permission::ManageRoles)?;
            below(role)?;
            if role == RoleId::RECRUIT {
                Err(GuildRefusal::Fixed)
            } else {
                Ok(())
            }
        }
        Deed::SetAccess {
            role,
            own: held,
            old,
            new,
        } => {
            needs(Permission::ManageTabs)?;
            below(role)?;
            let is_held = (held.see || old.see == new.see)
                && (held.put || old.put == new.put)
                && (held.take || old.take == new.take);
            if actor == RoleId::LEADER || is_held {
                Ok(())
            } else {
                Err(GuildRefusal::NotYours)
            }
        }
    }
}
