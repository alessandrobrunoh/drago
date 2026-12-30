//! What the game is made of: spells, statuses, items, characters, the people of
//! the city, its markets, the dungeons with their maps and the commands of the
//! chat.
//!
//! Each one is a struct with an attribute that holds its values:
//!
//! ```ignore
//! #[item(
//!     key = "runic_sabre",
//!     name = "Sciabola",
//!     tier = 1,
//!     slot = Weapon,
//!     attack = melee(Physical, 39.0, 1.0).reaching(3.0),
//!     penetration = 0.1,
//!     spells = [[RunicSlice, RunicThrust], [RunicFlank], [RunicDance]],
//! )]
//! pub struct RunicSabre {}
//! ```
//!
//! What data cannot say goes in an `impl Action` next to the spell: see
//! [`definition::Action`].
//!
//! To add one: a new file, and its `pub mod` line in the `mod.rs` of the folder.
//! The build then asks for whatever else is missing, such as sounds and pictures.
//! The names that can be used in an attribute are in [`prelude`].

pub mod actors;
pub mod categories;
pub mod commands;
pub mod definition;
pub mod dungeons;
pub mod items;
pub mod markets;
pub mod npcs;
pub mod prelude;
pub mod runes;
pub mod spells;
pub mod statuses;

include!(concat!(env!("OUT_DIR"), "/catalog.rs"));

/// A struct with one of the attributes of `drago-macros`.
pub trait Entry {
    type Def: 'static;
    const DEF: &'static Self::Def;
}

/// Changes with any value of the content. Client and server compare it, because
/// each one computes times and areas on its own.
pub fn fingerprint() -> u64 {
    let spells = SpellId::ALL.map(|id| (id.key(), id.def()));
    let statuses = StatusId::ALL.map(|id| (id.key(), id.def()));
    let items = ItemId::ALL.map(|id| (id.key(), id.def()));
    let categories = CategoryId::ALL.map(|id| (id.key(), id.def()));
    let runes = Rune::ALL.map(|id| (id.key(), id.def()));
    let actors = ActorKind::ALL.map(|id| (id.key(), id.def()));
    let npcs = NpcId::ALL.map(|id| (id.key(), id.def()));
    let markets = MarketId::ALL.map(|id| (id.key(), id.def()));
    let dungeons = DungeonId::ALL.map(|id| (id.key(), id.def()));
    let maps = MapId::ALL.map(|id| (id.key(), id.def()));
    let commands = CommandId::ALL.map(|id| (id.key(), id.def()));
    let text = format!(
        "{spells:?}{statuses:?}{items:?}{categories:?}{runes:?}{actors:?}{npcs:?}{markets:?}{dungeons:?}{maps:?}{commands:?}"
    );
    // FNV-1a: the same on every system.
    text.bytes().fold(0xCBF2_9CE4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3)
    })
}

#[cfg(test)]
mod runic_tests {
    use super::*;
    use crate::definition::{Dose, EffectKind, SpellDef};

    /// The Q of the weapons, which must be enough to fight alone.
    const PRIMARY: [SpellId; 6] = [
        SpellId::RunicSlice,
        SpellId::RunicThrust,
        SpellId::RunicArrow,
        SpellId::RunicRunningShot,
        SpellId::RunicOrb,
        SpellId::RunicSpark,
    ];

    fn runic_spells() -> impl Iterator<Item = SpellId> {
        SpellId::ALL.into_iter().filter(|spell| spell.is_runic())
    }

    /// All that a spell does, with what stays on the ground.
    fn kinds(def: &SpellDef) -> Vec<EffectKind> {
        let trail = def.trail.into_iter().flat_map(|trail| trail.effects);
        def.effects()
            .chain(trail)
            .map(|effect| effect.kind)
            .collect()
    }

    /// The statuses that a spell gives, with those of the arrows it changes.
    fn doses_of(def: &SpellDef) -> Vec<Dose> {
        let mut found = Vec::new();
        for kind in kinds(def) {
            if let EffectKind::Apply(dose)
            | EffectKind::ApplyAfterHits { dose, .. }
            | EffectKind::ApplyOnRecast { dose, .. } = kind
            {
                found.push(dose);
                found.extend(dose.def.arrow_burst.and_then(|burst| burst.status));
            }
        }
        found
    }

    fn heals(def: &SpellDef) -> bool {
        let is_heal =
            |kind: &EffectKind| matches!(kind, EffectKind::Heal(_) | EffectKind::HealCaster(_));
        kinds(def).iter().any(is_heal)
            || doses_of(def).iter().any(|dose| {
                dose.def.tick.iter().any(|effect| is_heal(&effect.kind))
                    || dose.def.attack_heal > 0.0
                    || dose.def.primary_heal > 0.0
                    || dose
                        .def
                        .arrow_burst
                        .is_some_and(|burst| burst.healing > 0.0)
            })
    }

    fn shields(def: &SpellDef) -> bool {
        kinds(def)
            .iter()
            .any(|kind| matches!(kind, EffectKind::ShieldPerTarget { .. }))
            || doses_of(def).iter().any(|dose| dose.shield > 0.0)
    }

