//! Plays a few prepared scenes and saves a picture of each one, to check the
//! look of the game after changing art, spells or interface. No window is
//! opened, and time advances in equal steps: the pictures are always the same.
//!
//! `cargo run --features dev --example snapshot -- <folder> [--full-hd] [scene...]`

use std::{path::PathBuf, time::Duration};

#[path = "snapshot/dungeon.rs"]
mod dungeon_scenes;
#[path = "snapshot/guild.rs"]
mod guild_scenes;
#[path = "snapshot/vault.rs"]
mod vault_scenes;

use bevy::{
    app::ScheduleRunnerPlugin,
    audio::AudioPlugin,
    camera::RenderTarget,
    input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
    },
    prelude::*,
    render::{
        render_resource::TextureFormat,
        view::screenshot::{Screenshot, save_to_disk},
    },
    time::TimeUpdateStrategy,
    window::{ExitCondition, PrimaryWindow, WindowResolution},
    winit::WinitPlugin,
};
use drago_client::{
    ClientPlugin, RulesPlugin,
    actors::{
        ActorKind, Facing, Mover, Player, Position,
        dragon::{Dragon, DragonPhase, DragonState, ENRAGED_SPELLS},
        player::{NewPlayer, PlayerCommand},
    },
    battle::{Battle, Lobby, Phase, Queued, Score, Seat, Standing, Standings, Team, towers::Tower},
    combat::{
        cast::{Aim, CastRequest, Casting, Channeling, Cooldowns},
        damage::{Health, Shielded},
        definition::Dose,
        fight::InCombat,
        mana::Mana,
        spells::{SpellId, StatusId},
        status::{Giver, Statuses},
    },
    config::{CITY_RADIUS, MAP_SEED, SACK_TIME, WORLD_SIZE},
    fame::Fame,
    gold::Gold,
    input::{Aiming, Pointer},
    items::{
        catalog::{ItemId, NpcId, Rune, Slot, Source},
        chest::Chest,
        inventory::{Inventory, Item, Place},
        pile,
        sack::Fallen,
    },
    mounts::{Parked, Riding},
    net::{Controller, Online},
    render::{Closeness, DrawSet, scene::Curtain},
    selection::Selection,
    settings::{Settings, Theme},
    social::{ChatLine, Companion, Companions, Invitation, Party, Roster, Voice},
    state::AppState,
    ui::{
        crafting::CraftingWindow,
        inspect::InspectWindow,
        inventory::InventoryWindow,
        settings::{SettingsWindow, Tab},
        stats::StatsWindow,
        world_map::WorldMap,
    },
    world::{
        generate::generate,
        grid::{Map, Prop, Tile, tile_center, tile_of},
        heights::{FLOOR, HIGHEST},
        island::ISLAND,
        sources::Vein,
    },
};

/// The default window on a screen with double density.
const SIZE: UVec2 = UVec2::new(2560, 1440);

struct Scene {
    name: &'static str,
    prepare: fn(&mut World),
    /// Seconds between preparation and picture.
    wait: f32,
}

