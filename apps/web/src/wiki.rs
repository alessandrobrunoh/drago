//! Everything that is in the game, as the site shows it. The types are of the
//! API: a change inside the game does not break who uses it. It cannot change
//! while the program runs, so it is written once.

use std::{
    hash::{DefaultHasher, Hasher},
    sync::Arc,
};

use axum::{
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use drago_content::{
    ActorKind, CategoryId, DungeonId, ItemId, MarketId, NpcId, Rune, SpellId, StatusId,
    definition::{
        AttackDef, EffectKind, Faction, NpcService, School, Slot, Source, SpellDef, Stats,
    },
};
use drago_rules::{
    combat::{stats::Stat, status::id_of},
    config::RUNE_PRICE,
    items::rarity::Rarity,
};
use serde::Serialize;

/// The answer, ready to send.
pub(crate) struct Page {
    body: Bytes,
    tag: String,
}

impl Page {
    pub(crate) fn new() -> Self {
        let version = format!("{:x}", drago_content::fingerprint());
        let body = serde_json::to_vec(&Wiki::new(version.clone())).expect("only texts and numbers");
        // The texts can change while the values of the content do not.
        let mut hasher = DefaultHasher::new();
        hasher.write(&body);
        Self {
            tag: format!("\"{version}-{:x}\"", hasher.finish()),
            body: body.into(),
        }
    }
}

pub(crate) async fn serve(State(page): State<Arc<Page>>, headers: HeaderMap) -> Response {
    let tag = [(header::ETAG, page.tag.clone())];
    let is_known = headers
        .get_all(header::IF_NONE_MATCH)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        // A proxy that compresses can turn it into a weak one.
        .any(|value| value.trim().trim_start_matches("W/") == page.tag);
    if is_known {
        return (StatusCode::NOT_MODIFIED, tag).into_response();
    }
    let kind = [(header::CONTENT_TYPE, "application/json")];
    (tag, kind, page.body.clone()).into_response()
}

#[derive(Serialize)]
struct Wiki {
    version: String,
    slots: Vec<Named>,
    sources: Vec<Named>,
    rarities: Vec<Named>,
    categories: Vec<Named>,
    items: Vec<Item>,
    spells: Vec<Spell>,
    actors: Vec<Actor>,
    runes: Vec<RuneEntry>,
    statuses: Vec<Status>,
    dungeons: Vec<Dungeon>,
    npcs: Vec<Npc>,
    markets: Vec<Market>,
}

impl Wiki {
    fn new(version: String) -> Self {
        Self {
            version,
            slots: Slot::ALL.map(|it| named(it.key(), it.name())).into(),
            sources: Source::ALL
                .map(|it| named(source_key(it), it.name()))
                .into(),
            rarities: Rarity::ALL.map(|it| named(it.key(), it.name())).into(),
            categories: CategoryId::ALL
                .map(|it| named(it.key(), it.def().name))
                .into(),
            items: ItemId::ALL.map(item).into(),
            spells: SpellId::ALL.map(spell).into(),
            actors: ActorKind::ALL.map(actor).into(),
            runes: Rune::ALL.map(rune).into(),
            statuses: StatusId::ALL.map(status).into(),
            dungeons: DungeonId::ALL.map(dungeon).into(),
            npcs: NpcId::ALL.map(npc).into(),
            markets: MarketId::ALL.map(market).into(),
        }
    }
}

#[derive(Serialize)]
struct Named {
    key: &'static str,
    name: &'static str,
}

fn named(key: &'static str, name: &'static str) -> Named {
    Named { key, name }
}

fn source_key(source: Source) -> &'static str {
    match source {
        Source::Wood => "wood",
        Source::Stone => "stone",
        Source::Ore => "ore",
    }
}

fn school(school: School) -> Named {
    let key = match school {
        School::Physical => "physical",
        School::Magic => "magic",
    };
    named(key, school.name())
}

