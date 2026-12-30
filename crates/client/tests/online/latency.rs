//! How long after a click the own character is seen to move and to turn, with
//! and without the prediction, over a slow line.
//!
//! `cargo test -p drago-client --test online latency -- --nocapture` prints the
//! numbers. In the game the click is read in the frame before, so both are
//! about one frame longer.

use std::{
    f32::consts::FRAC_PI_4,
    time::{Duration, Instant},
};

use bevy::prelude::*;
use drago_client::{
    actors::{Facing, Position, player::PlayerCommand},
    render::{
        Drawn, Glide,
        predict::{Prediction, add_prediction},
        sprites::{OWN_TURN, TURN, turn_towards},
    },
};

use crate::network::{Network, START};

/// Time from a click behind one's back to the first movement and to the first
/// change of view.
fn answer(one_way: Duration, is_on: bool) -> (Duration, Duration) {
    let mut net = Network::with_delay(one_way);
    let anna = net.join(1, START);
    let me = net.people[anna].me().unwrap();
    let at = net.people[anna].get::<Position>(me).unwrap().0;
    let app = &mut net.people[anna].0;
    add_prediction(app);
    app.world_mut()
        .entity_mut(me)
        .insert((Glide::still(at), Drawn(at)));
    app.world_mut().resource_mut::<Prediction>().is_on = is_on;
    // The ping settles.
    net.seconds(3.0);

    let facing = net.people[anna].get::<Facing>(me).unwrap().0;
    let from = net.people[anna].get::<Drawn>(me).unwrap().0;
    let mut heading = facing.to_angle();
    let first = (heading / FRAC_PI_4).round().rem_euclid(8.0) as usize;
    let mut view = first;
    // The turn of the drawing as it was, and as it is for one's own character.
    let rate = if is_on { OWN_TURN } else { TURN };

    net.people[anna].order(PlayerCommand::MoveTo(from - facing * 4.0));
    let start = Instant::now();
    let mut last = start;
    let (mut moved, mut turned) = (None, None);
    net.until("the character moves and turns", |net| {
        let person = &mut net.people[anna];
        let seconds = last.elapsed().as_secs_f32();
        last = Instant::now();
        let predicted = person.0.world().resource::<Prediction>().facing();
        let told = person.get::<Facing>(me).unwrap().0;
        (heading, view) = turn_towards(heading, view, predicted.unwrap_or(told), rate, seconds);
        if moved.is_none() && person.get::<Drawn>(me).unwrap().0.distance(from) > 0.005 {
            moved = Some(start.elapsed());
        }
        if turned.is_none() && view != first {
            turned = Some(start.elapsed());
        }
        moved.is_some() && turned.is_some()
    });
    (moved.unwrap(), turned.unwrap())
}

#[test]
fn the_own_character_answers_before_the_server() {
    for one_way in [15, 60].map(Duration::from_millis) {
        let before = answer(one_way, false);
        let after = answer(one_way, true);
        let ping = 2 * one_way.as_millis();
        println!(
            "ping {ping} ms, without prediction: moves after {:?}, turns after {:?}",
            before.0, before.1
        );
        println!(
            "ping {ping} ms, with prediction: moves after {:?}, turns after {:?}",
            after.0, after.1
        );
        assert!(after.0 < before.0, "{after:?} {before:?}");
        assert!(after.1 < before.1, "{after:?} {before:?}");
    }
}
