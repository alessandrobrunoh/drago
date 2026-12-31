//! Guilds in the database: each one that changed is written again, with its
//! roles, its people and the look of its tabs. Their items go with all the
//! others.

use std::collections::HashMap;

use drago_rules::{
    config::GUILD_LOG_TIME,
    guilds::{
        Access, Guild, GuildChanges, GuildId, GuildMember, Guilds, LogEvent, LogLine, Permissions,
        Role, RoleId,
    },
    items::{catalog::ItemId, tabs::TabOwner},
    market::now,
};
use sqlx::{PgConnection, PgPool, Row, postgres::PgRow};

use super::{tabs, unknown};

fn number_of(guild: GuildId) -> i64 {
    guild.0 as i64
}

/// Takes away the guilds that are not there any more, with all that was only
/// theirs, and returns the numbers of their tabs: what is still written in them
/// goes where the rest of the save says, or nowhere. First of all, so that their
/// names and their people are free for others.
pub(super) async fn remove(
    change: &mut PgConnection,
    removed: &[GuildId],
) -> Result<Vec<i64>, sqlx::Error> {
    if removed.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<i64> = removed.iter().copied().map(number_of).collect();
    let tabs = sqlx::query_scalar("SELECT id FROM vault_tabs WHERE guild = ANY($1)")
        .bind(&ids)
        .fetch_all(&mut *change)
        .await?;
    sqlx::query("DELETE FROM guilds WHERE id = ANY($1)")
        .bind(&ids)
        .execute(change)
        .await?;
    Ok(tabs)
}

/// The guilds that changed, as they are now.
pub(super) async fn write(change: &mut PgConnection, guilds: &[Guild]) -> Result<(), sqlx::Error> {
    if guilds.is_empty() {
        return Ok(());
    }
    let ids: Vec<i64> = guilds.iter().map(|guild| number_of(guild.id)).collect();
    // All of them before anybody comes back: a person can go from one to another.
    for table in [
        "DELETE FROM guild_people WHERE guild = ANY($1)",
        "DELETE FROM guild_roles WHERE guild = ANY($1)",
    ] {
        sqlx::query(table).bind(&ids).execute(&mut *change).await?;
    }
    let names: Vec<&str> = guilds.iter().map(|guild| guild.name.as_str()).collect();
    let colors: Vec<i16> = guilds.iter().map(|guild| guild.color.into()).collect();
    let emblems: Vec<&str> = guilds.iter().map(|guild| guild.emblem.key()).collect();
    let messages: Vec<&str> = guilds.iter().map(|guild| guild.message.as_str()).collect();
    let created: Vec<i64> = guilds.iter().map(|guild| guild.created as i64).collect();
    let balances: Vec<i64> = guilds.iter().map(|guild| guild.treasury as i64).collect();
    sqlx::query(
        "INSERT INTO guilds (id, name, color, emblem, message, created, treasury)
         SELECT id, name, color, emblem, message, created, treasury
         FROM unnest($1, $2, $3, $4, $5, $6, $7)
             AS new (id, name, color, emblem, message, created, treasury)
         ON CONFLICT (id) DO UPDATE SET
             name = excluded.name,
             color = excluded.color,
             emblem = excluded.emblem,
             message = excluded.message,
             treasury = excluded.treasury",
    )
    .bind(&ids)
    .bind(&names)
    .bind(&colors)
    .bind(&emblems)
    .bind(&messages)
    .bind(&created)
    .bind(&balances)
    .execute(&mut *change)
    .await?;
    write_roles(change, guilds).await?;
    write_people(change, guilds).await?;
    let mut rows = Vec::new();
    for guild in guilds {
        for (place, tab) in guild.tabs.iter().enumerate() {
            rows.push((TabOwner::Guild(guild.id), place as u32, tab));
        }
    }
    tabs::write_rows(change, rows).await?;
    write_access(change, guilds).await
}

