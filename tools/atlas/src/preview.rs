//! Enlarged pictures to judge the drawings, without writing the sheets:
//!
//! * `preview <file.png> weapon <name> <frames>`: the player with a weapon, a row
//!   for each direction. The frames are numbers and ranges, as in `0,14-20`.
//! * `preview <file.png> icons [text]`: weapons in their three tiers, then spells.
//!   With a text, only the names that contain it.
//! * `preview <file.png> passages`: the ways between the floors, a row for each
//!   dungeon.
//! * `preview <file.png> runes`: the runes, the broken ones and the seals.
use crate::{
    Point, arsenal, characters,
    dungeons::{self, passages},
    icons,
    paint::Canvas,
    palette::GRASS_MEADOW,
    runes,
};
use image::{Rgba, RgbaImage, imageops};
use std::error::Error;

const SCALE: u32 = 3;
/// The same as in the sheets: the weapons are cut with a mask of this size.
const CELL: Point = (112, 112);
const FOOT: Point = (56, 68);

pub fn save(args: &[String]) -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    let (file, image) = match args[..] {
        [file, "weapon", name, frames] => (file, weapon(name, &numbers(frames)?)?),
        [file, "icons"] => (file, signs("")),
        [file, "icons", text] => (file, signs(text)),
        [file, "passages"] => (file, passages()),
        [file, "runes"] => (file, runes()),
        _ => {
            let usage =
                "preview <file.png> weapon <name> <frames> | icons [text] | passages | runes";
            return Err(usage.into());
        }
    };
    let (w, h) = (image.width() * SCALE, image.height() * SCALE);
    imageops::resize(&image, w, h, imageops::Nearest).save(file)?;
    Ok(())
}

fn runes() -> RgbaImage {
    let runes = runes::sheet();
    let mut sheet = meadow(runes.width() as i32, runes.height() as i32);
    imageops::overlay(&mut sheet, &runes, 0, 0);
    sheet
}

fn passages() -> RgbaImage {
    let size = passages::SIZE;
    let mut sheet = meadow(size.0 * passages::ROWS as i32, size.1 * 3);
    for row in 0..dungeons::COUNT * passages::ROWS {
        let mut c = Canvas::new(size, passages::ANCHOR);
        dungeons::passage(&mut c, row, 2);
        let (line, column) = (row / passages::ROWS, row % passages::ROWS);
        let at = (column as i64 * size.0 as i64, line as i64 * size.1 as i64);
        imageops::overlay(&mut sheet, &c.image, at.0, at.1);
    }
    sheet
}

fn numbers(text: &str) -> Result<Vec<usize>, Box<dyn Error>> {
    let mut frames = Vec::new();
    for part in text.split(',') {
        let (first, last) = part.split_once('-').unwrap_or((part, part));
        frames.extend(first.parse::<usize>()?..=last.parse()?);
    }
    if frames.iter().any(|&frame| frame >= characters::VIEW) {
        return Err("no such frame".into());
    }
    Ok(frames)
}

fn weapon(name: &str, frames: &[usize]) -> Result<RgbaImage, Box<dyn Error>> {
    let names = characters::weapons();
    let base = name.trim_end_matches(['2', '3']);
    let index = names.iter().position(|&other| other == base);
    let index = index.ok_or("no such weapon")?;
    let tier = icons::TIERS
        .iter()
        .position(|&tier| tier == &name[base.len()..]);
    let row = tier.ok_or("no such tier")? * names.len() + index;
    let mut sheet = meadow(CELL.0 * frames.len() as i32, CELL.1 * 5);
    for view in 0..5 {
        for (column, frame) in frames.iter().enumerate() {
            let index = view * characters::VIEW + frame;
            let mut body = Canvas::new(CELL, FOOT);
            characters::body(&mut body, 0, index);
            let mut held = Canvas::new(CELL, FOOT);
            characters::weapon(&mut held, row, index);
            held.join_clusters();
            let at = (
                column as i64 * i64::from(CELL.0),
                view as i64 * i64::from(CELL.1),
            );
            imageops::overlay(&mut sheet, &body.image, at.0, at.1);
            imageops::overlay(&mut sheet, &held.image, at.0, at.1);
        }
    }
    Ok(sheet)
}

fn signs(text: &str) -> RgbaImage {
    const COLUMNS: usize = 12;
    let mut cells = Vec::new();
    let mut add = |draw: fn(&mut Canvas, usize, usize), index| {
        let mut c = Canvas::new((18, 18), (0, 0));
        draw(&mut c, 0, index);
        cells.push(c.image);
    };
    let items: Vec<_> = icons::item_names().collect();
    for name in arsenal::weapons().map(|weapon| weapon.icon.0) {
        for tier in icons::TIERS {
            if name.contains(text) {
                let full = format!("{name}{tier}");
                add(
                    icons::item,
                    items.iter().position(|item| *item == full).expect("drawn"),
                );
            }
        }
    }
    for (name, _) in arsenal::spells() {
        if name.contains(text) {
            add(
                icons::spell,
                icons::spell_names()
                    .position(|spell| spell == *name)
                    .expect("drawn"),
            );
        }
    }
    let lines = cells.len().div_ceil(COLUMNS).max(1);
    let mut sheet = meadow(COLUMNS as i32 * 22, lines as i32 * 22);
    for (index, icon) in cells.iter().enumerate() {
        let at = (
            (index % COLUMNS * 22 + 2) as i64,
            (index / COLUMNS * 22 + 2) as i64,
        );
        imageops::overlay(&mut sheet, icon, at.0, at.1);
    }
    sheet
}

fn meadow(w: i32, h: i32) -> RgbaImage {
    let [r, g, b] = GRASS_MEADOW[1];
    RgbaImage::from_pixel(w as u32, h as u32, Rgba([r, g, b, 255]))
}
