use std::time::Duration;

use bevy::prelude::*;

use super::*;
use crate::{
    combat::{definition::Dose, spells::StatusId, status::Giver},
    world::grid::Arena,
};

const FROM: Vec2 = Vec2::new(50.5, 50.5);
const FRAME: f32 = 1.0 / 60.0;
const SPEED: f32 = 4.0;
/// Frames between a command here and its effect on what the server tells.
const DELAY: usize = 6;
const LAG: f32 = DELAY as f32 * FRAME;

fn open() -> Map {
    let arena = Arena {
        center: Vec2::splat(300.5),
        radius: 14.0,
        chest: Vec2::splat(310.5),
        exits: [Vec2::splat(285.5); 2],
    };
    Map::open(FROM, arena)
}

fn moment(frame: usize) -> f64 {
    frame as f64 * f64::from(FRAME)
}

#[test]
fn a_constant_delay_never_pulls_back() {
    let map = open();
    let target = FROM + Vec2::X * 3.0;
    let mut ahead = Ahead::new(FROM, FROM, 0.0);
    ahead.head_to(&map, target, 0.0);
    let mut server = Mover::default();
    let (mut there, mut told) = (FROM, FROM);
    for frame in 1..150 {
        let now = moment(frame);
        if frame == DELAY {
            server.head_to(&map, there, target);
        }
        if server.is_moving() {
            server.advance(&mut there, SPEED, FRAME, |_, _| false);
        }
        // The server tells where it is every third step.
        if frame % 3 == 0 {
            told = there;
        }
        let before = ahead.at;
        ahead.walk(Some(SPEED), now, FRAME);
        assert!(ahead.agree(told, LAG, now, FRAME), "{frame}");
        assert!(
            ahead.at.x >= before.x - 0.005,
            "{frame}: {before} {}",
            ahead.at
        );
        if frame == 30 {
            assert!(ahead.at.x > told.x + 0.2, "{} {told}", ahead.at);
        }
    }
    assert!(ahead.is_done(told, LAG, moment(150)), "{} {told}", ahead.at);
}

#[test]
fn a_small_difference_is_absorbed() {
    let mut ahead = Ahead::new(FROM + Vec2::X * 0.5, FROM, 0.0);
    assert!(ahead.agree(FROM, LAG, moment(1), FRAME));
    // No jump: a part at a time.
    assert!(ahead.at.distance(FROM) > 0.3, "{}", ahead.at);
    for frame in 2..90 {
        ahead.walk(None, moment(frame), FRAME);
        assert!(ahead.agree(FROM, LAG, moment(frame), FRAME));
    }
    assert!(ahead.is_done(FROM, LAG, moment(90)), "{}", ahead.at);
}

#[test]
fn a_big_difference_is_for_the_server() {
    let mut ahead = Ahead::new(FROM, FROM, 0.0);
    assert!(!ahead.agree(FROM + Vec2::X * 3.0, LAG, moment(1), FRAME));
}

#[test]
fn a_server_that_stands_still_is_believed() {
    let map = open();
    let mut ahead = Ahead::new(FROM, FROM, 0.0);
    ahead.head_to(&map, FROM + Vec2::X * 8.0, 0.0);
    let gave_up = (1..60).find(|&frame| {
        ahead.walk(Some(SPEED), moment(frame), FRAME);
        !ahead.agree(FROM, LAG, moment(frame), FRAME)
    });
    let seconds = gave_up.expect("never gave up") as f32 * FRAME;
    assert!(seconds < LAG + QUIET + 3.0 * FRAME, "{seconds}");
}

#[test]
fn a_wall_stops_the_prediction_too() {
    let mut map = open();
    for y in 40..=60 {
        map.tile_mut(IVec2::new(52, y)).unwrap().block();
    }
    let mut ahead = Ahead::new(FROM, FROM, 0.0);
    ahead.head_to(&map, FROM + Vec2::X * 5.0, 0.0);
    for frame in 1..90 {
        ahead.walk(Some(SPEED), moment(frame), FRAME);
    }
    assert!(!ahead.mover.is_moving());
    assert!((51.6..51.8).contains(&ahead.at.x), "{}", ahead.at);
}

/// The drawing of one's own character, with the server standing where the test
/// puts it.
fn game() -> (App, Entity) {
    let mut app = App::new();
    app.insert_resource(Time::<()>::default())
        .insert_resource(open())
        .init_resource::<Prediction>()
        .add_message::<PlayerCommand>()
        .add_message::<CombatEvent>()
        .add_systems(Update, (follow_updates, predict).chain());
    let me = app
        .world_mut()
        .spawn((
            LocalPlayer,
            ActorKind::Player,
            Position(FROM),
            Facing(Vec2::X),
            Glide::still(FROM),
            Drawn(FROM),
            Statuses::default(),
            Sheet(ActorKind::Player.def().stats),
            Cooldowns::default(),
        ))
        .id();
    (app, me)
}

fn frames(app: &mut App, count: usize) {
    for _ in 0..count {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs_f32(FRAME));
        app.update();
    }
}

fn drawn(app: &App, me: Entity) -> Vec2 {
    app.world().get::<Drawn>(me).unwrap().0
}

fn walk_to(app: &mut App, target: Vec2) {
    app.world_mut().write_message(PlayerCommand::MoveTo(target));
}

#[test]
fn a_click_moves_and_turns_at_once_and_only_the_drawing() {
    let (mut app, me) = game();
    frames(&mut app, 1);
    walk_to(&mut app, FROM - Vec2::X * 4.0);
    frames(&mut app, 1);
    assert!(drawn(&app, me).x < FROM.x, "{}", drawn(&app, me));
    let facing = app.world().resource::<Prediction>().facing();
    let facing = facing.expect("turned at once");
    assert!(facing.distance(Vec2::NEG_X) < 0.001, "{facing}");
    assert_eq!(app.world().get::<Position>(me), Some(&Position(FROM)));
}

#[test]
fn a_stop_ends_exactly_where_the_server_is() {
    let (mut app, me) = game();
    frames(&mut app, 1);
    walk_to(&mut app, FROM + Vec2::X * 4.0);
    frames(&mut app, 8);
    assert!(drawn(&app, me).x > FROM.x + 0.3);
    app.world_mut().write_message(PlayerCommand::Stop);
    let there = FROM + Vec2::X * 0.3;
    app.world_mut().get_mut::<Position>(me).unwrap().0 = there;
    frames(&mut app, 90);
    assert_eq!(drawn(&app, me), there);
}

#[test]
fn a_stun_goes_back_to_the_server() {
    let (mut app, me) = game();
    frames(&mut app, 1);
    walk_to(&mut app, FROM + Vec2::X * 4.0);
    frames(&mut app, 8);
    let giver = Giver {
        author: me,
        cast: 0,
        damage: 1.0,
        healing: 1.0,
    };
    app.world_mut()
        .get_mut::<Statuses>(me)
        .unwrap()
        .apply(Dose::new(StatusId::Stunned.def()), giver);
    frames(&mut app, 8);
    assert!(drawn(&app, me).distance(FROM) < 0.001);
    // Nothing is predicted while stunned.
    walk_to(&mut app, FROM + Vec2::X * 4.0);
    frames(&mut app, 8);
    assert!(drawn(&app, me).distance(FROM) < 0.001);
}
