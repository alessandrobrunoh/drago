//! The tabs of the vault after the first one. A tab has a row that says whose it
//! is and how it looks; its items are rows of `items`, like all the others.

use std::collections::HashMap;

use drago_rules::{
    config::VAULT_SLOTS,
    items::{
        catalog::ItemId,
        tabs::{Tab, TabId, TabLook, TabOwner},
    },
};
use sqlx::{PgConnection, PgPool, Row, postgres::PgRow};

use super::{read_item, unknown};

/// A tab to write: its row, and the items that it has now.
#[derive(Clone, Debug, PartialEq)]
pub struct SavedTab {
    pub owner: TabOwner,
    /// Among the tabs of the same owner.
    pub position: u32,
    pub tab: Tab,
}

/// Writes how these tabs look and where they are in their list, not what is in
/// them. The new ones are there before their items.
pub(super) async fn write_rows(
    change: &mut PgConnection,
    tabs: Vec<(TabOwner, u32, &Tab)>,
) -> Result<(), sqlx::Error> {
    if tabs.is_empty() {
        return Ok(());
    }
    let ids: Vec<i64> = tabs.iter().map(|(_, _, tab)| number_of(tab.id)).collect();
    let (owners, guilds): (Vec<Option<i64>>, Vec<Option<i64>>) = tabs
        .iter()
        .map(|(owner, ..)| match owner {
            TabOwner::Character(id) => (Some(*id as i64), None),
            TabOwner::Guild(id) => (None, Some(id.0 as i64)),
        })
        .unzip();
    let positions: Vec<i32> = tabs.iter().map(|(_, at, _)| *at as i32).collect();
    let names: Vec<&str> = tabs
        .iter()
        .map(|(.., tab)| tab.look.name.as_str())
        .collect();
    let icons: Vec<&str> = tabs.iter().map(|(.., tab)| tab.look.icon.key()).collect();
    let colors: Vec<i16> = tabs
        .iter()
        .map(|(.., tab)| tab.look.color.into())
        .collect();
    // A tab never changes owner.
    sqlx::query(
        "INSERT INTO vault_tabs (id, owner, guild, position, name, icon, color)
         SELECT id, owner, guild, position, name, icon, color
         FROM unnest($1, $2, $3, $4, $5, $6, $7)
             AS new (id, owner, guild, position, name, icon, color)
         ON CONFLICT (id) DO UPDATE SET
             position = excluded.position,
             name = excluded.name,
             icon = excluded.icon,
             color = excluded.color",
    )
    .bind(&ids)
    .bind(&owners)
    .bind(&guilds)
    .bind(&positions)
    .bind(&names)
    .bind(&icons)
    .bind(&colors)
    .execute(change)
    .await?;
    Ok(())
}

pub(super) fn number_of(tab: TabId) -> i64 {
    tab.0 as i64
}

/// An icon that left the game is only a picture less: it stops nobody.
pub(super) fn read_icon(key: &str) -> ItemId {
    ItemId::from_key(key).unwrap_or(ItemId::LightWood)
}

/// A look from the three columns of its name, icon and color.
pub(super) fn read_look(name: String, icon: &str, color: i16) -> TabLook {
    TabLook {
        name,
        icon: read_icon(icon),
        color: color as u8,
    }
}

fn read_tab(row: &PgRow) -> Result<Tab, sqlx::Error> {
    let id = TabId(row.try_get::<i64, _>("id")? as u64);
    let icon: String = row.try_get("icon")?;
    let look = read_look(row.try_get("name")?, &icon, row.try_get("color")?);
    Ok(Tab::new(id, look))
}

/// Puts each item in its slot.
fn fill(tabs: &mut [Tab], rows: &[PgRow]) -> Result<(), sqlx::Error> {
    let places: HashMap<TabId, usize> = tabs
        .iter()
        .enumerate()
        .map(|(place, tab)| (tab.id, place))
        .collect();
    for row in rows {
        let id = TabId(row.try_get::<i64, _>("tab")? as u64);
        let slot: i16 = row.try_get("tab_slot")?;
        let place = usize::try_from(slot)
            .ok()
            .filter(|slot| *slot < VAULT_SLOTS)
            .and_then(|slot| tabs.get_mut(*places.get(&id)?)?.items.get_mut(slot))
            .ok_or_else(|| unknown("tab slot", format!("{slot} of {}", id.0)))?;
        // As for the bag: an item that is not understood stops the reading.
        *place = Some(read_item(row)?);
    }
    Ok(())
}

/// The tabs that a character bought, in their order, with what is inside.
pub(super) async fn load_own(pool: &PgPool, owner: u64) -> Result<Vec<Tab>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT id, name, icon, color FROM vault_tabs WHERE owner = $1 ORDER BY position, id",
    )
    .bind(owner as i64)
    .fetch_all(pool)
    .await?;
    let mut tabs = rows.iter().map(read_tab).collect::<Result<Vec<_>, _>>()?;
    if tabs.is_empty() {
        return Ok(tabs);
    }
    let rows = sqlx::query(
        "SELECT items.tab, items.tab_slot, items.id, items.kind, items.spells, items.quantity,
             items.created_by, items.rune, items.rarity, items.durability, items.rune_broken
         FROM items JOIN vault_tabs ON vault_tabs.id = items.tab
         WHERE vault_tabs.owner = $1",
    )
    .bind(owner as i64)
    .fetch_all(pool)
    .await?;
    fill(&mut tabs, &rows)?;
    Ok(tabs)
}

/// The tabs of all the guilds, each with the number of its guild, in the order in
/// which each guild lists them. Their access is not read here.
pub(super) async fn load_of_guilds(pool: &PgPool) -> Result<(Vec<u64>, Vec<Tab>), sqlx::Error> {
    let rows = sqlx::query(
        "SELECT guild, id, name, icon, color FROM vault_tabs
         WHERE guild IS NOT NULL ORDER BY guild, position, id",
    )
    .fetch_all(pool)
    .await?;
    let mut guilds = Vec::new();
    let mut tabs = Vec::new();
    for row in &rows {
        guilds.push(row.try_get::<i64, _>("guild")? as u64);
        tabs.push(read_tab(row)?);
    }
    let rows = sqlx::query(
        "SELECT items.tab, items.tab_slot, items.id, items.kind, items.spells, items.quantity,
             items.created_by, items.rune, items.rarity, items.durability, items.rune_broken
         FROM items JOIN vault_tabs ON vault_tabs.id = items.tab
         WHERE vault_tabs.guild IS NOT NULL",
    )
    .fetch_all(pool)
    .await?;
    fill(&mut tabs, &rows)?;
    Ok((guilds, tabs))
}
