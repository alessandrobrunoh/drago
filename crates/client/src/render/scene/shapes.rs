//! Who has a body in the scene, in which file it is and which of its movements
//! shows what it does. The order and the times are those of `tools/models`.

use crate::{
    actors::ActorKind,
    items::catalog::{ItemId, NpcId, Rune},
    render::sprites::{Act, Gesture},
};

/// Seconds of an attack seen before its blow, that the rules do not announce.
const SUDDEN: f32 = 0.12;
/// Seconds of a movement around its blow, while it is kept there.
const TREMBLE: f32 = 0.05;

/// One of the four roles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hero {
    Tank,
    Fire,
    Holy,
    Arcane,
}

impl Hero {
    pub const ALL: [Self; 4] = [Self::Tank, Self::Fire, Self::Holy, Self::Arcane];

    /// The rune makes the role. Without one, the weapon says what is likely.
    pub fn of(rune: Option<Rune>, style: Style) -> Self {
        match rune {
            Some(Rune::Stone) => Self::Tank,
            Some(Rune::Fire) => Self::Fire,
            Some(Rune::Holy) => Self::Holy,
            Some(Rune::Arcane) => Self::Arcane,
            None => match style {
                Style::Greatsword => Self::Tank,
                Style::Sabre | Style::Bow => Self::Fire,
                Style::Staff => Self::Holy,
            },
        }
    }

    /// The role that a guest of the masquerade always has.
    pub fn of_mask(kind: ActorKind) -> Option<Self> {
        Some(match kind {
            ActorKind::MaskedGuard => Self::Tank,
            ActorKind::MaskedArcher | ActorKind::MaskedBlade => Self::Fire,
            ActorKind::MaskedHealer => Self::Holy,
            ActorKind::MaskedMage => Self::Arcane,
            _ => return None,
        })
    }
}

/// How a weapon is held: every hero knows how to use them all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Greatsword,
    Sabre,
    Staff,
    Bow,
}

/// Whose body it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// On foot, with a weapon held in this way.
    Hero(Hero, Style),
    /// In the saddle, where the weapon is put away.
    Rider(Hero),
    Goblin,
    Archer,
    Shaman,
    Dragon,
    Bloat,
    Grub,
    Leech,
    Moth,
    GreatMoth,
    Heart,
    Keeper,
    Snuffer,
    Faceless,
    Horse,
    Wolf,
    Cub,
    /// Of the city: they only breathe.
    Townsfolk(NpcId),
}

/// A movement of a file, and its seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Clip(usize, f32);

/// The second of a movement when its blow lands.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Blow(Clip, f32);

/// What a body can do. Who cannot be hurt or die has nothing to show for it.
struct Moves {
    idle: Clip,
    run: Clip,
    hit: Option<Clip>,
    death: Option<Clip>,
    weapon: Blow,
    spell: Blow,
    breath: Option<Blow>,
    tail: Option<Blow>,
    stomp: Option<Blow>,
    wings: Option<Blow>,
    /// Whether a spell can go on, until the end of its movement and back. A blow
    /// only trembles, for as long as it lasts.
    keeps_spell: bool,
}

impl Moves {
    /// Of those that have the six movements, in the same order: standing,
    /// running, the weapon, a spell, a wound, death.
    fn six(first: usize, long: [f32; 6], [weapon, spell]: [f32; 2]) -> Self {
        let clip = |it: usize| Clip(first + it, long[it]);
        Self {
            idle: clip(0),
            run: clip(1),
            weapon: Blow(clip(2), weapon),
            spell: Blow(clip(3), spell),
            hit: Some(clip(4)),
            death: Some(clip(5)),
            breath: None,
            tail: None,
            stomp: None,
            wings: None,
            keeps_spell: false,
        }
    }