#[derive(Serialize)]
struct StatEntry {
    key: &'static str,
    name: &'static str,
    value: f32,
    text: String,
}

fn stat_key(stat: Stat) -> &'static str {
    match stat {
        Stat::Health => "health",
        Stat::HealthRegen => "health_regen",
        Stat::Mana => "mana",
        Stat::ManaRegen => "mana_regen",
        Stat::Damage => "damage",
        Stat::Healing => "healing",
        Stat::PhysicalDefence => "physical_defence",
        Stat::MagicDefence => "magic_defence",
        Stat::Speed => "speed",
        Stat::AttackSpeed => "attack_speed",
        Stat::Threat => "threat",
    }
}

/// The values that are not zero, each written by `show`.
fn values(stats: &Stats, show: fn(Stat, f32) -> String) -> Vec<StatEntry> {
    let mut entries: Vec<_> = Stat::ALL
        .into_iter()
        .filter(|stat| stat.of(stats) != 0.0)
        .map(|stat| StatEntry {
            key: stat_key(stat),
            name: stat.name(),
            value: stat.of(stats),
            text: show(stat, stat.of(stats)),
        })
        .collect();
    // The game has no window that shows this one.
    if stats.penetration != 0.0 {
        entries.push(StatEntry {
            key: "penetration",
            name: "Penetrazione",
            value: stats.penetration,
            text: format!("{:+.0}%", stats.penetration * 100.0),
        });
    }
    entries
}

#[derive(Serialize)]
struct Attack {
    school: Named,
    damage: f32,
    every: f32,
    range: f32,
    text: String,
}

fn attack(def: AttackDef) -> Attack {
    Attack {
        school: school(def.school),
        damage: def.damage,
        every: def.every,
        range: def.range,
        text: def.describe(),
    }
}

#[derive(Serialize)]
struct Mount {
    speed: f32,
    health: f32,
    call: f32,
}

#[derive(Serialize)]
struct Count {
    item: &'static str,
    count: u32,
}

#[derive(Serialize)]
struct Seller {
    npc: &'static str,
    price: u64,
}

#[derive(Serialize)]
struct Drop {
    actor: &'static str,
    chance: f32,
    least: u8,
    most: u8,
}

#[derive(Serialize)]
struct Item {
    key: &'static str,
    name: &'static str,
    full_name: String,
    category: Option<&'static str>,
    slot: Option<&'static str>,
    tier: Option<u8>,
    tiers: Vec<&'static str>,
    stats: Vec<StatEntry>,
    attack: Option<Attack>,
    mount: Option<Mount>,
    spells: Vec<Vec<&'static str>>,
    source: Option<&'static str>,
    gathers: Option<&'static str>,
    needs_tool: Option<u8>,
    gives: Option<&'static str>,
    recipe: Vec<Count>,
    crafted_by: Vec<&'static str>,
    sold_by: Vec<Seller>,
    dropped_by: Vec<Drop>,
    tradable: bool,
    bound: bool,
    runic: bool,
    rune: Option<&'static str>,
}

fn item(id: ItemId) -> Item {
    let def = id.def();
    Item {
        key: id.key(),
        name: def.name,
        full_name: def.full_name(),
        category: def.category.map(CategoryId::key),
        slot: def.slot.map(Slot::key),
        tier: def.tier,
        tiers: id.tiers().map(ItemId::key).collect(),
        stats: values(&def.stats, Stat::show_bonus),
        attack: def.attack.map(attack),
        mount: def.mount.map(|mount| Mount {
            speed: mount.speed,
            health: mount.health,
            call: mount.call,
        }),
        spells: def
            .spells
            .iter()
            .map(|group| group.iter().map(|spell| spell.key()).collect())
            .collect(),
        source: def.source.map(source_key),
        gathers: def.gathers.map(source_key),
        needs_tool: def.needs_tool,
        gives: def.gives.map(StatusId::key),
        recipe: id
            .recipe()
            .map(|(item, count)| Count {
                item: item.key(),
                count,
            })
            .collect(),
        crafted_by: crafters(id),
        sold_by: sellers(id),
        dropped_by: drops(id),
        tradable: def.tradable,
        bound: def.bound,
        runic: id.is_runic(),
        rune: Rune::from_item(id).map(Rune::key),
    }
}

