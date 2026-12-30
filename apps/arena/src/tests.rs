//! What the page receives, compared with `game/src/protocol.ts`.

use std::collections::BTreeMap;

use drago_clash::field::clearing;
use serde_json::{Value, json};

use crate::{
    battle::Battle,
    frame::{STRIDE, flag},
    options,
};

/// Steps in a second.
const SECOND: usize = 60;

fn battle(size: usize, hero: Value) -> Battle {
    let options = json!({ "size": size, "seed": 1, "hero": hero }).to_string();
    let (map, field) = clearing();
    Battle::new(map, field, options::read(&options).unwrap())
}

fn archer() -> Value {
    json!({ "role": "ranged", "weapon": "longbow" })
}

fn events(battle: &Battle) -> Vec<Value> {
    let events = serde_json::to_value(battle.events()).unwrap();
    events.as_array().unwrap().clone()
}

fn order(battle: &mut Battle, command: Value) {
    battle.command(serde_json::from_value(command).unwrap());
}

/// Where a fighter is.
fn place(battle: &Battle, id: usize) -> [f32; 2] {
    let numbers = battle.fighters();
    [numbers[id * STRIDE], numbers[id * STRIDE + 1]]
}

#[test]
fn wrong_options_are_refused() {
    for options in [
        json!({ "size": 7, "seed": 1, "hero": null }),
        json!({ "size": 5, "seed": 1, "hero": { "role": "cook", "weapon": "rod" } }),
        json!({ "size": 5, "seed": 1, "hero": { "role": "tank", "weapon": "spoon" } }),
    ] {
        assert!(options::read(&options.to_string()).is_err(), "{options}");
    }
}

#[test]
fn the_info_names_everybody_and_all_that_they_cast() {
    for size in [5, 10, 20] {
        let battle = battle(size, json!({ "role": "support", "weapon": "crook" }));
        let info = serde_json::to_value(battle.info()).unwrap();
        let fighters = info["fighters"].as_array().unwrap();
        let spells = info["spells"].as_array().unwrap();
        assert_eq!(fighters.len(), size * 2);
        for (id, fighter) in fighters.iter().enumerate() {
            assert_eq!(fighter["id"], id);
            let own = fighter["spells"].as_array().unwrap();
            assert_eq!(own.len(), 6);
            for (slot, spell) in own.iter().enumerate() {
                let spell = &spells[spell.as_u64().unwrap() as usize];
                // Only those of the weapon follow the rune.
                let rune = if slot < 3 {
                    fighter["rune"].clone()
                } else {
                    Value::Null
                };
                assert_eq!(spell["rune"], rune, "{spell}");
            }
        }
        for spell in spells {
            assert!(!spell["description"].as_str().unwrap().is_empty());
            assert!(spell["castTime"].is_number());
            assert!(spell["shape"]["kind"].is_string());
            assert!(spell["helps"] == true || spell["harms"] == true, "{spell}");
        }
        for status in info["statuses"].as_array().unwrap() {
            assert!(status["isDebuff"].is_boolean());
        }
        let hero = &fighters[info["hero"].as_u64().unwrap() as usize];
        assert_eq!(hero["side"], 0);
        assert_eq!(hero["role"], "support");
        assert_eq!(hero["weapon"], "crook");
        assert_eq!(hero["rune"], "arcane");
        assert_eq!(hero["isHero"], true);
        let heroes = fighters.iter().filter(|it| it["isHero"] == true);
        assert_eq!(heroes.count(), 1);
    }
}

#[test]
fn a_frame_has_twelve_numbers_for_each_fighter() {
    let mut battle = battle(10, Value::Null);
    battle.step();
    let numbers = battle.fighters();
    assert_eq!(numbers.len(), 20 * STRIDE);
    assert!(numbers.iter().all(|number| number.is_finite()));
    for fighter in numbers.chunks(STRIDE) {
        assert!(fighter[4] > 0.0 && fighter[4] <= fighter[5], "health");
        assert!(fighter[6] <= fighter[7], "mana");
        assert_eq!(fighter[9] as u32 & flag::DEAD, 0);
        assert!(fighter[10] >= -1.0 && (0.0..=1.0).contains(&fighter[11]));
    }
    // Who only watches has no keys, and nobody has won yet.
    assert!(battle.hero().is_none());
    let score = serde_json::to_value(battle.score()).unwrap();
    assert_eq!(score, json!({ "alive": [10, 10] }));
    assert_eq!(battle.scores().len(), 20);
}

