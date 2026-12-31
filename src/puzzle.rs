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

/// Every way a word can run: across, down, both diagonals, then all four backwards.
pub const WAYS: [Cell; 8] = [(1, 0), (0, 1), (1, 1), (1, -1), (-1, 0), (0, -1), (-1, -1), (-1, 1)];

pub struct Level {
    pub name: &'static str,
    pub size: i32,
    /// how many words, at least and at most
    words: (usize, usize),
    /// how long the missing word is
    pub secret: (usize, usize),
    /// size, words and ways in the versions before there was a missing word
    pub old: (i32, usize, usize),
}

pub const LEVELS: [Level; 3] = [
    Level { name: "Morning", size: 8, words: (8, 13), secret: (5, 7), old: (10, 8, 2) },
    Level {
        name: "Evening",
        size: 10,
        words: (12, 19),
        secret: (7, 9),
        old: (13, 12, 4),
    },
    Level {
        name: "Sunday",
        size: 12,
        words: (16, 26),
        secret: (8, 10),
        old: (16, 16, 8),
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
    /// What the letters left over spell. Empty in a game from before version 0.4.
    pub secret: String,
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
                for d in WAYS {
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

    /// A puzzle packed so tightly that the letters in no word are exactly the letters
    /// of a missing one. Both lists come with the ones to use first in front.
    pub fn new(pool: &[&str], secrets: &[&str], level: usize, seed: u64) -> Puzzle {
        let mut rng = Rng::new(seed);
        loop {
            if let Some(p) = Self::pack(pool, secrets, &LEVELS[level], &mut rng) {
                return p;
            }
        }
    }

    fn pack(pool: &[&str], secrets: &[&str], lv: &Level, rng: &mut Rng) -> Option<Puzzle> {
        let n = lv.size;
        let at = |c: Cell| (c.1 * n + c.0) as usize;
        // any of the four missing words that have rested longest will do
        let mut fit: Vec<&str> = secrets.iter().copied().collect();
        fit.truncate(4);
        rng.shuffle(&mut fit);
        // just one of them, or the longest would nearly always win
        fit.truncate(1);
        let least = fit.iter().map(|s| s.len()).min()?;
        let mut p = Puzzle { size: n, grid: vec![0; (n * n) as usize], words: vec![], secret: String::new() };
        // which ways the words through each square run, so that no two share a line
        let mut lines = vec![0u8; p.grid.len()];
        let mut used = [0i32; 8];
        let mut left = p.grid.len();
        let mut pool: Vec<(i32, &str)> = pool.iter().enumerate().filter(|w| w.1.len() as i32 <= n).map(|(i, w)| (i as i32, *w)).collect();
        while p.words.len() < lv.words.0 || fit.iter().all(|s| s.len() != left) {
            if p.words.len() == lv.words.1 {
                return None;
            }
            let mut best: Option<(i32, usize, Cell, usize)> = None;
            let (hug, loose) = if p.words.len() * 3 < lv.words.0 { (0, 90) } else { (6, 30) };
            for (k, &(rank, w)) in pool.iter().enumerate() {
                let last = w.len() as i32 - 1;
                for (j, d) in WAYS.iter().enumerate() {
                    let axis = 1u8 << [(1, 0), (0, 1), (1, 1), (1, -1)].iter().position(|a| a == d || *a == (-d.0, -d.1)).unwrap();
                    let span = |d: i32| if d > 0 { 0..n - last } else if d < 0 { last..n } else { 0..n };
                    for y in span(d.1) {
                        for x in span(d.0) {
                            let (mut new, mut snug) = (0, 0);
                            let fits = w.bytes().enumerate().all(|(i, c)| {
                                let q = (x + d.0 * i as i32, y + d.1 * i as i32);
                                let g = p.grid[at(q)];
                                if g == 0 {
                                    new += 1;
                                    // squares with little room round them are the hard ones to fill later
                                    snug += [(1, 0), (0, 1), (-1, 0), (0, -1)]
                                        .iter()
                                        .filter(|s| {
                                            let r = (q.0 + s.0, q.1 + s.1);
                                            r.0 < 0 || r.1 < 0 || r.0 >= n || r.1 >= n || p.grid[at(r)] != 0
                                        })
                                        .count() as i32;
                                }
                                g == 0 || g == c && lines[at(q)] & axis == 0
                            });
                            if !fits || new == 0 || left - (new as usize) < least {
                                continue;
                            }
                            // begin anywhere, then grow snug, and cross words where it can be done
                            let cross = w.len() as i32 - new;
                            let score = new * 20 + cross.min(3) * 11 + snug * hug - used[j] * 26 - rank / 2 + rng.below(loose) as i32;
                            if best.map_or(true, |b| score > b.0) {
                                best = Some((score, k, (x, y), j));
                            }
                        }
                    }
                }
            }
            let (_, k, a, j) = best?;
            let (d, w) = (WAYS[j], pool[k].1);
            let axis = 1u8 << [(1, 0), (0, 1), (1, 1), (1, -1)].iter().position(|a| *a == d || *a == (-d.0, -d.1)).unwrap();
            let mut b = a;
            for (i, c) in w.bytes().enumerate() {
                b = (a.0 + d.0 * i as i32, a.1 + d.1 * i as i32);
                left -= (p.grid[at(b)] == 0) as usize;
                p.grid[at(b)] = c;
                lines[at(b)] |= axis;
            }
            used[j] += 1;
            p.words.push(Word { text: w.to_string(), a, b });
            // a word inside another would be there twice
            let rev: String = w.chars().rev().collect();
            pool.retain(|(_, q)| !q.contains(w) && !w.contains(q) && !q.contains(&rev) && !rev.contains(q));
        }
        if !p.sound() || !p.lively(&used) {
            return None;
        }
        // the missing word goes into the gaps, well mixed
        let gaps: Vec<usize> = (0..p.grid.len()).filter(|&i| p.grid[i] == 0).collect();
        let aim = *fit.iter().find(|s| s.len() == left)?;
        let mut mixed = aim.as_bytes().to_vec();
        for _ in 0..20 {
            rng.shuffle(&mut mixed);
            for (&i, &c) in gaps.iter().zip(&mixed) {
                p.grid[i] = c;
            }
            let told = mixed.iter().zip(aim.bytes()).filter(|(a, b)| **a == *b).count() * 2 > aim.len();
            if !told && p.sound() {
                p.words.sort_by(|a, b| a.text.cmp(&b.text));
                p.secret = aim.to_string();
                return Some(p);
            }
        }
        None
    }

    /// The puzzle as it was saved, if it was saved whole.
    pub fn restore(grid: &str, words: &[(String, Cell, Cell)], secret: &str) -> Option<Puzzle> {
        let size = (1..=30).find(|n| (n * n) as usize == grid.len())?;
        let on = |c: Cell| (0..size).contains(&c.0) && (0..size).contains(&c.1);
        if secret.is_empty() || words.is_empty() || !grid.bytes().all(|c| c.is_ascii_uppercase()) {
            return None;
        }
        if words.iter().any(|(t, a, b)| !on(*a) || !on(*b) || t.len() as i32 != (b.0 - a.0).abs().max((b.1 - a.1).abs()) + 1) {
            return None;
        }
        let words = words.iter().map(|(t, a, b)| Word { text: t.clone(), a: *a, b: *b }).collect();
        let p = Puzzle { size, grid: grid.into(), words, secret: secret.into() };
        (p.spare().len() == secret.len()).then_some(p)
    }

    /// No dull pages: words run every way, and the gaps are scattered, not in a row.
    fn lively(&self, used: &[i32]) -> bool {
        let n = self.size as usize;
        let gaps: Vec<usize> = (0..self.grid.len()).filter(|&i| self.grid[i] == 0).collect();
        let most = |line: &dyn Fn(usize) -> usize| (0..n).map(|k| gaps.iter().filter(|&&i| line(i) == k).count()).max().unwrap_or(0);
        // a short list may miss out two ways, which still leaves some backwards and some aslant
        let idle = used.iter().filter(|&&u| u == 0).count();
        idle <= if self.words.len() < 16 { 2 } else { 0 } && most(&|i| i % n).max(most(&|i| i / n)) <= (n + 1) / 3
    }

    /// Every word is there once only, and nothing rude has crept in between them.
    /// (COCKPIT, CUCUMBER and, backwards, GINGER are innocent.)
    fn sound(&self) -> bool {
        let inside = |r: &str| {
            let back: String = r.chars().rev().collect();
            self.words.iter().map(|w| w.text.matches(r).count() + if back != r { w.text.matches(&back).count() } else { 0 }).sum::<usize>()
        };
        self.words.iter().all(|w| self.count(&w.text) == 1) && RUDE.iter().all(|r| self.count(r) <= inside(r))
    }

    /// The squares that are in no word, in reading order.
    pub fn spare(&self) -> Vec<usize> {
        let mut free = vec![!self.secret.is_empty(); self.grid.len()];
        for w in &self.words {
            let d = ((w.b.0 - w.a.0).signum(), (w.b.1 - w.a.1).signum());
            for i in 0..w.text.len() as i32 {
                free[((w.a.1 + d.1 * i) * self.size + w.a.0 + d.0 * i) as usize] = false;
            }
        }
        (0..free.len()).filter(|&i| free[i]).collect()
    }

    /// The puzzles made before version 0.4, for games that were left unfinished.
    pub fn old(pool: &[&str], level: usize, seed: u64) -> Puzzle {
        let mut rng = Rng::new(seed);
        loop {
            if let Some(p) = Self::attempt(pool, &LEVELS[level], &mut rng) {
                return p;
            }
        }
    }

    fn attempt(pool: &[&str], lv: &Level, rng: &mut Rng) -> Option<Puzzle> {
        let (n, most, ways) = lv.old;
        let mut pool: Vec<&str> = pool.iter().copied().filter(|w| w.len() as i32 <= n - 1).collect();
        rng.shuffle(&mut pool);
        let mut picked: Vec<&str> = vec![];
        for w in pool {
            let rev: String = w.chars().rev().collect();
            // a word inside another would be there twice
            if picked.iter().all(|p| !p.contains(w) && !w.contains(p) && !p.contains(&rev)) {
                picked.push(w);
            }
            if picked.len() == most {
                break;
            }
        }
        picked.sort_by_key(|w| std::cmp::Reverse(w.len()));
        let mut p = Puzzle { size: n, grid: vec![0; (n * n) as usize], words: vec![], secret: String::new() };
        for (i, w) in picked.iter().enumerate() {
            let last = w.len() as i32 - 1;
            let mut best: Option<(i32, Cell, Cell)> = None;
            // go round the directions so no puzzle leans on just one
            let d = WAYS[(i + rng.below(2)) % ways];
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
    use crate::editions::{next_theme, secret_pool, themes, word_pool};

    fn make(t: usize, lv: usize, seed: u64) -> Puzzle {
        let (pool, secrets) = (word_pool(t, &[], seed), secret_pool(t, lv, &[], seed));
        print(&pool, &secrets, lv, seed)
    }

    fn print(pool: &[String], secrets: &[String], lv: usize, seed: u64) -> Puzzle {
        Puzzle::new(&pool.iter().map(|w| w.as_str()).collect::<Vec<_>>(), &secrets.iter().map(|w| w.as_str()).collect::<Vec<_>>(), lv, seed)
    }

    #[test]
    fn every_edition_hides_a_missing_word() {
        let sums = std::sync::Mutex::new(([[0i32; 8]; 3], [0.0f64; 3], [vec![], vec![], vec![]]));
        let desk = |t: usize| {
            for lv in 0..3 {
                let (mut ways, mut told, mut slow, mut count) = ([0; 8], std::collections::HashSet::new(), 0.0f64, vec![]);
                for seed in 0..6 {
                    let t0 = std::time::Instant::now();
                    let p = make(t, lv, seed);
                    slow = slow.max(t0.elapsed().as_secs_f64());
                    let l = &LEVELS[lv];
                    assert!((l.words.0..=l.words.1).contains(&p.words.len()));
                    assert!(p.grid.iter().all(|c| c.is_ascii_uppercase()));
                    for w in &p.words {
                        assert_eq!(p.count(&w.text), 1, "{} desk {t} level {lv} seed {seed}", w.text);
                        let d = ((w.b.0 - w.a.0).signum(), (w.b.1 - w.a.1).signum());
                        ways[WAYS.iter().position(|q| *q == d).expect("not a straight line")] += 1;
                    }
                    // every single puzzle has some words backwards and some aslant
                    assert!(p.words.iter().any(|w| w.b.0 < w.a.0) && p.words.iter().any(|w| w.a.0 != w.b.0 && w.a.1 != w.b.1));
                    // what nobody circled is the missing word, but not in order
                    let left: String = p.spare().iter().map(|&i| p.grid[i] as char).collect();
                    let sorted = |s: &str| { let mut v = s.as_bytes().to_vec(); v.sort(); v };
                    assert_eq!(sorted(&left), sorted(&p.secret));
                    assert_ne!(left, p.secret);
                    // and they are scattered about
                    let n = p.size as usize;
                    for k in 0..n {
                        assert!(p.spare().iter().filter(|&&i| i % n == k).count() <= (n + 1) / 3 && p.spare().iter().filter(|&&i| i / n == k).count() <= (n + 1) / 3);
                    }
                    assert!((l.secret.0..=l.secret.1).contains(&left.len()));
                    assert!(!themes()[t].words.contains(&p.secret.as_str()));
                    count.push(p.words.len());
                    told.insert(p.secret);
                }
                assert!(told.len() >= 2, "always the same missing words: {told:?}");
                let mut all = sums.lock().unwrap();
                for (a, w) in all.0[lv].iter_mut().zip(ways) {
                    *a += w;
                }
                all.1[lv] = all.1[lv].max(slow);
                all.2[lv].extend(count);
            }
        };
        let next = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|s| {
            for _ in 0..8 {
                s.spawn(|| loop {
                    let t = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if t >= themes().len() {
                        break;
                    }
                    desk(t);
                });
            }
        });
        let all = sums.into_inner().unwrap();
        for lv in 0..3 {
            let (ways, count) = (all.0[lv], &all.2[lv]);
            println!("level {lv}: {}..{} words, slowest {:.0} ms, ways {ways:?}", count.iter().min().unwrap(), count.iter().max().unwrap(), all.1[lv] * 1e3);
            assert!(ways.iter().min().unwrap() * 32 > ways.iter().sum::<i32>(), "leans on some directions: {ways:?}");
        }
    }

    /// Someone who plays `each` puzzles of every edition listed, day after day: gives how many
    /// missing words came round again, and how many puzzles apart the same word was, sorted.
    fn play(levels: &[usize], days: usize) -> (usize, Vec<usize>) {
        let (mut recent, mut seen, mut told, mut again): (Vec<String>, Vec<usize>, _, usize) = (vec![], vec![], std::collections::HashSet::new(), 0);
        let (mut last, mut gaps, mut n) = (std::collections::HashMap::<String, usize>::new(), vec![], 0);
        for day in 0..days {
            for &lv in levels {
                n += 1;
                let seed = (day * 31 + n * 7919) as u64;
                let t = next_theme(&seen, lv, &recent, seed);
                let p = print(&word_pool(t, &recent, seed), &secret_pool(t, lv, &recent, seed), lv, seed);
                again += !told.insert(p.secret.clone()) as usize;
                let used: Vec<String> = p.words.iter().map(|w| w.text.clone()).chain([p.secret]).collect();
                gaps.extend(used.iter().filter_map(|w| last.insert(w.clone(), n)).map(|was| n - was));
                recent.retain(|w| !used.contains(w));
                recent.extend(used);
                seen.retain(|s| *s != t);
                seen.push(t);
            }
        }
        gaps.sort();
        (again, gaps)
    }

    /// Three months of playing all three editions daily. (`--ignored` runs eighteen.)
    #[test]
    fn nothing_comes_round_too_soon() {
        let (again, gaps) = play(&[0, 1, 2], 60);
        assert_eq!(again, 0);
        assert!(gaps[gaps.len() / 20] >= 8, "words come back too soon: {:?}", &gaps[..20]);
    }

    #[test]
    #[ignore]
    fn eighteen_months() {
        std::thread::scope(|s| {
            for (who, levels) in [("one of each a day", &[0, 1, 2][..]), ("two Mornings a day", &[0, 0]), ("two Evenings a day", &[1, 1]), ("two Sundays a day", &[2, 2]), ("one Morning a day", &[0]), ("four Mornings a day", &[0, 0, 0, 0])] {
                s.spawn(move || {
                    let (again, g) = play(levels, 548);
                    let at = |f: f32| g[(g.len() as f32 * f) as usize] / levels.len();
                    println!("{who}: {} puzzles, {again} missing words again; days before a word is seen again: middle {}, soonest tenth {}, soonest hundredth {}", 548 * levels.len(), at(0.5), at(0.1), at(0.01));
                });
            }
        });
    }

    #[test]
    fn old_games_keep_their_puzzle() {
        let p = Puzzle::old(&themes()[0].words[..26], 1, 7);
        assert_eq!(&p.grid[..13], b"RJVPWWTAOOLPK");
        assert_eq!((p.words[0].text.as_str(), p.words[11].text.as_str()), ("BEACON", "WHARF"));
        assert!(p.spare().is_empty());
    }

    #[test]
    fn same_seed_same_puzzle() {
        let (a, b) = (make(3, 2, 9), make(3, 2, 9));
        assert_eq!((&a.grid, &a.secret), (&b.grid, &b.secret));
        // and it comes back from a save just as it was
        let saved: Vec<_> = a.words.iter().map(|w| (w.text.clone(), w.a, w.b)).collect();
        let grid = String::from_utf8(a.grid.clone()).unwrap();
        let c = Puzzle::restore(&grid, &saved, &a.secret).unwrap();
        assert_eq!((c.size, &c.grid, c.spare()), (a.size, &a.grid, a.spare()));
        assert!(Puzzle::restore(&grid[1..], &saved, &a.secret).is_none() && Puzzle::restore(&grid, &saved[1..], &a.secret).is_none());
    }

    #[test]
    fn drags_snap_and_find() {
        let p = make(1, 2, 4);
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