async fn write_roles(change: &mut PgConnection, guilds: &[Guild]) -> Result<(), sqlx::Error> {
    let mut all: Vec<(i64, i16, &Role)> = Vec::new();
    for guild in guilds {
        for (place, role) in guild.roles.iter().enumerate() {
            all.push((number_of(guild.id), place as i16, role));
        }
    }
    let owners: Vec<i64> = all.iter().map(|(guild, ..)| *guild).collect();
    let ids: Vec<i16> = all.iter().map(|(.., role)| role.id.0.into()).collect();
    let positions: Vec<i16> = all.iter().map(|(_, place, _)| *place).collect();
    let names: Vec<&str> = all.iter().map(|(.., role)| role.name.as_str()).collect();
    let colors: Vec<i16> = all.iter().map(|(.., role)| role.color.into()).collect();
    let permissions: Vec<i32> = all
        .iter()
        .map(|(.., role)| role.permissions.0.into())
        .collect();
    sqlx::query(
        "INSERT INTO guild_roles (guild, id, position, name, color, permissions)
         SELECT guild, id, position, name, color, permissions
         FROM unnest($1, $2, $3, $4, $5, $6)
             AS new (guild, id, position, name, color, permissions)",
    )
    .bind(&owners)
    .bind(&ids)
    .bind(&positions)
    .bind(&names)
    .bind(&colors)
    .bind(&permissions)
    .execute(change)
    .await?;
    Ok(())
}

async fn write_people(change: &mut PgConnection, guilds: &[Guild]) -> Result<(), sqlx::Error> {
    let mut all: Vec<(i64, i16, &GuildMember)> = Vec::new();
    for guild in guilds {
        for (place, member) in guild.members.iter().enumerate() {
            all.push((number_of(guild.id), place as i16, member));
        }
    }
    let owners: Vec<i64> = all.iter().map(|(guild, ..)| *guild).collect();
    let ids: Vec<i64> = all.iter().map(|(.., it)| it.id as i64).collect();
    let positions: Vec<i16> = all.iter().map(|(_, place, _)| *place).collect();
    let names: Vec<&str> = all.iter().map(|(.., it)| it.name.as_str()).collect();
    let roles: Vec<i16> = all.iter().map(|(.., it)| it.role.0.into()).collect();
    let joined: Vec<i64> = all.iter().map(|(.., it)| it.joined as i64).collect();
    let seen: Vec<i64> = all.iter().map(|(.., it)| it.last_seen as i64).collect();
    sqlx::query(
        "INSERT INTO guild_people (member, guild, position, name, role, joined, last_seen)
         SELECT member, guild, position, name, role, joined, last_seen
         FROM unnest($1, $2, $3, $4, $5, $6, $7)
             AS new (member, guild, position, name, role, joined, last_seen)",
    )
    .bind(&ids)
    .bind(&owners)
    .bind(&positions)
    .bind(&names)
    .bind(&roles)
    .bind(&joined)
    .bind(&seen)
    .execute(change)
    .await?;
    Ok(())
}

async fn write_access(change: &mut PgConnection, guilds: &[Guild]) -> Result<(), sqlx::Error> {
    let mut written: Vec<i64> = Vec::new();
    let mut all: Vec<(i64, i16, RoleId, Access)> = Vec::new();
    for tab in guilds.iter().flat_map(|guild| &guild.tabs) {
        let id = tabs::number_of(tab.id);
        written.push(id);
        for (place, &(role, access)) in tab.access.iter().enumerate() {
            all.push((id, place as i16, role, access));
        }
    }
    if written.is_empty() {
        return Ok(());
    }
    sqlx::query("DELETE FROM tab_access WHERE tab = ANY($1)")
        .bind(&written)
        .execute(&mut *change)
        .await?;
    let ids: Vec<i64> = all.iter().map(|(tab, ..)| *tab).collect();
    let roles: Vec<i16> = all.iter().map(|(_, _, role, _)| role.0.into()).collect();
    let positions: Vec<i16> = all.iter().map(|(_, place, ..)| *place).collect();
    let see: Vec<bool> = all.iter().map(|(.., access)| access.see).collect();
    let put: Vec<bool> = all.iter().map(|(.., access)| access.put).collect();
    let take: Vec<bool> = all.iter().map(|(.., access)| access.take).collect();
    sqlx::query(
        "INSERT INTO tab_access (tab, role, position, see, put, take)
         SELECT tab, role, position, see, put, take
         FROM unnest($1, $2, $3, $4, $5, $6) AS new (tab, role, position, see, put, take)",
    )
    .bind(&ids)
    .bind(&roles)
    .bind(&positions)
    .bind(&see)
    .bind(&put)
    .bind(&take)
    .execute(change)
    .await?;
    Ok(())
}

