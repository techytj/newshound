//! Games in progress and records.
use crate::platform;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Slot {
    pub seed: u64,
    pub theme: usize,
    pub issue: u32,
    /// an extra puzzle's size, as one of the three daily ones
    pub kind: usize,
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

/// Each of the three daily puzzles keeps its own game in progress, and so does the extra one.
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Save {
    pub slots: [Option<Slot>; 3],
    /// Best times: `best` for the puzzles before version 0.4, `times` for those since.
    pub best: [Option<f32>; 3],
    pub times: [Option<f32>; 3],
    pub solved: [u32; 3],
    /// the day each edition was last solved
    pub done: [String; 3],
    pub level: usize,
    pub issue: u32,
    /// the extra puzzle being played, and how many have been solved (on their own, so that an
    /// older version can still read the rest)
    pub extra: Option<Slot>,
    pub extras: u32,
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

    pub fn game(&self, level: usize) -> &Option<Slot> {
        self.slots.get(level).unwrap_or(&self.extra)
    }
    pub fn game_mut(&mut self, level: usize) -> &mut Option<Slot> {
        self.slots.get_mut(level).unwrap_or(&mut self.extra)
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

    /// If a new version won't start on the web, the one before it comes back, and has to be able
    /// to read what the new one saved: three daily puzzles, never four.
    #[test]
    fn the_version_before_can_read_it() {
        let s = super::Save { extra: Some(Default::default()), level: 3, ..Default::default() };
        let j: serde_json::Value = serde_json::to_value(&s).unwrap();
        for k in ["slots", "best", "times", "solved"] {
            assert_eq!(j[k].as_array().unwrap().len(), 3);
        }
        let back: super::Save = serde_json::from_value(j).unwrap();
        assert!(back.game(3).is_some() && back.game(2).is_none());
    }
}
