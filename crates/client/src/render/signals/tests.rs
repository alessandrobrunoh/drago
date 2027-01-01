use bevy::prelude::*;

use super::{
    Bar,
    warnings::{Coming, DANGER, RING, add_preview, circle, zone_color},
};
use crate::{
    actors::ActorKind,
    combat::{
        cast::{Aim, Casting, Channeling, lock_aim, step_area},
        definition::{Delivery, Motion, Shape, Side},
        projectile,
        shapes::Area,
        spells::SpellId,
    },
};

#[test]
fn warnings_match_every_spell() {
    let from = Vec2::splat(20.0);
    let point = from + Vec2::Y * 4.0;
    for spell in SpellId::ALL {
        let def = spell.def();
        let aim = lock_aim(
            def,
            from,
            Vec2::X,
            Aim {
                point,
                second_point: None,
                unit: None,
            },
        );
        let coming = Coming {
            def,
            rune: None,
            aim: &aim,
            caster: from,
            unit: point,
            next_step: 0,
            elapsed: -def.cast_time,
            arrival: None,
        };
        let mut warnings = Vec::new();
        coming.add(&mut warnings, false, true);
        // The defences have their own colors.
        if def.affects(Side::Hostile) && zone_color(def).is_none() {
            assert!(warnings.iter().all(|signal| signal.color == DANGER));
        }
        let mut expected = Vec::new();
        let radius = ActorKind::Player.def().radius;
        match def.motion {
            Some(Motion::Blink { distance }) => {
                expected.push(circle(from + aim.direction * distance, radius));
            }
            Some(Motion::Dash { distance, .. }) => expected.push(Area {
                shape: Shape::Line {
                    length: distance,
                    width: 2.0 * radius,
                },
                origin: from,
                direction: aim.direction,
            }),
            // Where it jumps to is not shown.
            Some(Motion::Dodge { .. }) | None => {}
        }
        match def.delivery {
            Delivery::Projectile { count, width, .. } => {
                assert_eq!(warnings.len(), usize::from(count));
                for direction in projectile::directions(def, aim.direction) {
                    expected.push(Area {
                        shape: Shape::Line {
                            length: def.range,
                            width,
                        },
                        origin: from,
                        direction,
                    });
                }
            }
            // It is drawn by who knows what shelters from it.
            Delivery::Wave { .. } => {}
            Delivery::Area => {
                for step in def.steps {
                    // A step after a movement hits where the caster arrives.
                    let moved = match def.motion {
                        Some(Motion::Blink { distance }) => distance,
                        Some(Motion::Dash { distance, time }) => {
                            distance * (step.at / time).min(1.0)
                        }
                        Some(Motion::Dodge { .. }) | None => 0.0,
                    };
                    let caster = from + aim.direction * moved;
                    let mut area = step_area(def, step, &aim, caster, point);
                    match area.shape {
                        Shape::Contact => continue,
                        Shape::Unit => area.shape = Shape::Circle { radius: RING },
                        _ => {}
                    }
                    if !expected.contains(&area) {
                        expected.push(area);
                    }
                }
            }
        }
        let actual: Vec<_> = warnings.iter().map(|signal| signal.area).collect();
        assert_eq!(actual, expected, "{}", def.name);
    }
}

#[test]
fn fan_splits_once_and_each_missile_warns_only_ahead() {
    let def = SpellId::TripleArrow.def();
    let mut preview = Vec::new();
    add_preview(&mut preview, def, Vec2::ZERO, Vec2::X, None, None, None);
    assert_eq!(preview.len(), 3);
    let (speed, width) = projectile::flight(def).unwrap();
    for signal in preview {
        let direction = signal.area.direction;
        let aim = super::LockedAim {
            origin: Vec2::ZERO,
            direction,
            point: Vec2::X,
            unit: None,
        };
        let coming = Coming {
            def,
            rune: None,
            aim: &aim,
            caster: Vec2::Y,
            unit: Vec2::X,
            next_step: def.steps.len(),
            elapsed: 0.1,
            arrival: None,
        };
        let mut warnings = Vec::new();
        coming.add(&mut warnings, false, false);
        assert_eq!(warnings.len(), 1);
        assert_eq!(
            warnings[0].area,
            Area {
                shape: Shape::Line {
                    length: def.range - speed * 0.1,
                    width,
                },
                origin: direction * (speed * 0.1),
                direction,
            }
        );
    }
}

#[test]
fn a_channel_drains_its_bar_and_uninterruptible_spells_are_marked() {
    let mut channel = Channeling {
        spell: SpellId::RunicDance,
        rune: None,
        cast: 1,
        elapsed: 0.0,
    };
    let full = Bar::channel(&channel);
    assert_eq!(full.fraction, 1.0);
    assert_eq!(full.border, LinearRgba::BLACK);
    channel.elapsed = channel.spell.runic_def(channel.rune).channel / 2.0;
    assert_eq!(Bar::channel(&channel).fraction, 0.5);
    channel.elapsed *= 2.0;
    assert_eq!(Bar::channel(&channel).fraction, 0.0);

    let casting = |spell: SpellId| Casting {
        spell,
        rune: None,
        recast: 0,
        aim: super::LockedAim {
            origin: Vec2::ZERO,
            direction: Vec2::X,
            point: Vec2::X,
            unit: None,
        },
        elapsed: spell.def().cast_time / 4.0,
    };
    let cast = Bar::cast(&casting(SpellId::TripleArrow));
    assert_eq!(cast.fraction, 0.25);
    assert_ne!(cast.color, full.color);
    assert_eq!(cast.border, full.border);
    let stubborn = Bar::cast(&casting(SpellId::Rupture));
    assert_eq!(stubborn.border, LinearRgba::new(0.55, 0.55, 0.55, 1.0));
}
