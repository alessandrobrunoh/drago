//! What the page asks for before a battle, and the names that it uses.

use drago_clash::{Clash, battle::Hero, roster::Role};
use drago_rules::items::catalog::ItemId;
use serde::Deserialize;

/// The weapons that can be chosen, with their names for the page.
const WEAPONS: [(&str, ItemId); 6] = [
    ("sabre", ItemId::RunicSabre3),
    ("flamberge", ItemId::RunicFlamberge3),
    ("recurve", ItemId::RunicRecurve3),
    ("longbow", ItemId::RunicLongbow3),
    ("crook", ItemId::RunicCrook3),
    ("rod", ItemId::RunicRod3),
];

#[derive(Deserialize)]
struct Options {
    size: usize,
    seed: u64,
    hero: Option<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    role: String,
    weapon: String,
}

/// The battle that the page asks for, or what is wrong with it.
pub fn read(options: &str) -> Result<Clash, String> {
    let options: Options = serde_json::from_str(options).map_err(|error| error.to_string())?;
    if ![5, 10, 20].contains(&options.size) {
        return Err(format!("no battle has {} fighters a side", options.size));
    }
    let mut clash = Clash::new(options.size, options.seed);
    clash.hero = options.hero.map(|choice| choice.read()).transpose()?;
    Ok(clash)
}

impl Choice {
    fn read(&self) -> Result<Hero, String> {
        let role = Role::ALL
            .into_iter()
            .find(|role| role_key(*role) == self.role)
            .ok_or_else(|| format!("unknown role {}", self.role))?;
        let weapon = WEAPONS
            .iter()
            .find(|(key, _)| *key == self.weapon)
            .map(|(_, weapon)| *weapon)
            .ok_or_else(|| format!("unknown weapon {}", self.weapon))?;
        Ok(Hero { role, weapon })
    }
}

pub fn role_key(role: Role) -> &'static str {
    match role {
        Role::Tank => "tank",
        Role::Melee => "melee",
        Role::Ranged => "ranged",
        Role::Healer => "healer",
        Role::Support => "support",
    }
}

pub fn weapon_key(weapon: ItemId) -> &'static str {
    WEAPONS
        .iter()
        .find(|(_, item)| *item == weapon)
        .map(|(key, _)| *key)
        .expect("only these weapons fight here")
}
