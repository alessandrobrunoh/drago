//! The battles in a browser: the rules run here, step by step, and the page
//! draws what they say. What travels is written in `game/src/protocol.ts`, so a
//! change here needs the same change there.

mod battle;
mod events;
mod frame;
mod info;
mod options;
mod orders;
#[cfg(any(target_arch = "wasm32", test))]
mod quiet;
#[cfg(test)]
mod tests;

use drago_clash::field::{Field, clearing};
use drago_rules::world::grid::Map;
use serde::Serialize;
use wasm_bindgen::prelude::*;

use battle::Battle;

/// What the page holds. The numbers of the fighters are given as they are, all
/// the rest as JSON.
#[wasm_bindgen]
pub struct Arena {
    /// The same for every battle, so it is made only once.
    map: Map,
    field: Field,
    battle: Option<Battle>,
}

#[wasm_bindgen]
impl Arena {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        let (map, field) = clearing();
        Self {
            map,
            field,
            battle: None,
        }
    }

    /// Sets up a battle, in place of the one before.
    pub fn start(&mut self, options: &str) -> Result<String, JsError> {
        let options = options::read(options).map_err(|error| JsError::new(&error))?;
        // The one before gives back its memory first.
        self.battle = None;
        let battle = Battle::new(self.map.clone(), self.field, options);
        let info = json(&battle.info())?;
        self.battle = Some(battle);
        Ok(info)
    }

    /// One step of the rules.
    pub fn step(&mut self) -> Result<(), JsError> {
        self.battle_mut()?.step();
        Ok(())
    }

    /// Seconds since the armies took their places.
    pub fn clock(&self) -> Result<f32, JsError> {
        Ok(self.battle()?.clock())
    }

    /// A copy, one group of numbers for each fighter.
    pub fn fighters(&self) -> Result<Vec<f32>, JsError> {
        Ok(self.battle()?.fighters())
    }

    /// What happened in the last step.
    pub fn events(&self) -> Result<String, JsError> {
        json(self.battle()?.events())
    }

    /// `null` when one only watches.
    pub fn hero(&self) -> Result<String, JsError> {
        json(&self.battle()?.hero())
    }

    pub fn score(&self) -> Result<String, JsError> {
        json(&self.battle()?.score())
    }

    pub fn scores(&self) -> Result<String, JsError> {
        json(&self.battle()?.scores())
    }

    /// An order for the hero. If the rules refuse it, the next step says why.
    pub fn command(&mut self, command: &str) -> Result<(), JsError> {
        let order = serde_json::from_str(command)?;
        self.battle_mut()?.command(order);
        Ok(())
    }

    fn battle(&self) -> Result<&Battle, JsError> {
        self.battle.as_ref().ok_or_else(not_started)
    }

    fn battle_mut(&mut self) -> Result<&mut Battle, JsError> {
        self.battle.as_mut().ok_or_else(not_started)
    }
}

impl Default for Arena {
    fn default() -> Self {
        Self::new()
    }
}

fn not_started() -> JsError {
    JsError::new("no battle has started")
}

fn json(value: &impl Serialize) -> Result<String, JsError> {
    Ok(serde_json::to_string(value)?)
}