/// The columns of a line of the log that depend on its kind.
#[derive(Default)]
struct Told<'a> {
    kind: &'static str,
    person: Option<&'a str>,
    role: Option<&'a str>,
    tab: Option<&'a str>,
    item: Option<ItemId>,
    count: Option<i64>,
    gold: Option<i64>,
}

fn told(what: &LogEvent) -> Told<'_> {
    let of = |kind| Told {
        kind,
        ..Told::default()
    };
    match what {
        LogEvent::Created => of("created"),
        LogEvent::Joined { by } => Told {
            person: Some(by),
            ..of("joined")
        },
        LogEvent::Left => of("left"),
        LogEvent::Expelled { who } => Told {
            person: Some(who),
            ..of("expelled")
        },
        LogEvent::RoleChanged { who, role } => Told {
            person: Some(who),
            role: Some(role),
            ..of("role_changed")
        },
        LogEvent::CommandGiven { who } => Told {
            person: Some(who),
            ..of("command_given")
        },
        LogEvent::RoleAdded { role } => Told {
            role: Some(role),
            ..of("role_added")
        },
        LogEvent::RoleEdited { role } => Told {
            role: Some(role),
            ..of("role_edited")
        },
        LogEvent::RoleRemoved { role } => Told {
            role: Some(role),
            ..of("role_removed")
        },
        LogEvent::MessageChanged => of("message_changed"),
        LogEvent::LookChanged => of("look_changed"),
        LogEvent::GoldTransferred { gold, withdrew } => Told {
            gold: Some(*gold as i64),
            ..of(if *withdrew {
                "gold_withdrawn"
            } else {
                "gold_deposited"
            })
        },
        LogEvent::TabBought { tab, gold } => Told {
            tab: Some(tab),
            gold: Some(*gold as i64),
            ..of("tab_bought")
        },
        LogEvent::TabEdited { tab } => Told {
            tab: Some(tab),
            ..of("tab_edited")
        },
        LogEvent::AccessChanged { tab, role } => Told {
            tab: Some(tab),
            role: Some(role),
            ..of("access_changed")
        },
        LogEvent::Put { tab, item, count } => Told {
            tab: Some(tab),
            item: Some(*item),
            count: Some((*count).into()),
            ..of("put")
        },
        LogEvent::Took { tab, item, count } => Told {
            tab: Some(tab),
            item: Some(*item),
            count: Some((*count).into()),
            ..of("took")
        },
    }
}

/// Nothing when the line is about an item that left the game: it is only the
/// story of the guild, and it stops nobody.
fn read_event(row: &PgRow) -> Result<Option<LogEvent>, sqlx::Error> {
    let kind: String = row.try_get("kind")?;
    let text = |column: &str| row.try_get::<String, _>(column);
    let moved = || -> Result<Option<(String, ItemId, u32)>, sqlx::Error> {
        let item = ItemId::from_key(&text("item")?);
        let count = row.try_get::<i64, _>("count")? as u32;
        let tab = text("tab")?;
        Ok(item.map(|item| (tab, item, count)))
    };
    Ok(Some(match kind.as_str() {
        "created" => LogEvent::Created,
        "joined" => LogEvent::Joined {
            by: text("person")?,
        },
        "left" => LogEvent::Left,
        "expelled" => LogEvent::Expelled {
            who: text("person")?,
        },
        "role_changed" => LogEvent::RoleChanged {
            who: text("person")?,
            role: text("role")?,
        },
        "command_given" => LogEvent::CommandGiven {
            who: text("person")?,
        },
        "role_added" => LogEvent::RoleAdded {
            role: text("role")?,
        },
        "role_edited" => LogEvent::RoleEdited {
            role: text("role")?,
        },
        "role_removed" => LogEvent::RoleRemoved {
            role: text("role")?,
        },
        "message_changed" => LogEvent::MessageChanged,
        "look_changed" => LogEvent::LookChanged,
        "gold_deposited" | "gold_withdrawn" => LogEvent::GoldTransferred {
            gold: row.try_get::<i64, _>("gold")? as u64,
            withdrew: kind == "gold_withdrawn",
        },
        "tab_bought" => LogEvent::TabBought {
            tab: text("tab")?,
            gold: row.try_get::<i64, _>("gold")? as u64,
        },
        "tab_edited" => LogEvent::TabEdited { tab: text("tab")? },
        "access_changed" => LogEvent::AccessChanged {
            tab: text("tab")?,
            role: text("role")?,
        },
        "put" => {
            return Ok(moved()?.map(|(tab, item, count)| LogEvent::Put { tab, item, count }));
        }
        "took" => {
            return Ok(moved()?.map(|(tab, item, count)| LogEvent::Took { tab, item, count }));
        }
        _ => return Err(unknown("log line", kind)),
    }))
}

