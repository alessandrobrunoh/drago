//! What saved games depend on. The server refuses characters with items that it
//! does not know, so what is here can grow but never change.

use drago_content::{
    ActorKind, ItemId, MarketId, NpcId, SpellId, StatusId,
    definition::{Slot, Source},
    items::TIERS,
};

/// Markets in the saved orders.
const MARKETS: [&str; 2] = ["market", "black_market"];

/// First tier of the items in the saved games, with their place. The other two
/// tiers have the same key with `_2` and `_3`.
const PUBLISHED: [(&str, &str); 13] = [
    ("leather_helmet", "helmet"),
    ("plate_helmet", "helmet"),
    ("leather_jacket", "armor"),
    ("plate_armor", "armor"),
    ("leather_boots", "shoes"),
    ("plate_boots", "shoes"),
    ("cloth_hood", "helmet"),
    ("cloth_robe", "armor"),
    ("cloth_sandals", "shoes"),
    ("axe", "tool"),
    ("mallet", "tool"),
    ("pickaxe", "tool"),
    ("ice_helmet", "helmet"),
];

/// First tier of the runic weapons, the only ones with three tiers.
const RUNIC: [&str; 6] = [
    "runic_sabre",
    "runic_flamberge",
    "runic_longbow",
    "runic_recurve",
    "runic_rod",
    "runic_crook",
];

/// Weapon of who has none: it never gets a second tier.
const GIVEN: &str = "wooden_sword";

/// Kilograms of some items: tabs and the load of a person are counted with these.
const WEIGHTS: [(ItemId, f32); 12] = [
    (ItemId::LightWood, 0.5),
    (ItemId::Limestone, 1.0),
    (ItemId::DragonScale, 2.0),
    (ItemId::FieldBanner, 3.0),
    (ItemId::Axe, 3.0),
    (ItemId::RunicRecurve, 4.0),
    (ItemId::RunicFlamberge, 7.0),
    (ItemId::WoodenSword, 4.0),
    (ItemId::PlateHelmet, 6.0),
    (ItemId::PlateArmor, 15.0),
    (ItemId::LeatherBoots, 3.0),
    (ItemId::Horse, 20.0),
];

#[test]
fn everything_weighs_something_and_the_tiers_weigh_the_same() {
    for id in ItemId::ALL {
        let def = id.def();
        assert!(def.weight > 0.0, "{}", def.name);
        if let Some(first) = def.like {
            assert_eq!(def.weight, first.def().weight, "{}", def.name);
        }
    }
    for (id, weight) in WEIGHTS {
        assert_eq!(id.def().weight, weight, "{}", id.def().name);
    }
}

#[test]
fn each_mount_carries_its_load() {
    for (id, carries) in [
        (ItemId::FrostWolf, 150.0),
        (ItemId::VharokCub, 200.0),
        (ItemId::Horse, 250.0),
    ] {
        let mount = id.def().mount.expect("a mount");
        assert_eq!(mount.carries, carries);
    }
}

/// Animals in the saved games. They have no tiers.
const ANIMALS: [&str; 3] = ["horse", "frost_wolf", "vharok_cub"];

/// Materials in the saved games. Each one has a key of its own, whatever the
/// tier.
const MATERIALS: [&str; 15] = [
    "field_banner",
    "arcane_rune",
    "fire_rune",
    "stone_rune",
    "holy_rune",
    "light_wood",
    "dark_wood",
    "ember_wood",
    "limestone",
    "granite",
    "obsidian",
    "copper",
    "iron",
    "ember_ore",
    "dragon_scale",
];

/// What is used, in the saved games, with the status that it leaves. The time
/// left of the status is saved too.
/// The potions and foods that only give a status, and the status.
const CONSUMABLES: [(&str, &str); 4] = [
    ("fame_elixir", "renowned"),
    ("mushroom_soup", "soup_fed"),
    ("hunter_stew", "stew_fed"),
    ("frost_bread", "bread_fed"),
];

/// The potions that cast a spell, and the spell.
const POTIONS: [(&str, &str); 3] = [
    ("healing_potion", "healing_draught"),
    ("stone_potion", "stone_draught"),
    ("fire_vial", "fire_flask"),
];

