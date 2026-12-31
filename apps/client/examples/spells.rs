//! Casts the spells one after the other and saves a sheet for each: a column for
//! each rune and a row for each moment, from the release on. The spells without
//! runes stand four on a sheet. No window is opened.
//!
//! `cargo run --features dev --example spells -- <folder> [part of a name...]`

use std::{collections::VecDeque, path::PathBuf, time::Duration};

use bevy::{
    app::ScheduleRunnerPlugin,
    audio::AudioPlugin,
    camera::{RenderTarget, visibility::VisibilitySystems},
    prelude::*,
    render::{
        render_resource::TextureFormat,
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    time::TimeUpdateStrategy,
    window::{ExitCondition, WindowResolution},
    winit::WinitPlugin,
};
use bevy_replicon::prelude::ClientId;
use drago_clash::{
    field::Field,
    roster::{self, Role},
};
use drago_client::{
    ClientPlugin, RulesPlugin,
    actors::{Faction, Player, Position},
    battle::Team,
    combat::{
        cast::{ActiveSpell, Aim, CastRequest},
        definition::{Side, Targeting},
        spells::SpellId,
    },
    config::MAP_SEED,
    items::{
        catalog::{ItemId, Rune, Slot},
        inventory::Inventory,
    },
    render::{Closeness, Drawn, Reach, scene::Curtain},
    state::AppState,
    world::generate::generate,
};

const SIZE: UVec2 = UVec2::new(2560, 1440);
/// How much of the world is seen, in pixels of the flat art.
const VIEW: Vec2 = Vec2::new(860.0, 484.0);
/// Columns of a sheet, and tiles between two of them.
const COLUMNS: usize = 4;
const APART: f32 = 6.4;
/// Rows of pixels kept of each picture, around the middle.
const HEIGHT: u32 = 620;
/// Seconds after the release.
const MOMENTS: [f32; 4] = [0.07, 0.24, 0.55, 1.3];
/// Seconds between two sheets, for what is in the air to fall.
const PAUSE: f32 = 0.7;
/// Frames for the video card to prepare what has just been loaded.
const REST: u32 = 90;

type Cast = (SpellId, Option<Rune>);

struct Page {
    name: String,
    casts: Vec<Cast>,
}

#[derive(Resource)]
struct Gallery {
    folder: PathBuf,
    canvas: Handle<Image>,
    pages: VecDeque<Page>,
    /// Seconds since the casters of this page took their places.
    clock: f32,
    casters: Vec<(Entity, Entity)>,
    has_cast: Vec<bool>,
    taken: usize,
    /// Pixels of the pictures of this page.
    pixels: Vec<u8>,
    rest: u32,
}

/// Everybody that a page brings.
#[derive(Component)]
struct Extra;

fn main() -> AppExit {
    let mut arguments = std::env::args().skip(1);
    let folder = PathBuf::from(arguments.next().unwrap_or_else(|| "target/spells".into()));
    std::fs::create_dir_all(&folder).expect("the folder can be created");
    let wanted: Vec<String> = arguments.map(|name| name.to_lowercase()).collect();

    let mut map = generate(MAP_SEED);
    map.camps.clear();
    map.portals.clear();
    let field = Field::prepare(&mut map);
    let window = Window {
        resolution: WindowResolution::new(SIZE.x, SIZE.y),
        ..default()
    };
    App::new()
        .add_plugins((
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(window),
                    exit_condition: ExitCondition::DontExit,
                    ..default()
                })
                .set(ImagePlugin::default_nearest())
                .disable::<AudioPlugin>()
                .disable::<WinitPlugin>(),
            ScheduleRunnerPlugin::run_loop(Duration::ZERO),
            RulesPlugin { map, luck: 1 },
            ClientPlugin,
        ))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
            1.0 / 30.0,
        )))
        .insert_resource(field)
        .insert_resource(Reach(VIEW))
        .insert_resource(Gallery {
            folder,
            canvas: Handle::default(),
            pages: pages(&wanted),
            clock: 0.0,
            casters: Vec::new(),
            has_cast: Vec::new(),
            taken: 0,
            pixels: Vec::new(),
            rest: REST,
        })
        .add_systems(Startup, |mut next: ResMut<NextState<AppState>>| {
            next.set(AppState::Playing);
        })
        .add_systems(PostStartup, aim_camera)
        .add_systems(
            PreUpdate,
            (
                // After the game has given a character to who enters.
                watch.run_if(in_state(AppState::Playing).and_then(run_once)),
                // As far as the reach allows.
                |mut closeness: ResMut<Closeness>| closeness.add(-1000.0),
            ),
        )
        .add_systems(
            PostUpdate,
            hide_interface.before(VisibilitySystems::VisibilityPropagate),
        )
        .add_systems(Last, play.run_if(in_state(AppState::Playing)))
        .run()
}