    /// Of an animal, with the blow of its attack.
    fn animal(run: f32, attack: f32, blow: f32) -> Self {
        let weapon = Blow(Clip(2, attack), blow);
        Self {
            idle: Clip(0, 3.0),
            run: Clip(1, run),
            weapon,
            spell: weapon,
            hit: Some(Clip(3, 0.45)),
            death: None,
            breath: None,
            tail: None,
            stomp: None,
            wings: None,
            keeps_spell: false,
        }
    }

    fn keeping(self) -> Self {
        Self {
            keeps_spell: true,
            ..self
        }
    }

    fn only(clip: Clip) -> Self {
        let blow = Blow(clip, 0.0);
        Self {
            idle: clip,
            run: clip,
            weapon: blow,
            spell: blow,
            hit: None,
            death: None,
            breath: None,
            tail: None,
            stomp: None,
            wings: None,
            keeps_spell: false,
        }
    }

    fn blow(&self, gesture: Gesture) -> Blow {
        match gesture {
            Gesture::Weapon => self.weapon,
            Gesture::Spell => self.spell,
            Gesture::Breath => self.breath.unwrap_or(self.spell),
            Gesture::Tail => self.tail.unwrap_or(self.weapon),
            Gesture::Stomp => self.stomp.unwrap_or(self.weapon),
            Gesture::Wings => self.wings.unwrap_or(self.spell),
        }
    }
}

impl Shape {
    /// All of them, to load their files. Weapons change nothing of a file.
    pub fn all() -> impl Iterator<Item = Self> {
        Hero::ALL
            .into_iter()
            .map(|hero| Self::Hero(hero, Style::Sabre))
            .chain([
                Self::Goblin,
                Self::Archer,
                Self::Shaman,
                Self::Dragon,
                Self::Bloat,
                Self::Grub,
                Self::Leech,
                Self::Moth,
                Self::GreatMoth,
                Self::Heart,
                Self::Keeper,
                Self::Snuffer,
                Self::Faceless,
                Self::Horse,
                Self::Wolf,
                Self::Cub,
            ])
            .chain(NpcId::ALL.iter().copied().map(Self::Townsfolk))
    }

    /// Of who is not a player, nor a guest of the masquerade.
    pub fn of_enemy(kind: ActorKind) -> Option<Self> {
        Some(match kind {
            ActorKind::Goblin => Self::Goblin,
            ActorKind::Archer => Self::Archer,
            ActorKind::Shaman => Self::Shaman,
            ActorKind::Dragon => Self::Dragon,
            ActorKind::Bloat => Self::Bloat,
            ActorKind::Grub => Self::Grub,
            ActorKind::Leech => Self::Leech,
            ActorKind::Moth => Self::Moth,
            ActorKind::GreatMoth => Self::GreatMoth,
            ActorKind::Heart => Self::Heart,
            ActorKind::Keeper => Self::Keeper,
            ActorKind::Snuffer => Self::Snuffer,
            ActorKind::Faceless => Self::Faceless,
            _ => return None,
        })
    }

    pub fn of_animal(animal: ItemId) -> Option<Self> {
        Some(match animal {
            ItemId::Horse => Self::Horse,
            ItemId::FrostWolf => Self::Wolf,
            ItemId::VharokCub => Self::Cub,
            _ => return None,
        })
    }