const SCENES: &[Scene] = &[
    Scene {
        name: "menu",
        prepare: |_| {},
        // Images and shaders must also be ready.
        wait: 4.0,
    },
    Scene {
        name: "settings",
        prepare: |world| world.resource_mut::<SettingsWindow>().is_open = true,
        wait: 0.5,
    },
    Scene {
        name: "appearance",
        prepare: |world| world.resource_mut::<SettingsWindow>().tab = Tab::Appearance,
        wait: 0.5,
    },
    Scene {
        name: "start",
        prepare: |world| {
            world.resource_mut::<SettingsWindow>().tab = Tab::Game;
            world.resource_mut::<SettingsWindow>().is_open = false;
            world
                .resource_mut::<NextState<AppState>>()
                .set(AppState::Playing);
        },
        wait: 1.5,
    },
    Scene {
        name: "call",
        prepare: |world| {
            world.write_message(PlayerCommand::Mount);
        },
        wait: 1.6,
    },
    Scene {
        name: "saddle",
        prepare: |_| {},
        wait: 1.7,
    },
    Scene {
        name: "gallop",
        prepare: |world| {
            let there = player_position(world) + Vec2::new(9.0, -3.0);
            world.write_message(PlayerCommand::MoveTo(there));
        },
        wait: 0.8,
    },
    Scene {
        name: "off",
        prepare: |world| {
            world.write_message(PlayerCommand::Mount);
        },
        wait: 0.4,
    },
    Scene {
        name: "circle",
        prepare: |world| {
            let there = player_position(world) + Vec2::new(-1.0, 4.0);
            world.write_message(PlayerCommand::MoveTo(there));
        },
        wait: 1.0,
    },
    Scene {
        name: "preview",
        prepare: |world| {
            equip(world, ItemId::RunicSabre);
            let here = player_position(world);
            world.resource_mut::<Aiming>().0 = Some(SpellId::RunicSlice);
            world.insert_resource(Mouse(Some(here + Vec2::new(6.0, -1.0))));
        },
        wait: 0.4,
    },
    Scene {
        name: "meadow",
        prepare: |world| {
            world.resource_mut::<Aiming>().0 = None;
            go_to_camp(world, ActorKind::Goblin, 2.4);
            equip(world, ItemId::WoodenSword);
        },
        wait: 1.6,
    },
    Scene {
        name: "slash",
        prepare: |world| {
            select_nearest(world);
            cast(world, SpellId::Slash, Vec2::new(-1.0, 0.3));
        },
        wait: 0.3,
    },
    Scene {
        name: "frost",
        prepare: |world| cast(world, SpellId::FrostField, Vec2::ZERO),
        wait: 0.25,
    },
    Scene {
        name: "whirlwind",
        prepare: |world| cast(world, SpellId::Whirlwind, Vec2::new(-1.0, 0.3)),
        wait: 0.95,
    },
    Scene {
        name: "fire_tongue",
        prepare: |world| {
            go_to_camp(world, ActorKind::Goblin, 5.0);
            cast(world, SpellId::FireTongue, Vec2::new(4.0, 0.0));
        },
        wait: 0.8,
    },
    Scene {
        name: "statuses",
        prepare: |world| {
            select_nearest(world);
            let me = player(world);
            let other = world.resource::<Selection>().0;
            for who in [Some(me), other].into_iter().flatten() {
                give_all(world, who);
            }
        },
        wait: 0.4,
    },
    Scene {
        name: "forest",
        prepare: |world| {
            equip(world, ItemId::RunicLongbow);
            go_to_camp(world, ActorKind::Archer, 5.0);
            cast(world, SpellId::RunicSkyRain, Vec2::new(4.0, 2.0));
        },
        wait: 0.95,
    },
    // As far, and then as close, as the wheel can go.
    Scene {
        name: "far",
        prepare: |world| world.resource_mut::<Closeness>().add(-100.0),
        wait: 0.6,
    },
    Scene {
        name: "near",
        prepare: |world| world.resource_mut::<Closeness>().add(100.0),
        wait: 0.8,
    },
    Scene {
        name: "rocks",
        prepare: |world| {
            *world.resource_mut::<Closeness>() = default();
            equip(world, ItemId::RunicCrook);
            go_to_camp(world, ActorKind::Shaman, 3.0);
            cast(world, SpellId::HolyCircle, Vec2::new(1.5, 1.0));
        },
        wait: 1.7,
    },
    Scene {
        name: "stairs",
        prepare: |world| {
            go_to_tile(world, |map, at| {
                map.tile(at).unwrap().stairs().is_some() && map.is_joined(at, at + IVec2::Y)
            });
        },
        wait: 1.6,
    },
    Scene {
        name: "behind_hill",
        prepare: |world| go_to_tile(world, |map, at| map.is_covered(tile_center(at))),
        wait: 1.6,
    },
    Scene {
        name: "behind_tree",
        prepare: |world| {
            go_to_tile(world, |map, at| {
                let front = map.tile(at + IVec2::ONE).and_then(Tile::prop);
                matches!(front, Some(Prop::Oak | Prop::Pine))
            });
        },
        wait: 1.6,
    },
    Scene {
        name: "mountain",
        prepare: |world| go_to_tile(world, |map, at| map.tile(at).unwrap().height() == HIGHEST),
        wait: 1.6,
    },
    Scene {
        name: "highground",
        prepare: |world| {
            // On the edge, aiming at who is below.
            equip(world, ItemId::RunicLongbow);
            go_to_tile(world, |map, at| {
                map.tile(at).unwrap().height() == FLOOR && !map.is_joined(at, at + IVec2::X)
            });
            let here = player_position(world);
            world.resource_mut::<Aiming>().0 = Some(SpellId::RunicSkyRain);
            world.insert_resource(Mouse(Some(here + Vec2::new(1.6, 1.2))));
        },
        wait: 1.6,
    },
    // Trees, rocks and ore together, for each tier.
    Scene {
        name: "tier_3",
        prepare: |world| {
            world.resource_mut::<Aiming>().0 = None;
            world.insert_resource(Mouse(None));
            go_to_tile(world, |map, at| has_all_veins(map, at, 3));
        },
        wait: 1.6,
    },
    Scene {
        name: "tier_2",
        prepare: |world| go_to_tile(world, |map, at| has_all_veins(map, at, 2)),
        wait: 1.6,
    },
    Scene {
        name: "tier_1",
        prepare: |world| go_to_tile(world, |map, at| has_all_veins(map, at, 1)),
        wait: 1.6,
    },
    Scene {
        name: "city",
        prepare: |world| {
            let start = world.resource::<Map>().start;
            place_player(world, start - 3.0);
        },
        wait: 1.6,
    },
    Scene {
        name: "world_map",
        prepare: |world| world.resource_mut::<WorldMap>().is_open = true,
        wait: 0.4,
    },
    Scene {
        name: "world_map_near",
        prepare: |world| {
            let mut map = world.resource_mut::<WorldMap>();
            map.view.zoom = 8.0;
            // The city.
            map.view.middle = Vec2::splat(0.27);
        },
        wait: 0.4,
    },
    Scene {
        name: "leaving",
        prepare: |world| {
            world.resource_mut::<WorldMap>().is_open = false;
            let mut window = world.resource_mut::<SettingsWindow>();
            window.is_open = true;
            window.is_leaving = true;
        },
        wait: 0.4,
    },
    Scene {
        name: "border",
        prepare: |world| {
            world.resource_mut::<SettingsWindow>().is_open = false;
            let start = world.resource::<Map>().start;
            place_player(world, start + Vec2::new(18.0, 0.0));
        },
        wait: 1.6,
    },
    Scene {
        name: "gathering",
        prepare: |world| {
            equip(world, ItemId::Axe);
            gather(world, Source::Wood);
        },
        // A piece is already in the bag, and the next one is on its way.
        wait: 1.6,
    },
    Scene {
        name: "exhausted",
        // The best tool, to take soon what is left.
        prepare: |world| equip(world, ItemId::Axe3),
        wait: 3.0,
    },
    Scene {
        name: "mining",
        prepare: |world| {
            equip(world, ItemId::Pickaxe);
            gather(world, Source::Ore);
        },
        wait: 0.9,
    },
    Scene {
        name: "free_crafter",
        prepare: |world| {
            world.resource_mut::<CraftingWindow>().chosen = ItemId::RunicSabre2;
            talk(world, NpcId::FreeCrafter);
        },
        wait: 1.6,
    },
    Scene {
        name: "crafter",
        prepare: |world| {
            // Only the second material is missing.
            let chosen = ItemId::RunicSabre;
            let player = player(world);
            let mut inventory = world.get_mut::<Inventory>(player).unwrap();
            for (material, count) in chosen.recipe().take(1) {
                inventory.add(Item::stack(material, count as u8));
            }
            world.resource_mut::<CraftingWindow>().chosen = chosen;
            talk(world, NpcId::Crafter);
        },
        wait: 1.6,
    },
    Scene {
        name: "vault_chest",
        prepare: |world| {
            world.write_message(PlayerCommand::CloseCrafter);
            let city = world.resource::<Map>().city.expect("there is a city");
            let place = city.vaults().next().expect("there is a vault");
            place_player(world, place + Vec2::new(-1.4, 0.4));
        },
        wait: 1.0,
    },
    Scene {
        name: "vault",
        prepare: |world| {
            let player = player(world);
            let mut inventory = world.get_mut::<Inventory>(player).unwrap();
            for (slot, item) in [
                Item::stack(ItemId::LightWood, 99),
                Item::stack(ItemId::DragonScale, 5),
                Item::new(ItemId::RunicRecurve2),
                Item::new(ItemId::PlateHelmet),
            ]
            .into_iter()
            .enumerate()
            {
                inventory.put(Place::Vault(slot * 2), item);
            }
            world.write_message(PlayerCommand::OpenVault);
        },
        wait: 0.8,
    },
    Scene {
        name: "inventory",
        prepare: |world| {
            world.write_message(PlayerCommand::CloseVault);
            let player = player(world);
            let mut inventory = world.get_mut::<Inventory>(player).unwrap();
            for id in ItemId::PLATE {
                inventory.add(Item::new(id));
            }
            let mut window = world.resource_mut::<InventoryWindow>();
            window.is_open = true;
            window.selected = Some(Place::Equipped(Slot::Helmet));
        },
        wait: 0.5,
    },
    Scene {
        name: "inventory_iron",
        prepare: |world| world.resource_mut::<Settings>().theme = Theme::Iron,
        wait: 0.5,
    },
    Scene {
        name: "weapon_card",
        prepare: |world| {
            world.resource_mut::<Settings>().theme = Theme::Leather;
            equip(world, ItemId::RunicRecurve3);
            world.resource_mut::<InventoryWindow>().selected = Some(Place::Equipped(Slot::Weapon));
        },
        wait: 0.5,
    },
    Scene {
        name: "stats",
        prepare: |world| world.resource_mut::<StatsWindow>().is_open = true,
        wait: 0.5,
    },
    Scene {
        name: "elixir",
        prepare: |world| {
            world.resource_mut::<StatsWindow>().is_open = false;
            let player = player(world);
            let mut inventory = world.get_mut::<Inventory>(player).unwrap();
            inventory.add(Item::stack(ItemId::FameElixir, 3));
            let place = inventory
                .items()
                .find(|(_, item)| item.id == ItemId::FameElixir)
                .map(|(place, _)| place);
            world.resource_mut::<InventoryWindow>().selected = place;
        },
        wait: 0.5,
    },
    Scene {
        name: "profile",
        prepare: |world| {
            let mut inventory = world.resource_mut::<InventoryWindow>();
            inventory.is_open = false;
            inventory.selected = None;
            world.resource_mut::<StatsWindow>().is_open = true;
        },
        wait: 0.5,
    },
    Scene {
        name: "gains",
        prepare: |world| {
            world.resource_mut::<StatsWindow>().is_open = false;
            let player = player(world);
            world.get_mut::<Fame>(player).unwrap().add(300_000);
            world.get_mut::<Gold>(player).unwrap().add(12_500);
        },
        wait: 0.6,
    },
    Scene {
        name: "sack",
        prepare: |world| {
            world.resource_mut::<StatsWindow>().is_open = false;
            let mut inventory = world.resource_mut::<InventoryWindow>();
            inventory.is_open = false;
            inventory.selected = None;
            let position = player_position(world) + Vec2::new(1.0, 0.3);
            let mut items = vec![Item::stack(ItemId::LightWood, 40)];
            items.extend(ItemId::PLATE.map(Item::new));
            let fallen = Fallen {
                name: "Luca".to_owned(),
                position,
                gold: 0,
                items,
            };
            let sack = world.spawn(fallen.into_sack(SACK_TIME)).id();
            // A pile of each size, out of reach.
            for (amount, along) in [(8, 0.0), (60, 1.2), (400, 2.4)] {
                let at = position + Vec2::new(2.0 + along, -along);
                world.spawn(pile::bundle(amount, at, SACK_TIME));
            }
            world.write_message(PlayerCommand::OpenSack(sack));
        },
        wait: 1.0,
    },
    Scene {
        name: "dragon",
        prepare: |world| {
            world.write_message(PlayerCommand::CloseSack);
            equip(world, ItemId::RunicFlamberge3);
            let center = world.resource::<Map>().arena.center;
            place_player(world, center + Vec2::new(4.0, 2.5));
            set_health::<Player>(world, 4000.0);
        },
        wait: 1.2,
    },
    Scene {
        name: "breath",
        prepare: |world| {
            select_nearest(world);
            dragon_casts(world, SpellId::FireBreath);
        },
        wait: 1.55,
    },
    Scene {
        name: "meteors",
        prepare: |world| {
            set_health::<Player>(world, 4000.0);
            dragon_casts(world, SpellId::MeteorRain);
        },
        wait: 1.75,
    },
    Scene {
        name: "player_breath",
        prepare: |world| {
            set_health::<Player>(world, 4000.0);
            cast(world, SpellId::FireBreath, Vec2::new(-4.0, -2.5));
        },
        wait: 1.75,
    },
    Scene {
        name: "dying",
        prepare: |world| set_health::<Dragon>(world, 0.0),
        wait: 0.7,
    },
    Scene {
        name: "chest",
        prepare: |world| {
            let chest = world.resource::<Map>().arena.chest;
            place_player(world, chest + Vec2::new(-1.4, 0.3));
        },
        wait: 1.3,
    },
    Scene {
        name: "chest_window",
        prepare: |world| {
            world.write_message(PlayerCommand::OpenChest);
            world.resource_mut::<InventoryWindow>().selected = Some(Place::Chest(0));
        },
        wait: 0.6,
    },
    Scene {
        name: "warning",
        prepare: |world| {
            world.write_message(PlayerCommand::CloseChest);
            world.resource_mut::<DragonState>().since_death = 55.0;
            let center = world.resource::<Map>().arena.center;
            place_player(world, center + Vec2::new(5.0, 1.0));
        },
        wait: 2.5,
    },
    Scene {
        name: "fallen",
        prepare: |world| set_health::<Player>(world, 0.0),
        wait: 1.0,
    },
    // From here on the game believes it is on a server: the rules stay still,
    // and the scene shows exactly what is written here.
    Scene {
        name: "menu_again",
        prepare: |world| {
            world
                .resource_mut::<NextState<AppState>>()
                .set(AppState::Menu);
        },
        wait: 0.3,
    },
    Scene {
        name: "base",
        prepare: start_battle,
        wait: 1.5,
    },
    Scene {
        name: "bastion",
        prepare: |world| place_player(world, ISLAND.center + Vec2::new(9.0, 8.0)),
        wait: 1.2,
    },
    Scene {
        name: "ruins",
        prepare: |world| place_player(world, ISLAND.center + Vec2::new(12.5, 13.5)),
        wait: 1.2,
    },
    Scene {
        name: "shore",
        prepare: |world| {
            let map = world.resource::<Map>();
            // Towards who looks, as far as the land goes.
            let mut way = (0..80).map(|step| ISLAND.center + step as f32);
            let is_land = |at: &Vec2| map.is_walkable(tile_of(*at));
            let end = way.rfind(is_land).unwrap_or(ISLAND.center);
            place_player(world, end - 1.0);
        },
        wait: 1.2,
    },
    Scene {
        name: "tower",
        prepare: |world| {
            let tower = ISLAND.center;
            for (index, (player, team)) in fighters(world).into_iter().enumerate() {
                let side = if team == Team::Blue { 1.0 } else { -1.0 };
                let spot = tower + Vec2::new(side * 2.6, index as f32 * 0.7 - 3.0);
                world
                    .entity_mut(player)
                    .remove::<Shielded>()
                    .insert(Position(spot));
            }
            let mut battle = world.resource_mut::<Battle>();
            battle.points = [412, 367];
            battle.towers = [
                tower_held(1.0, Some(Team::Blue), false),
                tower_held(0.45, None, true),
                tower_held(-0.7, Some(Team::Red), false),
            ];
            let me = player(world);
            world.entity_mut(me).insert(InCombat::default());
            tell_companions(world);
            // Somebody of the other team.
            let rival = fighters(world)[3].0;
            world.resource_mut::<Selection>().0 = Some(rival);
        },
        wait: 1.0,
    },
    Scene {
        name: "chat",
        prepare: |world| {
            let lines = [
                (Voice::World("Marta".into()), "Qualcuno per una battaglia?"),
                (Voice::Party("Luca".into()), "Prendiamo la torre in basso"),
                (Voice::Game, "Ada entra nel gruppo"),
            ];
            for (voice, text) in lines {
                let text = text.to_owned();
                world.write_message(ChatLine { voice, text });
            }
            press_enter(world);
        },
        wait: 0.4,
    },
    Scene {
        name: "results",
        prepare: |world| {
            press_enter(world);
            world.resource_mut::<Battle>().phase = Phase::Over(Some(Team::Blue));
            world.resource_mut::<Battle>().clock = 9.0;
        },
        wait: 0.4,
    },
    Scene {
        name: "room",
        prepare: |world| {
            set_phase(world, Phase::Empty, 0.0);
            let seats = PEOPLE.into_iter().enumerate().map(|(index, name)| Seat {
                name: name.to_owned(),
                team: Team::ALL[index % 2],
                is_ready: index % 3 != 0,
            });
            world.resource_mut::<Lobby>().0 = seats.collect();
            let me = player(world);
            world.entity_mut(me).insert(Queued {
                ticket: 1,
                team: Team::Blue,
                is_ready: false,
            });
        },
        wait: 0.4,
    },
    Scene {
        name: "people",
        prepare: |world| {
            set_phase(world, Phase::Starting, 8.0);
            world.resource_mut::<Battle>().queued = 3;
            let start = world.resource::<Map>().start;
            for (index, (player, _)) in fighters(world).into_iter().enumerate() {
                let spot = start + Vec2::from_angle(index as f32 * 0.7) * 3.0;
                let mut player = world.entity_mut(player);
                player
                    .remove::<(Team, InCombat, Queued)>()
                    .insert(Position(spot));
                if index < 3 {
                    player.insert(Party(1));
                }
            }
            tell_companions(world);
            world.resource_mut::<Roster>().0 = PEOPLE.map(str::to_owned).to_vec();
            world.write_message(Invitation {
                from: "Marta".to_owned(),
            });
            world
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::Tab);
        },
        wait: 0.8,
    },
    Scene {
        name: "horse",
        prepare: |world| show_animal(world, ItemId::Horse),
        wait: 0.8,
    },
    Scene {
        name: "wolf",
        prepare: |world| show_animal(world, ItemId::FrostWolf),
        wait: 0.8,
    },
    Scene {
        name: "cub",
        prepare: |world| show_animal(world, ItemId::VharokCub),
        wait: 0.8,
    },
    Scene {
        name: "cub_claw",
        prepare: |world| cast(world, SpellId::CubClaw, Vec2::X),
        wait: 0.3,
    },
    Scene {
        name: "wing_beat",
        prepare: |world| cast(world, SpellId::WingBeat, Vec2::Y),
        wait: 0.5,
    },
    Scene {
        name: "flame",
        prepare: |world| cast(world, SpellId::Flame, Vec2::new(3.0, 1.0)),
        wait: 1.6,
    },
    Scene {
        name: "runic_shop",
        prepare: |world| {
            world.resource_mut::<CraftingWindow>().chosen = ItemId::RunicFlamberge;
            talk(world, NpcId::FreeCrafter);
        },
        wait: 1.6,
    },
    Scene {
        name: "runic_shop_rune",
        prepare: |world| world.resource_mut::<CraftingWindow>().chosen = ItemId::StoneRune,
        wait: 0.6,
    },
    Scene {
        name: "runic_card",
        prepare: |world| {
            world.write_message(PlayerCommand::CloseCrafter);
            hold_runic(
                world,
                ItemId::RunicRod3,
                SpellId::RunicHalo,
                Some(Rune::Holy),
            );
            let player = player(world);
            let mut inventory = world.get_mut::<Inventory>(player).unwrap();
            for (weapon, rune, rune_broken) in [
                (ItemId::RunicSabre, Some(Rune::Fire), false),
                (ItemId::RunicFlamberge2, Some(Rune::Stone), false),
                (ItemId::RunicRecurve, Some(Rune::Fire), true),
                (ItemId::RunicLongbow, None, false),
                (ItemId::RunicCrook, Some(Rune::Stone), true),
                (ItemId::FireRune, None, false),
                (ItemId::StoneRune, None, false),
                (ItemId::HolyRune, None, false),
            ] {
                let mut item = Item::new(weapon);
                (item.rune, item.rune_broken) = (rune, rune_broken);
                inventory.add(item);
            }
            let mut window = world.resource_mut::<InventoryWindow>();
            window.is_open = true;
            window.selected = Some(Place::Equipped(Slot::Weapon));
        },
        wait: 0.8,
    },
    Scene {
        name: "runic_card_empty",
        prepare: |world| select_runic(world, ItemId::RunicLongbow),
        wait: 0.5,
    },
    Scene {
        name: "runic_card_broken",
        prepare: |world| select_runic(world, ItemId::RunicRecurve),
        wait: 0.5,
    },
    Scene {
        name: "runic_inspect",
        prepare: |world| {
            world.resource_mut::<InventoryWindow>().is_open = false;
            let player = player(world);
            world.resource_mut::<InspectWindow>().0 = Some(player);
        },
        wait: 0.6,
    },
    Scene {
        name: "runic_inspect_spells",
        prepare: |world| world.resource_mut::<Settings>().inspects_spells = true,
        wait: 0.4,
    },
    Scene {
        name: "runic_halo_holy",
        prepare: |world| {
            world.resource_mut::<InspectWindow>().0 = None;
            go_to_camp(world, ActorKind::Shaman, 3.0);
            cast(world, SpellId::RunicHalo, Vec2::X);
        },
        wait: 1.2,
    },
    Scene {
        name: "runic_halo_fire",
        prepare: |world| {
            hold_runic(
                world,
                ItemId::RunicCrook,
                SpellId::RunicHalo,
                Some(Rune::Fire),
            );
            cast(world, SpellId::RunicHalo, Vec2::new(1.0, 0.0));
        },
        wait: 1.3,
    },
    // Away from the others, who would interrupt the spells.
    Scene {
        name: "runic_quiet",
        prepare: |world| {
            go_to_camp(world, ActorKind::Shaman, 16.0);
            cast(world, SpellId::RunicHalo, Vec2::X);
        },
        wait: 6.0,
    },
    Scene {
        name: "runic_circle_fire",
        prepare: |world| {
            hold_runic(
                world,
                ItemId::RunicCrook,
                SpellId::RunicCircle,
                Some(Rune::Fire),
            );
            cast(world, SpellId::RunicCircle, Vec2::new(2.5, 1.0));
        },
        wait: 2.2,
    },
    Scene {
        name: "runic_circle_stone",
        prepare: |world| {
            hold_runic(
                world,
                ItemId::RunicCrook,
                SpellId::RunicCircle,
                Some(Rune::Stone),
            );
            cast(world, SpellId::RunicCircle, Vec2::new(2.5, 1.0));
        },
        wait: 1.2,
    },
    Scene {
        name: "runic_circle_holy",
        prepare: |world| {
            hold_runic(
                world,
                ItemId::RunicCrook,
                SpellId::RunicCircle,
                Some(Rune::Holy),
            );
            cast(world, SpellId::RunicCircle, Vec2::new(2.5, 1.0));
        },
        wait: 2.2,
    },
    Scene {
        name: "runic_barrier_fire",
        prepare: |world| {
            hold_runic(
                world,
                ItemId::RunicRod,
                SpellId::RunicBarrier,
                Some(Rune::Fire),
            );
            cast(world, SpellId::RunicBarrier, Vec2::new(2.0, 1.0));
        },
        wait: 1.5,
    },
    Scene {
        name: "runic_barrier_stone",
        prepare: |world| {
            hold_runic(
                world,
                ItemId::RunicRod,
                SpellId::RunicBarrier,
                Some(Rune::Stone),
            );
            cast(world, SpellId::RunicBarrier, Vec2::new(2.0, 1.0));
        },
        wait: 1.5,
    },
    Scene {
        name: "runic_barrier_holy",
        prepare: |world| {
            hold_runic(
                world,
                ItemId::RunicRod,
                SpellId::RunicBarrier,
                Some(Rune::Holy),
            );
            cast(world, SpellId::RunicBarrier, Vec2::new(2.0, 1.0));
        },
        wait: 1.5,
    },
    Scene {
        name: "runic_trap",
        prepare: |world| {
            hold_runic(
                world,
                ItemId::RunicLongbow,
                SpellId::RunicTrap,
                Some(Rune::Stone),
            );
            cast(world, SpellId::RunicTrap, Vec2::new(-3.0, 2.0));
        },
        wait: 1.5,
    },
    Scene {
        name: "runic_rain",
        prepare: |world| {
            hold_runic(
                world,
                ItemId::RunicLongbow,
                SpellId::RunicSkyRain,
                Some(Rune::Fire),
            );
            cast(world, SpellId::RunicSkyRain, Vec2::new(2.5, 1.0));
        },
        wait: 2.0,
    },
    Scene {
        name: "runic_dragon",
        prepare: |world| {
            hold_runic(
                world,
                ItemId::RunicRecurve,
                SpellId::RunicDragonArrow,
                Some(Rune::Fire),
            );
            cast(world, SpellId::RunicDragonArrow, Vec2::new(4.0, -2.0));
        },
        wait: 0.78,
    },
    Scene {
        name: "runic_cataclysm_cast",
        prepare: |world| {
            hold_runic(
                world,
                ItemId::RunicRod,
                SpellId::RunicCataclysm,
                Some(Rune::Stone),
            );
            cast(world, SpellId::RunicCataclysm, Vec2::new(2.0, 0.0));
        },
        wait: 0.4,
    },
    Scene {
        name: "runic_cataclysm_fire",
        prepare: |world| {
            hold_runic(
                world,
                ItemId::RunicRod,
                SpellId::RunicCataclysm,
                Some(Rune::Fire),
            );
            cast(world, SpellId::RunicCataclysm, Vec2::new(2.0, 0.0));
        },
        wait: 1.7,
    },
    Scene {
        name: "runic_cataclysm_stone",
        prepare: |world| {
            hold_runic(
                world,
                ItemId::RunicRod,
                SpellId::RunicCataclysm,
                Some(Rune::Stone),
            );
            cast(world, SpellId::RunicCataclysm, Vec2::new(2.0, 0.0));
        },
        wait: 1.7,
    },
    Scene {
        name: "runic_grip",
        prepare: |world| {
            hold_runic(
                world,
                ItemId::RunicCrook,
                SpellId::RunicGrip,
                Some(Rune::Fire),
            );
            cast(world, SpellId::RunicGrip, Vec2::new(2.5, 0.0));
        },
        wait: 1.25,
    },
    Scene {
        name: "runic_tidal",
        prepare: |world| {
            hold_runic(
                world,
                ItemId::RunicFlamberge,
                SpellId::RunicTidalPull,
                Some(Rune::Stone),
            );
            cast(world, SpellId::RunicTidalPull, Vec2::new(2.0, 1.0));
        },
        wait: 0.75,
    },
    Scene {
        name: "runic_wave",
        prepare: |world| {
            hold_runic(
                world,
                ItemId::RunicSabre,
                SpellId::RunicWave,
                Some(Rune::Fire),
            );
            cast(world, SpellId::RunicWave, Vec2::new(2.0, -1.0));
        },
        wait: 0.42,
    },
    Scene {
        name: "runic_slice",
        prepare: |world| {
            hold_runic(
                world,
                ItemId::RunicSabre,
                SpellId::RunicSlice,
                Some(Rune::Holy),
            );
            cast(world, SpellId::RunicSlice, Vec2::new(2.0, 1.0));
        },
        wait: 0.35,
    },
    Scene {
        name: "runic_dance",
        prepare: |world| {
            hold_runic(
                world,
                ItemId::RunicSabre,
                SpellId::RunicDance,
                Some(Rune::Fire),
            );
            cast(world, SpellId::RunicDance, Vec2::new(1.0, 2.0));
        },
        wait: 0.3,
    },
    Scene {
        name: "guild-none",
        prepare: guild_scenes::none,
        wait: 1.0,
    },
    Scene {
        name: "guild-members",
        prepare: guild_scenes::members_page,
        wait: 1.0,
    },
    Scene {
        name: "guild-roles",
        prepare: guild_scenes::roles_page,
        wait: 0.5,
    },
    Scene {
        name: "guild-tabs",
        prepare: guild_scenes::tabs_page,
        wait: 0.5,
    },
    Scene {
        name: "guild-log",
        prepare: guild_scenes::log_page,
        wait: 0.5,
    },
    Scene {
        name: "vault-tabs",
        prepare: vault_scenes::tabs,
        wait: 1.5,
    },
    Scene {
        name: "vault-new-tab",
        prepare: vault_scenes::new_tab,
        wait: 0.5,
    },
    Scene {
        name: "overweight",
        prepare: vault_scenes::overweight,
        wait: 0.8,
    },
    Scene {
        name: "dungeon-dragon",
        prepare: dungeon_scenes::dragon,
        wait: 1.0,
    },
    Scene {
        name: "dungeon-dragon-inside",
        prepare: dungeon_scenes::dragon_inside,
        wait: 1.0,
    },
    Scene {
        name: "dungeon-dragon-lair",
        prepare: dungeon_scenes::dragon_lair,
        wait: 1.0,
    },
    Scene {
        name: "dungeon-ball",
        prepare: dungeon_scenes::ball,
        wait: 1.0,
    },
    Scene {
        name: "dungeon-ball-inside",
        prepare: dungeon_scenes::ball_inside,
        wait: 1.0,
    },
    Scene {
        name: "dungeon-ball-lair",
        prepare: dungeon_scenes::ball_lair,
        wait: 1.0,
    },
    Scene {
        name: "dungeon-light",
        prepare: dungeon_scenes::light,
        wait: 1.0,
    },
    Scene {
        name: "dungeon-light-inside",
        prepare: dungeon_scenes::light_inside,
        wait: 1.0,
    },
    Scene {
        name: "dungeon-light-lair",
        prepare: dungeon_scenes::light_lair,
        wait: 1.0,
    },
];

