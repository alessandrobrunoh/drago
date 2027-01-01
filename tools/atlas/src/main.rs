//! Run from the project folder: `cargo run --manifest-path tools/atlas/Cargo.toml`.
use image::{
    ImageEncoder, Rgba, RgbaImage,
    codecs::png::{CompressionType, FilterType, PngEncoder},
    imageops,
};
use std::{error::Error, fmt::Write as _, fs, path::Path};

mod arsenal;
mod characters;
mod city;
mod convert;
mod dragon;
mod dungeons;
mod effects;
mod giants;
mod icons;
mod mounts;
mod paint;
mod painted;
mod palette;
mod preview;
mod raw;
mod rock;
mod runes;
mod scenery;
mod smooth;
mod spells;

use dungeons::dead_dragon::signs;
use paint::Canvas;

type Point = (i32, i32);
type Painter = fn(&mut Canvas, usize, usize);

struct Group {
    name: &'static str,
    anchor: Point,
    frames: Vec<Vec<RgbaImage>>,
}

fn group(
    name: &'static str,
    rows: usize,
    count: usize,
    size: Point,
    anchor: Point,
    paint: impl Fn(&mut Canvas, usize, usize),
) -> Group {
    let frames = (0..rows)
        .map(|row| {
            (0..count)
                .map(|frame| {
                    let mut c = Canvas::new(size, anchor);
                    paint(&mut c, row, frame);
                    if matches!(
                        name,
                        "PROPS"
                            | "RAW"
                            | "GIANTS"
                            | "PALISADE"
                            | "BUILDINGS"
                            | "VAULT"
                            | "CHEST"
                            | "SACK"
                            | "COINS"
                            | "TOWER"
                            | "FLAGS"
                            | "BODIES"
                            | "CRAFTERS"
                            | "WEAPONS"
                            | "DRAGON"
                            | "MOUNTS"
                            | "DUNGEON_PROPS"
                            | "DUNGEON_WALLS"
                            | "PORTALS"
                    ) || dungeons::is_boss(name)
                    {
                        c.join_clusters();
                    }
                    if matches!(name, "BODIES" | "CRAFTERS" | "DRAGON" | "MOUNTS")
                        || dungeons::is_boss(name)
                    {
                        c.close_pinholes(palette::INK);
                    }
                    c.image
                })
                .collect()
        })
        .collect();
    Group {
        name,
        anchor,
        frames,
    }
}

fn tile(c: &mut Canvas, row: usize, v: usize) {
    match row.checked_sub(scenery::GROUNDS) {
        Some(row) => dungeons::tile(c, row, v),
        None => scenery::tile(c, row, v),
    }
}

/// The only sheet whose pictures are painted: see [`painted`].
const ICONS: &str = "icons.png";
/// Kinds of ground, those of the dungeons included.
const TILES: usize = scenery::GROUNDS + dungeons::COUNT * 2;
/// Frames in the strip of a character: five directions.
const STRIP: usize = characters::VIEW * 5;

