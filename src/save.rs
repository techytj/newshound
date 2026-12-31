//! Games in progress and records, kept in ~/.local/share/newshound.
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Slot {
    pub seed: u64,
    pub theme: usize,
    pub issue: u32,
    pub found: Vec<usize>,
    pub clues: Vec<usize>,
    pub secs: f32,
}

/// Each of the three editions keeps its own game in progress.
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Save {
    pub slots: [Option<Slot>; 3],
    pub best: [Option<f32>; 3],
    pub solved: [u32; 3],
    pub level: usize,
    pub issue: u32,
    pub muted: bool,
}

fn dir() -> PathBuf {
    if let Some(d) = std::env::var_os("NEWSHOUND_DIR") {
        return d.into();
    }
    let home = || PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/share");
    std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(home).join("newshound")
}

impl Save {
    pub fn load() -> Save {
        // the game's first name was Daily Seeker: bring those saves along
        let old = dir().with_file_name("daily-seeker");
        if std::env::var_os("NEWSHOUND_DIR").is_none() && old.exists() && !dir().exists() {
            let _ = std::fs::rename(&old, dir());
        }
        let path = dir().join("save.json");
        let Ok(text) = std::fs::read_to_string(&path) else { return Save::default() };
        serde_json::from_str(&text).unwrap_or_else(|_| {
            // keep a file we can't read, rather than writing over it
            let _ = std::fs::rename(&path, path.with_extension("json.bad"));
            Save::default()
        })
    }

    pub fn store(&self) {
        let d = dir();
        let _ = std::fs::create_dir_all(&d);
        let tmp = d.join("save.json.tmp");
        if std::fs::write(&tmp, serde_json::to_string_pretty(self).unwrap()).is_ok() {
            let _ = std::fs::rename(tmp, d.join("save.json"));
        }
    }
}