/// Spells that a player can choose: their keys are saved with the items. One
/// that is gone is replaced by the first of its group, so its key must not come
/// back with another meaning.
const CHOSEN: [&str; 109] = [
    // Defences for the engages.
    "runic_sanctuary",
    "daunting_aura",
    "hallowed_ground",
    "phalanx",
    "ice_block",
    // Runic weapons.
    "runic_arrow",
    "runic_backflip",
    "runic_barrier",
    "runic_cataclysm",
    "runic_circle",
    "runic_dance",
    "runic_dragon_arrow",
    "runic_explosive_arrows",
    "runic_fan",
    "runic_flank",
    "runic_fury",
    "runic_grip",
    "runic_halo",
    "runic_leap",
    "runic_orb",
    "runic_overhead",
    "runic_running_shot",
    "runic_sky_rain",
    "runic_slice",
    "runic_spark",
    "runic_thrust",
    "runic_tidal_pull",
    "runic_trap",
    "runic_wave",
    "adrenaline",
    "arcane_shield",
    "barrier",
    "battle_roar",
    "bloodthirst",
    "chain",
    "charge",
    "claw",
    "cleave",
    "cub_claw",
    "dodge",
    "fire_breath",
    "fire_pool",
    "fire_tongue",
    "fireball",
    "flame",
    "frost_field",
    "furious_blade",
    "heavy_blow",
    "heavy_step",
    "holy_circle",
    "holy_shield",
    "holy_touch",
    "inspiration",
    "light",
    "light_step",
    "meteor",
    "piercing_arrow",
    "protection_circle",
    "purify",
    "purity",
    "quick_hand",
    "regeneration",
    "sky_arrow",
    "slash",
    "spikes",
    "sprint",
    "stomp",
    "stone_skin",
    "tailwind",
    "taunt",
    "thrust",
    "triple_arrow",
    "war_cry",
    "whirlwind",
    "wing_beat",
    // Steel.
    "riposte",
    "onslaught",
    "crossed_guard",
    "thrown_blade",
    // Tailor.
    "kindled_mind",
    "life_thread",
    "quarry",
    "cold_blood",
    "whistle",
    "chrysalis",
    "rune_lining",
    "patch_up",
    "caltrops",
    "smoke_screen",
    "gust",
    "dew_trail",
    "static_steps",
    "trip",
    "on_the_trail",
    // Armorer.
    "headbutt",
    "lowered_visor",
    "rally",
    "lodestone",
    "plate_burst",
    "bulwark",
    "quake_leap",
    "furrow",
    "planted",
    // Three for each armor piece.
    "counter_beat",
    "shield_wall",
    "wind_wall",
    // One for each potion that casts.
    "healing_draught",
    "stone_draught",
    "fire_flask",
];

/// First tier of the weapons that are not in the game any more. The database
/// turns what was saved of them into runic weapons: their keys never come back.
const CONVERTED: [&str; 36] = [
    "sword",
    "bow",
    "holy_staff",
    "dragon_spear",
    "fire_staff",
    "mace",
    "war_bell",
    "anvil",
    "banner_spear",
    "harpoon",
    "frost_staff",
    "icicle",
    "winter_mirror",
    "dawn_chime",
    "reliquary",
    "crossbow",
    "nailer",
    "bellows",
    "brazier",
    "lava_lantern",
    "fangs",
    "thorn",
    "shears",
    "bone_bow",
    "hunting_harp",
    "crescent_blade",
    "lava_blade",
    "log_axe",
    "wheel_axe",
    "stag_axe",
    "shadow_staff",
    "ash_book",
    "raven_perch",
    "root_staff",
    "hive",
    "mushroom_staff",
];