fn sheets() -> [(&'static str, Vec<Group>); 8] {
    let actor = |name, rows, draw: Painter| group(name, rows, STRIP, (112, 112), (56, 68), draw);
    let icons = |name, count, draw: Painter| group(name, 1, count, (18, 18), (0, 0), draw);
    let mut environment = vec![
        group("TILES", TILES, 4, (48, 24), (0, 0), tile),
        group("PROPS", 15, 4, (96, 108), (48, 93), scenery::prop),
        group("RAW", 8, 4, (96, 108), (48, 93), raw::raw),
        group("GIANTS", 4, 4, (176, 240), (88, 222), giants::giant),
        group("PALISADE", 1, 4, (64, 60), (32, 48), city::palisade),
        group("BUILDINGS", 3, 1, (176, 160), (88, 116), city::building),
        group("VAULT", 1, 1, (56, 60), (28, 42), city::vault),
        group("CHEST", 1, 5, (48, 48), (24, 35), scenery::chest),
        group("SACK", 1, 1, (26, 28), (13, 21), scenery::sack),
        // Piles of Gold, from the smallest.
        group("COINS", 1, 3, (30, 25), (15, 15), scenery::coins),
        // Island in the sky. Towers: of nobody, then of each team.
        group("TOWER", 1, 3, (88, 152), (44, 132), scenery::tower),
        group("FLAGS", 1, 2, (72, 104), (16, 94), scenery::flag),
        group("CLOUDS", 1, 4, (190, 72), (95, 36), scenery::cloud),
        // Strips for the edges of the ground, cut into columns by the game.
        group("FACES", 6, 1, (rock::STRIP, 36), (0, 0), rock::face),
        group("HANGS", 1, 1, (rock::STRIP, 48), (0, 0), rock::hang),
        group("SHADOW_FOOT", 1, 1, (1, 9), (0, 0), rock::foot_shadow),
        group("RIDGES", 1, 1, (1, 3), (0, 0), rock::ridge),
        // Under the bottom left and bottom right side of the stairs.
        group("LOW_WALLS", 2, 4, (48, 38), (0, 0), scenery::low_wall),
        group("STAIRS", 2, 4, (48, 38), (0, 12), scenery::stairs),
        group("RUINS", 16, 4, (48, 52), (24, 39), rock::ruin),
        // Rows of each dungeon one after the other.
        group(
            "DUNGEON_WALLS",
            dungeons::COUNT * dungeons::JOINS,
            4,
            (48, 84),
            (24, 71),
            dungeons::wall,
        ),
        group(
            "DUNGEON_PROPS",
            dungeons::COUNT * dungeons::PROPS,
            4,
            (96, 108),
            (48, 93),
            dungeons::prop,
        ),
    ];
    for (name, w, h) in [
        ("SHADOW_SMALL", 20, 9),
        ("SHADOW_MEDIUM", 33, 15),
        ("SHADOW_LARGE", 53, 24),
        ("SHADOW_DRAGON", 113, 50),
    ] {
        environment.push(group(name, 1, 1, (w, h), (w / 2, h / 2), scenery::shadow));
    }
    let effect = |name, rows, count, w, h, draw: Painter| {
        group(name, rows, count, (w, h), (w / 2, h / 2), draw)
    };
    let giant = |name, draw: Painter| group(name, 5, 55, (224, 176), (112, 112), draw);
    let mut dungeons = vec![group(
        "PORTALS",
        dungeons::COUNT * 2,
        8,
        (128, 128),
        (64, 104),
        dungeons::portal,
    )];
    dungeons.push(group(
        "PASSAGES",
        dungeons::COUNT * dungeons::passages::ROWS,
        dungeons::passages::FRAMES,
        dungeons::passages::SIZE,
        dungeons::passages::ANCHOR,
        dungeons::passage,
    ));
    // How the Faceless steals a face.
    dungeons.push(group(
        "THIEF_MIRROR",
        1,
        8,
        (48, 56),
        (24, 28),
        dungeons::masquerade::hand_mirror,
    ));
    dungeons.push(group(
        "THIEF_SHARDS",
        3,
        8,
        (16, 16),
        (8, 8),
        dungeons::masquerade::shard,
    ));
    dungeons.push(group(
        "THIEF_BURST",
        1,
        8,
        (96, 96),
        (48, 48),
        dungeons::masquerade::shatter,
    ));
    // The braziers of the lighthouse: dead and lit.
    dungeons.push(group(
        "BRAZIERS",
        2,
        dungeons::lighthouse::FLICKERS,
        (64, 96),
        (32, 84),
        dungeons::lighthouse::brazier,
    ));
    dungeons.extend(dungeons::bosses().map(|boss| giant(boss.group, boss.paint)));
    // The beat of the heart of the dead dragon: the veins of the floor, for each
    // light and variant, and the crest of its wave.
    dungeons.extend([
        group("VEINS", signs::LIGHTS, 4, (48, 24), (24, 12), signs::veins),
        group("CREST", 1, signs::CREST, (40, 48), (20, 42), signs::crest),
    ]);
    [
        (
            "characters.png",
            vec![
                actor("BODIES", characters::BODIES.len(), characters::body),
                group(
                    "CRAFTERS",
                    characters::CRAFTERS.len(),
                    6,
                    (112, 112),
                    (56, 68),
                    characters::crafter,
                ),
            ],
        ),
        ("dragon.png", vec![giant("DRAGON", dragon::frame)]),
        ("environment.png", environment),
        (
            "effects.png",
            vec![
                effect("SPARKS", 10, 4, 12, 12, effects::spark),
                effect("ARROWS", 1, 16, 24, 24, effects::arrow),
                effect("ORBS", 4, 4, 16, 16, effects::orb),
                effect("LINK", 1, 1, 12, 8, effects::link),
                effect("CIRCLES", 3, 4, 212, 112, effects::circle),
                group("METEOR", 1, 4, (48, 64), (24, 64), effects::meteor),
                effect("STARS", 1, 4, 24, 12, effects::stars),
                effect("CONTROL_SIGNS", 3, 1, 12, 10, effects::control_sign),
                effect("CLICK", 1, 5, 24, 12, effects::click),
                group("MOUNT_SIGN", 1, 3, (33, 28), (16, 24), effects::mount_sign),
                group("SWINGS", 2, 96, (224, 136), (112, 80), effects::swing),
                group("WHIRL", 1, 6, (224, 160), (112, 100), effects::whirl),
                effect("IMPACTS", 10, 5, 32, 32, effects::impact),
                group("EXPLOSION", 1, 8, (160, 160), (80, 112), effects::explosion),
                effect("SHOCKWAVES", 4, 6, 288, 160, effects::shockwave),
                effect("FLAMES", 1, 8, 24, 24, effects::flame),
                group("DUST", 1, 5, (16, 16), (8, 12), effects::dust),
                group("PILLAR", 1, 6, (32, 112), (16, 104), effects::pillar),
                effect("AURAS", 5, 6, 40, 24, effects::aura),
                group("ICE_BLOCK", 1, 4, (40, 56), (20, 48), effects::ice_block),
            ],
        ),
        (
            "mounts.png",
            vec![group(
                "MOUNTS",
                mounts::NAMES.len(),
                225,
                (176, 144),
                (88, 100),
                mounts::frame,
            )],
        ),
        ("dungeons.png", dungeons),
        (
            "weapons.png",
            vec![actor(
                "WEAPONS",
                characters::weapons().len() * icons::TIERS.len()
                    + characters::TOOLS.len()
                    + characters::GIVEN.len(),
                characters::weapon,
            )],
        ),
        (
            ICONS,
            vec![
                icons("SPELL_ICONS", icons::spell_names().count(), icons::spell),
                icons("STATUS_ICONS", icons::STATUSES.len(), icons::status),
                icons("FOCUS_ICON", 1, icons::focus),
                icons("RESIST_ICON", 4, icons::resist),
                icons("GOLD_ICON", 1, icons::gold),
                icons("FAME_ICON", 1, icons::fame),
                icons("ITEM_ICONS", icons::item_names().count(), icons::item),
            ],
        ),
    ]
}

/// Functions that find a picture from the name of what it shows. A spell, an
/// item or a character without a picture does not compile.
fn lookups() -> String {
    let mut text = String::new();
    let spells: Vec<_> = icons::spell_names().map(str::to_owned).collect();
    let statuses = icons::STATUSES.iter().map(|sign| sign.0.to_owned());
    for (function, group, id, names) in [
        ("spell_icon", "SPELL_ICONS", "SpellId", spells),
        (
            "status_icon",
            "STATUS_ICONS",
            "StatusId",
            statuses.collect(),
        ),
        (
            "item_icon",
            "ITEM_ICONS",
            "ItemId",
            icons::item_names().collect(),
        ),
    ] {
        text += &format!(
            "\n#[rustfmt::skip]\npub fn {function}(id: {id}) -> &'static Frame {{\n    match id {{\n"
        );
        for (index, name) in names.iter().enumerate() {
            text += &format!("        {id}::{name} => &{group}[0][{index}],\n");
        }
        text += "    }\n}\n";
    }
    // Each name with its row. The tiers of a weapon have a row each, those of a
    // tool share one.
    let rows = |names: &[&str]| -> Vec<(String, usize)> {
        let names = names.iter().enumerate();
        names.map(|(row, name)| (name.to_string(), row)).collect()
    };
    let (weapons, tools) = (characters::weapons(), characters::TOOLS);
    let mut held = Vec::new();
    for (tier, suffix) in icons::TIERS.iter().enumerate() {
        for (base, name) in weapons.iter().enumerate() {
            held.push((format!("{name}{suffix}"), tier * weapons.len() + base));
        }
    }
    for (base, name) in tools.iter().enumerate() {
        for suffix in icons::TIERS {
            let row = icons::TIERS.len() * weapons.len() + base;
            held.push((format!("{name}{suffix}"), row));
        }
    }
    for (base, name) in characters::GIVEN.iter().enumerate() {
        let row = icons::TIERS.len() * weapons.len() + tools.len() + base;
        held.push((name.to_string(), row));
    }
    // Those with a group of their own instead of a row.
    let mut giants = vec![("Dragon", "DRAGON")];
    giants.extend(dungeons::bosses().map(|boss| (boss.actor, boss.group)));
    let bodiless: Vec<_> = giants
        .iter()
        .map(|(name, _)| format!("ActorKind::{name}"))
        .collect();
    let bodiless = bodiless.join(" | ");
    for (function, group, id, names, others, count) in [
        (
            "body",
            "BODIES",
            "ActorKind",
            rows(&characters::BODIES),
            bodiless.as_str(),
            STRIP,
        ),
        ("weapon", "WEAPONS", "ItemId", held, "_", STRIP),
        ("mount", "MOUNTS", "ItemId", rows(mounts::NAMES), "_", 225),
    ] {
        text += &format!(
            "\n#[rustfmt::skip]\npub const fn {function}(id: {id}) -> Option<&'static [Frame; {count}]> {{\n    match id {{\n"
        );
        for (name, row) in names {
            text += &format!("        {id}::{name} => Some(&{group}[{row}]),\n");
        }
        text += &format!("        {others} => None,\n    }}\n}}\n");
    }
    text += "\n/// Frames of the dragon, and of who is as big as it, in the five directions.\n\
             #[rustfmt::skip]\n\
             pub const fn giant(id: ActorKind) -> Option<&'static [[Frame; 55]; 5]> {\n    match id {\n";
    for (name, group) in giants {
        text += &format!("        ActorKind::{name} => Some(&{group}),\n");
    }
    text += "        _ => None,\n    }\n}\n";
    text += "\n#[rustfmt::skip]\npub const fn crafter(id: NpcId) -> &'static [Frame; 6] {\n    match id {\n";
    for (row, name) in characters::CRAFTERS.iter().enumerate() {
        text += &format!("        NpcId::{name} => &CRAFTERS[{row}],\n");
    }
    text += "    }\n}\n";
    text
}

fn main() -> Result<(), Box<dyn Error>> {
    if !Path::new("crates/client/src/render").exists() {
        return Err("run this tool from the game's folder".into());
    }
    let args: Vec<_> = std::env::args().skip(1).collect();
    if let Some((mode, rest)) = args.split_first() {
        return match mode.as_str() {
            "preview" => preview::save(rest),
            _ => Err("only `preview` can follow".into()),
        };
    }
    let output = Path::new("apps/client/assets/atlas");
    fs::create_dir_all(output)?;
    let mut table = String::from(
        "//! Position of every frame. Written by `tools/atlas`: do not edit.\n\n\
         use super::atlas::Frame;\n\
         use crate::{\n    \
             actors::ActorKind,\n    \
             combat::spells::{SpellId, StatusId},\n    \
             items::catalog::{ItemId, NpcId},\n\
         };\n\n\
         const fn f(x: u16, y: u16, w: u16, h: u16, ax: i16, ay: i16) -> Frame {\n    \
         Frame { x, y, w, h, ax, ay }\n}\n",
    );
    let mut sizes = Vec::new();
    for (name, mut groups) in sheets() {
        for group in &mut groups {
            for (index, frames) in group.frames.iter_mut().enumerate() {
                if name == ICONS {
                    painted::icons(group.name, frames)?;
                } else if let Some(images) =
                    convert::replacement(Path::new("art/source"), group.name, index, frames)?
                {
                    println!("{} {index}: from art/source", group.name);
                    *frames = images;
                }
            }
        }
        // All the weapons together would be too tall for some graphics cards.
        let width = if name == "weapons.png" { 4096 } else { 2048 };
        let edge = if name == ICONS { painted::EDGE } else { 0 };
        let image = pack(&groups, width, edge, &mut table)?;
        // Flat clusters compress well directly, without filtering neighboring pixels.
        let filter = if name == ICONS {
            FilterType::Adaptive
        } else {
            FilterType::NoFilter
        };
        save(&image, &output.join(name), filter)?;
        println!("{name}: {}x{}", image.width(), image.height());
        sizes.push(image.dimensions());
    }
    let mut runes = smooth::smooth(&runes::sheet());
    painted::runes(&mut runes)?;
    save(&runes, &output.join("runes.png"), FilterType::Adaptive)?;
    table += &lookups();
    writeln!(
        table,
        "\n/// Open jaws relative to the ground anchor, positive Y up.\n#[rustfmt::skip]\npub const DRAGON_MOUTH: [(i16, i16); 5] = {:?};",
        dragon::MOUTH
    )?;
    writeln!(
        table,
        "\n/// Cub's open jaws relative to the ground anchor, positive Y up.\n#[rustfmt::skip]\npub const CUB_MOUTH: [(i16, i16); 5] = {:?};",
        mounts::MOUTH
    )?;
    writeln!(
        table,
        "\n/// Width and height of each image, in the order of `Sheet`.\n#[rustfmt::skip]\npub const SHEET_SIZES: [(u16, u16); {}] = {sizes:?};",
        sizes.len()
    )?;
    // Written only when something moved: otherwise the game would be built again.
    let frames = Path::new("crates/client/src/render/frames.rs");
    if fs::read_to_string(frames).ok().as_ref() != Some(&table) {
        fs::write(frames, table)?;
    }
    RgbaImage::from_fn(48, palette::ALL.len() as u32 * 16, |x, y| {
        let [r, g, b] = palette::ALL[(y / 16) as usize][(x / 16) as usize];
        Rgba([r, g, b, 255])
    })
    .save("art/palette.png")?;
    Ok(())
}

fn save(image: &RgbaImage, path: &Path, filter: FilterType) -> Result<(), Box<dyn Error>> {
    let file = std::io::BufWriter::new(fs::File::create(path)?);
    PngEncoder::new_with_quality(file, CompressionType::Default, filter).write_image(
        image,
        image.width(),
        image.height(),
        image::ExtendedColorType::Rgba8,
    )?;
    Ok(())
}

fn trim(image: &RgbaImage) -> (u32, u32, u32, u32) {
    let (mut l, mut t, mut r, mut b) = (image.width(), image.height(), 0, 0);
    for (x, y, pixel) in image.enumerate_pixels() {
        if pixel[3] != 0 {
            l = l.min(x);
            t = t.min(y);
            r = r.max(x + 1);
            b = b.max(y + 1);
        }
    }
    if r == 0 {
        (0, 0, 1, 1)
    } else {
        (l, t, r - l, b - t)
    }
}

/// The picture with its border repeated around it.
fn edged(image: &RgbaImage, edge: u32) -> RgbaImage {
    let (w, h) = image.dimensions();
    RgbaImage::from_fn(w + 2 * edge, h + 2 * edge, |x, y| {
        let at = |place: u32, side: u32| place.saturating_sub(edge).min(side - 1);
        *image.get_pixel(at(x, w), at(y, h))
    })
}

/// Sort into shelves by height, then restore strip order for the frame table.
/// Between the frames there is an empty pixel, or the border of each repeated
/// `edge` times.
fn pack(
    groups: &[Group],
    width: u32,
    edge: u32,
    table: &mut String,
) -> Result<RgbaImage, Box<dyn Error>> {
    let gap = u32::from(edge == 0);
    let mut order = Vec::new();
    for group in groups {
        for frame in group.frames.iter().flatten() {
            let rect = if group.name.ends_with("ICONS") || group.name.ends_with("_ICON") {
                (0, 0, frame.width(), frame.height())
            } else {
                trim(frame)
            };
            order.push((order.len(), frame, rect, group.anchor));
        }
    }
    order.sort_by_key(|(_, _, (_, _, _, height), _)| std::cmp::Reverse(*height));
    let mut places = vec![String::new(); order.len()];
    let mut sheet = RgbaImage::new(width, 8192);
    let (mut x, mut y, mut row) = (gap, gap, 0);
    // In particular a weapon can move between frames without changing its shape.
    let mut placed = std::collections::BTreeMap::new();
    for (i, image, (l, t, w, h), (ax, ay)) in order {
        let cut = imageops::crop_imm(image, l, t, w, h).to_image();
        let slot = placed.entry((w, h, cut.into_raw()));
        let (u, v) = match slot {
            std::collections::btree_map::Entry::Occupied(slot) => *slot.get(),
            std::collections::btree_map::Entry::Vacant(slot) => {
                let cut = edged(&imageops::crop_imm(image, l, t, w, h).to_image(), edge);
                if x + cut.width() + gap > sheet.width() {
                    (x, y, row) = (gap, y + row + gap, 0);
                }
                if y + cut.height() + gap > sheet.height() {
                    return Err("frames do not fit".into());
                }
                imageops::replace(&mut sheet, &cut, x.into(), y.into());
                let origin = (x + edge, y + edge);
                slot.insert(origin);
                x += cut.width() + gap;
                row = row.max(cut.height());
                origin
            }
        };
        places[i] = format!(
            "        f({u}, {v}, {w}, {h}, {}, {}),\n",
            ax - l as i32,
            ay - t as i32
        );
    }
    let mut places = places.iter();
    for group in groups {
        let count = group.frames[0].len();
        writeln!(
            table,
            "\n#[rustfmt::skip]\npub static {}: [[Frame; {count}]; {}] = [",
            group.name,
            group.frames.len()
        )?;
        for frames in &group.frames {
            assert_eq!(frames.len(), count);
            table.push_str("    [\n");
            for place in places.by_ref().take(count) {
                table.push_str(place);
            }
            table.push_str("    ],\n");
        }
        table.push_str("];\n");
    }
    Ok(imageops::crop_imm(&sheet, 0, 0, width, (y + row + gap).next_multiple_of(4)).to_image())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packing_reuses_pixels_but_preserves_each_anchor() {
        let marks = group("MARKS", 1, 2, (24, 12), (12, 6), |c, _, i| {
            c.rect((i as i32 * 8 - 2, 1), 3, 2, palette::GOLD[2]);
        });
        let icons = group("ITEM_ICONS", 1, 1, (18, 18), (0, 0), |c, _, _| {
            c.rect((4, 4), 2, 2, palette::GOLD[2]);
        });
        let mut table = String::new();
        let sheet = pack(&[marks, icons], 2048, 0, &mut table).unwrap();
        assert_eq!(sheet.dimensions(), (2048, 20));
        assert!(table.contains("f(1, 1, 18, 18, 0, 0)"));
        assert!(table.contains("f(20, 1, 3, 2, 2, -1)"));
        assert!(table.contains("f(20, 1, 3, 2, -6, -1)"));
    }

    #[test]
    fn the_border_of_an_icon_goes_on_around_it() {
        let icons = group("ITEM_ICONS", 1, 2, (18, 18), (0, 0), |c, _, i| {
            c.rect((0, 0), 18, 18, palette::GOLD[i]);
        });
        let mut table = String::new();
        let sheet = pack(&[icons], 2048, 4, &mut table).unwrap();
        assert_eq!(sheet.dimensions(), (2048, 28));
        assert!(table.contains("f(4, 4, 18, 18, 0, 0)"));
        assert!(table.contains("f(30, 4, 18, 18, 0, 0)"));
        // Each has all of its 26 pixels, up to where the next one begins.
        for y in 0..26 {
            assert_eq!(sheet.get_pixel(0, y), sheet.get_pixel(25, y));
            assert_ne!(sheet.get_pixel(25, y), sheet.get_pixel(26, y));
            assert_eq!(sheet.get_pixel(51, y)[3], 255);
        }
    }

    #[test]
    fn diamonds_tile_exactly_once() {
        for material in 0..TILES {
            let mut covered = [[0u8; 48]; 24];
            for variant in 0..4 {
                let mut c = Canvas::new((48, 24), (0, 0));
                tile(&mut c, material, variant);
                for (x, y, p) in c.image.enumerate_pixels() {
                    if p[3] == 0 {
                        continue;
                    }
                    assert_eq!(p[3], 255);
                    let u = (x as usize + 24 * (variant % 2)) % 48;
                    let v = (y as usize + 12 * (variant % 2)) % 24;
                    covered[v][u] += 1;
                }
                if variant % 2 == 1 {
                    assert!(covered.iter().flatten().all(|&n| n == 1));
                    covered = [[0; 48]; 24];
                }
            }
        }
    }

    #[test]
    fn check_art_bounds_and_opacity() {
        // All of them at once: the drawings take a while.
        let mut clipped = Vec::new();
        for (sheet, groups) in sheets() {
            for group in groups {
                for (i, image) in group.frames.iter().flatten().enumerate() {
                    let (x, y, w, h) = trim(image);
                    let label = format!("{} {i}", group.name);
                    // From behind, the body can cover the whole of a short weapon.
                    let is_behind = i % STRIP >= STRIP - characters::VIEW;
                    if group.name == "WEAPONS" && is_behind && w * h == 1 {
                        continue;
                    }
                    assert!(w * h > 1, "empty frame: {label}");
                    if group.name == "DRAGON" {
                        assert!(w <= 190, "{w} wide: {label}");
                    }
                    if group.name == "MOUNTS" {
                        assert!(w <= 110, "{w} wide: {label}");
                    }
                    let must_fit = matches!(
                        group.name,
                        "DRAGON"
                            | "MOUNTS"
                            | "BODIES"
                            | "CRAFTERS"
                            | "WEAPONS"
                            | "PROPS"
                            | "RAW"
                            | "GIANTS"
                            | "PALISADE"
                            | "BUILDINGS"
                            | "VAULT"
                            | "CHEST"
                            | "SACK"
                            | "COINS"
                            | "TOWER"
                            | "FLAGS"
                            | "CLOUDS"
                            | "DUNGEON_PROPS"
                            | "DUNGEON_WALLS"
                            | "PORTALS"
                            | "PASSAGES"
                    ) || dungeons::is_boss(group.name);
                    let fits = x > 0 && y > 0 && x + w < image.width() && y + h < image.height();
                    if must_fit && !fits {
                        clipped.push(format!("{label}: {w}x{h} from {x},{y}"));
                    }
                    // Shades and edges go over any ground, and the icons are smooth.
                    let is_shade = group.name.starts_with("SHADOW") || group.name == "RIDGES";
                    if !matches!(sheet, "effects.png" | "icons.png" | "runes.png") && !is_shade {
                        assert!(
                            image.pixels().all(|p| matches!(p[3], 0 | 255)),
                            "blended: {label}"
                        );
                    }
                    if group.name == "SPELL_ICONS" {
                        assert!(image.pixels().all(|p| p[3] == 255), "not filled: {label}");
                    }
                }
            }
        }
        assert!(clipped.is_empty(), "clipped: {clipped:#?}");
    }
}
