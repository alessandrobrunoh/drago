//! Starting screen.

use bevy::prelude::*;

use super::{GOLD, MUTED, RED, TEXT, label, login::LoginForm};
use crate::{
    render::{
        atlas::{Atlas, Frame, Sheet},
        frames,
    },
    state::AppState,
    world::grid::Prop,
};

const CONTROLS: &str = "Clic destro: cammina     Q W E R D F: spell, poi clic sinistro per lanciare     I: inventario\nCon gli altri     Invio: chat     Tab tenuto premuto: chi gioca e risultati     In alto a destra: battaglia";

/// Picture that shows the frames of a strip in turn.
#[derive(Component)]
struct IdleDragon;

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Menu), spawn_menu)
            .add_systems(
                Update,
                (breathe, start_with_enter).run_if(in_state(AppState::Menu)),
            );
    }
}

fn spawn_menu(mut commands: Commands, atlas: Res<Atlas>) {
    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                padding: px(38).vertical(),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb_u8(38, 27, 52)),
            DespawnOnExit(AppState::Menu),
        ))
        .with_children(|screen| {
            spawn_scenery(screen, &atlas);
            screen
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|title| {
                    title.spawn(label(&atlas, "DRAGO DI CENERE", 104.0, GOLD));
                    title.spawn(label(&atlas, "La cassa di Vharok ti aspetta", 30.0, TEXT));
                });
            screen
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(18),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|bottom| {
                    bottom
                        .spawn((
                            Node {
                                column_gap: px(18),
                                ..default()
                            },
                            Pickable::IGNORE,
                        ))
                        .with_children(|row| {
                            row.spawn(button(&atlas, "Play"))
                                .observe(
                                    |_: On<PointerClick>, mut next: ResMut<NextState<AppState>>| {
                                        next.set(AppState::Playing);
                                    },
                                )
                                .observe(paint_on_over)
                                .observe(paint_on_out);
                            row.spawn(button(&atlas, "Online"))
                                .observe(|_: On<PointerClick>, mut form: ResMut<LoginForm>| {
                                    form.is_open = true;
                                })
                                .observe(paint_on_over)
                                .observe(paint_on_out);
                        });
                    bottom.spawn(label(&atlas, CONTROLS, 22.0, MUTED));
                });
        });
}

fn button(atlas: &Atlas, text: &str) -> impl Bundle {
    (
        Node {
            width: px(230),
            height: px(66),
            border: px(4).all(),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(RED),
        BorderColor::all(GOLD),
        children![label(atlas, text, 44.0, TEXT)],
    )
}

fn paint_on_over(over: On<PointerOver>, mut buttons: Query<&mut BackgroundColor>) {
    if let Ok(mut color) = buttons.get_mut(over.event_target()) {
        color.0 = RED.lighter(0.12);
    }
}

fn paint_on_out(out: On<PointerOut>, mut buttons: Query<&mut BackgroundColor>) {
    if let Ok(mut color) = buttons.get_mut(out.event_target()) {
        color.0 = RED;
    }
}

/// The dragon among its trees, made with the pictures of the game.
fn spawn_scenery(screen: &mut ChildSpawnerCommands, atlas: &Atlas) {
    let prop = |prop: Prop, variant: usize| &frames::PROPS[prop as usize][variant];
    // From the farthest to the nearest: picture, place, zoom and light.
    let trees = [
        (prop(Prop::Pine, 0), -560.0, 210.0, 3.0, 0.32),
        (prop(Prop::DeadTree, 1), -330.0, 225.0, 3.0, 0.32),
        (prop(Prop::Pillar, 0), 330.0, 215.0, 3.0, 0.4),
        (prop(Prop::Pine, 1), 540.0, 215.0, 3.0, 0.32),
        (prop(Prop::Pine, 2), -470.0, 110.0, 4.0, 0.55),
        (prop(Prop::DeadTree, 0), 455.0, 120.0, 4.0, 0.55),
    ];
    // Ground under everything.
    screen.spawn((
        Node {
            position_type: PositionType::Absolute,
            bottom: px(0),
            width: percent(100),
            height: px(300),
            border: px(6).top(),
            ..default()
        },
        BackgroundColor(Color::srgb_u8(46, 33, 48)),
        BorderColor::all(Color::srgb_u8(66, 45, 58)),
        Pickable::IGNORE,
    ));
    for (frame, x, foot, zoom, light) in trees {
        screen.spawn(standing(
            atlas,
            Sheet::Environment,
            frame,
            x,
            foot,
            zoom,
            light,
        ));
    }
    let dragon = &frames::DRAGON[0][0];
    screen.spawn((
        IdleDragon,
        standing(atlas, Sheet::Dragon, dragon, 0.0, 215.0, 3.0, 1.0),
    ));
    let front = [
        (prop(Prop::Boulder, 0), -300.0, 150.0, 3.0, 0.85),
        (prop(Prop::Bones, 1), 235.0, 165.0, 3.0, 0.9),
        (prop(Prop::Crystal, 0), 330.0, 140.0, 3.0, 0.95),
    ];
    for (frame, x, foot, zoom, light) in front {
        screen.spawn(standing(
            atlas,
            Sheet::Environment,
            frame,
            x,
            foot,
            zoom,
            light,
        ));
    }
}

/// A picture whose anchor is `x` from the middle and `foot` from the bottom.
fn standing(
    atlas: &Atlas,
    sheet: Sheet,
    frame: &Frame,
    x: f32,
    foot: f32,
    zoom: f32,
    light: f32,
) -> impl Bundle {
    let mut picture = atlas.picture(sheet, frame);
    picture.color = Color::srgb(light, light, light);
    (place(frame, x, foot, zoom), picture, Pickable::IGNORE)
}

fn place(frame: &Frame, x: f32, foot: f32, zoom: f32) -> Node {
    let size = frame.size() * zoom;
    Node {
        position_type: PositionType::Absolute,
        left: percent(50),
        margin: UiRect::left(px(x - f32::from(frame.ax) * zoom)),
        bottom: px(foot - (size.y - f32::from(frame.ay) * zoom)),
        width: px(size.x),
        height: px(size.y),
        ..default()
    }
}

fn breathe(time: Res<Time>, dragon: Single<(&mut Node, &mut ImageNode), With<IdleDragon>>) {
    let frame = &frames::DRAGON[0][(time.elapsed_secs() * 4.0) as usize % 4];
    let (mut node, mut picture) = dragon.into_inner();
    if picture.rect != Some(frame.rect()) {
        picture.rect = Some(frame.rect());
        *node = place(frame, 0.0, 215.0, 3.0);
    }
}

fn start_with_enter(
    keys: Res<ButtonInput<KeyCode>>,
    form: Res<LoginForm>,
    mut next: ResMut<NextState<AppState>>,
) {
    if keys.just_pressed(KeyCode::Enter) && !form.is_open {
        next.set(AppState::Playing);
    }
}
