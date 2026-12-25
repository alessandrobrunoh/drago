//! Draws or converts every image of the game and packs them in four sheets.
//!
//! Run it from the project folder: `cargo run --manifest-path tools/atlas/Cargo.toml`.

use std::{error::Error, fmt::Write as _, fs, path::Path};

use image::{Rgba, RgbaImage, imageops};

mod characters;
mod convert;
mod dragon;
mod effects;
mod paint;
mod palette;
mod scenery;

use characters::{Weapon, Who};
use paint::View;

const SHEET_WIDTH: u32 = 2048;
const SHEET_LIMIT: u32 = 2048;
/// Empty pixels between two frames.
const GAP: u32 = 1;

/// Frames of the same kind: `frames[subject][frame]`.
struct Group {
    name: &'static str,
    about: &'static str,
    anchor: (f32, f32),
    frames: Vec<Vec<RgbaImage>>,
}

struct Sheet {
    file: &'static str,
    groups: Vec<Group>,
}

/// Position of a frame in its sheet; the anchor is relative to its corner.
struct Placed {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    anchor: (i32, i32),
}

fn main() -> Result<(), Box<dyn Error>> {
    let source = Path::new("art/source");
    let output = Path::new("assets/atlas");
    if !Path::new("Cargo.toml").exists() || !Path::new("src/render").exists() {
        return Err("run this tool from the game's folder".into());
    }
    fs::create_dir_all(output)?;

    let mut table = String::from(
        "//! Position of every frame. Written by `tools/atlas`: do not edit.\n\n\
         use super::atlas::Frame;\n\n\
         const fn f(x: u16, y: u16, w: u16, h: u16, ax: i16, ay: i16) -> Frame {\n    \
         Frame { x, y, w, h, ax, ay }\n}\n",
    );
    let mut sizes = Vec::new();
    for mut sheet in sheets() {
        for group in &mut sheet.groups {
            for (index, frames) in group.frames.iter_mut().enumerate() {
                if let Some(images) = convert::replacement(source, group.name, index, frames)? {
                    println!("{} {index}: from art/source", group.name);
                    *frames = images;
                }
            }
        }
        let (image, placed) = pack(&sheet)?;
        image.save(output.join(sheet.file))?;
        println!("{}: {}x{}", sheet.file, image.width(), image.height());
        sizes.push(image.dimensions());
        for (group, subjects) in sheet.groups.iter().zip(placed) {
            write_group(&mut table, group, &subjects)?;
        }
    }
    writeln!(
        table,
        "\n/// Width and height of each image, in the order of `Sheet`."
    )?;
    writeln!(table, "#[rustfmt::skip]")?;
    writeln!(
        table,
        "pub const SHEET_SIZES: [(u16, u16); {}] = {sizes:?};",
        sizes.len()
    )?;
    fs::write("src/render/frames.rs", table)?;
    save_palette()?;
    Ok(())
}

fn sheets() -> [Sheet; 4] {
    [
        Sheet {
            file: "characters.png",
            groups: vec![bodies(), weapons()],
        },
        Sheet {
            file: "dragon.png",
            groups: vec![dragon_frames()],
        },
        Sheet {
            file: "environment.png",
            groups: environment(),
        },
        Sheet {
            file: "effects.png",
            groups: effect_groups(),
        },
    ]
}

/// Frames of both views, one after the other, for all animations.
fn all_poses(draw: impl Fn(View, characters::Animation, usize) -> RgbaImage) -> Vec<RgbaImage> {
    let mut frames = Vec::new();
    for view in View::ALL {
        for (animation, count) in characters::ANIMATIONS {
            frames.extend((0..count).map(|frame| draw(view, animation, frame)));
        }
    }
    frames
}

fn bodies() -> Group {
    let who = [Who::Player, Who::Goblin, Who::Archer, Who::Shaman];
    Group {
        name: "BODIES",
        about: "Player, goblin, archer and shaman: front view, then back view.",
        anchor: characters::FEET,
        frames: who
            .map(|who| {
                all_poses(|view, animation, frame| {
                    characters::character(who, view, animation, frame)
                })
            })
            .into(),
    }
}

fn weapons() -> Group {
    let weapons = [Weapon::Sword, Weapon::Bow, Weapon::Staff, Weapon::Spear];
    Group {
        name: "WEAPONS",
        about: "The player's weapons, frame by frame with its body.",
        anchor: characters::FEET,
        frames: weapons
            .map(|weapon| {
                all_poses(|view, animation, frame| {
                    characters::weapon(weapon, view, animation, frame)
                })
            })
            .into(),
    }
}

