//! Games in progress and records.
use crate::platform;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Slot {
    pub seed: u64,
    pub theme: usize,
    pub issue: u32,
    /// the words the puzzle was made from (none in a save from version 0.1)
    pub pool: Vec<String>,
    pub found: Vec<usize>,
    pub clues: Vec<usize>,
    pub secs: f32,
    /// The puzzle itself (from version 0.4 on; older games are made again from the seed).
    pub grid: String,
    pub words: Vec<(String, (i32, i32), (i32, i32))>,
    pub secret: String,
    /// Squares of the leftover letters picked up so far.
    pub spare: Vec<usize>,
    /// Clues taken after the list was done, what they gave, and whether it is all over.
    pub helps: usize,
    pub hinted: bool,
    pub given: usize,
    pub named: bool,
}

/// Each of the three editions keeps its own game in progress.
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Save {
    pub slots: [Option<Slot>; 3],
    /// Best times: `best` for the puzzles before version 0.4, `times` for those since.
    pub best: [Option<f32>; 3],
    pub times: [Option<f32>; 3],
    pub solved: [u32; 3],
    pub level: usize,
    pub issue: u32,
    pub muted: bool,
    /// every word and missing word seen, and every theme, the latest last, so that new
    /// puzzles can rest them
    pub recent: Vec<String>,
    pub themes: Vec<usize>,
}

impl Save {
    pub fn load() -> Save {
        let Some(text) = platform::read_save() else { return Save::default() };
        serde_json::from_str(&text).unwrap_or_else(|_| {
            platform::set_aside_save();
            Save::default()
        })
    }

    pub fn store(&self) {
        platform::write_save(&serde_json::to_string(self).unwrap());
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_first_version_save_still_opens() {
        let old = r#"{"slots":[{"seed":9,"theme":2,"issue":3,"found":[1,4],"clues":[0],"secs":41.5},null,null],"best":[null,55.0,null],"solved":[0,1,0],"level":0,"issue":3,"muted":true}"#;
        let s: super::Save = serde_json::from_str(old).unwrap();
        let slot = s.slots[0].as_ref().unwrap();
        assert!(slot.pool.is_empty() && slot.found == [1, 4] && s.best[1] == Some(55.0) && s.muted);
    }
}
