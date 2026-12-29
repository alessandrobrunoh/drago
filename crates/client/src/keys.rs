//! Which key does what. Escape and Enter are not here: they never change.
//!
//! A key is a place on the keyboard, not a letter: the names are those of the
//! Italian and of the American one.

use bevy::{prelude::*, ui::UiSystems};

use crate::{items::inventory::SpellKey, settings::Settings};

/// What a person can do with a key of their choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Spell(SpellKey),
    Attack,
    Stop,
    Mount,
    Bag,
    Map,
    Inspect,
    People,
    Guild,
    Potion,
    Food,
}

impl Action {
    pub const ALL: [Self; 16] = [
        Self::Spell(SpellKey::Q),
        Self::Spell(SpellKey::W),
        Self::Spell(SpellKey::E),
        Self::Spell(SpellKey::R),
        Self::Spell(SpellKey::D),
        Self::Spell(SpellKey::F),
        Self::Attack,
        Self::Stop,
        Self::Mount,
        Self::Bag,
        Self::Map,
        Self::Inspect,
        Self::People,
        Self::Guild,
        Self::Potion,
        Self::Food,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Spell(SpellKey::Q) => "Prima spell dell'arma",
            Self::Spell(SpellKey::W) => "Seconda spell dell'arma",
            Self::Spell(SpellKey::E) => "Terza spell dell'arma",
            Self::Spell(SpellKey::R) => "Spell dell'elmo",
            Self::Spell(SpellKey::D) => "Spell dell'armatura",
            Self::Spell(SpellKey::F) => "Spell delle scarpe",
            Self::Attack => "Attacca",
            Self::Stop => "Fermati",
            Self::Mount => "Cavalcatura",
            Self::Bag => "Inventario",
            Self::Map => "Mappa",
            Self::Inspect => "Ispeziona",
            Self::People => "Chi gioca, online",
            Self::Guild => "Gilda, online",
            Self::Potion => "Bevi la pozione",
            Self::Food => "Mangia il cibo",
        }
    }

    fn index(self) -> usize {
        match self {
            Self::Spell(key) => key as usize,
            Self::Attack => 6,
            Self::Stop => 7,
            Self::Mount => 8,
            Self::Bag => 9,
            Self::Map => 10,
            Self::Inspect => 11,
            Self::People => 12,
            Self::Guild => 13,
            Self::Potion => 14,
            Self::Food => 15,
        }
    }
}

/// The keys that can be chosen, with their name on the screen.
const KNOWN: [(KeyCode, &str); 57] = [
    (KeyCode::KeyA, "A"),
    (KeyCode::KeyB, "B"),
    (KeyCode::KeyC, "C"),
    (KeyCode::KeyD, "D"),
    (KeyCode::KeyE, "E"),
    (KeyCode::KeyF, "F"),
    (KeyCode::KeyG, "G"),
    (KeyCode::KeyH, "H"),
    (KeyCode::KeyI, "I"),
    (KeyCode::KeyJ, "J"),
    (KeyCode::KeyK, "K"),
    (KeyCode::KeyL, "L"),
    (KeyCode::KeyM, "M"),
    (KeyCode::KeyN, "N"),
    (KeyCode::KeyO, "O"),
    (KeyCode::KeyP, "P"),
    (KeyCode::KeyQ, "Q"),
    (KeyCode::KeyR, "R"),
    (KeyCode::KeyS, "S"),
    (KeyCode::KeyT, "T"),
    (KeyCode::KeyU, "U"),
    (KeyCode::KeyV, "V"),
    (KeyCode::KeyW, "W"),
    (KeyCode::KeyX, "X"),
    (KeyCode::KeyY, "Y"),
    (KeyCode::KeyZ, "Z"),
    (KeyCode::Digit1, "1"),
    (KeyCode::Digit2, "2"),
    (KeyCode::Digit3, "3"),
    (KeyCode::Digit4, "4"),
    (KeyCode::Digit5, "5"),
    (KeyCode::Digit6, "6"),
    (KeyCode::Digit7, "7"),
    (KeyCode::Digit8, "8"),
    (KeyCode::Digit9, "9"),
    (KeyCode::Digit0, "0"),
    (KeyCode::Space, "Spazio"),
    (KeyCode::Tab, "Tab"),
    (KeyCode::ShiftLeft, "Maiusc"),
    (KeyCode::Comma, ","),
    (KeyCode::Period, "."),
    (KeyCode::ArrowUp, "Su"),
    (KeyCode::ArrowDown, "Giù"),
    (KeyCode::ArrowLeft, "Sinistra"),
    (KeyCode::ArrowRight, "Destra"),
    (KeyCode::F1, "F1"),
    (KeyCode::F2, "F2"),
    (KeyCode::F3, "F3"),
    (KeyCode::F4, "F4"),
    (KeyCode::F5, "F5"),
    (KeyCode::F6, "F6"),
    (KeyCode::F7, "F7"),
    (KeyCode::F8, "F8"),
    (KeyCode::F9, "F9"),
    (KeyCode::F10, "F10"),
    (KeyCode::F11, "F11"),
    (KeyCode::F12, "F12"),
];

/// Whether an action can be put on this key.
pub fn is_known(code: KeyCode) -> bool {
    KNOWN.iter().any(|(known, _)| *known == code)
}

/// The key of every action, in the order of [`Action::ALL`]. Never the same one
/// twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Keys([KeyCode; Action::ALL.len()]);