/// A page for each runic spell, and one for four of the others.
fn pages(wanted: &[String]) -> VecDeque<Page> {
    let is_wanted = |spell: &SpellId| {
        let name = format!("{spell:?}").to_lowercase();
        wanted.is_empty() || wanted.iter().any(|part| name.contains(part))
    };
    let (runic, plain): (Vec<SpellId>, Vec<SpellId>) = SpellId::ALL
        .into_iter()
        .filter(is_wanted)
        .partition(|spell| spell.is_runic());
    let runic = runic.into_iter().map(|spell| Page {
        name: format!("{spell:?}"),
        casts: [Rune::Stone, Rune::Fire, Rune::Holy, Rune::Arcane]
            .map(|rune| (spell, Some(rune)))
            .to_vec(),
    });
    let plain = plain.chunks(COLUMNS).map(|spells| {
        let names: Vec<String> = spells.iter().map(|spell| format!("{spell:?}")).collect();
        Page {
            name: names.join("-"),
            casts: spells.iter().map(|spell| (*spell, None)).collect(),
        }
    });
    runic.chain(plain).collect()
}

fn aim_camera(
    mut commands: Commands,
    mut gallery: ResMut<Gallery>,
    mut images: ResMut<Assets<Image>>,
    camera: Single<Entity, With<Camera2d>>,
) {
    let canvas = Image::new_target_texture(SIZE.x, SIZE.y, TextureFormat::Rgba8UnormSrgb, None);
    gallery.canvas = images.add(canvas);
    commands.entity(*camera).insert((
        RenderTarget::Image(gallery.canvas.clone().into()),
        IsDefaultUiCamera,
    ));
}

/// Who watches has no body, and stands in the middle.
fn watch(mut commands: Commands, field: Res<Field>, own: Query<Entity, With<Player>>) {
    for entity in &own {
        commands.entity(entity).despawn();
    }
    commands.spawn((
        Player::default(),
        Position(field.center),
        Drawn(field.center),
        Faction::Player,
        Team::Blue,
        Inventory::empty(),
        DespawnOnExit(AppState::Playing),
    ));
}

fn hide_interface(mut roots: Query<&mut Visibility, (With<Node>, Without<ChildOf>)>) {
    for mut visibility in &mut roots {
        visibility.set_if_neq(Visibility::Hidden);
    }
}

/// Seconds before the release of the slowest spell of a page.
fn wind_up(page: &Page) -> f32 {
    page.casts
        .iter()
        .map(|(spell, rune)| spell.runic_def(*rune).cast_time)
        .fold(0.0, f32::max)
}

fn play(world: &mut World, curtain: &mut bevy::ecs::system::SystemState<Curtain>) {
    let is_open = curtain.get(world).is_ok_and(|curtain| curtain.is_open());
    let seconds = world.resource::<Time>().delta_secs();
    let mut gallery = world.resource_mut::<Gallery>();
    if !is_open {
        // Later only few things are still to load.
        gallery.rest = if gallery.has_cast.is_empty() { REST } else { 5 };
        return;
    }
    if gallery.rest > 0 {
        gallery.rest -= 1;
        return;
    }
    if gallery.pages.is_empty() {
        world.write_message(AppExit::Success);
        return;
    }
    if gallery.casters.is_empty() {
        gallery.clock = 0.0;
        gallery.taken = 0;
        take_places(world);
        return;
    }
    gallery.clock += seconds;
    let clock = gallery.clock;
    let page = &gallery.pages[0];
    let release = PAUSE + wind_up(page);
    let starts: Vec<(usize, SpellId)> = (page.casts.iter().enumerate())
        .filter(|(index, (spell, rune))| {
            // Slow and fast spells are released together.
            !gallery.has_cast[*index] && clock >= release - spell.runic_def(*rune).cast_time
        })
        .map(|(index, (spell, _))| (index, *spell))
        .collect();
    let next = MOMENTS.get(gallery.taken).copied();
    let is_full = gallery.pixels.len() == (SIZE.x * HEIGHT * 4) as usize * MOMENTS.len();
    for (index, spell) in starts {
        cast(world, index, spell);
    }
    // Drawing is what takes time: only around the pictures.
    let is_drawn = MOMENTS
        .iter()
        .any(|moment| (-2.5..1.5).contains(&((clock - release - moment) / seconds)));
    // The one of the scene follows it.
    let mut cameras = world.query_filtered::<&mut Camera, With<Camera2d>>();
    for mut camera in cameras.iter_mut(world) {
        camera.is_active = is_drawn;
    }
    match next {
        Some(moment) if clock >= release + moment => {
            let mut gallery = world.resource_mut::<Gallery>();
            gallery.taken += 1;
            let canvas = gallery.canvas.clone();
            world.spawn(Screenshot::image(canvas)).observe(keep_picture);
        }
        None if is_full => turn_page(world),
        _ => {}
    }
}