fn dragon_frames() -> Group {
    let frames = View::ALL
        .into_iter()
        .map(|view| {
            dragon::ANIMATIONS
                .iter()
                .flat_map(|&(animation, count)| {
                    (0..count).map(move |frame| dragon::frame(view, animation, frame))
                })
                .collect()
        })
        .collect();
    Group {
        name: "DRAGON",
        about: "Front view, then back view.",
        anchor: dragon::FEET,
        frames,
    }
}

fn environment() -> Vec<Group> {
    let corner = (0.0, 0.0);
    let mut groups = vec![
        Group {
            name: "TILES",
            about: "Four variants of each ground material.",
            anchor: corner,
            frames: scenery::MATERIALS
                .iter()
                .map(|&material| {
                    (0..4)
                        .map(|variant| scenery::tile(material, variant))
                        .collect()
                })
                .collect(),
        },
        Group {
            name: "EDGES",
            about: "Border of each material, spilling from each side of a tile.",
            anchor: corner,
            frames: scenery::MATERIALS
                .iter()
                .map(|&material| (0..4).map(|side| scenery::edge(material, side)).collect())
                .collect(),
        },
        Group {
            name: "PROPS",
            about: "Four variants of each prop.",
            anchor: scenery::PROP_FOOT,
            frames: scenery::PROPS
                .iter()
                .map(|&prop| {
                    (0..scenery::VARIANTS)
                        .map(|variant| scenery::prop(prop, variant))
                        .collect()
                })
                .collect(),
        },
        Group {
            name: "CHEST",
            about: "Closed and open.",
            anchor: scenery::CHEST_FOOT,
            frames: vec![vec![scenery::chest(false), scenery::chest(true)]],
        },
        Group {
            name: "TOWER",
            about: "Of nobody, then of each team.",
            anchor: scenery::TOWER_FOOT,
            frames: vec![
                [palette::BONE, palette::CRYSTAL, palette::RED]
                    .map(scenery::tower)
                    .into(),
            ],
        },
        Group {
            name: "FLAGS",
            about: "One for each team.",
            anchor: scenery::FLAG_FOOT,
            frames: vec![[palette::CRYSTAL, palette::RED].map(scenery::flag).into()],
        },
        Group {
            name: "CLIFFS",
            about: "Four variants under the bottom left and bottom right side of a tile.",
            anchor: corner,
            frames: (0..2)
                .map(|side| {
                    (0..4)
                        .map(|variant| scenery::cliff(side, variant))
                        .collect()
                })
                .collect(),
        },
        Group {
            name: "CLOUDS",
            about: "Seen from the island in the sky.",
            anchor: (
                scenery::CLOUD_SIZE.0 as f32 / 2.0,
                scenery::CLOUD_SIZE.1 as f32 / 2.0,
            ),
            frames: vec![(0..4).map(scenery::cloud).collect()],
        },
    ];
    // Here, and not with the effects, so that ground and tree shadows share an
    // image and are drawn together. Each one is centered on its own size.
    for (index, name) in [
        "SHADOW_SMALL",
        "SHADOW_MEDIUM",
        "SHADOW_LARGE",
        "SHADOW_DRAGON",
    ]
    .into_iter()
    .enumerate()
    {
        let (width, height) = effects::SHADOWS[index];
        groups.push(Group {
            name,
            about: "Shadow on the ground.",
            anchor: (width as f32 / 2.0, height as f32 / 2.0),
            frames: vec![vec![effects::shadow(index)]],
        });
    }
    groups
}

fn effect_groups() -> Vec<Group> {
    vec![
        Group {
            name: "SPARKS",
            about: "Particles of each spell look, fading over four frames.",
            anchor: (8.0, 8.0),
            frames: (0..effects::SPARKS.len())
                .map(|look| (0..4).map(|frame| effects::spark(look, frame)).collect())
                .collect(),
        },
        Group {
            name: "ARROWS",
            about: "Sixteen directions, clockwise from the right.",
            anchor: (16.0, 16.0),
            frames: vec![(0..effects::ARROW_ANGLES).map(effects::arrow).collect()],
        },
        Group {
            name: "METEOR",
            about: "Falling meteor.",
            anchor: (24.0, 48.0),
            frames: vec![vec![effects::meteor()]],
        },
        Group {
            name: "STARS",
            about: "Turning over a stunned head.",
            anchor: (16.0, 8.0),
            frames: vec![(0..4).map(effects::stars).collect()],
        },
        Group {
            name: "CLICK",
            about: "Mark on the ground where the player clicked.",
            anchor: (16.0, 8.0),
            frames: vec![(0..4).map(effects::click_mark).collect()],
        },
        Group {
            name: "SPELL_ICONS",
            about: "One icon for each spell.",
            anchor: (0.0, 0.0),
            frames: vec![(0..22).map(effects::spell_icon).collect()],
        },
        Group {
            name: "ITEM_ICONS",
            about: "One icon for each item.",
            anchor: (0.0, 0.0),
            frames: vec![(0..10).map(effects::item_icon).collect()],
        },
    ]
}

