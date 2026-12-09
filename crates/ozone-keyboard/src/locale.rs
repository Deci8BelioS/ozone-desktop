use crate::{Direction, Effect, Error, InvalidSetting};
use polib::{catalog::Catalog, po_file};
use std::{collections::BTreeMap, fs, io, path::Path};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Text {
    Language,
    Lighting,
    Effect,
    Color,
    PerKeyColor,
    Rainbow,
    Brightness,
    Speed,
    Direction,
    KeyMap,
    Macros,
    GameMode,
    Profiles,
    OpenProfile,
    SaveProfile,
    ApplyLighting,
    ApplyProfile,
    Persistence,
    Applied,
    NoKeyboard,
}

pub struct Language {
    code: String,
    catalog: Catalog,
}

impl Language {
    pub fn code(&self) -> &str {
        &self.code
    }

    pub fn name(&self) -> &str {
        self.lookup("Language name").unwrap_or(&self.code)
    }

    pub fn translate<'a>(&'a self, msgid: &'a str) -> &'a str {
        self.lookup(msgid).unwrap_or(msgid)
    }

    fn lookup(&self, msgid: &str) -> Option<&str> {
        self.catalog
            .find_message(None, msgid, None)
            .filter(|message| !message.is_fuzzy())
            .and_then(|message| message.msgstr().ok())
            .filter(|translation| !translation.is_empty())
    }

    pub fn text(&self, key: Text) -> &str {
        self.translate(match key {
            Text::Language => "Language",
            Text::Lighting => "Lighting",
            Text::Effect => "Effect",
            Text::Color => "Colour",
            Text::PerKeyColor => "Per-key colour",
            Text::Rainbow => "Multicolour",
            Text::Brightness => "Brightness",
            Text::Speed => "Speed",
            Text::Direction => "Direction",
            Text::KeyMap => "Key mappings",
            Text::Macros => "Macros",
            Text::GameMode => "Game mode",
            Text::Profiles => "Profiles",
            Text::OpenProfile => "Open profile",
            Text::SaveProfile => "Save profile",
            Text::ApplyLighting => "Apply lighting",
            Text::ApplyProfile => "Apply profile",
            Text::Persistence => "Changes may persist after disconnecting the keyboard.",
            Text::Applied => "Data acknowledged by keyboard.",
            Text::NoKeyboard => "No Ozone keyboard found.",
        })
    }

    pub fn effect(&self, effect: Effect) -> &str {
        self.translate(match effect {
            Effect::Static => "Static",
            Effect::PressOn => "Light up on press",
            Effect::PressOff => "Go dark on press",
            Effect::Sparkle => "Sparkle",
            Effect::Rain => "Rain",
            Effect::Colors => "Colours",
            Effect::Breathing => "Breathing",
            Effect::Spectrum => "Spectrum",
            Effect::CenterWave => "Centre wave",
            Effect::VerticalWave => "Vertical wave",
            Effect::HorizontalWave => "Horizontal wave",
            Effect::Rotating => "Rotating",
            Effect::Explosion => "Explosion",
            Effect::Start => "Start",
            Effect::Ripple => "Ripple",
            Effect::Snake => "Snake",
            Effect::Pulse => "Pulse",
            Effect::Disco => "Disco",
            Effect::Lines => "Lines",
            Effect::Custom => "Per-key lighting",
        })
    }

    pub fn direction(&self, direction: Direction) -> &str {
        self.translate(match direction {
            Direction::Right => "Right",
            Direction::Left => "Left",
            Direction::Up => "Up",
            Direction::Down => "Down",
        })
    }

    pub fn error(&self, error: &Error) -> String {
        format_error(error, |msgid| self.translate(msgid).to_owned())
    }

    pub fn invalid_setting(&self, error: InvalidSetting) -> String {
        self.translate(&error.to_string()).to_owned()
    }
}

/// Catalogues are selectable by filename, for example `es-ES.po`.
pub struct Languages {
    all: BTreeMap<String, Language>,
}

impl Languages {
    pub fn bundled() -> io::Result<Self> {
        let mut languages = Self {
            all: BTreeMap::new(),
        };
        for (code, data) in [
            ("en", include_str!("../locales/en.po")),
            ("es-ES", include_str!("../locales/es-ES.po")),
        ] {
            languages.insert(code, data)?;
        }
        Ok(languages)
    }

    /// Loads the bundled languages and adds or replaces them from a directory.
    /// The caller can reload this directory without recompiling the app.
    pub fn from_directory(directory: &Path) -> io::Result<Self> {
        let mut languages = Self::bundled()?;
        for entry in fs::read_dir(directory)? {
            let path = entry?.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("po") {
                continue;
            }
            if let Some(code) = path.file_stem().and_then(|name| name.to_str()) {
                languages.insert(code, &fs::read_to_string(&path)?)?;
            }
        }
        Ok(languages)
    }

    pub fn available(&self) -> impl Iterator<Item = &Language> {
        self.all.values()
    }

    pub fn select(&self, code: &str) -> &Language {
        let code = normalize_code(code);
        self.all
            .get(&code)
            .or_else(|| {
                if code == "es" {
                    self.all.get("es-es")
                } else {
                    None
                }
            })
            .or_else(|| {
                code.split_once('-')
                    .and_then(|(base, _)| self.all.get(base))
            })
            .unwrap_or(&self.all["en"])
    }

    fn insert(&mut self, code: &str, data: &str) -> io::Result<()> {
        let input = data.trim_start_matches('\u{feff}');
        let catalog = po_file::parse_from_reader(input.as_bytes()).map_err(|error| {
            io::Error::new(io::ErrorKind::InvalidData, format!("{code}.po: {error}"))
        })?;
        self.all.insert(
            normalize_code(code),
            Language {
                code: code.to_owned(),
                catalog,
            },
        );
        Ok(())
    }
}

fn normalize_code(code: &str) -> String {
    code.replace('_', "-").to_ascii_lowercase()
}

pub(crate) fn format_error(error: &Error, translate: impl Fn(&str) -> String) -> String {
    match error {
        Error::Transport(error) => {
            translate("Transport error: {detail}").replace("{detail}", &error.to_string())
        }
        Error::Invalid(error) => translate(&error.to_string()),
        Error::Random(error) => translate("Could not generate session data: {detail}")
            .replace("{detail}", &error.to_string()),
        Error::NoAcknowledgment(command) => {
            translate("The keyboard did not acknowledge command {command}.")
                .replace("{command}", &format!("{command:02X}"))
        }
        Error::Checksum { expected, received } => {
            translate("Expected checksum {expected}, received {received}.")
                .replace("{expected}", &format!("{expected:04X}"))
                .replace("{received}", &format!("{received:04X}"))
        }
    }
}
