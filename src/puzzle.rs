//! The puzzle itself: pure logic, no drawing.

pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.wrapping_add(0x9E37_79B9_7F4A_7C15))
    }
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.below(i + 1);
            v.swap(i, j);
        }
    }
}

pub type Cell = (i32, i32);

pub struct Level {
    pub name: &'static str,
    pub size: i32,
    pub words: usize,
    pub dirs: &'static [Cell],
    pub blurb: &'static str,
}

pub const LEVELS: [Level; 3] = [
    Level { name: "Morning", size: 10, words: 8, dirs: &[(1, 0), (0, 1)], blurb: "Eight words, running across and down" },
    Level {
        name: "Evening",
        size: 13,
        words: 12,
        dirs: &[(1, 0), (0, 1), (1, 1), (1, -1)],
        blurb: "Twelve words, across, down and aslant",
    },
    Level {
        name: "Sunday",
        size: 16,
        words: 16,
        dirs: &[(1, 0), (0, 1), (1, 1), (1, -1), (-1, 0), (0, -1), (-1, -1), (-1, 1)],
        blurb: "Sixteen words, in every direction",
    },
];

pub struct Word {
    pub text: String,
    pub a: Cell,
    pub b: Cell,
}

pub struct Puzzle {
    pub size: i32,
    pub grid: Vec<u8>,
    pub words: Vec<Word>,
}

/// Never let the random filler spell any of these.
const RUDE: [&str; 20] = [
    "FUCK", "SHIT", "CUNT", "COCK", "DICK", "TWAT", "WANK", "PISS", "SLUT", "WHORE", "RAPE", "NAZI", "FAG", "NIG", "TITS", "ARSE", "CUM",
    "KKK", "ANUS", "PORN",
];

impl Puzzle {
    pub fn at(&self, c: Cell) -> u8 {
        self.grid[(c.1 * self.size + c.0) as usize]
    }

    /// How often a word can be read anywhere, in any direction.
    fn count(&self, w: &str) -> usize {
        let (w, n, mut hits) = (w.as_bytes(), self.size, 0);
        for y in 0..n {
            for x in 0..n {
                for d in LEVELS[2].dirs {
                    let last = w.len() as i32 - 1;
                    let (ex, ey) = (x + d.0 * last, y + d.1 * last);
                    if ex < 0 || ey < 0 || ex >= n || ey >= n {
                        continue;
                    }
                    if w.iter().enumerate().all(|(i, &c)| self.at((x + d.0 * i as i32, y + d.1 * i as i32)) == c) {
                        hits += 1;
                    }
                }
            }
        }
        hits
    }

    pub fn new(pool: &[&str], level: usize, seed: u64) -> Puzzle {
        let mut rng = Rng::new(seed);
        loop {
            if let Some(p) = Self::attempt(pool, &LEVELS[level], &mut rng) {
                return p;
            }
        }
    }

    fn attempt(pool: &[&str], lv: &Level, rng: &mut Rng) -> Option<Puzzle> {
        let n = lv.size;
        let mut pool: Vec<&str> = pool.iter().copied().filter(|w| w.len() as i32 <= n - 1).collect();
        rng.shuffle(&mut pool);
        let mut picked: Vec<&str> = vec![];
        for w in pool {
            let rev: String = w.chars().rev().collect();
            // a word inside another would be there twice
            if picked.iter().all(|p| !p.contains(w) && !w.contains(p) && !p.contains(&rev)) {
                picked.push(w);
            }
            if picked.len() == lv.words {
                break;
            }
        }
        picked.sort_by_key(|w| std::cmp::Reverse(w.len()));
        let mut p = Puzzle { size: n, grid: vec![0; (n * n) as usize], words: vec![] };
        for (i, w) in picked.iter().enumerate() {
            let last = w.len() as i32 - 1;
            let mut best: Option<(i32, Cell, Cell)> = None;
            // go round the directions so no puzzle leans on just one
            let d = lv.dirs[(i + rng.below(2)) % lv.dirs.len()];
            for _ in 0..90 {
                let a = (rng.below(n as usize) as i32, rng.below(n as usize) as i32);
                let e = (a.0 + d.0 * last, a.1 + d.1 * last);
                if e.0 < 0 || e.1 < 0 || e.0 >= n || e.1 >= n {
                    continue;
                }
                let mut cross = 0;
                let ok = w.bytes().enumerate().all(|(k, c)| {
                    let g = p.at((a.0 + d.0 * k as i32, a.1 + d.1 * k as i32));
                    cross += (g == c) as i32;
                    g == 0 || g == c
                });
                // crossings are nice, but two words on one line are not
                if ok && cross <= 2 && best.map_or(true, |b| cross > b.0) {
                    best = Some((cross, a, d));
                }
            }
            let (_, a, d) = best?;
            for (k, c) in w.bytes().enumerate() {
                p.grid[((a.1 + d.1 * k as i32) * n + a.0 + d.0 * k as i32) as usize] = c;
            }
            p.words.push(Word { text: w.to_string(), a, b: (a.0 + d.0 * last, a.1 + d.1 * last) });
        }
        // filler: half everyday letters, half letters from the words themselves
        let own: Vec<u8> = picked.iter().flat_map(|w| w.bytes()).collect();
        let common = b"EEEAAAIIOOTTNNRRSSLLDHCUMPGBFYWKV";
        let blank = p.grid.clone();
        for _ in 0..60 {
            for (i, &b) in blank.iter().enumerate() {
                if b == 0 {
                    p.grid[i] = if rng.below(2) == 0 { own[rng.below(own.len())] } else { common[rng.below(common.len())] };
                }
            }
            if p.words.iter().all(|w| p.count(&w.text) == 1) && RUDE.iter().all(|w| p.count(w) == 0) {
                p.words.sort_by(|a, b| a.text.cmp(&b.text));
                return Some(p);
            }
        }
        None
    }