/// Seen from the eight sides, with a rider and, farther away, alone.
fn show_animal(world: &mut World, animal: ItemId) {
    world
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(KeyCode::Tab);
    let start = world.resource::<Map>().start;
    let max = animal.def().mount.as_ref().expect("it is a mount").health;
    let mut people: Vec<_> = world
        .query::<(Entity, &Player)>()
        .iter(world)
        .map(|(entity, player)| (player.id, entity))
        .collect();
    people.sort_unstable();
    for (index, (_, person)) in people.into_iter().enumerate() {
        // The person in front of the screen stays in the middle.
        let way = Vec2::from_angle(index as f32 * std::f32::consts::FRAC_PI_4);
        let ring = if index == 0 { 0.0 } else { 4.0 };
        let current = max * (1.0 - index as f32 * 0.1);
        world.entity_mut(person).insert((
            Position(start + way * ring),
            Facing(way),
            Riding {
                animal,
                health: Health { current, max },
            },
        ));
        if index == 1 {
            world.resource_mut::<Selection>().0 = Some(person);
        }
    }
    let old: Vec<_> = world
        .query_filtered::<Entity, With<Parked>>()
        .iter(world)
        .collect();
    for entity in old {
        world.despawn(entity);
    }
    for index in 0..8 {
        let way = Vec2::from_angle(index as f32 * std::f32::consts::FRAC_PI_4);
        world.spawn((
            Parked(animal),
            Position(start + way.rotate(Vec2::from_angle(0.39)) * 6.5),
            Facing(way),
        ));
    }
}

