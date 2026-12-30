//! Computes every sound of the game and writes it as a WAV file.
//!
//! Run it from the project folder: `cargo run --manifest-path tools/sounds/Cargo.toml`.
//! There are no recordings: the same code always gives the same files.

use std::{fs, io, path::Path};

mod ambience;
mod effects;
mod music;
mod synth;

use synth::{Clip, RATE};

const FOLDER: &str = "apps/client/assets/sounds";

/// Name of the file, sound, and loudest point from 0 to 1.
type Entry = (&'static str, fn() -> Clip, f32);

const SOUNDS: &[Entry] = &[
    ("swing", effects::swing, 0.7),
    ("claw", effects::claw, 0.8),
    ("whirl", effects::whirl, 0.75),
    ("hit", effects::hit, 0.85),
    ("heavy_hit", effects::heavy_hit, 0.95),
    ("hurt", effects::hurt, 0.7),
    ("shot", effects::shot, 0.75),
    ("arrow_hit", effects::arrow_hit, 0.75),
    ("light_cast", effects::light_cast, 0.6),
    ("light_hit", effects::light_hit, 0.6),
    ("heal", effects::heal, 0.65),
    ("holy", effects::holy, 0.6),
    ("purify", effects::purify, 0.6),
    ("dark_cast", effects::dark_cast, 0.7),
    ("dark_hit", effects::dark_hit, 0.75),
    ("arcane_cast", effects::arcane_cast, 0.6),
    ("arcane_hit", effects::arcane_hit, 0.65),
    ("frost", effects::frost, 0.6),
    ("stone", effects::stone, 0.8),
    ("rage", effects::rage, 0.75),
    ("dash", effects::dash, 0.65),
    ("fire", effects::fire, 0.8),
    ("burn", effects::burn, 0.55),
    ("shield", effects::shield, 0.65),
    ("chain", effects::chain, 0.75),
    ("quake", effects::quake, 0.9),
    ("silence", effects::silence, 0.6),
    ("explosion", effects::explosion, 0.95),
    ("slam", effects::slam, 0.95),
    ("roar", effects::roar, 0.95),
    ("charge", effects::charge, 0.6),
    ("step_grass", effects::step_grass, 0.6),
    ("step_stone", effects::step_stone, 0.6),
    ("dragon_step", effects::dragon_step, 0.85),
    ("hoof", effects::hoof, 0.7),
    ("mount_call", effects::mount_call, 0.7),
    ("enemy_death", effects::enemy_death, 0.7),
    ("dragon_death", effects::dragon_death, 0.95),
    ("player_death", effects::player_death, 0.75),
    ("chest_open", effects::chest_open, 0.75),
    ("sack", effects::sack, 0.55),
    ("coins", effects::coins, 0.55),
    ("equip", effects::equip, 0.6),
    ("chop", effects::chop, 0.7),
    ("mine", effects::mine, 0.65),
    ("craft", effects::craft, 0.6),
    ("window", effects::window, 0.5),
    ("button", effects::button, 0.5),
    ("error", effects::error, 0.5),
    ("wind_meadow", ambience::meadow, 0.5),
    ("wind_forest", ambience::forest, 0.5),
    ("wind_rocks", ambience::rocks, 0.5),
    ("wind_ash", ambience::ash, 0.55),
    ("music_explore", music::explore, 0.75),
    ("music_boss", music::boss, 0.85),
];

fn main() -> io::Result<()> {
    let folder = Path::new(FOLDER);
    fs::create_dir_all(folder)?;
    let mut total = 0;
    for (name, make, peak) in SOUNDS {
        let clip = make().normalized(*peak);
        let bytes = wav(&clip);
        total += bytes.len();
        println!("{name:14} {:6.2} s", clip.seconds());
        fs::write(folder.join(name).with_extension("wav"), bytes)?;
    }
    println!("{} files, {} KB", SOUNDS.len(), total / 1024);
    Ok(())
}

/// One channel, 16 bits.
fn wav(clip: &Clip) -> Vec<u8> {
    let data = clip.samples().len() as u32 * 2;
    let mut bytes = Vec::with_capacity(44 + data as usize);
    bytes.extend(b"RIFF");
    bytes.extend((36 + data).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes()); // PCM
    bytes.extend(1u16.to_le_bytes()); // Channels
    bytes.extend((RATE as u32).to_le_bytes());
    bytes.extend((RATE as u32 * 2).to_le_bytes());
    bytes.extend(2u16.to_le_bytes()); // Bytes for each sample
    bytes.extend(16u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend(data.to_le_bytes());
    for sample in clip.samples() {
        let value = (sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)).round() as i16;
        bytes.extend(value.to_le_bytes());
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_is_clean_and_can_be_heard() {
        for (name, make, peak) in SOUNDS {
            let clip = make().normalized(*peak);
            let samples = clip.samples();
            assert!(samples.iter().all(|sample| sample.is_finite()), "{name}");
            let top = samples.iter().fold(0.0_f32, |top, s| top.max(s.abs()));
            assert!((top - peak).abs() < 0.01, "{name}: {top}");
            let mean = samples.iter().sum::<f32>() / samples.len() as f32;
            assert!(mean.abs() < 0.02, "{name} is off center: {mean}");
            let power = samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32;
            assert!(power.sqrt() > 0.015, "{name} is too quiet");
        }
    }

    #[test]
    fn single_sounds_start_and_end_in_silence() {
        for (name, make, _) in SOUNDS {
            if name.starts_with("wind") || name.starts_with("music") {
                continue;
            }
            let clip = make().normalized(1.0);
            let samples = clip.samples();
            assert!(samples[0].abs() < 0.1, "{name} starts with a click");
            let last = samples[samples.len() - 1];
            assert!(last.abs() < 0.01, "{name} ends with a click");
        }
    }

    #[test]
    fn loops_have_no_click_at_the_seam() {
        for (name, make, _) in SOUNDS {
            if !name.starts_with("wind") && !name.starts_with("music") {
                continue;
            }
            let clip = make().normalized(1.0);
            let samples = clip.samples();
            let jump = |a: f32, b: f32| (a - b).abs();
            let usual = samples
                .windows(2)
                .map(|pair| jump(pair[0], pair[1]))
                .fold(0.0, f32::max);
            let seam = jump(samples[samples.len() - 1], samples[0]);
            assert!(seam <= usual, "{name}: {seam} against {usual}");
        }
    }

    #[test]
    fn files_have_the_size_they_declare() {
        let clip = effects::button();
        let bytes = wav(&clip);
        assert_eq!(bytes.len(), 44 + clip.samples().len() * 2);
        let declared = u32::from_le_bytes([bytes[40], bytes[41], bytes[42], bytes[43]]);
        assert_eq!(declared as usize, bytes.len() - 44);
    }
}