/// Spells that left with those weapons. A saved choice of one of them is dropped,
/// and its key never comes back with another meaning.
const REMOVED: [&str; 108] = [
    "arrow_rain",
    "earthquake",
    "explosive_arrows",
    "fire_wall",
    "miracle",
    "scales",
    "shockwave",
    "big_catch",
    "forging",
    "picket",
    "shaft_sweep",
    "spear_tip",
    "standard",
    "toll",
    "vault",
    "avalanche",
    "first_song",
    "ice_shard",
    "ice_sheet",
    "reflection",
    "rime",
    "spire",
    "vow",
    "winter_breath",
    "barbed_quarrel",
    "broken_lantern",
    "ember_shower",
    "forge_gust",
    "nail_storm",
    "quarrel",
    "recoil",
    "siege_quarrel",
    "snare",
    "chord",
    "clean_cut",
    "double_bite",
    "dust_throw",
    "prick",
    "rib_shot",
    "side_thorn",
    "smoke_step",
    "twin_cut",
    "fell",
    "lava_flow",
    "millstone",
    "moon_tide",
    "notch",
    "rolling_log",
    "sap",
    "splinter",
    "stag_rush",
    "black_ember",
    "stain",
    "evil_eye",
    "hollow",
    "eclipse",
    "torn_page",
    "flock",
    "sprout",
    "spore",
    "glade",
    "brambles",
    "great_oak",
    "swarm",
    "fairy_ring",
    "stump",
    "bark",
    "low_cut",
    "wood_fever",
    "dent",
    "broken_ground",
    "iron_voice",
    "rebound",
    "double_tip",
    "javelin",
    "spear_ring",
    "skewer",
    "drip",
    "knife_fan",
    "emerge",
    "acid_vial",
    "heavy_arrow",
    "tether_arrow",
    "hunter_step",
    "double_latch",
    "flare_bolt",
    "pavise",
    "hot_oil",
    "spark",
    "ember_mantle",
    "flare_up",
    "fire_leap",
    "snowball",
    "ice_cocoon",
    "shatter",
    "snowfall",
    "ray",
    "light_chain",
    "dazzle",
    "penance",
    "leech",
    "black_mist",
    "theft",
    "shade_chain",
    "vine_whip",
    "living_sap",
    "dandelion",
    "moss",
];

#[test]
fn published_items_never_change() {
    let runic = RUNIC.map(|first| (first, "weapon"));
    for (first, slot) in PUBLISHED.into_iter().chain(runic) {
        for (tier, key) in [
            (1, first.to_owned()),
            (2, format!("{first}_2")),
            (3, format!("{first}_3")),
        ] {
            let item = ItemId::from_key(&key).unwrap_or_else(|| panic!("{key} is gone"));
            let def = item.def();
            assert_eq!(def.slot.map(Slot::key), Some(slot), "{key}");
            assert_eq!(def.tier, Some(tier), "{key}");
            assert_eq!(item.first_tier().key(), first, "{key}");
        }
    }
    let given = ItemId::from_key(GIVEN).expect("the wooden sword is gone");
    assert_eq!(given.def().slot, Some(Slot::Weapon));
    assert_eq!(given.tiers().count(), 1);
    assert!(given.def().bound && !given.def().tradable);
    for key in ANIMALS {
        let item = ItemId::from_key(key).unwrap_or_else(|| panic!("{key} is gone"));
        assert_eq!(item.def().slot, Some(Slot::Mount), "{key}");
    }
    for key in MATERIALS {
        let item = ItemId::from_key(key).unwrap_or_else(|| panic!("{key} is gone"));
        assert_eq!(item.def().slot, None, "{key}");
    }
    for (key, status) in CONSUMABLES {
        let item = ItemId::from_key(key).unwrap_or_else(|| panic!("{key} is gone"));
        let given = item.def().gives.expect("a status");
        assert_eq!(given.key(), status, "{key}");
        assert!(given.def().is_saved(), "{status}");
    }
    for (key, spell) in POTIONS {
        let item = ItemId::from_key(key).unwrap_or_else(|| panic!("{key} is gone"));
        assert_eq!(item.def().slot, Some(Slot::Potion), "{key}");
        let spells: Vec<_> = item.def().all_spells().map(SpellId::key).collect();
        assert_eq!(spells, [spell], "{key}");
    }
    assert_eq!(
        ItemId::ALL.len(),
        // And the wooden sword.
        (PUBLISHED.len() + RUNIC.len()) * 3
            + ANIMALS.len()
            + MATERIALS.len()
            + CONSUMABLES.len()
            + POTIONS.len()
            + 1,
        "add the new items to the list of what is published"
    );
}

#[test]
fn what_left_the_game_is_converted_and_never_comes_back() {
    const MIGRATION: &str = include_str!("../../server/migrations/0017_runic_weapons_only.sql");
    // The tiers of every family.
    assert!(MIGRATION.contains("CROSS JOIN (VALUES (''), ('_2'), ('_3')) AS tier (suffix)"));
    for first in CONVERTED {
        let row = format!("('{first}', 'runic_");
        assert!(MIGRATION.contains(&row), "{first} is not converted");
        for key in [first.to_owned(), format!("{first}_2"), format!("{first}_3")] {
            assert_eq!(ItemId::from_key(&key), None, "{key} is back");
        }
    }
    for key in REMOVED {
        assert_eq!(SpellId::from_key(key), None, "{key} is back");
    }
}