const PEOPLE: [&str; 9] = [
    "Ada", "Bruno", "Carla", "Dino", "Elsa", "Franco", "Gina", "Ivo", "Luca",
];

/// A battle without points lost, in this phase.
fn set_phase(world: &mut World, phase: Phase, clock: f32) {
    let mut battle = world.resource_mut::<Battle>();
    *battle = Battle::default();
    battle.phase = phase;
    battle.clock = clock;
}

/// Two teams in their bases, as a server would describe them.
fn start_battle(world: &mut World) {
    world.insert_resource(Online);
    world
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Playing);
    set_phase(world, Phase::Fighting, 754.0);
    let mut lines = Vec::new();
    for (index, name) in PEOPLE.into_iter().enumerate() {
        let team = Team::ALL[index % 2];
        let spot = team.base() + Vec2::from_angle(index as f32 * 1.9) * 3.0;
        let player = NewPlayer {
            // Number zero is the person in front of the screen.
            player: Player {
                id: index as u64,
                name: name.to_owned(),
            },
            controller: Controller(None),
            position: spot,
            health: Some(1000.0 - index as f32 * 90.0),
            inventory: Inventory::default(),
            tabs: default(),
            gold: Gold::default(),
            fame: Fame::default(),
            lasting: Vec::new(),
        };
        world.spawn((player.into_bundle(), team, Shielded));
        lines.push(Standing {
            name: name.to_owned(),
            team,
            score: Score {
                kills: 9 - index as u16,
                deaths: index as u16 / 2,
                damage: 4210.0 - index as f32 * 333.0,
                healing: index as f32 * 150.0,
                towers: 2,
            },
        });
    }
    world.resource_mut::<Standings>().0 = lines;
    tell_companions(world);
}