/// Crafters that ask for the recipe. The one that asks for nothing is only for
/// trials, and who sells is in [`sellers`].
fn crafters(item: ItemId) -> Vec<&'static str> {
    NpcId::ALL
        .into_iter()
        .filter(|npc| {
            let def = npc.def();
            !def.is_free && def.sells.is_empty() && item.is_made_by(*npc)
        })
        .map(NpcId::key)
        .collect()
}

/// What an NPC sells, each thing with its price. The price of the runes is a
/// rule of the game, not a value of who sells them.
fn goods(npc: NpcId) -> Vec<(ItemId, u64)> {
    let def = npc.def();
    if def.service == Some(NpcService::SellsRunes) {
        return Rune::ALL.map(|rune| (rune.item(), RUNE_PRICE)).into();
    }
    def.sells
        .iter()
        .map(|(item, price)| (*item, u64::from(*price)))
        .collect()
}

fn sellers(item: ItemId) -> Vec<Seller> {
    NpcId::ALL
        .into_iter()
        .filter_map(|npc| {
            let (_, price) = goods(npc).into_iter().find(|(sold, _)| *sold == item)?;
            Some(Seller {
                npc: npc.key(),
                price,
            })
        })
        .collect()
}

/// The chance of a group is shared by its items.
fn drops(item: ItemId) -> Vec<Drop> {
    ActorKind::ALL
        .into_iter()
        .flat_map(|actor| {
            let groups = actor.def().loot.iter();
            groups
                .filter(|loot| loot.items.contains(&item))
                .map(move |loot| Drop {
                    actor: actor.key(),
                    chance: loot.chance / loot.items.len() as f32,
                    least: loot.least,
                    most: loot.most,
                })
        })
        .collect()
}

#[derive(Serialize)]
struct RuneText {
    rune: &'static str,
    text: String,
}

#[derive(Serialize)]
struct Spell {
    key: &'static str,
    name: &'static str,
    mana: f32,
    cooldown: f32,
    cast_time: f32,
    range: f32,
    channel: f32,
    text: String,
    school: Option<Named>,
    runic: bool,
    runes: Vec<RuneText>,
    statuses: Vec<&'static str>,
    items: Vec<&'static str>,
    actors: Vec<&'static str>,
}

fn spell(id: SpellId) -> Spell {
    let def = id.def();
    Spell {
        key: id.key(),
        name: def.name,
        mana: def.mana,
        cooldown: def.cooldown,
        cast_time: def.cast_time,
        range: def.range,
        channel: def.channel,
        text: def.describe(),
        school: def.school.map(school),
        runic: id.is_runic(),
        runes: runes_of(id),
        statuses: statuses_of(id).into_iter().map(StatusId::key).collect(),
        items: ItemId::ALL
            .into_iter()
            .filter(|item| item.def().all_spells().any(|spell| spell == id))
            .map(ItemId::key)
            .collect(),
        actors: ActorKind::ALL
            .into_iter()
            .filter(|actor| actor.def().spells.contains(&id))
            .map(ActorKind::key)
            .collect(),
    }
}

fn runes_of(id: SpellId) -> Vec<RuneText> {
    if !id.is_runic() {
        return Vec::new();
    }
    Rune::ALL
        .map(|rune| RuneText {
            rune: rune.key(),
            text: id.runic_def(Some(rune)).describe(),
        })
        .into()
}