/// New lines, and those that grew since they were written, and the list of who
/// was put out while away when it changed.
pub(super) async fn write_news(
    change: &mut PgConnection,
    changes: &GuildChanges,
) -> Result<(), sqlx::Error> {
    if !changes.lines.is_empty() {
        let lines = &changes.lines;
        let told: Vec<Told> = lines.iter().map(|(_, line)| told(&line.what)).collect();
        let guilds: Vec<i64> = lines.iter().map(|(guild, _)| number_of(*guild)).collect();
        let numbers: Vec<i64> = lines.iter().map(|(_, line)| line.number as i64).collect();
        let at: Vec<i64> = lines.iter().map(|(_, line)| line.at as i64).collect();
        let who: Vec<&str> = lines.iter().map(|(_, line)| line.who.as_str()).collect();
        let kinds: Vec<&str> = told.iter().map(|it| it.kind).collect();
        let people: Vec<Option<&str>> = told.iter().map(|it| it.person).collect();
        let roles: Vec<Option<&str>> = told.iter().map(|it| it.role).collect();
        let tabs: Vec<Option<&str>> = told.iter().map(|it| it.tab).collect();
        let items: Vec<Option<&str>> = told.iter().map(|it| Some(it.item?.key())).collect();
        let counts: Vec<Option<i64>> = told.iter().map(|it| it.count).collect();
        let gold: Vec<Option<i64>> = told.iter().map(|it| it.gold).collect();
        sqlx::query(
            "INSERT INTO guild_log
                 (guild, number, at, who, kind, person, role, tab, item, count, gold)
             SELECT guild, number, at, who, kind, person, role, tab, item, count, gold
             FROM unnest($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
                 AS new (guild, number, at, who, kind, person, role, tab, item, count, gold)
             ON CONFLICT (guild, number) DO UPDATE SET at = excluded.at, count = excluded.count",
        )
        .bind(&guilds)
        .bind(&numbers)
        .bind(&at)
        .bind(&who)
        .bind(&kinds)
        .bind(&people)
        .bind(&roles)
        .bind(&tabs)
        .bind(&items)
        .bind(&counts)
        .bind(&gold)
        .execute(&mut *change)
        .await?;
    }
    if let Some(expelled) = &changes.expelled {
        let (ids, names): (Vec<i64>, Vec<&str>) = expelled
            .iter()
            .map(|(id, guild)| (*id as i64, guild.as_str()))
            .unzip();
        sqlx::query("DELETE FROM guild_expelled")
            .execute(&mut *change)
            .await?;
        sqlx::query(
            "INSERT INTO guild_expelled (member, guild)
             SELECT member, guild FROM unnest($1, $2) AS new (member, guild)",
        )
        .bind(&ids)
        .bind(&names)
        .execute(change)
        .await?;
    }
    Ok(())
}

/// Every guild as it was saved. The lines of the log that are too old go away
/// for good.
pub(super) async fn load(pool: &PgPool) -> Result<Guilds, sqlx::Error> {
    sqlx::query("DELETE FROM guild_log WHERE at < $1")
        .bind(now().saturating_sub(GUILD_LOG_TIME) as i64)
        .execute(pool)
        .await?;

    let rows =
        sqlx::query("SELECT id, name, color, emblem, message, created, treasury FROM guilds")
            .fetch_all(pool)
            .await?;
    let mut guilds = HashMap::new();
    for row in &rows {
        let id = row.try_get::<i64, _>("id")? as u64;
        let emblem: String = row.try_get("emblem")?;
        let guild = Guild {
            id: GuildId(id),
            name: row.try_get("name")?,
            color: row.try_get::<i16, _>("color")? as u8,
            emblem: tabs::read_icon(&emblem),
            message: row.try_get("message")?,
            created: row.try_get::<i64, _>("created")? as u64,
            treasury: row.try_get::<i64, _>("treasury")? as u64,
            roles: Vec::new(),
            members: Vec::new(),
            tabs: Vec::new(),
        };
        guilds.insert(id, guild);
    }
    // The tables refuse rows of a guild that is not there.
    let missing = |id: u64| unknown("guild", id.to_string());

    let rows = sqlx::query(
        "SELECT guild, id, name, color, permissions FROM guild_roles ORDER BY guild, position",
    )
    .fetch_all(pool)
    .await?;
    for row in &rows {
        let id = row.try_get::<i64, _>("guild")? as u64;
        let guild = guilds.get_mut(&id).ok_or_else(|| missing(id))?;
        guild.roles.push(Role {
            id: RoleId(row.try_get::<i16, _>("id")? as u8),
            name: row.try_get("name")?,
            color: row.try_get::<i16, _>("color")? as u8,
            permissions: Permissions(row.try_get::<i32, _>("permissions")? as u16),
        });
    }

    let rows = sqlx::query(
        "SELECT guild, member, name, role, joined, last_seen FROM guild_people
         ORDER BY guild, position",
    )
    .fetch_all(pool)
    .await?;
    for row in &rows {
        let id = row.try_get::<i64, _>("guild")? as u64;
        let guild = guilds.get_mut(&id).ok_or_else(|| missing(id))?;
        guild.members.push(GuildMember {
            id: row.try_get::<i64, _>("member")? as u64,
            name: row.try_get("name")?,
            role: RoleId(row.try_get::<i16, _>("role")? as u8),
            joined: row.try_get::<i64, _>("joined")? as u64,
            last_seen: row.try_get::<i64, _>("last_seen")? as u64,
        });
    }

    let rows =
        sqlx::query("SELECT tab, role, see, put, take FROM tab_access ORDER BY tab, position")
            .fetch_all(pool)
            .await?;
    let mut access: HashMap<u64, Vec<(RoleId, Access)>> = HashMap::new();
    for row in &rows {
        let tab = row.try_get::<i64, _>("tab")? as u64;
        let role = RoleId(row.try_get::<i16, _>("role")? as u8);
        let may = Access {
            see: row.try_get("see")?,
            put: row.try_get("put")?,
            take: row.try_get("take")?,
        };
        access.entry(tab).or_default().push((role, may));
    }
    let (owners, all_tabs) = tabs::load_of_guilds(pool).await?;
    for (id, mut tab) in owners.into_iter().zip(all_tabs) {
        tab.access = access.remove(&tab.id.0).unwrap_or_default();
        let guild = guilds.get_mut(&id).ok_or_else(|| missing(id))?;
        guild.tabs.push(tab);
    }

    let rows = sqlx::query(
        "SELECT guild, number, at, who, kind, person, role, tab, item, count, gold
         FROM guild_log ORDER BY number",
    )
    .fetch_all(pool)
    .await?;
    let mut lines = Vec::new();
    for row in &rows {
        let Some(what) = read_event(row)? else {
            continue;
        };
        let line = LogLine {
            number: row.try_get::<i64, _>("number")? as u64,
            at: row.try_get::<i64, _>("at")? as u64,
            who: row.try_get("who")?,
            what,
        };
        lines.push((GuildId(row.try_get::<i64, _>("guild")? as u64), line));
    }

    let rows = sqlx::query("SELECT member, guild FROM guild_expelled")
        .fetch_all(pool)
        .await?;
    let expelled = rows
        .iter()
        .map(|row| Ok((row.try_get::<i64, _>(0)? as u64, row.try_get(1)?)))
        .collect::<Result<Vec<_>, sqlx::Error>>()?;

    Ok(Guilds::restored(
        guilds.into_values().collect(),
        lines,
        expelled,
    ))
}