    /// Which word runs between these two cells, either way round?
    pub fn find(&self, a: Cell, b: Cell) -> Option<usize> {
        self.words.iter().position(|w| (w.a, w.b) == (a, b) || (w.a, w.b) == (b, a))
    }

    /// Snap a drag to the nearest of the eight directions. `dx, dy` are in cells.
    pub fn snap(&self, a: Cell, dx: f32, dy: f32) -> Cell {
        let dir = ((dy.atan2(dx) / std::f32::consts::FRAC_PI_4).round() as i32).rem_euclid(8);
        let d = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)][dir as usize];
        let len = if d.0 != 0 && d.1 != 0 { (dx.abs() + dy.abs()) / 2.0 } else { dx.abs().max(dy.abs()) };
        let room = |p: i32, d: i32| match d {
            1 => self.size - 1 - p,
            -1 => p,
            _ => self.size,
        };
        let k = (len.round() as i32).min(room(a.0, d.0)).min(room(a.1, d.1));
        (a.0 + d.0 * k, a.1 + d.1 * k)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editions::{word_pool, DESKS};

    #[test]
    fn every_edition_prints() {
        for theme in 0..DESKS.len() {
            for lv in 0..3 {
                let mut recent = vec![];
                for seed in 0..60 {
                    let pool = word_pool(theme, &recent, seed);
                    let pool: Vec<&str> = pool.iter().map(|s| s.as_str()).collect();
                    let p = Puzzle::new(&pool, lv, seed);
                    assert_eq!(p.words.len(), LEVELS[lv].words);
                    assert!(p.grid.iter().all(|c| c.is_ascii_uppercase()));
                    for w in &p.words {
                        assert_eq!(p.count(&w.text), 1);
                        let d = ((w.b.0 - w.a.0).signum(), (w.b.1 - w.a.1).signum());
                        assert!(LEVELS[lv].dirs.contains(&d));
                        recent.push(w.text.clone());
                    }
                }
            }
        }
    }

    /// Saved games from version 0.1 kept only a seed: it must still give the same grid.
    #[test]
    fn old_saves_keep_their_puzzle() {
        let p = Puzzle::new(&DESKS[0].words[..26], 1, 7);
        assert_eq!(&p.grid[..13], b"RJVPWWTAOOLPK");
        assert_eq!(p.words[0].text, "BEACON");
        assert_eq!(p.words[11].text, "WHARF");
    }

    #[test]
    fn same_seed_same_puzzle() {
        let w = DESKS[0].words;
        assert_eq!(Puzzle::new(w, 2, 9).grid, Puzzle::new(w, 2, 9).grid);
    }

    #[test]
    fn drags_snap_and_find() {
        let p = Puzzle::new(DESKS[1].words, 2, 4);
        for (i, w) in p.words.iter().enumerate() {
            // a shaky hand, a third of a cell off
            let (dx, dy) = ((w.b.0 - w.a.0) as f32 + 0.3, (w.b.1 - w.a.1) as f32 - 0.3);
            assert_eq!(p.find(w.a, p.snap(w.a, dx, dy)), Some(i));
            assert_eq!(p.find(w.b, w.a), Some(i));
        }
        assert_eq!(p.snap((2, 2), -50.0, -50.0), (0, 0));
        assert_eq!(p.snap((2, 2), 0.2, 0.1), (2, 2));
    }
}