/// The statuses that the text of a spell names, with any rune. What a spell
/// does in code only is in its note, not here.
fn statuses_of(id: SpellId) -> Vec<StatusId> {
    let mut found = Vec::new();
    collect_statuses(id.def(), &mut found);
    for rune in Rune::ALL {
        collect_statuses(id.runic_def(Some(rune)), &mut found);
    }
    StatusId::ALL
        .into_iter()
        .filter(|status| found.contains(status))
        .collect()
}

fn collect_statuses(def: &SpellDef, found: &mut Vec<StatusId>) {
    let trail = def.trail.into_iter().flat_map(|trail| trail.effects);
    for effect in def.effects().chain(trail) {
        let dose = match effect.kind {
            EffectKind::Apply(dose)
            | EffectKind::ApplyAfterHits { dose, .. }
            | EffectKind::ApplyOnRecast { dose, .. } => dose,
            EffectKind::ConditionalDamage { status, .. } => {
                found.push(status);
                continue;
            }
            _ => continue,
        };
        found.extend(id_of(dose.def));
        // What the arrows leave is told together with the status.
        let burst = dose.def.arrow_burst.and_then(|burst| burst.status);
        found.extend(burst.and_then(|dose| id_of(dose.def)));
    }
}

#[derive(Serialize)]
struct Gold {
    least: u32,
    most: u32,
}

#[derive(Serialize)]
struct Loot {
    items: Vec<&'static str>,
    chance: f32,
    least: u8,
    most: u8,
}

#[derive(Serialize)]
struct Actor {
    key: &'static str,
    name: &'static str,
    enemy: bool,
    boss: bool,
    stats: Vec<StatEntry>,
    attack: Option<Attack>,
    immune_to: Vec<&'static str>,
    gold: Option<Gold>,
    fame: u32,
    spells: Vec<&'static str>,
    loot: Vec<Loot>,
    dungeons: Vec<&'static str>,
}

fn actor(id: ActorKind) -> Actor {
    let def = id.def();
    // The dragon of the world, and those that guard the dungeons.
    let is_boss = id == ActorKind::Dragon
        || DungeonId::ALL
            .iter()
            .any(|dungeon| dungeon.def().boss == id);
    Actor {
        key: id.key(),
        name: def.name,
        enemy: def.faction == Faction::Enemies,
        boss: is_boss,
        stats: values(&def.stats, Stat::show),
        attack: def.attack.map(attack),
        immune_to: def.immune_to.iter().map(|control| control.name()).collect(),
        gold: (def.gold.most > 0).then_some(Gold {
            least: def.gold.least,
            most: def.gold.most,
        }),
        fame: def.fame,
        spells: def.spells.iter().map(|spell| spell.key()).collect(),
        loot: def
            .loot
            .iter()
            .map(|loot| Loot {
                items: loot.items.iter().map(|item| item.key()).collect(),
                chance: loot.chance,
                least: loot.least,
                most: loot.most,
            })
            .collect(),
        dungeons: DungeonId::ALL
            .into_iter()
            .filter(|dungeon| dwellers(*dungeon).contains(&id))
            .map(DungeonId::key)
            .collect(),
    }
}

#[derive(Serialize)]
struct RuneEntry {
    key: &'static str,
    name: &'static str,
    item: &'static str,
    spells: Vec<&'static str>,
}

fn rune(id: Rune) -> RuneEntry {
    RuneEntry {
        key: id.key(),
        name: id.def().name,
        item: id.item().key(),
        spells: SpellId::ALL
            .into_iter()
            .filter(|spell| spell.is_runic())
            .map(SpellId::key)
            .collect(),
    }
}

#[derive(Serialize)]
struct Status {
    key: &'static str,
    name: &'static str,
    debuff: bool,
    duration: f32,
    text: String,
    spells: Vec<&'static str>,
    items: Vec<&'static str>,
}

fn status(id: StatusId) -> Status {
    let def = id.def();
    Status {
        key: id.key(),
        name: def.name,
        debuff: def.is_debuff,
        duration: def.duration,
        text: def.describe(),
        spells: SpellId::ALL
            .into_iter()
            .filter(|spell| statuses_of(*spell).contains(&id))
            .map(SpellId::key)
            .collect(),
        items: ItemId::ALL
            .into_iter()
            .filter(|item| item.def().gives == Some(id))
            .map(ItemId::key)
            .collect(),
    }
}