    pub fn file(self) -> &'static str {
        match self {
            Self::Hero(hero, _) | Self::Rider(hero) => match hero {
                Hero::Tank => "tank",
                Hero::Fire => "fire",
                Hero::Holy => "holy",
                Hero::Arcane => "arcane",
            },
            Self::Goblin => "goblin",
            Self::Archer => "goblin-archer",
            Self::Shaman => "goblin-shaman",
            Self::Dragon => "dragon",
            Self::Bloat => "bloat",
            Self::Grub => "grub",
            Self::Leech => "leech",
            Self::Moth => "moth",
            Self::GreatMoth => "great-moth",
            Self::Heart => "heart",
            Self::Keeper => "keeper",
            Self::Snuffer => "snuffer",
            Self::Faceless => "faceless",
            Self::Horse => "horse",
            Self::Wolf => "frost-wolf",
            Self::Cub => "vharok-cub",
            Self::Townsfolk(npc) => match npc {
                NpcId::Crafter => "crafter",
                NpcId::FreeCrafter => "free-crafter",
                NpcId::DungeonGuide => "dungeon-guide",
                NpcId::Merchant => "merchant",
                NpcId::GateMerchant => "gate-merchant",
                NpcId::Smuggler => "smuggler",
                NpcId::Stableman => "stableman",
                NpcId::RuneMerchant => "rune-merchant",
                NpcId::RuneKeeper => "rune-keeper",
                NpcId::Repairer => "repairer",
            },
        }
    }

    /// How many movements its file has.
    pub fn clips(self) -> usize {
        match self {
            Self::Hero(..) | Self::Rider(_) => 25,
            Self::Dragon => 9,
            Self::Horse | Self::Wolf => 4,
            Self::Townsfolk(_) => 1,
            _ => 6,
        }
    }

    fn moves(self) -> Moves {
        match self {
            Self::Hero(_, Style::Greatsword) => {
                Moves::six(0, [2.4, 0.6, 1.05, 1.0, 0.42, 1.3], [0.5, 0.44])
            }
            Self::Hero(_, Style::Sabre) => {
                Moves::six(6, [2.4, 0.52, 0.78, 0.8, 0.42, 1.3], [0.32, 0.36])
            }
            Self::Hero(_, Style::Staff) => {
                Moves::six(12, [2.4, 0.6, 0.95, 1.0, 0.42, 1.3], [0.42, 0.42])
            }
            Self::Hero(_, Style::Bow) => {
                Moves::six(18, [2.4, 0.54, 0.9, 1.0, 0.42, 1.3], [0.56, 0.6])
            }
            Self::Rider(_) => Moves::only(Clip(24, 1.0)),
            Self::Goblin => Moves::six(0, [2.4, 0.5, 0.9, 1.0, 0.42, 1.15], [0.44, 0.42]),
            Self::Archer => Moves::six(0, [2.4, 0.48, 0.9, 1.0, 0.42, 1.15], [0.56, 0.6]),
            Self::Shaman => Moves::six(0, [2.4, 0.56, 0.95, 1.1, 0.42, 1.15], [0.42, 0.42]),
            Self::Dragon => Moves {
                idle: Clip(0, 3.2),
                run: Clip(1, 1.2),
                weapon: Blow(Clip(2, 1.05), 0.44),
                spell: Blow(Clip(5, 1.4), 0.84),
                breath: Some(Blow(Clip(3, 1.6), 0.86)),
                tail: Some(Blow(Clip(4, 1.5), 0.84)),
                stomp: Some(Blow(Clip(5, 1.4), 0.84)),
                wings: Some(Blow(Clip(6, 1.7), 0.6)),
                hit: Some(Clip(7, 0.6)),
                death: Some(Clip(8, 2.6)),
                keeps_spell: false,
            },
            Self::Bloat => Moves::six(0, [2.0, 0.8, 0.95, 1.05, 0.42, 0.9], [0.42, 0.52]),
            Self::Grub => Moves::six(0, [1.6, 0.44, 0.8, 0.95, 0.4, 0.9], [0.36, 0.55]),
            Self::Leech => Moves::six(0, [2.0, 0.7, 0.95, 1.3, 0.42, 0.95], [0.4, 0.38]).keeping(),
            Self::Moth => Moves::six(0, [1.6, 0.36, 0.8, 0.87, 0.44, 0.9], [0.4, 0.4]).keeping(),
            Self::GreatMoth => {
                Moves::six(0, [2.4, 0.88, 1.2, 1.3, 0.44, 2.2], [0.6, 0.6]).keeping()
            }
            Self::Heart => Moves::six(0, [1.2, 1.2, 1.0, 2.1, 0.45, 2.4], [0.42, 1.4]),
            Self::Keeper => Moves::six(0, [2.4, 0.8, 1.1, 1.1, 0.42, 0.95], [0.5, 0.5]),
            Self::Snuffer => Moves::six(0, [2.4, 0.5, 0.9, 1.05, 0.42, 0.95], [0.42, 0.46]),
            Self::Faceless => Moves::six(0, [2.4, 0.62, 0.8, 1.15, 0.42, 2.3], [0.32, 0.5]),
            Self::Horse => Moves::animal(0.68, 0.95, 0.6),
            Self::Wolf => Moves::animal(0.62, 0.8, 0.4),
            Self::Cub => Moves {
                breath: Some(Blow(Clip(3, 1.1), 0.5)),
                wings: Some(Blow(Clip(4, 1.2), 0.4)),
                hit: Some(Clip(5, 0.45)),
                ..Moves::animal(0.64, 0.8, 0.4)
            },
            Self::Townsfolk(_) => Moves::only(Clip(0, 2.4)),
        }
    }

    /// Which movement shows an act, and at which second.
    pub fn pose(self, act: Act) -> (usize, f32) {
        let moves = self.moves();
        let still = |clock: f32| {
            let Clip(it, long) = moves.idle;
            (it, clock.rem_euclid(long))
        };
        let end = |Clip(it, long): Clip, at: f32| (it, at.clamp(0.0, long - 0.01));
        match act {
            Act::Idle(clock) => still(clock),
            Act::Run(cycle) => {
                let Clip(it, long) = moves.run;
                (it, cycle.rem_euclid(1.0) * long)
            }
            Act::Ready { kind, part } => {
                let Blow(Clip(it, _), at) = moves.blow(kind);
                (it, part.clamp(0.0, 1.0) * at)
            }
            Act::Released { kind, since } => {
                let Blow(clip, at) = moves.blow(kind);
                end(clip, at - SUDDEN + since * (1.0 + SUDDEN))
            }
            Act::Held { kind, since } => {
                let Blow(clip, at) = moves.blow(kind);
                let is_kept = match kind {
                    Gesture::Breath => true,
                    Gesture::Spell | Gesture::Wings => moves.keeps_spell,
                    _ => false,
                };
                let part = if is_kept {
                    (clip.1 - at).max(TREMBLE)
                } else {
                    TREMBLE
                };
                let pace = (0.9 / part).min(9.0);
                end(clip, at + part * (since * pace).sin().abs())
            }
            Act::Hurt(part) => match moves.hit {
                Some(Clip(it, long)) => (it, part.clamp(0.0, 1.0) * long),
                None => still(0.0),
            },
            Act::Dead(since) => match moves.death {
                Some(clip) => end(clip, since),
                None => still(0.0),
            },
        }
    }
}