fn fighters(world: &mut World) -> Vec<(Entity, Team)> {
    let mut fighters: Vec<_> = world
        .query::<(Entity, &Player, &Team)>()
        .iter(world)
        .map(|(entity, player, team)| (player.id, entity, *team))
        .collect();
    fighters.sort_unstable_by_key(|(id, ..)| *id);
    fighters
        .into_iter()
        .map(|(_, entity, team)| (entity, team))
        .collect()
}

fn tower_held(hold: f32, owner: Option<Team>, is_contested: bool) -> Tower {
    Tower {
        hold,
        owner,
        is_contested,
    }
}

/// Everybody on the side of the person in front of the screen.
fn tell_companions(world: &mut World) {
    let me = player(world);
    let side = |entity: EntityRef| {
        (
            entity.get::<Team>().copied(),
            entity.get::<Party>().copied(),
        )
    };
    let own = side(world.entity(me));
    let companions = world
        .query::<(EntityRef, &Player, &Position, &Health)>()
        .iter(world)
        .filter(|(entity, ..)| entity.id() != me && side(*entity) == own)
        .map(|(_, player, position, health)| Companion {
            name: player.name.clone(),
            health: health.fraction(),
            position: position.0,
        })
        .collect();
    world.resource_mut::<Companions>().0 = companions;
}

