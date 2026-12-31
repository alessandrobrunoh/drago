//! Pictures of the models for the windows: the face of everybody, and the whole
//! body of the heroes. `tools/models/portraits.html` takes them.

use super::{
    atlas::Frame,
    scene::shapes::{Hero, Shape},
};
use crate::actors::ActorKind;

/// Side of a face, and of the picture of a body, in pixels.
const FACE: u16 = 256;
const BODY: (u16, u16) = (512, 768);
const COLUMNS: u16 = 8;
/// Rows of faces over the bodies.
const ROWS: u16 = 3;

const fn face_at(index: u16) -> Frame {
    Frame {
        x: index % COLUMNS * FACE,
        y: index / COLUMNS * FACE,
        w: FACE,
        h: FACE,
        ax: 0,
        ay: 0,
    }
}

const fn body_at(index: u16) -> Frame {
    Frame {
        x: index * BODY.0,
        y: ROWS * FACE,
        w: BODY.0,
        h: BODY.1,
        ax: 0,
        ay: 0,
    }
}

/// In the order of `FACES` in `tools/models/portraits.html`.
static FACES: [Frame; 20] = {
    let mut all = [face_at(0); 20];
    let mut index = 0;
    while index < all.len() {
        all[index] = face_at(index as u16);
        index += 1;
    }
    all
};
static BODIES: [Frame; 4] = [body_at(0), body_at(1), body_at(2), body_at(3)];

const fn row(hero: Hero) -> usize {
    match hero {
        Hero::Tank => 0,
        Hero::Fire => 1,
        Hero::Holy => 2,
        Hero::Arcane => 3,
    }
}

/// The face of a character, on [`Sheet::Portraits`](super::atlas::Sheet): a square.
/// `hero` is who it looks like, as [`Solid::hero`](super::scene::people::Solid::hero)
/// says, if it is a person.
pub fn face(kind: ActorKind, hero: Option<Hero>) -> &'static Frame {
    let hero = hero.or_else(|| Hero::of_mask(kind));
    let index = match (hero, Shape::of_enemy(kind)) {
        (Some(hero), _) => row(hero),
        (None, Some(shape)) => match shape {
            Shape::Goblin => 4,
            Shape::Archer => 5,
            Shape::Shaman => 6,
            Shape::Dragon => 7,
            Shape::Bloat => 8,
            Shape::Grub => 9,
            Shape::Leech => 10,
            Shape::Moth => 11,
            Shape::GreatMoth => 12,
            Shape::Heart => 13,
            Shape::Keeper => 14,
            Shape::Snuffer => 15,
            Shape::Faceless => 16,
            Shape::Horse => 17,
            Shape::Wolf => 18,
            Shape::Cub => 19,
            Shape::Hero(hero, _) | Shape::Rider(hero) => row(hero),
            Shape::Townsfolk(_) => row(Hero::Fire),
        },
        (None, None) => row(Hero::Fire),
    };
    &FACES[index]
}

/// The whole body of a hero, two wide and three tall, on the same picture.
pub fn body(hero: Hero) -> &'static Frame {
    &BODIES[row(hero)]
}
