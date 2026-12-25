use bevy::prelude::*;

use super::{Battle, Phase, Team};
use crate::config::BATTLE_POINTS;

#[test]
fn the_battle_ends_when_it_should() {
    let mut battle = Battle {
        phase: Phase::Fighting,
        clock: 10.0,
        ..default()
    };
    assert_eq!(battle.verdict([1, 1]), None);
    battle.lose(Team::Blue, BATTLE_POINTS - 1);
    assert_eq!(battle.verdict([1, 1]), None);
    // Nobody left on one side: points do not matter.
    assert_eq!(battle.verdict([1, 0]), Some(Some(Team::Blue)));
    assert_eq!(battle.verdict([0, 0]), Some(None));
    // Points never go below zero.
    battle.lose(Team::Blue, 10);
    assert_eq!(battle.points[0], 0);
    assert_eq!(battle.verdict([1, 1]), Some(Some(Team::Red)));
    battle.lose(Team::Red, BATTLE_POINTS);
    assert_eq!(battle.verdict([1, 1]), Some(None));

    let mut late = Battle {
        phase: Phase::Fighting,
        clock: 0.0,
        ..default()
    };
    assert_eq!(late.verdict([1, 1]), Some(None));
    late.lose(Team::Red, 1);
    assert_eq!(late.verdict([1, 1]), Some(Some(Team::Blue)));
}