#[test]
fn published_markets_never_change() {
    for key in MARKETS {
        assert!(MarketId::from_key(key).is_some(), "{key} is gone");
    }
    assert_eq!(
        MarketId::ALL.len(),
        MARKETS.len(),
        "add the new markets to the list of what is published"
    );
    // Without somebody who opens it, nobody could take back what is there.
    for market in MarketId::ALL {
        let is_open = NpcId::ALL
            .into_iter()
            .any(|npc| npc.def().opens == Some(market));
        assert!(is_open, "nobody opens {}", market.key());
    }
}

#[test]
fn the_spells_to_choose_never_change() {
    for key in CHOSEN {
        assert!(SpellId::from_key(key).is_some(), "{key} is gone");
    }
    for item in ItemId::ALL {
        for spell in item.def().all_spells() {
            assert!(
                CHOSEN.contains(&spell.key()),
                "add {} to the list of what is published",
                spell.key()
            );
        }
    }
}

#[test]
fn weapons_and_armor_leave_enough_to_choose() {
    let mut worn: Vec<(SpellId, ItemId)> = Vec::new();
    for item in ItemId::ALL {
        let def = item.def();
        if def.tier != Some(1) {
            continue;
        }
        match def.slot {
            // Runic weapons have two, four and one, the crook one more.
            Some(Slot::Weapon) if item.is_runic() => {
                let sizes: Vec<_> = def.spells.iter().map(|group| group.len()).collect();
                let w = if item == ItemId::RunicCrook { 5 } else { 4 };
                assert_eq!(sizes, [2, w, 1], "{}", item.key());
            }
            Some(Slot::Weapon) => {
                assert!(def.spells[0].len() >= 3, "Q of {}", item.key());
                assert!(def.spells[1].len() >= 5, "W of {}", item.key());
            }
            Some(Slot::Helmet | Slot::Armor | Slot::Shoes) => {
                // The ice helmet is only its block of ice.
                let least = if item == ItemId::IceHelmet { 1 } else { 3 };
                assert!(def.spells[0].len() >= least, "{}", item.key());
                for &spell in def.spells[0] {
                    let other = worn.iter().find(|(seen, _)| *seen == spell);
                    assert_eq!(other, None, "{} is also on {}", spell.key(), item.key());
                    worn.push((spell, item));
                }
            }
            _ => {}
        }
    }
}

#[test]
fn a_higher_tier_is_the_same_item_but_better() {
    for item in ItemId::ALL {
        // Animals have no tiers, and each tier of a material is on its own.
        if item.def().is_consumable() || matches!(item.def().slot, None | Some(Slot::Mount)) {
            continue;
        }
        let Some(first) = item.def().like else {
            assert_eq!(item.def().tier, Some(1), "{}", item.key());
            continue;
        };
        assert_eq!(first.def().like, None, "{}", item.key());
        let below = ItemId::ALL
            .into_iter()
            .find(|other| {
                other.first_tier() == first
                    && other.def().tier == item.def().tier.map(|tier| tier - 1)
            })
            .unwrap_or_else(|| panic!("{} has no tier below", item.key()));
        let (now, before) = (item.def(), below.def());
        assert_eq!(now.name, before.name, "{}", item.key());
        assert_eq!(now.slot, before.slot, "{}", item.key());
        assert_eq!(now.spells, before.spells, "{}", item.key());
        assert_eq!(now.gathers, before.gathers, "{}", item.key());
        assert_eq!(now.recipe, before.recipe, "{}", item.key());
        // How much faster a tool is depends only on its tier: see
        // `TOOL_FACTORS` in the rules.
        if now.slot == Some(Slot::Tool) {
            continue;
        }
        let (a, b) = (&now.stats, &before.stats);
        for (value, old) in [
            (a.health, b.health),
            (a.health_regen, b.health_regen),
            (a.mana, b.mana),
            (a.mana_regen, b.mana_regen),
            (a.damage, b.damage),
            (a.healing, b.healing),
            (a.physical_defence, b.physical_defence),
            (a.magic_defence, b.magic_defence),
            (a.speed, b.speed),
            (a.attack_speed, b.attack_speed),
            (a.threat, b.threat),
        ] {
            assert!(value >= old, "{}: {value} after {old}", item.key());
        }
        if let (Some(now), Some(before)) = (now.attack, before.attack) {
            assert!(now.damage > before.damage, "{}", item.key());
            assert_eq!(now.every, before.every, "{}", item.key());
            assert_eq!(now.range, before.range, "{}", item.key());
        }
        assert_ne!(now, before, "{} is worth nothing more", item.key());
    }
}

