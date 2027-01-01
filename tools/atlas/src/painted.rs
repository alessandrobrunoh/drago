//! The painted icons and runes. `npm run icons`, in `tools/models`, writes one
//! picture for each in `art/icons`: here they take the place of the drawings, with
//! all their colours. What has no picture keeps its drawing, made large.
use std::path::{Path, PathBuf};

use image::{RgbaImage, imageops};

use crate::{icons, smooth};

const FOLDER: &str = "art/icons";
/// Side of an icon in `icons.png`.
pub const SIDE: u32 = 128;
/// Around each icon its border goes on for this many pixels: the smaller copies
/// that the game makes never mix two icons. With the icon it is a multiple of 8.
pub const EDGE: u32 = 4;

/// Files of the pictures of a group of `icons.png`, in its order.
pub fn names(group: &str) -> Vec<String> {
    let of = |folder: &str, names: &mut dyn Iterator<Item = String>| {
        names.map(|name| format!("{folder}/{name}")).collect()
    };
    let signs = |names: &[&str]| of("signs", &mut names.iter().map(|name| name.to_string()));
    match group {
        "SPELL_ICONS" => of("spells", &mut icons::spell_names().map(str::to_owned)),
        "STATUS_ICONS" => {
            let mut names = icons::STATUSES.iter().map(|sign| sign.0.to_owned());
            of("statuses", &mut names)
        }
        "ITEM_ICONS" => of("items", &mut icons::item_names()),
        "FOCUS_ICON" => signs(&["Focus"]),
        "RESIST_ICON" => signs(&["ResistStun", "ResistRoot", "ResistSilence", "ResistShove"]),
        "GOLD_ICON" => signs(&["Gold"]),
        "FAME_ICON" => signs(&["Fame"]),
        _ => Vec::new(),
    }
}

fn path(name: &str) -> PathBuf {
    Path::new(FOLDER).join(format!("{name}.png"))
}

fn sized(image: RgbaImage, side: u32) -> RgbaImage {
    if image.dimensions() == (side, side) {
        return image;
    }
    imageops::resize(&image, side, side, imageops::CatmullRom)
}

/// The picture of an icon or of a rune, or None when nobody has painted it.
fn picture(name: &str, side: u32) -> Result<Option<RgbaImage>, String> {
    let path = path(name);
    if !path.exists() {
        println!("{}: not there, the drawing stays", path.display());
        return Ok(None);
    }
    let image = image::open(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(Some(sized(image.into_rgba8(), side)))
}

/// Puts the pictures in the place of the drawings of a group.
pub fn icons(group: &str, drawings: &mut [RgbaImage]) -> Result<(), String> {
    let names = names(group);
    assert_eq!(names.len(), drawings.len(), "a name for each of {group}");
    for (name, drawing) in names.iter().zip(drawings) {
        *drawing = match picture(name, SIDE)? {
            Some(picture) => picture,
            None => sized(smooth::smooth(drawing), SIDE),
        };
    }
    Ok(())
}

const RUNES: [&str; 4] = ["Fire", "Stone", "Holy", "Arcane"];
/// Sides of a rune and of a seal in `runes.png`, and from one to the next.
const RUNE: u32 = 18 * smooth::TIMES;
const SEAL: u32 = 48 * smooth::TIMES;
const GAP: u32 = smooth::TIMES;

/// Name, corner and side of each picture of `runes.png`. The places are those that
/// `render/atlas.rs` knows.
fn places() -> Vec<(String, (u32, u32), u32)> {
    let mut places = Vec::new();
    for (row, end) in ["", "Broken"].iter().enumerate() {
        for (column, rune) in RUNES.iter().enumerate() {
            let x = (row * RUNES.len() + column) as u32 * (RUNE + GAP) + GAP;
            places.push((format!("runes/{rune}{end}"), (x, GAP), RUNE));
            let at = (
                column as u32 * (SEAL + GAP) + GAP,
                row as u32 * (SEAL + GAP) + RUNE + 2 * GAP,
            );
            places.push((format!("runes/seal{rune}{end}"), at, SEAL));
        }
    }
    let last = RUNES.len() as u32 * (SEAL + GAP) + GAP;
    places.push(("runes/sealNone".to_owned(), (last, RUNE + 2 * GAP), SEAL));
    places
}

/// Puts the pictures over the drawn sheet of the runes, already made large.
pub fn runes(sheet: &mut RgbaImage) -> Result<(), String> {
    for (name, (x, y), side) in places() {
        if let Some(picture) = picture(&name, side)? {
            imageops::replace(sheet, &picture, x.into(), y.into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runes as drawn;

    /// The tests run in the folder of the tool.
    fn open(name: &str) -> RgbaImage {
        let path = Path::new("../..").join(path(name));
        image::open(&path)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()))
            .into_rgba8()
    }

    #[test]
    fn every_icon_is_painted() {
        for group in [
            "SPELL_ICONS",
            "STATUS_ICONS",
            "FOCUS_ICON",
            "RESIST_ICON",
            "GOLD_ICON",
            "FAME_ICON",
            "ITEM_ICONS",
        ] {
            for name in names(group) {
                let image = open(&name);
                assert_eq!(image.dimensions(), (SIDE, SIDE), "{name}");
                // Spells and statuses fill their square, the things lie on anything.
                let is_thing = matches!(group, "GOLD_ICON" | "FAME_ICON" | "ITEM_ICONS");
                let filled = image.pixels().all(|pixel| pixel[3] == 255);
                assert_eq!(filled, !is_thing, "{name}");
            }
        }
    }

    #[test]
    fn the_runes_lie_where_they_were_drawn() {
        let sheet = drawn::sheet();
        let mut covered = RgbaImage::new(
            sheet.width() * smooth::TIMES,
            sheet.height() * smooth::TIMES,
        );
        for (name, (x, y), side) in places() {
            let image = open(&name);
            assert_eq!(image.dimensions(), (side, side), "{name}");
            assert!(x + side < covered.width() && y + side < covered.height());
            for (_, _, pixel) in imageops::crop(&mut covered, x, y, side, side)
                .to_image()
                .enumerate_pixels()
            {
                assert_eq!(pixel[3], 0, "{name} lies on another");
            }
            let full = RgbaImage::from_pixel(side, side, image::Rgba([255; 4]));
            imageops::replace(&mut covered, &full, x.into(), y.into());
        }
        // Nothing of the drawings is left out.
        for (x, y, pixel) in sheet.enumerate_pixels() {
            if pixel[3] > 0 {
                let at = (x * smooth::TIMES, y * smooth::TIMES);
                assert_eq!(covered.get_pixel(at.0, at.1)[3], 255, "{x}, {y}");
            }
        }
    }
}
