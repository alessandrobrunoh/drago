//! Starting screen.

use bevy::{
    image::{ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    window::PrimaryWindow,
};

use super::{
    GOLD, INK, RED, SLOT, TEXT, button, label,
    login::LoginForm,
    settings::SettingsWindow,
    style::{self, Surface, heading},
};
use crate::{render::atlas::Atlas, state::AppState};

const CONTROLS: &str = "Clic destro: cammina e attacca     Q W E R D F: spell     S: fermati     Rotella: zoom     I: inventario     N: mappa     Esc: impostazioni\nCon gli altri     Invio: chat     G: gilda     Tab tenuto premuto: chi gioca e risultati     In alto a destra: battaglia";

/// Size of `title.png`.
const PICTURE: Vec2 = Vec2::new(1920.0, 1080.0);
/// How much larger the picture becomes, and the seconds of a whole breath.
const BREATH: f32 = 0.02;
const BREATH_TIME: f32 = 14.0;

/// The dragon and the heroes in the forest, behind everything.
#[derive(Component)]
struct Backdrop;

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Menu), spawn_menu)
            .add_systems(
                Update,
                (fit_backdrop, start_with_enter).run_if(in_state(AppState::Menu)),
            );
    }
}

fn spawn_menu(mut commands: Commands, atlas: Res<Atlas>, assets: Res<AssetServer>) {
    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::new(px(0), px(0), px(30), px(12)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb_u8(91, 75, 138)),
            DespawnOnExit(AppState::Menu),
        ))
        .with_children(|screen| {
            spawn_backdrop(screen, &assets);
            spawn_title(screen, &atlas);
            screen
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(10),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|bottom| {
                    // Side by side, to leave the ground to the heroes.
                    let row = Node {
                        column_gap: px(18),
                        ..default()
                    };
                    bottom.spawn((row, Pickable::IGNORE)).with_children(|row| {
                        let mut play = row.spawn(large_button(RED));
                        button(&mut play, RED);
                        play.with_child(label(&atlas, "Play", 34.0, Color::WHITE))
                            .observe(
                                |_: On<PointerClick>, mut next: ResMut<NextState<AppState>>| {
                                    next.set(AppState::Playing);
                                },
                            );
                        let mut online = row.spawn(large_button(SLOT));
                        button(&mut online, SLOT);
                        online
                            .with_child(label(&atlas, "Online", 28.0, TEXT))
                            .observe(|_: On<PointerClick>, mut form: ResMut<LoginForm>| {
                                form.is_open = true;
                            });
                        let mut settings = row.spawn(large_button(SLOT));
                        button(&mut settings, SLOT);
                        settings
                            .with_child(label(&atlas, "Impostazioni", 28.0, TEXT))
                            .observe(|_: On<PointerClick>, mut window: ResMut<SettingsWindow>| {
                                window.is_open = true;
                            });
                    });
                    bottom.spawn((
                        label(&atlas, CONTROLS, 17.0, TEXT),
                        TextLayout::justify(Justify::Center),
                    ));
                });
        });
}

fn large_button(color: Color) -> impl Bundle {
    (
        Node {
            width: px(230),
            height: px(60),
            border: px(3).all(),
            border_radius: BorderRadius::px(14.0, 14.0, 14.0, 14.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        style::raised(color),
        // Flat and without blur: the side of a thick button.
        BoxShadow::new(INK.with_alpha(0.85), px(0), px(5), px(0), px(0)),
        Surface::Button,
    )
}

/// In the corner that the picture leaves to the sky.
fn spawn_title(screen: &mut ChildSpawnerCommands, atlas: &Atlas) {
    let line = |text: &str, size: f32, color: Color| {
        (
            Text::new(text),
            atlas.interface_font(size),
            TextColor(color),
            TextLayout::no_wrap(),
            TextShadow {
                offset: Vec2::new(0.0, size * 0.06),
                color: INK,
            },
            Pickable::IGNORE,
        )
    };
    screen
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                align_self: AlignSelf::FlexStart,
                margin: px(52).left(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|title| {
            title.spawn(line("DRAGO", 148.0, GOLD));
            title
                .spawn((
                    Node {
                        margin: UiRect::vertical(px(-14)),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_child(line("DI CENERE", 84.0, Color::WHITE));
            title
                .spawn((
                    Node {
                        margin: px(24).top(),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_child(heading(atlas, "La cassa di Vharok ti aspetta"));
        });
}

fn spawn_backdrop(screen: &mut ChildSpawnerCommands, assets: &AssetServer) {
    let whole = Node {
        position_type: PositionType::Absolute,
        left: px(0),
        top: px(0),
        width: percent(100),
        height: percent(100),
        ..default()
    };
    let picture = assets
        .load_builder()
        .with_settings(|settings: &mut ImageLoaderSettings| {
            settings.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor::linear());
        })
        .load("title.png");
    screen.spawn((
        Backdrop,
        whole.clone(),
        ImageNode {
            image: picture,
            image_mode: NodeImageMode::Stretch,
            ..default()
        },
        Pickable::IGNORE,
    ));
    // Dark under the buttons and the words.
    let stops = vec![
        ColorStop::percent(INK.with_alpha(0.0), 62.0),
        ColorStop::percent(INK.with_alpha(0.8), 86.0),
        ColorStop::percent(INK.with_alpha(0.95), 100.0),
    ];
    screen.spawn((
        whole,
        BackgroundGradient(vec![LinearGradient::to_bottom(stops).into()]),
        Pickable::IGNORE,
    ));
}

/// The picture covers the screen whatever its shape, and breathes slowly.
fn fit_backdrop(
    time: Res<Time>,
    screen: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    backdrop: Single<(&mut Node, &mut UiTransform), With<Backdrop>>,
) {
    let (mut node, mut transform) = backdrop.into_inner();
    let screen = screen.size() / scale.0;
    let size = PICTURE * (screen / PICTURE).max_element();
    let corner = (screen - size) / 2.0;
    if node.width != px(size.x) || node.height != px(size.y) || node.left != px(corner.x) {
        node.left = px(corner.x);
        node.top = px(corner.y);
        node.width = px(size.x);
        node.height = px(size.y);
    }
    let breath = (time.elapsed_secs() * std::f32::consts::TAU / BREATH_TIME).sin() * 0.5 + 0.5;
    transform.scale = Vec2::splat(1.0 + BREATH * breath);
}

fn start_with_enter(
    keys: Res<ButtonInput<KeyCode>>,
    window: Res<SettingsWindow>,
    form: Res<LoginForm>,
    mut next: ResMut<NextState<AppState>>,
) {
    if keys.just_pressed(KeyCode::Enter) && !window.is_open && !form.is_open {
        next.set(AppState::Playing);
    }
}