#[test]
fn every_step_is_a_sixtieth_of_a_second() {
    let mut battle = battle(5, Value::Null);
    let before = battle.clock();
    for _ in 0..SECOND {
        battle.step();
    }
    assert!((battle.clock() - before - 1.0).abs() < 0.001);
}

#[test]
fn the_hero_walks_only_where_it_is_told() {
    let mut battle = battle(5, archer());
    let hero = serde_json::to_value(battle.info()).unwrap()["hero"]
        .as_u64()
        .unwrap() as usize;
    for _ in 0..SECOND {
        battle.step();
    }
    let start = place(&battle, hero);
    let to = [start[0] - 2.0, start[1] + 1.0];
    order(
        &mut battle,
        json!({ "type": "move", "to": to, "held": false }),
    );
    for _ in 0..2 * SECOND {
        battle.step();
    }
    let end = place(&battle, hero);
    let missing = (end[0] - to[0]).hypot(end[1] - to[1]);
    assert!(missing < 0.6, "from {start:?} to {to:?}, now at {end:?}");
}

#[test]
fn the_hero_casts_and_then_has_to_wait() {
    let mut battle = battle(5, archer());
    let hero = serde_json::to_value(battle.info()).unwrap()["hero"]
        .as_u64()
        .unwrap() as usize;
    battle.step();
    let at = place(&battle, hero);
    let rain = json!({
        "type": "cast", "slot": 2, "at": [at[0] + 2.0, at[1]], "second": null, "target": null,
    });
    order(&mut battle, rain.clone());
    let mut has_released = false;
    for _ in 0..3 * SECOND {
        battle.step();
        has_released |= events(&battle)
            .iter()
            .any(|event| event["type"] == "released" && event["who"] == hero);
        if has_released {
            break;
        }
    }
    assert!(has_released, "the spell never leaves");
    let state = serde_json::to_value(battle.hero().unwrap()).unwrap();
    assert_eq!(state["slots"].as_array().unwrap().len(), 6);
    let slot = &state["slots"][2];
    assert!(slot["left"].as_f64() > Some(0.0) && slot["left"].as_f64() <= slot["total"].as_f64());

    order(&mut battle, rain);
    battle.step();
    let refused = json!({ "type": "refused", "slot": 2, "text": "Non è ancora pronta" });
    assert!(events(&battle).contains(&refused));
    battle.step();
    assert!(!events(&battle).contains(&refused), "said only once");
}

#[test]
fn an_order_against_a_friend_is_refused() {
    let mut battle = battle(5, archer());
    let info = serde_json::to_value(battle.info()).unwrap();
    let friend = info["fighters"]
        .as_array()
        .unwrap()
        .iter()
        .position(|it| it["side"] == 0 && it["isHero"] == false)
        .unwrap();
    order(&mut battle, json!({ "type": "attack", "target": friend }));
    battle.step();
    let refused = json!({ "type": "refused", "slot": null, "text": "Scegli un nemico" });
    assert!(events(&battle).contains(&refused));
}

#[test]
fn whatever_appears_goes_away_and_in_time() {
    let mut battle = battle(10, Value::Null);
    // The missiles in the air, with the step in which they have to be gone.
    let mut flying: BTreeMap<u64, usize> = BTreeMap::new();
    let mut zones = Vec::new();
    let mut missiles = 0;
    // Long enough to pass the minute in which the rules look at the date.
    for step in 0..75 * SECOND {
        battle.step();
        for event in events(&battle) {
            let id = event["id"].as_u64();
            match event["type"].as_str().unwrap() {
                "missile" => {
                    let time =
                        event["range"].as_f64().unwrap() / event["speed"].as_f64().unwrap();
                    let end = step + (time * SECOND as f64).ceil() as usize + 2;
                    assert!(flying.insert(id.unwrap(), end).is_none());
                    missiles += 1;
                }
                "zone" => {
                    assert!(event["time"].as_f64().unwrap() >= 0.0);
                    assert!(!zones.contains(&id.unwrap()));
                    zones.push(id.unwrap());
                }
                "gone" => {
                    let id = id.unwrap();
                    let was_a_zone = zones.iter().position(|zone| *zone == id);
                    if let Some(zone) = was_a_zone {
                        zones.swap_remove(zone);
                    } else {
                        assert!(flying.remove(&id).is_some(), "{id} was never there");
                    }
                }
                _ => {}
            }
        }
        for (id, end) in &flying {
            assert!(step <= *end, "the missile {id} never ends");
        }
    }
    assert!(missiles > 0, "nobody shot");
}