/// The casters side by side, each with somebody to hit in front.
fn take_places(world: &mut World) {
    let field = *world.resource::<Field>();
    let casts = world.resource::<Gallery>().pages[0].casts.clone();
    let mut casters = Vec::new();
    for (index, (spell, rune)) in casts.into_iter().enumerate() {
        let across = (index as f32 - (COLUMNS as f32 - 1.0) / 2.0) * APART - 1.2;
        let place = field.center + Field::AXIS * across;
        let mut build = roster::chosen(Role::Melee, ItemId::RunicSabre3);
        let weapon = ItemId::ALL.into_iter().rev().find(|item| {
            item.def().slot == Some(Slot::Weapon) && item.def().all_spells().any(|it| it == spell)
        });
        if let Some(weapon) = weapon.filter(|_| spell.is_runic()) {
            build.weapon = weapon;
            let groups: Vec<SpellId> = (weapon.def().spells.iter())
                .filter_map(|group| {
                    let has = group.contains(&spell);
                    if has {
                        Some(spell)
                    } else {
                        group.first().copied()
                    }
                })
                .collect();
            for (slot, spell) in build.spells.iter_mut().zip(groups) {
                *slot = spell;
            }
        }
        if let Some(rune) = rune {
            build.rune = rune;
        }
        let mut stand = |at: Vec2, side: Team, id: usize| {
            let person = build.person(id as u64 + 1, ClientId::Server, at);
            let entity = roster::spawn(world, person, side, side as u32 + 1);
            world.entity_mut(entity).insert(Extra);
            entity
        };
        let caster = stand(place, Team::Blue, index * 2);
        let foe = stand(place + target(), Team::Red, index * 2 + 1);
        casters.push((caster, foe));
    }
    let mut gallery = world.resource_mut::<Gallery>();
    gallery.has_cast = vec![false; casters.len()];
    gallery.casters = casters;
}

/// From who casts to who is hit: to the right of the screen, and a little down.
fn target() -> Vec2 {
    (Field::AXIS + Field::LINE * 0.35).normalize() * 2.6
}

fn cast(world: &mut World, index: usize, spell: SpellId) {
    let mut gallery = world.resource_mut::<Gallery>();
    gallery.has_cast[index] = true;
    let (caster, foe) = gallery.casters[index];
    let Some(from) = world.get::<Position>(caster).map(|at| at.0) else {
        return;
    };
    let unit = match spell.def().targeting {
        Targeting::Unit(Side::Allied) => caster,
        _ => foe,
    };
    world.write_message(CastRequest {
        caster,
        spell,
        aim: Aim {
            point: from + target(),
            second_point: Some(from + target() + Field::LINE),
            unit: Some(unit),
        },
    });
}

/// Only the rows around the middle.
fn keep_picture(captured: On<ScreenshotCaptured>, mut gallery: ResMut<Gallery>) {
    let line = (SIZE.x * 4) as usize;
    let first = ((SIZE.y - HEIGHT) / 2) as usize * line;
    let data = captured.image.data.as_ref().expect("a picture has pixels");
    gallery
        .pixels
        .extend_from_slice(&data[first..first + HEIGHT as usize * line]);
}

fn turn_page(world: &mut World) {
    let mut gallery = world.resource_mut::<Gallery>();
    let pixels = std::mem::take(&mut gallery.pixels);
    let page = gallery.pages.pop_front().expect("a page was open");
    gallery.casters.clear();
    let path = gallery.folder.join(format!("{}.png", page.name));
    let mut sheet = Image::new_target_texture(
        SIZE.x,
        HEIGHT * MOMENTS.len() as u32,
        TextureFormat::Rgba8UnormSrgb,
        None,
    );
    sheet.data = Some(pixels);
    let sheet = sheet.try_into_dynamic().expect("a plain picture");
    // Without the transparency, which means nothing here.
    sheet.to_rgb8().save(&path).expect("the sheet can be saved");
    println!("{}", path.display());
    let gone: Vec<Entity> = world
        .query_filtered::<Entity, Or<(With<Extra>, With<ActiveSpell>)>>()
        .iter(world)
        .collect();
    for entity in gone {
        world.despawn(entity);
    }
}