/// What a person holds, by its file.
pub fn weapon(id: ItemId) -> Option<(&'static str, Style)> {
    Some(match id {
        ItemId::RunicFlamberge | ItemId::RunicFlamberge2 | ItemId::RunicFlamberge3 => {
            ("flamberge", Style::Greatsword)
        }
        ItemId::RunicSabre | ItemId::RunicSabre2 | ItemId::RunicSabre3 => ("sabre", Style::Sabre),
        ItemId::RunicRod | ItemId::RunicRod2 | ItemId::RunicRod3 => ("rod", Style::Staff),
        ItemId::RunicCrook | ItemId::RunicCrook2 | ItemId::RunicCrook3 => ("crook", Style::Staff),
        ItemId::RunicLongbow | ItemId::RunicLongbow2 | ItemId::RunicLongbow3 => {
            ("longbow", Style::Bow)
        }
        ItemId::RunicRecurve | ItemId::RunicRecurve2 | ItemId::RunicRecurve3 => {
            ("recurve", Style::Bow)
        }
        _ => return None,
    })
}

/// Files of what is held.
pub const WEAPONS: [&str; 6] = ["flamberge", "sabre", "rod", "crook", "longbow", "recurve"];

#[cfg(test)]
mod tests {
    use super::*;

    const STYLES: [Style; 4] = [Style::Greatsword, Style::Sabre, Style::Staff, Style::Bow];