fn press_enter(world: &mut World) {
    let window = world
        .query_filtered::<Entity, With<PrimaryWindow>>()
        .single(world)
        .expect("there is a window");
    world.write_message(KeyboardInput {
        key_code: KeyCode::Enter,
        logical_key: Key::Enter,
        state: ButtonState::Pressed,
        text: None,
        repeat: false,
        window,
    });
}

/// Point on the ground used in place of the real mouse.
#[derive(Resource, Default)]
struct Mouse(Option<Vec2>);

#[derive(Resource)]
struct Script {
    folder: PathBuf,
    scenes: Vec<&'static Scene>,
    /// Pictures asked so far.
    pictures: Vec<PathBuf>,
    next: usize,
    clock: f32,
    is_taken: bool,
}

fn main() -> AppExit {
    let mut arguments = std::env::args().skip(1);
    let folder = PathBuf::from(
        arguments
            .next()
            .unwrap_or_else(|| "target/snapshots".into()),
    );
    std::fs::create_dir_all(&folder).expect("the folder can be created");
    let mut arguments = arguments.peekable();
    let size = if arguments.next_if(|arg| arg == "--full-hd").is_some() {
        UVec2::new(1920, 1080)
    } else {
        SIZE
    };
    let wanted: Vec<String> = arguments.collect();

    let wanted = Wanted(wanted);
    // Scenes are played in order, because each one starts from the previous.
    let last = SCENES.iter().rposition(|scene| wanted.has(scene));
    // Those of the runes, the guild, the vault and the dungeons need nothing from the
    // others but the start.
    let group = |name: &str| match name {
        // It carries what the scenes of the vault put in the bag.
        "overweight" => Some("vault-"),
        _ => ["runic_", "guild-", "vault-", "dungeon-"]
            .into_iter()
            .find(|group| name.starts_with(group)),
    };
    let only_apart = !wanted.0.is_empty() && wanted.0.iter().all(|name| group(name).is_some());
    let is_asked = |name: &str| {
        group(name).is_some_and(|it| wanted.0.iter().any(|other| group(other) == Some(it)))
    };
    let scenes = SCENES
        .iter()
        .take(last.map_or(0, |last| last + 1))
        .filter(|scene| !only_apart || scene.name == "start" || is_asked(scene.name))
        .collect();
    // Never shown: the game only reads its size.
    let window = Window {
        resolution: WindowResolution::new(size.x, size.y),
        ..default()
    };
    App::new()
        .add_plugins((
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(window),
                    exit_condition: ExitCondition::DontExit,
                    ..default()
                })
                .set(ImagePlugin::default_nearest())
                .disable::<AudioPlugin>()
                .disable::<WinitPlugin>(),
            ScheduleRunnerPlugin::run_loop(Duration::ZERO),
            RulesPlugin {
                map: generate(MAP_SEED),
                luck: 1,
            },
            ClientPlugin,
        ))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
            1.0 / 60.0,
        )))
        .init_resource::<Mouse>()
        .insert_resource(wanted)
        .insert_resource(Script {
            folder,
            scenes,
            pictures: Vec::new(),
            next: 0,
            clock: 0.0,
            is_taken: false,
        })
        .add_systems(
            Update,
            use_fake_mouse
                .after(DrawSet::Input)
                .before(DrawSet::Effects),
        )
        .init_resource::<Rest>()
        .add_systems(PostStartup, draw_on_canvas)
        .add_systems(Last, (wait_for_models, play).chain())
        .run()
}

