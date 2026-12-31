//! A button to keep pressed: a distracted click must not destroy a rune.

use bevy::prelude::*;

use crate::{
    actors::player::PlayerCommand,
    render::atlas::Atlas,
    ui::{GOLD, MUTED, RED, SLOT, TEXT, button, button_frame, label},
};

/// Seconds to keep the button down.
const HOLD: f32 = 1.0;

/// What the button asks once it has been held long enough.
#[derive(Component)]
pub(super) struct HoldToConfirm(PlayerCommand);

/// The bar that fills while the button is down.
#[derive(Component)]
pub(super) struct HoldFill;

/// The button that is down, and for how long.
#[derive(Resource, Default)]
pub(super) struct Holding(Option<(Entity, f32)>);

/// Grey, and deaf, when the server would refuse.
pub(super) fn hold_button(
    parent: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    text: &str,
    order: Option<PlayerCommand>,
) {
    let (color, ink) = if order.is_some() {
        (RED, TEXT)
    } else {
        (SLOT, MUTED)
    };
    let mut frame = parent.spawn(button_frame(color));
    frame.with_children(|frame| {
        frame.spawn((
            HoldFill,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                bottom: px(0),
                width: percent(0),
                height: px(5),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(GOLD),
            Pickable::IGNORE,
        ));
        frame.spawn(label(atlas, text, 24.0, ink));
    });
    let Some(order) = order else {
        return;
    };
    button(&mut frame, color);
    frame
        .insert(HoldToConfirm(order))
        .observe(press)
        .observe(|_: On<PointerRelease>, mut holding: ResMut<Holding>| holding.0 = None)
        .observe(|_: On<PointerOut>, mut holding: ResMut<Holding>| holding.0 = None);
}

fn press(press: On<PointerPress>, mut holding: ResMut<Holding>) {
    if press.button == PointerButton::Primary {
        holding.0 = Some((press.event_target(), 0.0));
    }
}

pub(super) fn advance(
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut holding: ResMut<Holding>,
    buttons: Query<(&HoldToConfirm, &Children)>,
    mut fills: Query<&mut Node, With<HoldFill>>,
    mut orders: MessageWriter<PlayerCommand>,
) {
    let held = holding.0.map_or(0.0, |(_, held)| held);
    // A window built again has another button: the hold starts over.
    let pressed = holding
        .0
        .filter(|_| mouse.pressed(MouseButton::Left))
        .and_then(|(entity, _)| Some((entity, buttons.get(entity).ok()?)));
    let Some((entity, (order, children))) = pressed else {
        holding.0 = None;
        for mut fill in &mut fills {
            if fill.width != percent(0) {
                fill.width = percent(0);
            }
        }
        return;
    };
    let held = held + time.delta_secs();
    for &child in children {
        if let Ok(mut fill) = fills.get_mut(child) {
            fill.width = percent((held / HOLD).min(1.0) * 100.0);
        }
    }
    if held >= HOLD {
        orders.write(order.0);
        holding.0 = None;
    } else {
        holding.0 = Some((entity, held));
    }
}