    #[test]
    fn the_blow_of_a_movement_is_seen_when_it_lands() {
        let heroes = STYLES.map(|style| Shape::Hero(Hero::Tank, style));
        let others = [Shape::Goblin, Shape::Archer, Shape::Shaman, Shape::Dragon];
        for shape in heroes.into_iter().chain(others) {
            for kind in [Gesture::Weapon, Gesture::Spell] {
                let Blow(Clip(it, _), blow) = shape.moves().blow(kind);
                assert_eq!(shape.pose(Act::Ready { kind, part: 1.0 }), (it, blow));
                let (_, after) = shape.pose(Act::Released { kind, since: 0.15 });
                assert!((after - blow).abs() < 0.06, "{shape:?} {after} {blow}");
            }
        }
    }

    #[test]
    fn a_rune_makes_the_role() {
        assert_eq!(Hero::of(Some(Rune::Stone), Style::Staff), Hero::Tank);
        assert_eq!(Hero::of(Some(Rune::Arcane), Style::Bow), Hero::Arcane);
        assert_eq!(Hero::of(None, Style::Staff), Hero::Holy);
    }

    /// The names of the movements in a file, and their seconds.
    fn movements(file: &str) -> Vec<(String, f32)> {
        let folder = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../apps/client/assets/models"
        );
        let bytes = std::fs::read(format!("{folder}/{file}.glb")).unwrap();
        let long = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
        let json: serde_json::Value = serde_json::from_slice(&bytes[20..20 + long]).unwrap();
        let end = |sampler: &serde_json::Value| {
            let input = sampler["input"].as_u64().unwrap() as usize;
            json["accessors"][input]["max"][0].as_f64().unwrap() as f32
        };
        json["animations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|it| {
                let samplers = it["samplers"].as_array().unwrap();
                let long = samplers.iter().map(end).fold(0.0, f32::max);
                (it["name"].as_str().unwrap().to_owned(), long)
            })
            .collect()
    }

    #[test]
    fn the_files_have_the_movements_that_are_asked() {
        for shape in Shape::all() {
            let found = movements(shape.file());
            assert_eq!(found.len(), shape.clips(), "{shape:?}");
            let shapes = match shape {
                Shape::Hero(hero, _) => {
                    let mut all = STYLES.map(|style| Shape::Hero(hero, style)).to_vec();
                    all.push(Shape::Rider(hero));
                    all
                }
                _ => vec![shape],
            };
            for shape in shapes {
                let moves = shape.moves();
                let check = |clip: Option<Clip>, names: &[&str]| {
                    let Some(Clip(it, long)) = clip else { return };
                    let (name, real) = &found[it];
                    let is_right = names.iter().any(|wanted| name.ends_with(wanted));
                    assert!(is_right, "{shape:?} {name} is not {names:?}");
                    assert!((real - long).abs() < 0.02, "{shape:?} {name} {real} {long}");
                };
                let of = |blow: Option<Blow>| blow.map(|Blow(clip, _)| clip);
                check(Some(moves.idle), &["idle", "ride"]);
                check(Some(moves.run), &["run", "walk", "ride", "idle"]);
                check(moves.hit, &["hit", "hurt"]);
                check(moves.death, &["death"]);
                check(of(moves.breath), &["breath"]);
                check(of(moves.tail), &["tail"]);
                check(of(moves.stomp), &["stomp"]);
                check(of(moves.wings), &["wings"]);
                check(of(Some(moves.weapon)), &["attack", "bite", "ride", "idle"]);
            }
        }
    }
}
