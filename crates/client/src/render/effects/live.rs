//! Pictures whose lifetime belongs to a replicated spell, not to an event.

use bevy::{platform::collections::HashSet, prelude::*, sprite::Anchor};

use super::{
    FALL_HEIGHT, FALL_TIME, FLIGHT_HEIGHT,
    stage::{arrow_frame, orb},
};
use crate::{
    combat::{
        cast::{ActiveSpell, Casting, Channeling, CombatEvent, LockedAim, step_area},
        definition::{Delivery, Look, Shape},
        projectile,
        spells::SpellId,
    },
    render::{
        Drawn, Zoom,
        atlas::{Atlas, Frame, Sheet, set_frame, set_sheet},
        frames,
    },
    state::AppState,
    world::{
        grid::Map,
        iso::{LAYER_EFFECT, LAYER_GROUND_SIGNAL, STEP_HEIGHT, to_screen},
    },
};

#[derive(Component)]
pub(super) struct Live;

pub(super) struct Picture {
    frame: &'static Frame,
    sheet: Sheet,
    pub(super) transform: Transform,
}

impl Picture {
    pub(super) fn new(frame: &'static Frame, at: Vec2, layer: f32, scale: f32) -> Self {
        Self {
            frame,
            sheet: Sheet::Effects,
            transform: Transform::from_translation(at.extend(layer)).with_scale(Vec3::splat(scale)),
        }
    }

    /// One of the pictures that belong to the runes.
    pub(super) fn rune(frame: &'static Frame, at: Vec2, layer: f32, scale: f32) -> Self {
        Self {
            sheet: Sheet::Runes,
            ..Self::new(frame, at, layer, scale)
        }
    }
}

/// Where something that flies is drawn. It takes the average height of the
/// ground along its way, or it would jump over every cliff.
fn in_flight(map: &Map, at: Vec2, way: Vec2) -> Vec2 {
    let around = [-1.0, -0.5, 0.0, 0.5, 1.0];
    let height = around
        .map(|step| map.height(at + way * step))
        .iter()
        .sum::<f32>()
        / 5.0;
    to_screen(at) + Vec2::Y * (height * STEP_HEIGHT + FLIGHT_HEIGHT)
}

pub(super) fn missile(map: &Map, active: &ActiveSpell) -> Option<Picture> {
    let def = active.spell.runic_def(active.rune);
    let (speed, _) = projectile::flight(def)?;
    if speed * active.elapsed >= def.range {
        return None;
    }
    let place = projectile::position_at(active, active.elapsed);
    let at = in_flight(map, place, active.aim.direction);
    let frame = match def.look {
        // Ambush.
        _ if active.spell == SpellId::KnifeFan => super::ambush::knife(active.elapsed),
        // An arrow with a rune does not turn into a ball of fire.
        _ if active.spell.def().look == Look::Arrow => {
            &frames::ARROWS[0][arrow_frame(to_screen(active.aim.direction))]
        }
        Look::Stone => &frames::IMPACTS[Look::Stone as usize][1],
        // Steel. A small whirl: a blade that spins as it goes.
        Look::Slash if active.spell == SpellId::ThrownBlade => {
            &frames::WHIRL[0][(active.elapsed * 18.0) as usize % 6]
        }
        look => &orb(look)[(active.elapsed * 16.0) as usize % 4],
    };
    let scale = match active.spell {
        // Steel.
        SpellId::ThrownBlade => 0.25,
        // Weight. Longer than an arrow.
        SpellId::Javelin | SpellId::RunicDragonArrow => 2.0,
        _ => 1.0,
    };
    Some(Picture::new(frame, at, LAYER_EFFECT + 1.0, scale))
}

fn links(pictures: &mut Vec<Picture>, from: Vec2, to: Vec2) {
    let way = to - from;
    let count = (way.length() / 7.0).ceil() as usize;
    let rotation = Quat::from_rotation_z(way.to_angle());
    for i in 0..count {
        let at = from + way * (i as f32 + 0.5) / count as f32;
        let mut link = Picture::new(&frames::LINK[0][0], at, LAYER_EFFECT, 1.0);
        link.transform.rotation = rotation;
        pictures.push(link);
    }
}

