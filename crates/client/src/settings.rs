//! Choices of the person playing, kept between one game and the next in a small
//! text file. Only `main` adds [`SettingsFile`]: tests always start from the
//! default values and never touch the disk.

use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

use bevy::prelude::*;

/// Highest value of volumes and shake.
pub const LEVELS: u8 = 10;

/// How a spell that needs an aim starts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CastMode {
    /// The key casts at once towards the mouse, without showing the area.
    Click,
    /// The area is visible while the key is down, letting it go casts.
    #[default]
    Release,
    /// The key shows the area, the left button casts.
    Confirm,
}

impl CastMode {
    pub const ALL: [Self; 3] = [Self::Click, Self::Release, Self::Confirm];

    pub fn name(self) -> &'static str {
        match self {
            Self::Click => "Al clic",
            Self::Release => "Al rilascio",
            Self::Confirm => "Con conferma",
        }
    }

    pub fn help(self) -> &'static str {
        match self {
            Self::Click => "Il tasto lancia subito la spell nel punto del mouse.",
            Self::Release => "Tieni premuto il tasto per mirare, lascialo per lanciare.",
            Self::Confirm => "Il tasto mostra l'area, il clic sinistro lancia la spell.",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Click => "click",
            Self::Release => "release",
            Self::Confirm => "confirm",
        }
    }
}

#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub cast_mode: CastMode,
    pub attacks_on_first_click: bool,
    /// Spells on a single target take the nearest one to the mouse.
    pub assists_aim: bool,
    /// Volumes and shake go from 0 to [`LEVELS`].
    pub effects: u8,
    pub music: u8,
    pub shake: u8,
    pub shows_numbers: bool,
    pub is_fullscreen: bool,
    /// Top left corner of the party window.
    pub party_window: IVec2,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            cast_mode: CastMode::default(),
            attacks_on_first_click: false,
            assists_aim: true,
            effects: 8,
            music: 5,
            shake: 6,
            shows_numbers: true,
            is_fullscreen: false,
            // Under the badges, which are higher in the saddle.
            party_window: IVec2::new(14, 106),
        }
    }
}

impl Settings {
    /// Unknown lines and wrong values are ignored: the file can be edited by hand.
    pub fn parse(text: &str) -> Self {
        let mut settings = Self::default();
        for (key, value) in text.lines().filter_map(|line| line.split_once('=')) {
            let value = value.trim();
            let level = |old: u8| value.parse().map_or(old, |level: u8| level.min(LEVELS));
            let flag = |old: bool| value.parse().unwrap_or(old);
            match key.trim() {
                "cast_mode" => {
                    if let Some(mode) = CastMode::ALL.iter().find(|mode| mode.key() == value) {
                        settings.cast_mode = *mode;
                    }
                }
                "attacks_on_first_click" => {
                    settings.attacks_on_first_click = flag(settings.attacks_on_first_click);
                }
                "assists_aim" => settings.assists_aim = flag(settings.assists_aim),
                "effects" => settings.effects = level(settings.effects),
                "music" => settings.music = level(settings.music),
                "shake" => settings.shake = level(settings.shake),
                "shows_numbers" => settings.shows_numbers = flag(settings.shows_numbers),
                "is_fullscreen" => settings.is_fullscreen = flag(settings.is_fullscreen),
                "party_window" => {
                    if let Some((x, y)) = value.split_once(',')
                        && let (Ok(x), Ok(y)) = (x.trim().parse(), y.trim().parse())
                    {
                        settings.party_window = IVec2::new(x, y);
                    }
                }
                _ => {}
            }
        }
        settings
    }

    pub fn to_text(self) -> String {
        format!(
            "cast_mode={}\nassists_aim={}\neffects={}\nmusic={}\nshake={}\n\
             shows_numbers={}\nis_fullscreen={}\nparty_window={},{}\nattacks_on_first_click={}\n",
            self.cast_mode.key(),
            self.assists_aim,
            self.effects,
            self.music,
            self.shake,
            self.shows_numbers,
            self.is_fullscreen,
            self.party_window.x,
            self.party_window.y,
            self.attacks_on_first_click,
        )
    }
}

/// Where the settings are kept.
#[derive(Resource, Clone, Debug)]
pub struct SettingsFile(PathBuf);

impl SettingsFile {
    /// Folder that each system reserves to the settings of programs.
    pub fn find() -> Option<Self> {
        let folder = if cfg!(target_os = "macos") {
            PathBuf::from(env::var_os("HOME")?).join("Library/Application Support")
        } else if cfg!(windows) {
            PathBuf::from(env::var_os("APPDATA")?)
        } else if let Some(folder) = env::var_os("XDG_CONFIG_HOME") {
            PathBuf::from(folder)
        } else {
            PathBuf::from(env::var_os("HOME")?).join(".config")
        };
        Some(Self::new(&folder.join("Drago di Cenere")))
    }

    pub fn new(folder: &Path) -> Self {
        Self(folder.join("settings.txt"))
    }

    pub fn load(&self) -> Settings {
        fs::read_to_string(&self.0)
            .map_or_else(|_| Settings::default(), |text| Settings::parse(&text))
    }

    pub fn save(&self, settings: Settings) -> io::Result<()> {
        if let Some(folder) = self.0.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(&self.0, settings.to_text())
    }
}

pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Settings>().add_systems(Update, save);
    }
}

fn save(settings: Res<Settings>, file: Option<Res<SettingsFile>>) {
    if settings.is_changed()
        && !settings.is_added()
        && let Some(file) = file
        && let Err(error) = file.save(*settings)
    {
        warn!("The settings could not be saved: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_keeps_every_choice() {
        let settings = Settings {
            cast_mode: CastMode::Confirm,
            attacks_on_first_click: true,
            assists_aim: false,
            effects: 3,
            music: 0,
            shake: 10,
            shows_numbers: false,
            is_fullscreen: true,
            party_window: IVec2::new(700, 0),
        };
        assert_eq!(Settings::parse(&settings.to_text()), settings);
    }

    #[test]
    fn wrong_values_are_ignored() {
        let text = "cast_mode=wizard\neffects=99\nmusic=-1\nshake\n\nother=1\nshows_numbers=no\n\
                    party_window=12";
        let expected = Settings {
            effects: LEVELS,
            ..default()
        };
        assert_eq!(Settings::parse(text), expected);
    }

    #[test]
    fn a_missing_file_gives_the_default_values() {
        let file = SettingsFile::new(Path::new("/nowhere/at/all"));
        assert_eq!(file.load(), Settings::default());
    }
}