    /// Whether it takes freedom from someone, slows included.
    fn controls(def: &SpellDef) -> bool {
        kinds(def).iter().any(|kind| {
            matches!(
                kind,
                EffectKind::Push(_)
                    | EffectKind::Pull(_)
                    | EffectKind::PullToPoint(_)
                    | EffectKind::PullToCenter(_)
                    | EffectKind::Repel(_)
                    | EffectKind::DenyPassage
            )
        }) || doses_of(def)
            .iter()
            .any(|dose| dose.def.controls().next().is_some())
    }

    /// Damage of the blows on one target. The torch counts, because it is most
    /// of its trap. The other burning, what is only for who already burns and
    /// the trail do not.
    fn blows(def: &SpellDef) -> f32 {
        let torch = StatusId::RunicTorch.def();
        def.effects()
            .map(|effect| match effect.kind {
                EffectKind::Damage(amount) => amount,
                EffectKind::Apply(dose) if dose.def == torch => {
                    let tick: f32 = torch
                        .tick
                        .iter()
                        .map(|effect| match effect.kind {
                            EffectKind::Damage(amount) => amount,
                            _ => 0.0,
                        })
                        .sum();
                    tick * dose.duration / torch.every
                }
                _ => 0.0,
            })
            .sum()
    }

    #[test]
    fn each_rune_hurts_as_much_as_its_role() {
        // Least and most, compared with Fire: for the Q, then for W and E.
        let shares = [
            (Rune::Stone, (0.55, 0.65), (0.35, 0.5)),
            (Rune::Holy, (0.4, 0.5), (0.2, 0.35)),
            (Rune::Arcane, (0.45, 0.55), (0.25, 0.4)),
        ];
        let mut wrong = Vec::new();
        for spell in runic_spells() {
            let fire = blows(spell.runic_def(Some(Rune::Fire)));
            let is_primary = PRIMARY.contains(&spell);
            for (rune, primary, other) in shares {
                let damage = blows(spell.runic_def(Some(rune)));
                // A W or an E may give up all its damage to do something else.
                if damage == 0.0 && !is_primary {
                    continue;
                }
                let (least, most) = if is_primary { primary } else { other };
                let share = damage / fire;
                if !(least..=most).contains(&share) {
                    wrong.push((spell.key(), rune, share));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:?}");
    }

    #[test]
    fn each_rune_leaves_to_the_others_what_is_theirs() {
        // They stun or pull by their nature.
        let is_control =
            |spell: SpellId| matches!(spell, SpellId::RunicGrip | SpellId::RunicTidalPull);
        for spell in runic_spells() {
            let [fire, stone, holy, arcane] = [Rune::Fire, Rune::Stone, Rune::Holy, Rune::Arcane]
                .map(|rune| spell.runic_def(Some(rune)));
            let key = spell.key();
            assert!(!heals(fire) && !shields(fire), "{key}");
            assert!(is_control(spell) || !controls(fire), "{key}");
            assert!(!heals(stone), "{key}");
            assert!(is_control(spell) || !controls(holy), "{key}");
            assert!(!heals(arcane), "{key}");
            assert!(doses_of(arcane).iter().all(|dose| !dose.def.stun), "{key}");
        }
    }

    #[test]
    fn rune_items_round_trip_without_marking_weapons_as_runes() {
        assert_eq!(Rune::ALL.len(), 4);
        for rune in Rune::ALL {
            assert_eq!(Rune::from_item(rune.item()), Some(rune));
            assert!(!rune.item().is_runic());
        }

        assert_eq!(Rune::from_item(ItemId::RunicSabre), None);
        assert_eq!(Rune::from_item(ItemId::WoodenSword), None);
    }

    #[test]
    fn runic_weapon_tiers_and_spell_catalog_are_complete() {
        let weapons = [
            ItemId::RunicSabre,
            ItemId::RunicSabre2,
            ItemId::RunicSabre3,
            ItemId::RunicFlamberge,
            ItemId::RunicFlamberge2,
            ItemId::RunicFlamberge3,
            ItemId::RunicRecurve,
            ItemId::RunicRecurve2,
            ItemId::RunicRecurve3,
            ItemId::RunicLongbow,
            ItemId::RunicLongbow2,
            ItemId::RunicLongbow3,
            ItemId::RunicCrook,
            ItemId::RunicCrook2,
            ItemId::RunicCrook3,
            ItemId::RunicRod,
            ItemId::RunicRod2,
            ItemId::RunicRod3,
        ];
        assert!(weapons.into_iter().all(ItemId::is_runic));
        assert_eq!(
            ItemId::RunicSabre.def().category,
            Some(CategoryId::RunicSabres)
        );
        assert_eq!(
            ItemId::RunicRecurve.def().category,
            Some(CategoryId::RunicBows)
        );
        assert_eq!(
            ItemId::RunicRod.def().category,
            Some(CategoryId::RunicStaves)
        );
        assert_eq!(
            SpellId::ALL
                .into_iter()
                .filter(|spell| spell.is_runic())
                .count(),
            25
        );
    }

    #[test]
    fn runic_definitions_keep_plain_fallback_and_share_caps() {
        let spell = SpellId::RunicSlice;
        let plain = spell.runic_def(None);
        let fire = spell.runic_def(Some(Rune::Fire));
        let stone = spell.runic_def(Some(Rune::Stone));
        let holy = spell.runic_def(Some(Rune::Holy));
        let arcane = spell.runic_def(Some(Rune::Arcane));

        assert_eq!(spell.runic_cap(), 5);
        assert_eq!(plain.max_targets, fire.max_targets);
        assert_eq!(fire.max_targets, stone.max_targets);
        assert_eq!(stone.max_targets, holy.max_targets);
        assert_eq!(holy.max_targets, arcane.max_targets);
        assert_ne!(plain.steps[0].effects, fire.steps[0].effects);
        assert_ne!(fire.steps[0].effects, stone.steps[0].effects);
        assert_ne!(stone.steps[0].effects, holy.steps[0].effects);
        assert_ne!(holy.steps[0].effects, arcane.steps[0].effects);
        assert_eq!(arcane.look, crate::definition::Look::Arcane);
        assert!(!SpellId::Slash.is_runic());
        assert_eq!(
            SpellId::Slash.runic_def(Some(Rune::Fire)),
            SpellId::Slash.def()
        );
    }

    #[test]
    fn rune_variants_keep_the_same_geometry_and_timing() {
        for spell in SpellId::ALL.into_iter().filter(|spell| spell.is_runic()) {
            let plain = spell.runic_def(None);
            for rune in Rune::ALL {
                let variant = spell.runic_def(Some(rune));
                assert_eq!(variant.range, plain.range, "{}", spell.key());
                assert_eq!(variant.targeting, plain.targeting, "{}", spell.key());
                assert_eq!(variant.delivery, plain.delivery, "{}", spell.key());
                assert_eq!(variant.cast_time, plain.cast_time, "{}", spell.key());
                assert_eq!(variant.cooldown, plain.cooldown, "{}", spell.key());
                assert_eq!(variant.max_targets, plain.max_targets, "{}", spell.key());
                // Stone's Circle gathers once instead of pulsing.
                if (spell, rune) != (SpellId::RunicCircle, Rune::Stone) {
                    assert_eq!(variant.steps.len(), plain.steps.len(), "{}", spell.key());
                }
                for (step, plain_step) in variant.steps.iter().zip(plain.steps) {
                    assert_eq!(step.at, plain_step.at, "{}", spell.key());
                    assert_eq!(step.shape, plain_step.shape, "{}", spell.key());
                    assert_eq!(step.offset, plain_step.offset, "{}", spell.key());
                    assert_eq!(step.aim_offset, plain_step.aim_offset, "{}", spell.key());
                }
                // The arcane corridor stays for twice as long.
                let longer = if (spell, rune) == (SpellId::RunicCataclysm, Rune::Arcane) {
                    2.0
                } else {
                    1.0
                };
                assert_eq!(
                    variant.trail.map(|trail| {
                        (
                            trail.origin,
                            trail.shape,
                            trail.offset,
                            trail.follows_caster,
                            trail.duration,
                            trail.every,
                        )
                    }),
                    plain.trail.map(|trail| {
                        (
                            trail.origin,
                            trail.shape,
                            trail.offset,
                            trail.follows_caster,
                            trail.duration * longer,
                            trail.every,
                        )
                    }),
                    "{}",
                    spell.key()
                );
            }
        }
    }

    #[test]
    fn runic_explosive_payloads_are_distinct() {
        let fire = StatusId::RunicFireExplosive
            .def()
            .arrow_burst
            .expect("Fire has an arrow burst");
        let stone = StatusId::RunicStoneExplosive
            .def()
            .arrow_burst
            .expect("Stone has an arrow burst");
        let holy = StatusId::RunicHolyExplosive
            .def()
            .arrow_burst
            .expect("Holy has an arrow burst");
        let arcane = StatusId::RunicArcaneExplosive
            .def()
            .arrow_burst
            .expect("Arcane has an arrow burst");

        assert_eq!((fire.radius, fire.bonus, fire.share), (2.0, 0.2, 0.5));
        assert_eq!((stone.damage, stone.healing), (15.0, 0.0));
        assert_eq!(
            stone.status,
            Some(Dose::new(StatusId::Hampered.def()).lasting(1.0))
        );
        assert_eq!((holy.damage, holy.healing), (0.0, 15.0));
        assert_eq!((arcane.damage, arcane.healing), (10.0, 0.0));
        assert_eq!(arcane.status, Some(Dose::new(StatusId::ArcaneMark.def())));
    }

    #[test]
    fn runic_torch_has_its_own_aura() {
        let torch = StatusId::RunicTorch.def();
        assert_eq!(torch.aura_radius, 2.0);
        assert_eq!(torch.aura_every, 1.0);
        assert_eq!(torch.duration, 4.0);
        assert_eq!(torch.aura_tick.len(), 1);
    }
}
