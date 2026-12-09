use crate::profile::Draft;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, io, path::PathBuf};

#[derive(Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct Library {
    pub active: String,
    pub profiles: BTreeMap<String, Draft>,
    pub settings: Settings,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct Settings {
    pub locale: String,
    pub dark: bool,
    pub accent: u32,
    pub recent: Vec<[u8; 3]>,
    pub layout: Option<crate::keyboard_view::Layout>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            locale: "es-ES".into(),
            dark: true,
            accent: 0x3b82f6,
            recent: Vec::new(),
            layout: None,
        }
    }
}

impl Default for Library {
    fn default() -> Self {
        let active = "Ozone".to_owned();
        Self {
            profiles: BTreeMap::from([(active.clone(), Draft::default())]),
            active,
            settings: Settings::default(),
        }
    }
}

impl Library {
    pub fn load() -> io::Result<Self> {
        let file = config_path()?;
        match fs::read(file) {
            Ok(data) => serde_json::from_slice(&data).map_err(invalid_data),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error),
        }
    }

    pub fn save(&self) -> io::Result<()> {
        let file = config_path()?;
        let directory = file.parent().expect("settings path has a parent");
        fs::create_dir_all(directory)?;
        let tmp = directory.join(format!(".profiles-{}.tmp", std::process::id()));
        fs::write(&tmp, serde_json::to_vec_pretty(self).map_err(invalid_data)?)?;
        fs::rename(tmp, file)
    }
}

fn config_path() -> io::Result<PathBuf> {
    let root = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME"))
        .or_else(|| {
            std::env::var_os("HOME")
                .map(|home| PathBuf::from(home).join(".config").into_os_string())
        })
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "Local configuration folder unavailable",
            )
        })?;
    Ok(PathBuf::from(root)
        .join("OzoneDesktop")
        .join("profiles.json"))
}

fn invalid_data(error: serde_json::Error) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, error)
}