/// The same offsets before and after release keep the first volley continuous.
fn rain(map: &Map, pictures: &mut Vec<Picture>, spell: SpellId, aim: &LockedAim, elapsed: f32) {
    let count = match spell {
        SpellId::ArrowRain | SpellId::RunicSkyRain => 8,
        SpellId::SkyArrow
        | SpellId::Meteor
        | SpellId::MeteorRain
        | SpellId::Embers
        | SpellId::Bile => 1,
        _ => return,
    };
    let def = spell.def();
    for (index, step) in def.steps.iter().enumerate() {
        let remaining = step.at - elapsed;
        if !(0.0..FALL_TIME).contains(&remaining) {
            continue;
        }
        let area = step_area(def, step, aim, aim.origin, aim.point);
        let Shape::Circle { radius } = area.shape else {
            continue;
        };
        for i in 0..count {
            let offset = if count == 1 {
                Vec2::ZERO
            } else {
                let angle = (index * count + i) as f32 * 2.4;
                Vec2::from_angle(angle) * radius * ((i as f32 + 0.5) / count as f32).sqrt()
            };
            let up = Vec2::Y * FALL_HEIGHT * (remaining / FALL_TIME);
            let at = map.to_screen(area.origin + offset) + up;
            let frame = if def.look == Look::Arrow {
                &frames::ARROWS[0][4]
            } else {
                &frames::METEOR[0][((FALL_TIME - remaining) * 14.0) as usize % 4]
            };
            pictures.push(Picture::new(frame, at, LAYER_EFFECT + 2.0, 1.0));
        }
    }
}

pub(super) fn ground(
    map: &Map,
    pictures: &mut Vec<Picture>,
    active: &ActiveSpell,
    caster: Vec2,
    now: f32,
) {
    let def = active.spell.runic_def(active.rune);
    let Some(step) = def.steps.first() else {
        return;
    };
    if super::runic::lasting(map, pictures, active, caster, now) {
        return;
    }
    let time = active.elapsed;
    let direction = active.aim.direction;
    let center = active.aim.point;
    let layer = LAYER_GROUND_SIGNAL + 1.0;
    match (active.spell, step.shape) {
        // Dawn.
        (SpellId::WinterBreath, Shape::Cone { length, angle }) => {
            super::dawn::breath(map, pictures, caster, direction, time, length, angle);
        }
        (SpellId::Spire, _) => {
            super::dawn::fall(pictures, map.to_screen(center), step.at - time);
        }
        (SpellId::Snowfall, Shape::Circle { radius }) => {
            super::dawn::snow(map, pictures, center, radius, time);
        }
        (SpellId::FireWall, Shape::Wall { length, .. }) => {
            let across = direction.perp() * length;
            for i in 0..16 {
                let place = center + across * (i as f32 / 15.0 - 0.5);
                let at = map.to_screen(place) + Vec2::Y * 9.0;
                let frame = &frames::FLAMES[0][((time * 13.0) as usize + i * 3) % 5];
                pictures.push(Picture::new(frame, at, LAYER_EFFECT, 1.4));
            }
        }
        (
            SpellId::FirePool | SpellId::HolyCircle | SpellId::ProtectionCircle | SpellId::Glade,
            Shape::Circle { radius },
        ) => {
            let row = match def.look {
                Look::Fire => 0,
                Look::Light | Look::Leaf => 1,
                _ => 2,
            };
            let frame = &frames::CIRCLES[row][(time * 8.0) as usize % 4];
            let at = map.to_screen(center);
            pictures.push(Picture::new(frame, at, layer, radius / 3.0));
        }
        // Ambush.
        (SpellId::AcidVial, Shape::Circle { radius }) => {
            super::ambush::acid(map, pictures, active, radius);
        }
        // Forge.
        (SpellId::Pavise | SpellId::EmberMantle, shape) => {
            super::forge::lasting(map, pictures, active, caster, shape);
        }
        // Wild.
        (SpellId::Swarm | SpellId::FairyRing, Shape::Circle { radius }) => {
            super::wild::circle(map, pictures, active, caster, radius);
        }
        (SpellId::BlackMist, Shape::Circle { radius }) => {
            super::wild::mist(map, pictures, center, radius, time);
        }
        (SpellId::Moss, Shape::Circle { radius }) => {
            super::wild::moss(map, pictures, center, radius, time);
        }
        // Weight.
        (SpellId::BrokenGround, Shape::Circle { radius }) => {
            super::weight::slabs(map, pictures, active, layer, radius);
        }
        // Both reach as far as the picture. The second is of Steel.
        (SpellId::Whirlwind | SpellId::Millstone, _) => {
            let frame = &frames::WHIRL[0][(time * 12.0) as usize % 6];
            let at = map.to_screen(caster);
            pictures.push(Picture::new(frame, at, LAYER_EFFECT, 1.0));
        }
        (SpellId::FireTongue, Shape::Cone { length, angle }) => {
            for i in 0..24 {
                let part = (time * 2.8 + i as f32 / 24.0).fract();
                let turn = ((i * 3 % 7) as f32 / 6.0 - 0.5) * angle.to_radians();
                let way = Vec2::from_angle(turn).rotate(direction);
                let place = map.to_screen(caster + way * length * part);
                let at = place + Vec2::Y * (15.0 - 9.0 * part);
                let frame = &frames::FLAMES[0][(part * 6.0) as usize];
                pictures.push(Picture::new(frame, at, LAYER_EFFECT, 0.7 + part));
            }
        }
        // What it drinks goes from the prey to its mouth.
        (SpellId::Drain, Shape::Cone { length, angle }) => {
            for i in 0..14 {
                let part = 1.0 - (time * 2.2 + i as f32 / 14.0).fract();
                let turn = ((i * 3 % 7) as f32 / 6.0 - 0.5) * angle.to_radians() * part;
                let way = Vec2::from_angle(turn).rotate(direction);
                let place = map.to_screen(caster + way * length * part);
                let at = place + Vec2::Y * (20.0 - 8.0 * part);
                let frame = &frames::SPARKS[Look::Dark as usize][i % 3];
                pictures.push(Picture::new(frame, at, LAYER_EFFECT, 1.0));
            }
        }
        (SpellId::Earthquake, Shape::Circle { radius }) if def.is_channelled() => {
            let frame = &frames::SHOCKWAVES[0][(time * 12.0) as usize % 6];
            let at = map.to_screen(caster);
            pictures.push(Picture::new(frame, at, layer, radius / 4.0));
        }
        _ => {
            super::tailor::lasting(map, pictures, active, caster);
            super::armorer::lasting(map, pictures, active, caster);
        }
    }
}