impl Default for Keys {
    fn default() -> Self {
        Self([
            KeyCode::KeyQ,
            KeyCode::KeyW,
            KeyCode::KeyE,
            KeyCode::KeyR,
            KeyCode::KeyD,
            KeyCode::KeyF,
            KeyCode::Space,
            KeyCode::KeyS,
            KeyCode::KeyA,
            KeyCode::KeyI,
            KeyCode::KeyN,
            KeyCode::KeyY,
            KeyCode::Tab,
            KeyCode::KeyG,
            KeyCode::Digit1,
            KeyCode::Digit2,
        ])
    }
}

/// The actions of the first lines that were saved, before the guilds.
const OLDEST_LINE: usize = 13;

impl Keys {
    pub fn of(&self, action: Action) -> KeyCode {
        self.0[action.index()]
    }

    pub fn label(&self, action: Action) -> &'static str {
        let code = self.of(action);
        KNOWN
            .iter()
            .find(|(known, _)| *known == code)
            .map_or("?", |(_, label)| label)
    }

    /// Whoever had this key takes the old one: no key does two things.
    pub fn set(&mut self, action: Action, code: KeyCode) {
        if !is_known(code) {
            return;
        }
        let old = self.of(action);
        if let Some(other) = self.0.iter_mut().find(|other| **other == code) {
            *other = old;
        }
        self.0[action.index()] = code;
    }

    /// `None` when a key is missing, unknown or written twice.
    pub fn parse(text: &str) -> Option<Self> {
        let mut codes = Vec::new();
        for name in text.split(',') {
            let (code, _) = KNOWN
                .iter()
                .find(|(code, _)| format!("{code:?}") == name.trim())?;
            if codes.contains(code) {
                return None;
            }
            codes.push(*code);
        }
        // A line saved before the guilds or before the consumables is shorter:
        // each missing action takes its usual key, or the first free one.
        if (OLDEST_LINE..Action::ALL.len()).contains(&codes.len()) {
            for wanted in &Self::default().0[codes.len()..] {
                let free = [*wanted]
                    .into_iter()
                    .chain(KNOWN.map(|(code, _)| code))
                    .find(|code| !codes.contains(code))?;
                codes.push(free);
            }
        }
        codes.try_into().ok().map(Self)
    }

    pub fn to_text(self) -> String {
        self.0.map(|code| format!("{code:?}")).join(",")
    }
}

/// A text that names some keys. It is written again when they change.
#[derive(Component)]
pub struct KeyText(Box<dyn Fn(&Keys) -> String + Send + Sync>);

impl KeyText {
    pub fn new(text: impl Fn(&Keys) -> String + Send + Sync + 'static) -> Self {
        Self(Box::new(text))
    }

    /// Only the name of the key.
    pub fn of(action: Action) -> Self {
        Self::new(move |keys| keys.label(action).to_owned())
    }
}

pub struct KeysPlugin;

impl Plugin for KeysPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, write.before(UiSystems::Prepare));
    }
}

fn write(settings: Res<Settings>, mut texts: Query<(Ref<KeyText>, &mut Text)>) {
    for (wanted, mut text) in &mut texts {
        if settings.is_changed() || wanted.is_added() {
            let value = (wanted.0)(&settings.keys);
            if text.0 != value {
                text.0 = value;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_action_has_its_own_place_and_key() {
        let keys = Keys::default();
        for (index, action) in Action::ALL.into_iter().enumerate() {
            assert_eq!(action.index(), index);
            assert_ne!(keys.label(action), "?");
        }
        assert_eq!(Keys::parse(&keys.to_text()), Some(keys));
    }

    #[test]
    fn a_key_already_used_changes_place_with_the_other() {
        let mut keys = Keys::default();
        keys.set(Action::Bag, KeyCode::KeyQ);
        assert_eq!(keys.of(Action::Bag), KeyCode::KeyQ);
        assert_eq!(keys.of(Action::Spell(SpellKey::Q)), KeyCode::KeyI);
        assert_eq!(Keys::parse(&keys.to_text()), Some(keys));

        // The same key again, and one that cannot be chosen, change nothing.
        let before = keys;
        keys.set(Action::Bag, KeyCode::KeyQ);
        keys.set(Action::Bag, KeyCode::Escape);
        assert_eq!(keys, before);
    }

    #[test]
    fn a_line_saved_before_the_guilds_keeps_its_keys() {
        let mut keys = Keys::default();
        keys.set(Action::Bag, KeyCode::KeyB);
        let old = keys.to_text();
        assert_eq!(Keys::parse(&first(&old, 13)), Some(keys));
        assert_eq!(Keys::parse(&first(&old, 14)), Some(keys));
        assert_eq!(Keys::parse(&first(&old, 12)), None);
    }

    #[test]
    fn a_new_action_does_not_steal_a_key_already_chosen() {
        let mut keys = Keys::default();
        keys.set(Action::Bag, KeyCode::Digit1);
        let old = first(&keys.to_text(), 14);
        let read = Keys::parse(&old).unwrap();
        assert_eq!(read.of(Action::Bag), KeyCode::Digit1);
        assert_ne!(read.of(Action::Potion), KeyCode::Digit1);
        assert_eq!(read.of(Action::Food), KeyCode::Digit2);
    }

    /// The first names of a saved line.
    fn first(line: &str, count: usize) -> String {
        line.split(',').take(count).collect::<Vec<_>>().join(",")
    }

    #[test]
    fn a_wrong_line_is_refused_whole() {
        let right = Keys::default().to_text();
        for wrong in [
            String::new(),
            "KeyQ".to_owned(),
            format!("{right},KeyZ"),
            right.replace("KeyW", "KeyQ"),
            right.replace("KeyW", "Escape"),
            right.replace("KeyW", "wizard"),
        ] {
            assert_eq!(Keys::parse(&wrong), None, "{wrong}");
        }
    }
}