#[derive(Serialize)]
struct Dungeon {
    key: &'static str,
    name: &'static str,
    hint: &'static str,
    floors: usize,
    boss: &'static str,
    actors: Vec<&'static str>,
}

/// Who is on some floor of a dungeon, the boss included.
fn dwellers(id: DungeonId) -> Vec<ActorKind> {
    let def = id.def();
    let found: Vec<_> = def
        .floors
        .iter()
        .flat_map(|floor| {
            let map = floor.def();
            map.letters()
                .filter_map(move |(_, _, letter)| map.mob(letter))
        })
        .chain([def.boss])
        .collect();
    ActorKind::ALL
        .into_iter()
        .filter(|actor| found.contains(actor))
        .collect()
}

fn dungeon(id: DungeonId) -> Dungeon {
    let def = id.def();
    Dungeon {
        key: id.key(),
        name: def.name,
        hint: def.hint,
        floors: def.floors.len(),
        boss: def.boss.key(),
        actors: dwellers(id).into_iter().map(ActorKind::key).collect(),
    }
}

#[derive(Serialize)]
struct Sale {
    item: &'static str,
    price: u64,
}

#[derive(Serialize)]
struct Npc {
    key: &'static str,
    name: &'static str,
    trade: &'static str,
    market: Option<&'static str>,
    sells: Vec<Sale>,
    crafts: bool,
    service: Option<String>,
}

fn npc(id: NpcId) -> Npc {
    let def = id.def();
    Npc {
        key: id.key(),
        name: def.name,
        trade: def.trade,
        market: def.opens.map(MarketId::key),
        sells: goods(id)
            .into_iter()
            .map(|(item, price)| Sale {
                item: item.key(),
                price,
            })
            .collect(),
        crafts: def.is_crafter() && def.sells.is_empty(),
        service: def.service.map(service),
    }
}

fn service(service: NpcService) -> String {
    match service {
        NpcService::SellsRunes => "Vende le rune per le armi runiche".to_owned(),
        NpcService::ChangesRunes => "Cambia la runa di un'arma runica".to_owned(),
        NpcService::Repairs { fee } => {
            format!("Ripara armi e vestiti, con una fee del {fee}% sul prezzo")
        }
    }
}

#[derive(Serialize)]
struct Market {
    key: &'static str,
    name: &'static str,
    fee: f32,
    order_fee: f32,
}

fn market(id: MarketId) -> Market {
    let def = id.def();
    Market {
        key: id.key(),
        name: def.name,
        fee: def.fee,
        order_fee: def.order_fee,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The wiki lists the runes from `Rune::ALL`: each one brings its item, and
    /// every runic spell says what it does with each of them.
    #[test]
    fn every_rune_is_in_the_wiki_with_its_item_and_its_spells() {
        let wiki = Wiki::new(String::new());
        let keys: Vec<_> = wiki.runes.iter().map(|rune| rune.key).collect();
        assert_eq!(keys, Rune::ALL.map(Rune::key));
        for rune in &wiki.runes {
            let item = wiki
                .items
                .iter()
                .find(|item| item.key == rune.item)
                .expect("the item of a rune is in the wiki");
            assert_eq!(item.rune, Some(rune.key), "{}", rune.key);
            assert!(!rune.spells.is_empty(), "{}", rune.key);
        }
        for spell in wiki.spells.iter().filter(|spell| !spell.runes.is_empty()) {
            let told: Vec<_> = spell.runes.iter().map(|version| version.rune).collect();
            assert_eq!(told, keys, "{}", spell.key);
            assert!(
                spell.runes.iter().all(|version| !version.text.is_empty()),
                "{}",
                spell.key
            );
        }
    }
}