pub(super) fn draw_live(
    mut commands: Commands,
    atlas: Res<Atlas>,
    (map, zoom, time): (Res<Map>, Res<Zoom>, Res<Time>),
    mut events: MessageReader<CombatEvent>,
    active: Query<(Entity, &ActiveSpell)>,
    casts: Query<&Casting>,
    casters: Query<(&Drawn, Option<&Channeling>)>,
    mut stopped: Local<HashSet<Entity>>,
    mut pictures: Local<Vec<Picture>>,
    mut pool: Query<(&mut Transform, &mut Sprite, &mut Anchor, &mut Visibility), With<Live>>,
) {
    // A hit can arrive before the despawn. Its direction identifies a fan member.
    stopped.retain(|entity| active.contains(*entity));
    for event in events.read() {
        if let CombatEvent::Step {
            caster,
            spell,
            rune,
            area,
            ..
        } = *event
            && matches!(
                spell.runic_def(rune).delivery,
                Delivery::Projectile { pierces: false, .. }
            )
        {
            for (entity, flight) in &active {
                if flight.caster == caster
                    && flight.spell == spell
                    && flight.aim.direction == area.direction
                {
                    stopped.insert(entity);
                }
            }
        }
    }

    pictures.clear();
    for cast in &casts {
        super::runic::coming(&map, &mut pictures, cast);
        rain(
            &map,
            &mut pictures,
            cast.spell,
            &cast.aim,
            -cast.remaining(),
        );
    }
    for (entity, spell) in &active {
        if stopped.contains(&entity) {
            continue;
        }
        let owner = casters.get(spell.caster).ok();
        let caster = owner.map_or(spell.aim.origin, |(drawn, _)| drawn.0);
        if let Some(head) = missile(&map, spell) {
            // Dawn.
            if spell.spell == SpellId::Snowball {
                super::dawn::ball(&mut pictures, &head, spell.elapsed);
            }
            // Wild.
            if spell.spell == SpellId::Flock {
                super::wild::wings(&mut pictures, &head, spell);
            }
            // Forge.
            if spell.spell == SpellId::FlareBolt {
                super::forge::tail(&mut pictures, &head, spell);
            }
            super::runic::tail(&mut pictures, &head, spell);
            if spell.spell == SpellId::Chain {
                let from = map.to_screen(caster) + Vec2::Y * FLIGHT_HEIGHT;
                links(&mut pictures, from, head.transform.translation.truncate());
            }
            pictures.push(head);
        } else if !spell.spell.runic_def(spell.rune).is_channelled()
            || owner
                .and_then(|(_, channel)| channel)
                .is_some_and(|c| c.cast == spell.cast)
        {
            ground(&map, &mut pictures, spell, caster, time.elapsed_secs());
            rain(&map, &mut pictures, spell.spell, &spell.aim, spell.elapsed);
        }
    }

    // Reuse even the links of a shrinking chain and the flames of the next wall.
    let mut needed = pictures.iter_mut().take(1024);
    for (mut transform, mut sprite, mut anchor, mut visibility) in &mut pool {
        let Some(picture) = needed.next() else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let at = &mut picture.transform.translation;
        *at = zoom.fit(at.truncate()).extend(at.z);
        transform.set_if_neq(picture.transform);
        set_sheet(&mut sprite, &atlas, picture.sheet);
        set_frame(&mut sprite, &mut anchor, picture.frame, false);
    }
    for picture in needed {
        commands.spawn((
            Live,
            atlas.sprite(picture.sheet, picture.frame),
            picture.transform,
            DespawnOnExit(AppState::Playing),
        ));
    }
}
