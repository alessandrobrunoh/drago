//! The window of the guild, page by page, with made-up people: twelve members,
//! five roles, four tabs and a day of log.

use std::time::{SystemTime, UNIX_EPOCH};

use bevy::prelude::*;
use drago_client::{
    actors::{
        Player,
        player::NewPlayer,
    },
    fame::Fame,
    gold::Gold,
    guilds::{
        Access, GuildId, GuildInvitation, GuildTabView, GuildTag, GuildView, LogEvent, LogLine,
        MemberView, OwnGuild, Permission, Permissions, Role, RoleId,
    },
    items::{
        catalog::ItemId,
        inventory::Inventory,
        tabs::{TabId, TabLook},
    },
    net::{Controller, Online},
    ui::guild::{GuildWindow, Page},
    world::grid::Map,
};

const NAME: &str = "Lupi di Brina";
const COLOR: u8 = 6;
const HOUR: u64 = 3600;
const DAY: u64 = 24 * HOUR;

/// The person in front of the screen is Bruno, an officer.
const ME: u64 = 2;
const OFFICER: RoleId = RoleId::OFFICER;
const KEEPER: RoleId = RoleId(3);
const SCOUT: RoleId = RoleId(4);

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |it| it.as_secs())
}

fn roles() -> Vec<Role> {
    let permissions = |list: &[Permission]| {
        list.iter()
            .fold(Permissions::NONE, |all, &one| all.with(one))
    };
    let officer = permissions(&[
        Permission::Invite,
        Permission::Expel,
        Permission::AssignRoles,
        Permission::ManageRoles,
        Permission::WriteMessage,
        Permission::ReadLog,
        Permission::BuyTabs,
        Permission::ManageTabs,
    ]);
    let keeper = permissions(&[Permission::ReadLog, Permission::ManageTabs]);
    [
        (RoleId::LEADER, "Capo", 3, Permissions::all()),
        (OFFICER, "Ufficiale", 6, officer),
        (KEEPER, "Magazziniere", 4, keeper),
        (SCOUT, "Esploratore", 2, permissions(&[Permission::Invite])),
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

fn members() -> Vec<MemberView> {
    let now = now();
    // Name, role, hours since last seen: zero is playing now.
    [
        ("Anna", RoleId::LEADER, 0),
        ("Bruno", OFFICER, 0),
        ("Carla", KEEPER, 0),
        ("Gino", OFFICER, 26),
        ("Elio", RoleId::RECRUIT, 0),
        ("Fabia", RoleId::RECRUIT, 0),
        ("Dario", RoleId::RECRUIT, 74),
        ("Ivo", SCOUT, 15 * 24),
        ("Lupetto", SCOUT, 0),
        ("Marta", RoleId::RECRUIT, 5),
        ("Nadia", KEEPER, 48),
        ("Orso", RoleId::RECRUIT, 40 * 24),
    ]
    .into_iter()
    .zip(1..)
    .map(|((name, role, hours), id)| MemberView {
        id,
        name: name.to_owned(),
        role,
        is_online: hours == 0,
        last_seen: now - hours * HOUR,
        joined: now - (40 - id) * DAY,
    })
    .collect()
}

fn tabs() -> Vec<GuildTabView> {
    [
        ("Per tutti", ItemId::LightWood, 4, 12, 310.0),
        ("Armi", ItemId::RunicSabre, 1, 5, 35.0),
        ("Pietre rare", ItemId::Granite, 7, 44, 980.0),
        ("Pozioni", ItemId::FameElixir, 5, 9, 4.5),
    ]
    .into_iter()
    .zip(1..)
    .map(|((name, icon, color, used, weight), id)| GuildTabView {
        id: TabId(id),
        look: TabLook::new(name, icon, color),
        used,
        weight,
        access: roles()
            .into_iter()
            .map(|role| {
                let access = match role.id {
                    RoleId::LEADER | OFFICER | KEEPER => Access::ALL,
                    RoleId::RECRUIT if id > 1 => Access::SEE,
                    _ => Access::PUT,
                };
                (role.id, access)
            })
            .collect(),
    })
    .collect()
}

fn view() -> GuildView {
    GuildView {
        id: GuildId(1),
        name: NAME.to_owned(),
        color: COLOR,
        emblem: ItemId::RunicLongbow,
        message: "Stasera alle 21 al drago, portate le pozioni".to_owned(),
        created: now() - 60 * DAY,
        treasury: 12_500,
        roles: roles(),
        me: ME,
        members: members(),
        tabs: tabs(),
    }
}

/// The newest first.
fn log() -> Vec<LogLine> {
    let now = now();
    let took = |tab: &str, item, count| LogEvent::Took {
        tab: tab.to_owned(),
        item,
        count,
    };
    let put = |tab: &str, item, count| LogEvent::Put {
        tab: tab.to_owned(),
        item,
        count,
    };
    let lines = [
        ("Carla", 5 * 60, took("Per tutti", ItemId::LightWood, 20)),
        ("Bruno", 17 * 60, put("Armi", ItemId::RunicSabre, 1)),
        (
            "Anna",
            HOUR,
            LogEvent::RoleChanged {
                who: "Carla".to_owned(),
                role: "Magazziniere".to_owned(),
            },
        ),
        (
            "Elio",
            2 * HOUR,
            LogEvent::Joined {
                by: "Bruno".to_owned(),
            },
        ),
        (
            "Anna",
            DAY,
            LogEvent::TabBought {
                tab: "Pietre rare".to_owned(),
                gold: 8000,
            },
        ),
        ("Gino", DAY + 60, put("Pietre rare", ItemId::Granite, 99)),
        ("Anna", DAY + HOUR, LogEvent::MessageChanged),
        (
            "Bruno",
            3 * DAY,
            LogEvent::Expelled {
                who: "Pietro".to_owned(),
            },
        ),
        (
            "Anna",
            4 * DAY,
            LogEvent::AccessChanged {
                tab: "Armi".to_owned(),
                role: "Recluta".to_owned(),
            },
        ),
        ("Anna", 9 * DAY, LogEvent::Created),
    ];
    let count = lines.len() as u64;
    lines
        .into_iter()
        .zip(0..)
        .map(|((who, ago, what), index)| LogLine {
            number: count - index,
            at: now - ago,
            who: who.to_owned(),
            what,
        })
        .collect()
}

/// Somebody of the guild a few steps away, with its name under theirs.
fn stand_near(world: &mut World, name: &str, id: u64, away: Vec2) {
    let position = world.resource::<Map>().start + away;
    let player = NewPlayer {
        player: Player {
            id,
            name: name.to_owned(),
        },
        controller: Controller(None),
        position,
        health: None,
        inventory: Inventory::default(),
        tabs: default(),
        gold: Gold::default(),
        fame: Fame::default(),
        lasting: Vec::new(),
    };
    let tag = GuildTag {
        id: GuildId(1),
        name: NAME.to_owned(),
        color: COLOR,
        emblem: ItemId::RunicLongbow,
    };
    world.spawn((player.into_bundle(), tag));
}

fn give_gold(world: &mut World) {
    let mut gold = world.query::<(&Player, &mut Gold)>();
    for (player, mut gold) in gold.iter_mut(world) {
        if player.id == 0 {
            gold.0 = 6250;
        }
    }
}

/// Without a guild: an invitation to one, and the founding of another.
pub fn none(world: &mut World) {
    world.insert_resource(Online);
    give_gold(world);
    world.resource_mut::<OwnGuild>().invitation = Some(GuildInvitation {
        by: "Bruno".to_owned(),
        guild: NAME.to_owned(),
        color: COLOR,
        emblem: ItemId::RunicLongbow,
        left: 24.0,
    });
    let mut window = world.resource_mut::<GuildWindow>();
    window.is_open = true;
    window.guild_name = "Corvi di Cenere".to_owned();
    window.chosen.color = 1;
    window.chosen.emblem = ItemId::PlateHelmet;
}

pub fn members_page(world: &mut World) {
    stand_near(world, "Anna", 101, Vec2::new(1.0, -3.0));
    stand_near(world, "Lupetto", 109, Vec2::new(3.0, 1.0));
    let mut own = world.resource_mut::<OwnGuild>();
    own.invitation = None;
    own.view = Some(view());
    let mut window = world.resource_mut::<GuildWindow>();
    window.chosen.page = Page::Members;
    // An officer can do something with a recruit.
    window.chosen.member = Some(5);
}

pub fn roles_page(world: &mut World) {
    let mut window = world.resource_mut::<GuildWindow>();
    window.chosen.page = Page::Roles;
    window.chosen.role = Some(KEEPER);
}

pub fn tabs_page(world: &mut World) {
    let mut window = world.resource_mut::<GuildWindow>();
    window.chosen.page = Page::Chest;
    window.chosen.tab = Some(TabId(2));
}

pub fn log_page(world: &mut World) {
    let mut own = world.resource_mut::<OwnGuild>();
    own.log = log();
    own.log_is_whole = true;
    world.resource_mut::<GuildWindow>().chosen.page = Page::Log;
}