/// Image the camera draws on.
#[derive(Resource)]
struct Canvas(Handle<Image>);

fn draw_on_canvas(
    mut commands: Commands,
    camera: Single<Entity, With<Camera2d>>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut images: ResMut<Assets<Image>>,
) {
    let size = window.physical_size();
    let image = Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
    let image = images.add(image);
    commands
        .entity(*camera)
        .insert((RenderTarget::Image(image.clone().into()), IsDefaultUiCamera));
    commands.insert_resource(Canvas(image));
}

/// Names of the pictures to save. Empty for all of them.
#[derive(Resource)]
struct Wanted(Vec<String>);

impl Wanted {
    fn has(&self, scene: &Scene) -> bool {
        self.0.is_empty() || self.0.iter().any(|name| name == scene.name)
    }
}

/// The first scenes are always drawn, while images and shaders get ready.
const WARM_UP: usize = 3;

fn use_fake_mouse(mouse: Res<Mouse>, mut pointer: ResMut<Pointer>) {
    pointer.ground = mouse.0;
}

/// Nobody moves until the models around the player are there: loading them takes
/// longer than any scene lasts.
fn wait_for_models(
    curtain: Curtain,
    state: Res<State<AppState>>,
    camera: Single<&Camera, With<Camera2d>>,
    mut time: ResMut<Time<Virtual>>,
    mut rest: ResMut<Rest>,
) {
    // Nobody looks at the scenes that are not drawn.
    if !camera.is_active {
        rest.0 = 0;
    } else if *state.get() == AppState::Playing && !curtain.is_open() {
        rest.0 = REST;
    } else {
        rest.0 = rest.0.saturating_sub(1);
    }
    let speed = if rest.0 > 0 { 0.0 } else { 1.0 };
    if time.relative_speed() != speed {
        time.set_relative_speed(speed);
    }
}

/// Frames that the video card needs for what has just been loaded.
const REST: u32 = 30;

/// Frames still to wait.
#[derive(Resource, Default)]
struct Rest(u32);

fn play(world: &mut World) {
    if world.resource::<Rest>().0 > 0 {
        return;
    }
    let seconds = world.resource::<Time<Real>>().delta_secs();
    let mut script = world.resource_mut::<Script>();
    script.clock += seconds;
    let clock = script.clock;
    let current = script
        .next
        .checked_sub(1)
        .and_then(|index| script.scenes.get(index).copied());

    let is_taken = script.is_taken;
    if let Some(scene) = current
        && !is_taken
    {
        if clock < scene.wait {
            return;
        }
        script.is_taken = true;
        let path = script.folder.join(format!("{}.png", scene.name));
        if world.resource::<Wanted>().has(scene) {
            // The old picture goes away, so that a file means a new picture.
            let _ = std::fs::remove_file(&path);
            world.resource_mut::<Script>().pictures.push(path.clone());
            let canvas = world.resource::<Canvas>().0.clone();
            world
                .spawn(Screenshot::image(canvas))
                .observe(save_to_disk(path));
        }
        // The picture is of the next frame, so the next scene waits a little.
        return;
    }
    if current.is_some_and(|scene| clock < scene.wait + 0.05) {
        return;
    }
    let mut script = world.resource_mut::<Script>();
    script.is_taken = false;
    script.clock = 0.0;
    script.next += 1;
    let next = script.next;
    if let Some(scene) = script.scenes.get(next - 1).copied() {
        // Drawing is what takes time: nobody looks at the other scenes.
        let is_drawn = next <= WARM_UP || world.resource::<Wanted>().has(scene);
        // The one of the scene follows it.
        let mut cameras = world.query_filtered::<&mut Camera, With<Camera2d>>();
        for mut camera in cameras.iter_mut(world) {
            camera.is_active = is_drawn;
        }
        (scene.prepare)(world);
    } else if script.pictures.iter().all(|picture| picture.exists()) {
        // Pictures are written in the background.
        world.write_message(AppExit::Success);
    }
}

fn player(world: &mut World) -> Entity {
    world
        .query::<(Entity, &Player)>()
        .iter(world)
        .find(|(_, player)| player.id == 0)
        .expect("the player exists")
        .0
}

fn select_nearest(world: &mut World) {
    let me = player(world);
    let place = player_position(world);
    let distance = |position: &Position| position.0.distance(place);
    let nearest = world
        .query_filtered::<(Entity, &Position), With<ActorKind>>()
        .iter(world)
        .filter(|(entity, _)| *entity != me)
        .min_by(|a, b| distance(a.1).total_cmp(&distance(b.1)))
        .map(|(entity, _)| entity);
    world.resource_mut::<Selection>().0 = nearest;
}

fn player_position(world: &mut World) -> Vec2 {
    let player = player(world);
    world.get::<Position>(player).unwrap().0
}

fn place_player(world: &mut World, position: Vec2) {
    let player = player(world);
    world
        .entity_mut(player)
        .insert((Position(position), Mover::default()));
}

