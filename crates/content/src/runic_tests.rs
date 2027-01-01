//! What makes a rune a role, checked on every spell of the weapons.

use super::*;
use crate::definition::{Dose, EffectKind, SpellDef};

const WEAPONS: [ItemId; 3] = [ItemId::RunicLongbow, ItemId::RunicSabre, ItemId::RunicRod];

/// The spells of the weapons, with what one of them opens on the ground.
fn runic_spells() -> impl Iterator<Item = SpellId> {
    SpellId::ALL.into_iter().filter(|spell| spell.is_runic())
}

/// The four versions of a spell, in the order Fire, Stone, Holy and Arcane.
fn versions(spell: SpellId) -> [&'static SpellDef; 4] {
    [Rune::Fire, Rune::Stone, Rune::Holy, Rune::Arcane].map(|rune| spell.runic_def(Some(rune)))
}

/// The statuses that a spell gives, with those of the arrows it changes.
fn doses_of(def: &SpellDef) -> Vec<Dose> {
    let mut found = Vec::new();
    for effect in def.effects() {
        if let EffectKind::Apply(dose) = effect.kind {
            found.push(dose);
            found.extend(dose.def.arrow_burst.and_then(|burst| burst.status));
        }
    }
    found
}

fn heals(def: &SpellDef) -> bool {
    def.effects()
        .any(|effect| matches!(effect.kind, EffectKind::Heal(_) | EffectKind::HealCaster(_)))
        || doses_of(def).iter().any(|dose| {
            dose.def
                .arrow_burst
                .is_some_and(|burst| burst.healing > 0.0)
        })
}

/// Damage of a spell on one enemy who takes all of it: ten arrows that burst,
/// and the circles that open under who stands still.
fn blows(spell: SpellId, rune: Option<Rune>) -> f32 {
    spell
        .runic_def(rune)
        .effects()
        .map(|effect| match effect.kind {
            EffectKind::Damage(amount) => amount,
            EffectKind::Raise(other) => blows(other, rune),
            EffectKind::Apply(dose) => dose
                .def
                .arrow_burst
                .map_or(0.0, |burst| burst.damage * f32::from(burst.shots)),
            _ => 0.0,
        })
        .sum()
}

#[test]
fn fire_is_the_one_that_hurts() {
    let mut wrong = Vec::new();
    for spell in runic_spells() {
        let fire = blows(spell, Some(Rune::Fire));
        assert!(fire > 0.0, "{}", spell.key());
        for rune in [Rune::Stone, Rune::Holy, Rune::Arcane] {
            let share = blows(spell, Some(rune)) / fire;
            if share > 0.45 {
                wrong.push((spell.key(), rune, share));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn each_rune_leaves_to_the_others_what_is_theirs() {
    for spell in runic_spells() {
        let key = spell.key();
        let [fire, stone, holy, arcane] = versions(spell);
        assert!(heals(holy), "{key}");
        for other in [fire, stone, arcane] {
            assert!(!heals(other), "{key}");
        }
        // Who heals and who protects take no freedom away, slows aside.
        for helper in [holy, arcane] {
            assert!(
                doses_of(helper).iter().all(|dose| !dose.def.is_control()),
                "{key}"
            );
        }
        // Stuns and silences last longer with Stone than with Fire.
        let longest = |def| {
            doses_of(def)
                .iter()
                .filter(|dose| dose.def.is_control())
                .map(|dose| dose.duration)
                .fold(0.0, f32::max)
        };
        let (short, long) = (longest(fire), longest(stone));
        assert!(short < long || short == 0.0, "{key}: {short} and {long}");
    }
}

#[test]
fn arcane_shields_in_every_weapon_and_stops_the_stuns() {
    for weapon in WEAPONS {
        for group in weapon.def().spells {
            assert!(
                group.iter().any(|spell| {
                    doses_of(spell.runic_def(Some(Rune::Arcane)))
                        .iter()
                        .any(|dose| dose.def.is_shield())
                }),
                "{}",
                weapon.key()
            );
        }
    }
    let ward = StatusId::ArcaneWard.def();
    assert!(ward.is_shield());
    assert_eq!(ward.immune_to, [definition::Control::Stun]);
}

/// Everything at once, three Q and six blows of the weapon: seven seconds or so.
#[test]
fn a_whole_combo_with_the_best_gear_is_about_three_thousand() {
    let worn = [
        ItemId::PlateHelmet3,
        ItemId::PlateArmor3,
        ItemId::PlateBoots3,
    ];
    let clothes: f32 = worn.iter().map(|item| item.def().stats.damage).sum();
    for weapon in [
        ItemId::RunicLongbow3,
        ItemId::RunicSabre3,
        ItemId::RunicRod3,
    ] {
        let def = weapon.def();
        let best = |group: usize| {
            def.spells[group]
                .iter()
                .map(|spell| blows(*spell, Some(Rune::Fire)))
                .fold(0.0, f32::max)
        };
        let attack = def.attack.expect("a weapon").damage;
        // Of the two Q, the one without a cooldown of its own.
        let primary = blows(def.spells[0][0], Some(Rune::Fire));
        let sum = primary * 3.0 + best(1) + best(2) + attack * 6.0;
        let total = sum * (1.0 + def.stats.damage + clothes);
        assert!(
            (2500.0..=3400.0).contains(&total),
            "{}: {total}",
            weapon.key()
        );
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
fn there_are_three_weapons_with_five_spells_each() {
    assert_eq!(
        ItemId::ALL
            .into_iter()
            .filter(|item| item.is_runic())
            .count(),
        WEAPONS.len() * 3
    );
    let given: Vec<_> = WEAPONS
        .iter()
        .flat_map(|weapon| weapon.def().all_spells())
        .collect();
    assert_eq!(given.len(), 15);
    for spell in runic_spells() {
        // Only what another spell opens has no key.
        assert!(
            given.contains(&spell) || spell == SpellId::RunicArtCircle,
            "{}",
            spell.key()
        );
    }
}

#[test]
fn only_runic_spells_change_with_the_rune() {
    let spell = SpellId::RunicStrike;
    assert_eq!(spell.runic_def(None), spell.def());
    assert_eq!(
        spell.runic_def(Some(Rune::Arcane)).look,
        definition::Look::Arcane
    );
    assert!(!SpellId::Slash.is_runic());
    assert_eq!(
        SpellId::Slash.runic_def(Some(Rune::Fire)),
        SpellId::Slash.def()
    );
}

#[test]
fn ten_arrows_burst_with_every_rune() {
    let spell = SpellId::RunicExplosiveArrows;
    for def in versions(spell).into_iter().chain([spell.def()]) {
        let bursts: Vec<_> = doses_of(def)
            .iter()
            .filter_map(|dose| dose.def.arrow_burst)
            .collect();
        assert_eq!(bursts.len(), 1);
        assert_eq!((bursts[0].shots, bursts[0].radius), (10, 5.0));
    }
}