#[test]
fn every_tier_of_weapons_clothes_and_tools_has_a_recipe() {
    for item in ItemId::ALL {
        let is_crafted = !item.def().bound
            && !item.def().is_consumable()
            && !matches!(item.def().slot, None | Some(Slot::Mount));
        assert_eq!(item.is_craftable(), is_crafted, "{}", item.key());
        for (material, count) in item.recipe() {
            assert!(count > 0, "{}", item.key());
            // The scales have no tier.
            let tier = material.def().tier;
            assert!(
                tier.is_none() || tier == item.def().tier,
                "{} asks for {}",
                item.key(),
                material.key()
            );
        }
    }
    assert_eq!(
        ItemId::made_by(NpcId::Crafter).count(),
        PUBLISHED.len() + RUNIC.len()
    );
    let sabre: Vec<_> = ItemId::RunicSabre2.recipe().collect();
    assert_eq!(sabre, [(ItemId::Iron, 8), (ItemId::DarkWood, 2)]);
}

#[test]
fn the_stableman_sells_only_the_horse() {
    let sold: Vec<_> = ItemId::made_by(NpcId::Stableman).collect();
    assert_eq!(sold, [ItemId::Horse]);
    assert_eq!(NpcId::Stableman.def().price(ItemId::Horse), Some(200));
    assert_eq!(NpcId::Stableman.def().price(ItemId::FrostWolf), None);
    assert_eq!(NpcId::Crafter.def().price(ItemId::Horse), None);
}

#[test]
fn every_source_has_a_material_for_each_tier() {
    for source in Source::ALL {
        for tier in 1..=TIERS {
            let material = ItemId::material(source, tier)
                .unwrap_or_else(|| panic!("{source:?} has nothing of tier {tier}"));
            assert_eq!(material.def().source, Some(source));
            assert_eq!(material.def().tier, Some(tier));
        }
        assert_eq!(ItemId::material(source, TIERS + 1), None);
    }
}

#[test]
fn whoever_starts_with_bare_hands_can_make_everything() {
    let can_gather = |material: ItemId, tools: &[ItemId]| {
        let material = material.def();
        material.needs_tool.is_none_or(|needed| {
            tools.iter().any(|tool| {
                tool.def().gathers == material.source && tool.def().tier >= Some(needed)
            })
        })
    };
    for item in ItemId::ALL {
        let def = item.def();
        // The first tier with bare hands, the others with the tool below.
        let expected = def.source.and(def.tier).filter(|tier| *tier > 1);
        assert_eq!(
            def.needs_tool,
            expected.map(|tier| tier - 1),
            "{}",
            item.key()
        );
    }

    let mut tools = Vec::new();
    loop {
        let new: Vec<_> = ItemId::ALL
            .into_iter()
            .filter(|item| item.def().gathers.is_some() && !tools.contains(item))
            .filter(|item| item.recipe().all(|(need, _)| can_gather(need, &tools)))
            .collect();
        if new.is_empty() {
            break;
        }
        tools.extend(new);
    }
    for item in ItemId::ALL {
        for (material, _) in item.recipe() {
            assert!(can_gather(material, &tools), "{}", item.key());
        }
    }
}

#[test]
fn a_spell_is_in_one_group_only() {
    for item in ItemId::ALL {
        let mut spells: Vec<_> = item.def().all_spells().map(SpellId::key).collect();
        spells.sort_unstable();
        let count = spells.len();
        spells.dedup();
        assert_eq!(spells.len(), count, "{}", item.key());
    }
}

#[test]
fn slots_never_change() {
    assert_eq!(
        Slot::ALL.map(Slot::key),
        [
            "weapon", "helmet", "armor", "shoes", "mount", "tool", "potion", "food"
        ]
    );
}

#[test]
fn keys_lead_back_to_their_entry() {
    for id in SpellId::ALL {
        assert_eq!(SpellId::from_key(id.key()), Some(id));
    }
    for id in StatusId::ALL {
        assert_eq!(StatusId::from_key(id.key()), Some(id));
    }
    for id in ItemId::ALL {
        assert_eq!(ItemId::from_key(id.key()), Some(id));
    }
    for id in ActorKind::ALL {
        assert_eq!(ActorKind::from_key(id.key()), Some(id));
    }
    assert_eq!(ItemId::from_key("nothing"), None);
}