fn set_health<T: Component>(world: &mut World, value: f32) {
    let mut query = world.query_filtered::<&mut Health, With<T>>();
    for mut health in query.iter_mut(world) {
        health.current = value.min(health.max);
    }
}

/// On the free tile nearest to the start that passes a test.
fn go_to_tile(world: &mut World, test: fn(&Map, IVec2) -> bool) {
    let map = world.resource::<Map>();
    let side = 8..WORLD_SIZE as i32 - 8;
    let tile = side
        .clone()
        .flat_map(|y| side.clone().map(move |x| IVec2::new(x, y)))
        .filter(|at| map.is_walkable(*at) && test(map, *at))
        .min_by_key(|at| at.distance_squared(tile_of(map.start)))
        .expect("a tile like this");
    place_player(world, tile_center(tile));
    set_health::<Player>(world, 4000.0);
}

/// Whether everything that can be gathered in this tier is around a tile.
fn has_all_veins(map: &Map, at: IVec2, tier: u8) -> bool {
    Source::ALL.into_iter().all(|source| {
        (-5..=5)
            .flat_map(|y| (-5..=5).map(move |x| at + IVec2::new(x, y)))
            .any(|near| map.vein(near) == Some(Vein { source, tier }))
    })
}

/// From the nearest tree or rock of the city, standing in front of it.
fn gather(world: &mut World, source: Source) {
    let map = world.resource::<Map>();
    let middle = tile_of(map.start);
    let reach = CITY_RADIUS as i32;
    let vein = (-reach..=reach)
        .flat_map(|y| (-reach..=reach).map(move |x| middle + IVec2::new(x, y)))
        .filter(|at| map.vein(*at).is_some_and(|vein| vein.source == source))
        .filter(|at| map.is_walkable(*at + IVec2::X))
        .min_by_key(|at| at.distance_squared(middle))
        .expect("the city has trees and rocks");
    place_player(world, tile_center(vein + IVec2::X));
    world.write_message(PlayerCommand::Gather(vein));
}

/// Opens the window of somebody of the city.
fn talk(world: &mut World, npc: NpcId) {
    let city = world.resource::<Map>().city.expect("there is a city");
    let place = city.place_of(npc).expect("they live here");
    // On the side of the start: their shop is on the other one.
    let way = (city.center - place).normalize_or(Vec2::X);
    place_player(world, place + way * 1.5);
    world.write_message(PlayerCommand::Talk(npc));
}

/// Next to the nearest camp with an enemy of this kind.
fn go_to_camp(world: &mut World, kind: ActorKind, distance: f32) {
    let map = world.resource::<Map>();
    let camp = map
        .camps
        .iter()
        .filter(|camp| camp.members.contains(&kind) && camp.members.len() > 1)
        .min_by(|a, b| {
            let to_start = |position: Vec2| position.distance(map.start);
            to_start(a.position).total_cmp(&to_start(b.position))
        })
        .expect("a camp of this kind");
    let position = (0..32)
        .map(|step| camp.position + Vec2::from_angle(step as f32 * 0.2) * distance)
        .find(|spot| map.is_walkable(tile_of(*spot)))
        .unwrap_or(camp.position);
    place_player(world, position);
    set_health::<Player>(world, 4000.0);
}

fn equip(world: &mut World, id: ItemId) {
    let slot = id.def().slot.expect("it can be worn");
    let player = player(world);
    let mut inventory = world.get_mut::<Inventory>(player).unwrap();
    if inventory.equipped(slot).is_some_and(|item| item.id == id) {
        return;
    }
    let find = |inventory: &Inventory| {
        (0..24).map(Place::Bag).find(|place| {
            inventory
                .get(*place, &Chest::default())
                .is_some_and(|item| item.id == id)
        })
    };
    if find(&inventory).is_none() {
        inventory.add(Item::new(id));
    }
    let place = find(&inventory).expect("there is room in the bag");
    inventory.swap(place, Place::Equipped(slot), None);
}

/// A runic weapon with its rune and a spell chosen, ready to be used.
fn hold_runic(world: &mut World, id: ItemId, spell: SpellId, rune: Option<Rune>) {
    let player = player(world);
    let mut item = Item::new(id);
    item.rune = rune;
    item.choose(spell);
    let mut inventory = world.get_mut::<Inventory>(player).unwrap();
    let place = Place::Equipped(Slot::Weapon);
    if let Some(before) = inventory.weapon() {
        inventory.take_from(place, before);
    }
    inventory.put(place, item);
}

fn select_runic(world: &mut World, id: ItemId) {
    let player = player(world);
    let inventory = world.get::<Inventory>(player).unwrap();
    let place = inventory
        .items()
        .find(|(place, item)| matches!(place, Place::Bag(_)) && item.id == id)
        .map(|(place, _)| place);
    world.resource_mut::<InventoryWindow>().selected = place;
}

fn cast(world: &mut World, spell: SpellId, toward: Vec2) {
    let caster = player(world);
    let point = player_position(world) + toward;
    world.get_mut::<Cooldowns>(caster).unwrap().clear();
    world.entity_mut(caster).remove::<(Casting, Channeling)>();
    // Enough for any spell, and not full to show the bar.
    let mut mana = world.get_mut::<Mana>(caster).unwrap();
    mana.current = mana.max * 0.7;
    // A stun would refuse the spell.
    world.get_mut::<Statuses>(caster).unwrap().clear();
    world.write_message(CastRequest {
        caster,
        spell,
        aim: Aim {
            point,
            second_point: None,
            unit: None,
        },
    });
}

/// Every status at once, to look at their icons.
fn give_all(world: &mut World, who: Entity) {
    let mut statuses = world.get_mut::<Statuses>(who).unwrap();
    for id in StatusId::ALL {
        let giver = Giver {
            author: who,
            cast: 0,
            damage: 1.0,
            healing: 1.0,
        };
        statuses.apply(Dose::new(id.def()), giver);
    }
}

fn dragon_casts(world: &mut World, spell: SpellId) {
    let point = player_position(world);
    if world.resource::<DragonState>().phase != DragonPhase::Alive {
        return;
    }
    let caster = world
        .query_filtered::<Entity, With<Dragon>>()
        .single(world)
        .expect("the dragon exists");
    world.entity_mut(caster).remove::<(Casting, Channeling)>();
    // The others wait, or one of them would cover the spell in the picture.
    let mut cooldowns = world.get_mut::<Cooldowns>(caster).unwrap();
    cooldowns.clear();
    for other in ENRAGED_SPELLS.iter().filter(|other| **other != spell) {
        cooldowns.start(*other, None);
    }
    world.write_message(CastRequest {
        caster,
        spell,
        aim: Aim {
            point,
            second_point: None,
            unit: None,
        },
    });
}