/// Smallest rectangle with something in it, or one pixel for an empty image.
fn trim(image: &RgbaImage) -> (u32, u32, u32, u32) {
    let mut area = (image.width(), image.height(), 0, 0);
    for (x, y, pixel) in image.enumerate_pixels() {
        if pixel[3] > 0 {
            area = (
                area.0.min(x),
                area.1.min(y),
                area.2.max(x + 1),
                area.3.max(y + 1),
            );
        }
    }
    if area.2 == 0 {
        (0, 0, 1, 1)
    } else {
        (area.0, area.1, area.2 - area.0, area.3 - area.1)
    }
}

/// Frames of a sheet: by group, then by strip.
type Layout = Vec<Vec<Vec<Placed>>>;

/// Places frames in rows, the tallest first. Icons keep their full size.
fn pack(sheet: &Sheet) -> Result<(RgbaImage, Layout), String> {
    let mut order = Vec::new();
    for (g, group) in sheet.groups.iter().enumerate() {
        let keep_size = group.name.ends_with("ICONS");
        for (s, frames) in group.frames.iter().enumerate() {
            for (f, image) in frames.iter().enumerate() {
                let area = if keep_size {
                    (0, 0, image.width(), image.height())
                } else {
                    trim(image)
                };
                order.push((area, (g, s, f)));
            }
        }
    }
    order.sort_by_key(|&((_, _, _, height), index)| (std::cmp::Reverse(height), index));

    let (mut x, mut y, mut row) = (GAP, GAP, 0);
    let mut spots = std::collections::BTreeMap::new();
    let mut image = RgbaImage::new(SHEET_WIDTH, SHEET_LIMIT);
    for ((left, top, width, height), index) in order {
        if x + width + GAP > SHEET_WIDTH {
            (x, y, row) = (GAP, y + row + GAP, 0);
        }
        if y + height + GAP > SHEET_LIMIT {
            return Err(format!("{}: frames do not fit", sheet.file));
        }
        let (g, s, f) = index;
        let group = &sheet.groups[g];
        let cut = imageops::crop_imm(&group.frames[s][f], left, top, width, height).to_image();
        imageops::replace(&mut image, &cut, x.into(), y.into());
        let anchor = (
            group.anchor.0 as i32 - left as i32,
            group.anchor.1 as i32 - top as i32,
        );
        spots.insert(
            index,
            Placed {
                x,
                y,
                width,
                height,
                anchor,
            },
        );
        x += width + GAP;
        row = row.max(height);
    }
    let used = (y + row + GAP).next_multiple_of(4).min(SHEET_LIMIT);
    let image = imageops::crop_imm(&image, 0, 0, SHEET_WIDTH, used).to_image();

    let mut placed: Vec<Vec<Vec<Placed>>> = sheet
        .groups
        .iter()
        .map(|group| group.frames.iter().map(|_| Vec::new()).collect())
        .collect();
    for ((g, s, _), spot) in spots {
        placed[g][s].push(spot);
    }
    Ok((image, placed))
}

fn write_group(table: &mut String, group: &Group, subjects: &[Vec<Placed>]) -> std::fmt::Result {
    let count = subjects.first().map_or(0, Vec::len);
    writeln!(table, "\n/// {}", group.about)?;
    writeln!(table, "#[rustfmt::skip]")?;
    writeln!(
        table,
        "pub static {}: [[Frame; {count}]; {}] = [",
        group.name,
        subjects.len()
    )?;
    for frames in subjects {
        writeln!(table, "    [")?;
        for Placed {
            x,
            y,
            width,
            height,
            anchor,
        } in frames
        {
            let (ax, ay) = anchor;
            writeln!(table, "        f({x}, {y}, {width}, {height}, {ax}, {ay}),")?;
        }
        writeln!(table, "    ],")?;
    }
    writeln!(table, "];")
}

/// One row for each ramp, to use as a reference when drawing or generating.
fn save_palette() -> Result<(), image::ImageError> {
    const CELL: u32 = 16;
    let rows = palette::ALL.len() as u32;
    RgbaImage::from_fn(5 * CELL, rows * CELL, |x, y| {
        let [r, g, b] = palette::ALL[(y / CELL) as usize][(x / CELL) as usize];
        Rgba([r, g, b, 255])
    })
    .save("art/palette.png")
}
