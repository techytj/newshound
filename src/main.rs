//! Nana's Puzzle Search: a word search printed like an old newspaper. When every word is
//! found, the letters nobody circled spell one more.
//!
//! The sheet is drawn in two layers, ink and red pencil, finer than the screen; the
//! paper shader then multiplies both onto aged newsprint. That is only done when
//! something on the sheet has changed, so an idle page costs next to nothing.
#![cfg_attr(windows, windows_subsystem = "windows")]
mod audio;
mod editions;
mod engrave;
mod layout;
mod party;
mod pen;
mod platform;
mod puzzle;
mod save;
mod shaders;
mod update;

use audio::{play, Sounds};
use editions::themes;
use layout::{missing_places, name_lay, name_size, Btn, Lay};
use macroquad::prelude::*;
use pen::*;
use puzzle::{Cell, Puzzle, LEVELS};
use save::{Save, Slot};
use shaders::Shaders;

const NAME: &str = "Nana's Puzzle Search";
/// The edition that waits for the evening.
const EVENING: usize = 1;
/// After the three daily puzzles: the extra ones, as many as the player likes.
const EXTRA: usize = 3;
const LOOP_T: f64 = 0.5;

pub fn arg(name: &str) -> Option<String> {
    let a: Vec<String> = std::env::args().collect();
    a.iter().position(|x| x == name).map(|i| a.get(i + 1).cloned().unwrap_or_default())
}

fn conf() -> Conf {
    let size = arg("--size").and_then(|s| s.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))));
    let (window_width, window_height) = size.unwrap_or((1440, 900));
    Conf {
        window_title: NAME.into(),
        window_width,
        window_height,
        high_dpi: true,
        platform: miniquad::conf::Platform { linux_wm_class: "newshound", ..Default::default() },
        ..Default::default()
    }
}

/// One printed sheet and its layers.
struct Sheet {
    ink: RenderTarget,
    marks: RenderTarget,
    /// both, printed on paper
    out: RenderTarget,
    stale: bool,
    w: f32,
    h: f32,
    px: f32,
    seed: f32,
    ink_key: String,
    /// Print each change twice: new letters can move the font's glyph sheet while
    /// it is in use, which spoils the first impression but never the second.
    again: bool,
    marks_key: String,
    plate: Option<(String, Texture2D)>,
}

impl Sheet {
    fn new(w: f32, h: f32, px: f32, screen: f32) -> Sheet {
        let rt = |px: f32| {
            let r = render_target((w * px).round() as u32, (h * px).round() as u32);
            r.texture.set_filter(FilterMode::Linear);
            r
        };
        Sheet { ink: rt(px), marks: rt(px), out: rt(screen), stale: true, w, h, px, seed: 1.0, ink_key: String::new(), again: false, marks_key: String::new(), plate: None }
    }
    fn on(&self, rt: &RenderTarget) {
        set_camera(&Camera2D { render_target: Some(rt.clone()), ..Camera2D::from_display_rect(Rect::new(0.0, 0.0, self.w, self.h)) });
        clear_background(WHITE);
    }
    /// The same, to carry on with what is there already.
    fn over(&self, rt: &RenderTarget) {
        set_camera(&Camera2D { render_target: Some(rt.clone()), ..Camera2D::from_display_rect(Rect::new(0.0, 0.0, self.w, self.h)) });
    }
    /// The engraving, cut afresh whenever its size changes so its lines stay crisp.
    fn picture(&mut self, (theme, mirror): (usize, bool), r: Rect, period: f32) {
        let (w, h) = ((r.w * self.px).round() as usize, (r.h * self.px).round() as usize);
        let key = format!("{theme} {mirror} {w} {h}");
        if self.plate.as_ref().map_or(true, |p| p.0 != key) {
            self.plate = Some((key, engrave::engrave(theme, mirror, w, h, period * self.px)));
        }
        let t = &self.plate.as_ref().unwrap().1;
        draw_texture_ex(t, r.x, r.y, WHITE, DrawTextureParams { dest_size: Some(vec2(r.w, r.h)), ..Default::default() });
    }
}

#[derive(Default, Clone, Copy)]
struct Input {
    pos: Vec2,
    pressed: bool,
    down: bool,
    released: bool,
    cancel: bool,
}

/// How far along this page is.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Stage {
    /// circling the words on the list
    Find,
    /// picking up the letters nobody circled
    Gather,
    /// putting them in order
    Name,
    Done,
}

/// The sheet lying on top of the page.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Pop {
    Press,
    Name,
    Extra,
}

/// One letter of the missing word: in a box, or still loose.
struct Tile {
    ch: char,
    home: usize,
    slot: Option<usize>,
    /// put there by a clue: it stays
    fixed: bool,
    pos: Vec2,
    size: f32,
}

struct Game {
    save: Save,
    puzzle: Puzzle,
    found_at: Vec<f64>,
    sel: Option<Cell>,
    to: Cell,
    /// first letter was clicked, not dragged: the next click ends the word
    anchored: bool,
    miss: Option<(Cell, Cell, f64)>,
    won: Option<f64>,
    /// Stop Press is open, since when
    press: Option<f64>,
    /// so is the sheet for the missing word
    naming: Option<f64>,
    /// squares no word covers, and when each letter was picked up
    free: Vec<usize>,
    spare_at: Vec<f64>,
    /// when the last word on the list was found
    listed: f64,
    tiles: Vec<Tile>,
    /// the letter being moved: which, where it is held, where that began, really moved
    drag: Option<(usize, Vec2, Vec2, bool)>,
    /// all the letters are in, but in the wrong order, since when
    wrong: Option<f64>,
    /// the missing word was found: the party began then, and its backdrop closed then
    party: Option<f64>,
    party_over: f64,
    sweep: Option<Cell>,
    record: bool,
    confirm: f64,
    /// the player is choosing a word from the list to have a hint for, and the one pointed at
    asking: bool,
    pick: Option<usize>,
    /// when the last hint was given
    shown: f64,
    /// when the player asked for the Evening puzzle too early
    early: f64,
    slide: f64,
    active: f64,
    saved: f64,
    hover: Option<Btn>,
}

fn strs(v: &[String]) -> Vec<&str> {
    v.iter().map(|s| s.as_str()).collect()
}
fn clock(s: f32) -> String {
    format!("{}:{:02}", s as u32 / 60, s as u32 % 60)
}
fn number(n: usize) -> String {
    const N: [&str; 20] = [
        "No", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten", "Eleven", "Twelve", "Thirteen", "Fourteen", "Fifteen", "Sixteen", "Seventeen", "Eighteen",
        "Nineteen",
    ];
    match n {
        0..=19 => N[n].into(),
        20 => "Twenty".into(),
        21..=29 => format!("Twenty-{}", N[n - 20].to_lowercase()),
        _ => n.to_string(),
    }
}

impl Game {
    fn slot(&self) -> &Slot {
        self.save.game(self.save.level).as_ref().unwrap()
    }
    fn slot_mut(&mut self) -> &mut Slot {
        self.save.game_mut(self.save.level).as_mut().unwrap()
    }
    /// Which engraving, and which way round.
    fn plate(&self) -> (usize, bool) {
        (themes()[self.slot().theme].plate, self.slot().seed / 7 % 2 == 1)
    }
    fn stage(&self) -> Stage {
        let s = self.slot();
        if s.found.len() < self.puzzle.words.len() {
            Stage::Find
        } else if self.puzzle.secret.is_empty() || s.named {
            Stage::Done
        } else if s.spare.len() < self.free.len() {
            Stage::Gather
        } else {
            Stage::Name
        }
    }
    fn solved(&self) -> bool {
        self.stage() == Stage::Done
    }
    /// The best time for this edition (the smaller, tighter puzzles have their own).
    fn best(&self) -> Option<f32> {
        let k = self.save.level;
        if k == EXTRA {
            return None; // they come in every size
        }
        if self.puzzle.secret.is_empty() { self.save.best[k] } else { self.save.times[k] }
    }
    fn clues(&self) -> usize {
        self.slot().clues.len() + self.slot().helps
    }
    fn hint(&self) -> &'static str {
        themes()[self.slot().theme].secrets.iter().find(|s| s.0 == self.puzzle.secret).map_or("", |s| s.1)
    }
    fn pop(&self, now: f64) -> Option<Pop> {
        if self.won.is_some_and(|t| now >= t) {
            Some(Pop::Extra)
        } else if let Some(t) = self.party {
            (now < t + party::BURST).then_some(Pop::Name)
        } else if self.press.is_some() {
            Some(Pop::Press)
        } else {
            self.naming.is_some_and(|t| now >= t).then_some(Pop::Name)
        }
    }
    /// Has this edition been solved today?
    fn complete(&self, level: usize) -> bool {
        level != EXTRA && self.save.done[level] == platform::today()
    }
    /// The Evening puzzle can only be had in the evening.
    fn shut(&self, level: usize) -> bool {
        level == EVENING && !platform::evening()
    }
    /// Pick up this edition's game where it was left, or print a new one. One that was solved
    /// today stays to be looked at until tomorrow.
    fn open(&mut self, level: usize, fresh: bool, now: f64) {
        self.save.level = level;
        let mut kept = self.save.game(level).as_ref().and_then(|s| Puzzle::restore(&s.grid, &s.words, &s.secret));
        let done = self.save.game(level).as_ref().map_or(true, |s| {
            // (a game from before there were missing words is played to its end, if it was begun)
            s.named && !self.complete(level) || s.theme >= themes().len() || kept.is_none() && (!s.grid.is_empty() || s.found.is_empty() || s.found.len() >= LEVELS[level.min(2)].old.1)
        });
        if fresh || done {
            self.save.issue += 1;
            let seed = arg("--seed").and_then(|t| t.parse().ok()).unwrap_or((platform::unix_secs() * 1e6) as u64 ^ self.save.issue as u64);
            // an extra puzzle can be any size
            let kind = if level == EXTRA { (seed / 7 % 3) as usize } else { level };
            let theme = arg("--theme").and_then(|t| t.parse().ok()).unwrap_or_else(|| editions::next_theme(&self.save.themes, kind, &self.save.recent, seed));
            let pool = editions::word_pool(theme, &self.save.recent, seed);
            let secrets = editions::secret_pool(theme, kind, &self.save.recent, seed);
            let p = Puzzle::new(&strs(&pool), &strs(&secrets), kind, seed);
            *self.save.game_mut(level) = Some(Slot {
                seed,
                kind,
                theme,
                issue: self.save.issue,
                grid: p.grid.iter().map(|&c| c as char).collect(),
                words: p.words.iter().map(|w| (w.text.clone(), w.a, w.b)).collect(),
                secret: p.secret.clone(),
                ..Default::default()
            });
            kept = Some(p);
        }
        let s = self.slot().clone();
        self.puzzle = kept.unwrap_or_else(|| {
            let pool = if s.pool.is_empty() { themes()[s.theme].words[..26].to_vec() } else { strs(&s.pool) };
            Puzzle::old(&pool, level.min(2), s.seed)
        });
        self.free = self.puzzle.spare();
        if fresh || done {
            let used: Vec<String> = self.puzzle.words.iter().map(|w| w.text.clone()).chain([self.puzzle.secret.clone()]).collect();
            self.save.recent.retain(|w| !used.contains(w));
            self.save.recent.extend(used);
            let extra = self.save.recent.len().saturating_sub(12_000);
            self.save.recent.drain(..extra);
            self.save.themes.retain(|t| *t != s.theme);
            self.save.themes.push(s.theme);
        }
        let n = self.puzzle.words.len();
        self.slot_mut().found.retain(|&i| i < n);
        self.slot_mut().clues.retain(|&i| i < n);
        let free = self.free.clone();
        let sl = self.slot_mut();
        sl.spare.retain(|i| free.contains(i));
        sl.given = sl.given.min(free.len());
        self.spare_at = vec![-9.0; self.slot().spare.len()];
        self.found_at = vec![-9.0; n];
        self.listed = -9.0;
        self.naming = (self.stage() == Stage::Name).then_some(now + 1.0);
        self.tiles = vec![];
        self.drag = None;
        self.wrong = None;
        self.party = None;
        self.sweep = None;
        self.sel = None;
        self.anchored = false;
        self.miss = None;
        self.won = None;
        self.confirm = -9.0;
        self.asking = false;
        self.pick = None;
        self.shown = -9.0;
        self.early = -9.0;
        self.slide = now;
        self.active = now;
        self.save.store();
    }
    fn mark(&mut self, a: Cell, b: Cell, now: f64, snd: &Sounds) {
        let on = !self.save.muted;
        match self.puzzle.find(a, b) {
            Some(i) if !self.slot().found.contains(&i) => {
                self.slot_mut().found.push(i);
                self.found_at[i] = now;
                play(&snd.scratch, on);
                if self.solved() {
                    self.finish();
                    self.won = Some(now + 1.1);
                } else if self.stage() == Stage::Gather {
                    self.listed = now;
                    play(&snd.bell, on);
                }
                self.save.store();
            }
            Some(_) => {}
            None => {
                self.miss = Some((a, b, now));
                play(&snd.thud, on);
            }
        }
    }
    /// Into the record book.
    fn finish(&mut self) {
        let (lv, secs, old) = (self.save.level, self.slot().secs, self.best());
        if lv == EXTRA {
            self.save.extras += 1;
            self.record = false;
            return;
        }
        self.save.solved[lv] += 1;
        self.save.done[lv] = platform::today();
        self.record = old.map_or(true, |b| secs < b);
        if self.record {
            *if self.puzzle.secret.is_empty() { &mut self.save.best[lv] } else { &mut self.save.times[lv] } = Some(secs);
        }
    }
    /// Pick up a letter nobody circled. False if it is part of a word.
    fn gather(&mut self, c: Cell, now: f64, snd: &Sounds) -> bool {
        let i = (c.1 * self.puzzle.size + c.0) as usize;
        if !self.free.contains(&i) {
            return false;
        }
        if !self.slot().spare.contains(&i) {
            play(&snd.notes[self.slot().spare.len() % snd.notes.len()], !self.save.muted);
            self.slot_mut().spare.push(i);
            self.spare_at.push(now);
            if self.stage() == Stage::Name {
                self.naming = Some(now + 0.9);
            }
            self.save.store();
        }
        true
    }

    /// Lay the letters out, mixed, with any a clue has already placed.
    fn deal(&mut self, from: Vec2) {
        let word: Vec<char> = self.puzzle.secret.chars().collect();
        let mut home: Vec<usize> = (0..word.len()).collect();
        let mut rng = puzzle::Rng::new(self.slot().seed ^ 0x7115);
        while home.iter().enumerate().filter(|(i, h)| word[*i] == word[**h]).count() * 2 > word.len() {
            rng.shuffle(&mut home);
        }
        let given = self.slot().given;
        self.tiles = word
            .iter()
            .zip(home)
            .enumerate()
            .map(|(i, (&ch, home))| Tile { ch, home, slot: (i < given).then_some(i), fixed: i < given, pos: from, size: 10.0 })
            .collect();
        self.wrong = None;
        self.drag = None;
    }
    /// Move a letter to a box, changing places with any letter in it, or take it out.
    fn put(&mut self, i: usize, slot: Option<usize>, now: f64, snd: &Sounds) {
        let was = self.tiles[i].slot;
        if let Some(j) = slot.and_then(|s| self.tiles.iter().position(|t| t.slot == Some(s))) {
            if self.tiles[j].fixed {
                return;
            }
            self.tiles[j].slot = was;
        }
        self.tiles[i].slot = slot;
        let on = !self.save.muted;
        play(&snd.tick, on);
        let mut said = vec![' '; self.tiles.len()];
        for t in &self.tiles {
            if let Some(s) = t.slot {
                said[s] = t.ch;
            }
        }
        if said.contains(&' ') {
            self.wrong = None;
        } else if said.iter().collect::<String>() == self.puzzle.secret {
            self.slot_mut().named = true;
            self.wrong = None;
            self.finish();
            self.party = Some(now);
            self.won = Some(now + party::EXTRA);
            self.save.store();
        } else if self.tiles[i].slot != was {
            self.wrong = Some(now);
            play(&snd.thud, on);
        }
    }
    /// The first clue is a riddle; each one after it puts the next letter in its place.
    fn help(&mut self, now: f64, snd: &Sounds) {
        self.slot_mut().helps += 1;
        if !self.slot().hinted {
            self.slot_mut().hinted = true;
        } else {
            let k = self.slot().given;
            let want = self.puzzle.secret.as_bytes()[k] as char;
            let fits = |t: &Tile| t.ch == want && !t.fixed;
            let i = self.tiles.iter().position(|t| fits(t) && t.slot == Some(k)).or_else(|| self.tiles.iter().position(|t| fits(t) && t.slot.is_none())).or_else(|| self.tiles.iter().position(fits));
            if let Some(i) = i {
                self.slot_mut().given = k + 1;
                self.put(i, Some(k), now, snd);
                self.tiles[i].fixed = true;
            }
        }
        self.save.store();
    }
    fn mix(&mut self) {
        if self.tiles.iter().all(|t| t.slot.is_some()) {
            self.tiles.iter_mut().filter(|t| !t.fixed).for_each(|t| t.slot = None);
        }
        self.wrong = None;
        let before: Vec<usize> = self.tiles.iter().map(|t| t.home).collect();
        let mut home = before.clone();
        while home == before {
            for i in (1..home.len()).rev() {
                home.swap(i, rand::gen_range(0, i as i32 + 1) as usize);
            }
        }
        self.tiles.iter_mut().zip(home).for_each(|(t, h)| t.home = h);
    }

    fn clue(&mut self, now: f64, snd: &Sounds) {
        match self.stage() {
            Stage::Gather => {
                let i = *self.free.iter().find(|i| !self.slot().spare.contains(i)).unwrap() as i32;
                self.slot_mut().helps += 1;
                self.gather((i % self.puzzle.size, i / self.puzzle.size), now, snd);
                return;
            }
            Stage::Name => {
                self.naming = Some(now);
                return;
            }
            _ => {}
        }
        // which word? If only one is left, there is nothing to ask
        let mut left = (0..self.puzzle.words.len()).filter(|i| !self.slot().found.contains(i));
        let (one, more) = (left.next(), left.next());
        match (one, more) {
            (Some(i), None) => self.point_out(i, now),
            _ => self.asking = !self.asking,
        }
        self.pick = None;
        self.sel = None;
    }
    /// The hint for a word on the list: a blue ring round its first letter.
    fn point_out(&mut self, i: usize, now: f64) {
        self.slot_mut().clues.retain(|&k| k != i);
        self.slot_mut().clues.push(i);
        self.asking = false;
        self.pick = None;
        self.shown = now;
        self.save.store();
    }
    /// The word that has its first letter ringed: the last one asked for, until it is found.
    fn ringed(&self) -> Option<usize> {
        self.slot().clues.last().copied().filter(|i| !self.slot().found.contains(i))
    }
    /// What the slip of paper at the top of the page has to say.
    fn slip_line(&self, now: f64) -> Option<String> {
        if now - self.early < 4.5 {
            return Some("The Evening Puzzle opens at 6 PM".into());
        }
        if self.stage() != Stage::Find {
            return None;
        }
        if self.asking {
            return Some(self.pick.map_or("Which word can't you find?".into(), |i| self.puzzle.words[i].text.clone()));
        }
        let i = self.ringed().filter(|_| now - self.shown < 5.0)?;
        Some(format!("{} starts in the blue ring", self.puzzle.words[i].text))
    }
}

fn label(g: &Game, b: Btn, now: f64, broad: bool) -> String {
    match b {
        Btn::Level(2) => "Big Puzzle".into(),
        Btn::Level(i) => LEVELS[i].name.into(),
        Btn::Clue if g.asking => "Cancel".into(),
        Btn::Clue => "Hint".into(),
        Btn::Sound => if g.save.muted { "Sound off" } else { "Sound on" }.into(),
        Btn::New if now < g.confirm => if broad { "Leave this one? Click again" } else { "Sure?" }.into(),
        Btn::New => "New Puzzle".into(),
        Btn::Press => "Updates".into(),
        Btn::Check => match update::state() {
            update::State::Newer(_) => "Go to the download",
            update::State::Ready(_) => "Open the new version",
            s if s.busy() => "One moment",
            update::State::Idle => "Check for updates",
            _ => "Check again",
        }
        .into(),
        Btn::Solve => "Rearrange the letters".into(),
        Btn::Hint if !g.slot().hinted => "Give me a hint".into(),
        Btn::Hint => "Place a letter".into(),
        Btn::Mix => "Mix them up".into(),
        Btn::Next => "New Puzzle".into(),
        Btn::Back => "Back to the page".into(),
    }
}

/// What an edition's button says besides its name.
#[derive(Clone, Copy, PartialEq)]
enum Sign {
    None,
    /// solved today
    Tick,
    /// not open yet
    Lock,
}

fn button(p: &Pen, r: Rect, s: &str, u: f32, lit: bool, hover: bool) {
    button_with(p, r, s, u, lit, hover, Sign::None)
}

fn button_with(p: &Pen, r: Rect, s: &str, u: f32, lit: bool, hover: bool, sign: Sign) {
    let (bg, fg) = if lit { (INK, WHITE) } else if hover { (Color::new(0.80, 0.78, 0.74, 1.0), INK) } else { (WHITE, INK) };
    let fg = if sign == Sign::Lock && !lit { Color::new(0.42, 0.42, 0.42, 1.0) } else { fg };
    draw_rectangle(r.x, r.y, r.w, r.h, bg);
    frame(r, 1.4 * u);
    let i = 3.4 * u;
    let inner = Rect::new(r.x + i, r.y + i, r.w - 2.0 * i, r.h - 2.0 * i);
    draw_rectangle_lines(inner.x, inner.y, inner.w, inner.h, 1.2 * u, fg);
    let most = (r.h * 0.45).max(17.0 * u);
    let d = if sign == Sign::None { 0.0 } else { most * 0.80 };
    let gap = d * 0.40;
    let size = p.fit(s, r.w - 16.0 * u - d - gap, most, F::Bold);
    let mid = r.x + r.w / 2.0 + (d + gap) / 2.0;
    p.tc(s, mid, r.y + r.h / 2.0 + size * 0.31, size, F::Bold, fg);
    let (x, y) = (mid - p.w(s, size, F::Bold) / 2.0 - gap - d, r.y + (r.h - d) / 2.0);
    let at = |a: f32, b: f32| vec2(x + a * d, y + b * d);
    let line = |a: Vec2, b: Vec2, w: f32| {
        draw_line(a.x, a.y, b.x, b.y, w, fg);
        for c in [a, b] {
            draw_poly(c.x, c.y, 16, w / 2.0, 0.0, fg);
        }
    };
    match sign {
        Sign::None => {}
        Sign::Tick => {
            line(at(0.08, 0.55), at(0.38, 0.86), d * 0.17);
            line(at(0.38, 0.86), at(0.94, 0.16), d * 0.17);
        }
        Sign::Lock => {
            for k in 0..12 {
                let a = |k: i32| std::f32::consts::PI * (1.0 + k as f32 / 12.0);
                line(at(0.5 + 0.23 * a(k).cos(), 0.32 + 0.24 * a(k).sin()), at(0.5 + 0.23 * a(k + 1).cos(), 0.32 + 0.24 * a(k + 1).sin()), d * 0.11);
            }
            line(at(0.27, 0.32), at(0.27, 0.50), d * 0.11);
            line(at(0.73, 0.32), at(0.73, 0.50), d * 0.11);
            let b = at(0.12, 0.46);
            draw_rectangle(b.x, b.y, d * 0.76, d * 0.50, fg);
        }
    }
}

/// Where each word of the list sits: x, baseline, size, width.
fn word_places(p: &Pen, l: &Lay, words: &[puzzle::Word]) -> Vec<(f32, f32, f32, f32)> {
    let head = if l.broad { 74.0 * l.u } else { 0.0 };
    // (the last strip on the wide sheet is for the best time)
    let room = l.words.h - if l.broad { head + 44.0 * l.u } else { 0.0 };
    let (most, high) = if l.broad { (34.0, 54.0) } else { (24.0, 34.0) };
    let widest = words.iter().map(|w| p.w(&w.text, 40.0, F::Reg) / 40.0).fold(1.0, f32::max);
    // as many columns as make the words biggest
    let fit = |cols: usize| (most * l.u).min(room / words.len().div_ceil(cols) as f32 * 0.76).min((l.words.w / cols as f32 - 12.0 * l.u) / widest);
    let cols = (1..=4).max_by(|a, b| fit(*a).total_cmp(&fit(*b)).then(b.cmp(a))).unwrap();
    let (size, rows, cw) = (fit(cols), words.len().div_ceil(cols), l.words.w / cols as f32);
    let rh = (room / rows as f32).min(high * l.u);
    let place = |(i, w): (usize, &puzzle::Word)| {
        let (c, r) = (i / rows, i % rows);
        (l.words.x + c as f32 * cw, l.words.y + head + rh * (r as f32 + 0.72), size, p.w(&w.text, size, F::Reg))
    };
    words.iter().enumerate().map(place).collect()
}

/// The strip of the list that belongs to each word, with no gaps between them: a finger
/// always lands on one.
fn word_rows(p: &Pen, l: &Lay, words: &[puzzle::Word]) -> Vec<Rect> {
    let at = word_places(p, l, words);
    let rh = at[1].1 - at[0].1;
    let cw = at.iter().map(|w| w.0 - at[0].0).find(|d| *d > 1.0).unwrap_or(l.words.w);
    at.iter().map(|w| Rect::new(w.0 - 5.0 * l.u, w.1 - w.2 * 0.36 - rh / 2.0, cw - 2.0 * l.u, rh)).collect()
}

fn cell_mid(l: &Lay, n: i32, c: Cell) -> Vec2 {
    let s = l.grid.w / n as f32;
    vec2(l.grid.x + (c.0 as f32 + 0.5) * s, l.grid.y + (c.1 as f32 + 0.5) * s)
}

fn draw_ink(sh: &mut Sheet, p: &Pen, g: &Game, l: &Lay, now: f64) {
    sh.on(&sh.ink);
    let u = l.u;
    let mid = l.w / 2.0;

    // masthead
    let ms = p.fit(NAME, l.mast.w * 0.96, l.mast.h * 0.92, F::Black);
    p.tc(NAME, mid, l.mast.y + l.mast.h * 0.52 + ms * 0.27, ms, F::Black, INK);
    // dateline between a thick and a thin rule
    let st = l.strip;
    rule(st.x, st.y, st.right(), st.y, 2.4 * u);
    rule(st.x, st.y + 3.4 * u, st.right(), st.y + 3.4 * u, 0.8 * u);
    rule(st.x, st.bottom(), st.right(), st.bottom(), 0.9 * u);
    let ss = if l.broad { 18.0 } else { 13.0 } * u;
    let sy = st.y + 3.4 * u + (st.h - 3.4 * u) / 2.0 + ss * 0.31;
    let about = format!("Theme: {}", themes()[g.slot().theme].name);
    let date = platform::date(if l.broad { "%A, %B %-d, %Y" } else { "%a, %b %-d, %Y" });
    p.t(&format!("No. {}", g.slot().issue), st.x + 2.0 * u, sy, ss, F::Reg, INK);
    p.tc(&date, mid, sy, ss, F::Bold, INK);
    // the theme gets what is left beside the date, and a long one is written smaller
    let room = st.right() - 2.0 * u - (mid + p.w(&date, ss, F::Bold) / 2.0 + 8.0 * u);
    p.tr(&about, st.right() - 2.0 * u, sy, p.fit(&about, room, ss, F::Reg), F::Reg, INK);

    if l.broad {
        let x = (l.grid.right() + l.words.x) / 2.0;
        rule(x, l.title.y + 6.0 * u, x, l.buttons.last().unwrap().1.bottom(), 0.8 * u);
    }

    // the puzzle
    let t = l.title;
    let base = t.y + t.h * 0.60;
    let title = if g.save.level == EXTRA { "New Puzzle".to_string() } else { format!("The {} Puzzle", LEVELS[g.save.level].name) };
    let hs = if l.broad { 30.0 } else { 21.0 } * u;
    p.t(&title, t.x, base, hs, F::Head, INK);
    p.tr(&clock(g.slot().secs), t.right(), base, hs, F::Head, INK);
    let tx = t.x + p.w(&title, hs, F::Head) + 14.0 * u;
    let room = t.right() - p.w("00:00", hs, F::Head) - 14.0 * u - tx;
    let blurb = match g.stage() {
        Stage::Find => format!("{} words, in every direction", number(g.puzzle.words.len())),
        Stage::Done if g.complete(g.save.level) => "Complete for today".into(),
        Stage::Done => "All solved".into(),
        _ => "One word is still missing".into(),
    };
    let bs = p.fit(&blurb, room, 19.0 * u, F::Ital);
    if bs > 10.0 {
        p.t(&blurb, tx, base, bs, F::Ital, INK);
    }
    let gr = l.grid;
    frame(gr, 1.8 * u);
    let i = 4.0 * u;
    draw_rectangle_lines(gr.x + i, gr.y + i, gr.w - 2.0 * i, gr.h - 2.0 * i, 1.2 * u, INK);
    let n = g.puzzle.size;
    let s = gr.w / n as f32;
    for y in 0..n {
        for x in 0..n {
            let c = cell_mid(l, n, (x, y));
            let ch = (g.puzzle.at((x, y)) as char).to_string();
            p.tc(&ch, c.x, c.y + s * 0.262, s * 0.78, F::Bold, INK);
        }
    }
    if let Some(r) = l.notice {
        frame(r, 1.0 * u);
        p.tc("How to play", r.x + r.w / 2.0, r.y + 25.0 * u, 19.0 * u, F::Head, INK);
        let long = "Press on the first letter of a word, draw your pencil to the last, and let go. Or click the first letter, then the last.";
        let mut lines = p.wrap(long, r.w - 30.0 * u, 15.5 * u, F::Reg);
        if (45.0 + 19.0 * (lines.len() - 1) as f32) * u > r.h - 8.0 * u {
            lines = vec!["Draw from the first letter of a word to the last, then let go.".into()];
        }
        for (i, s) in lines.iter().enumerate() {
            p.tc(s, r.x + r.w / 2.0, r.y + (45.0 + 19.0 * i as f32) * u, p.fit(s, r.w - 24.0 * u, 15.5 * u, F::Reg), F::Reg, INK);
        }
    }

    let missing = g.stage() != Stage::Find && !g.puzzle.secret.is_empty();
    if missing {
        draw_missing(p, g, l);
    }
    // the list
    let left = g.puzzle.words.len() - g.slot().found.len();
    if l.broad && !missing {
        let w = l.words;
        p.t("Wanted", w.x, w.y + 25.0 * u, 32.0 * u, F::Head, INK);
        let s = match left {
            0 => "All words accounted for".to_string(),
            1 => "One word still at large".to_string(),
            n => format!("{} words still at large", number(n)),
        };
        p.t(&s, w.x, w.y + 48.0 * u, p.fit(&s, w.w, 20.0 * u, F::Ital), F::Ital, INK);
        rule(w.x, w.y + 58.0 * u, w.right(), w.y + 58.0 * u, 1.8 * u);
        rule(w.x, w.y + 61.5 * u, w.right(), w.y + 61.5 * u, 0.7 * u);
    }
    let places = word_places(p, l, &g.puzzle.words);
    if !missing {
        for (w, &(x, y, size, _)) in g.puzzle.words.iter().zip(&places) {
            p.t(&w.text, x, y, size, F::Reg, INK);
        }
    }
    if l.broad {
        // records, if the list leaves room for them
        let end = if missing { missing_places(l, g.free.len(), true).1.bottom() } else { places.iter().map(|w| w.1).fold(0.0, f32::max) };
        if l.words.bottom() - end > 54.0 * u {
            let y = l.words.bottom() - 8.0 * u;
            rule(l.words.x, y - 24.0 * u, l.words.right(), y - 24.0 * u, 0.8 * u);
            let k = g.save.level;
let (left, count) = if k == EXTRA {
                ("Play as many as you like".into(), g.save.extras)
            } else {
                (format!("Best time {}", g.best().map_or("not yet set".into(), clock)), g.save.solved[k])
            };
            p.t(&left, l.words.x, y - 3.0 * u, 20.0 * u, F::Ital, INK);
            p.tr(&format!("Solved {count}"), l.words.right(), y - 3.0 * u, 20.0 * u, F::Ital, INK);
        }
    }
    for &(b, r) in &l.buttons {
        let lit = b == Btn::Level(g.save.level) || b == Btn::New && g.save.level == EXTRA || b == Btn::Clue && g.asking;
        let sign = match b {
            Btn::Level(k) if g.complete(k) => Sign::Tick,
            Btn::Level(k) if g.shut(k) => Sign::Lock,
            _ => Sign::None,
        };
        button_with(p, r, &label(g, b, now, l.broad), u, lit, g.hover == Some(b), sign);
    }
}

/// The list is done, so its place goes to the one word that wasn't on it.
fn draw_missing(p: &Pen, g: &Game, l: &Lay) {
    let (u, r, st, n) = (l.u, l.words, g.stage(), g.free.len());
    let text = match st {
        Stage::Gather if l.broad => format!("Every word on the list is found, but one was left off it. Its {} letters are the ones nobody circled. Tap each of them.", number(n).to_lowercase()),
        Stage::Gather => format!("Tap the {} letters nobody circled.", number(n).to_lowercase()),
        Stage::Name => "You have all its letters. Now put them in order.".into(),
        _ => g.hint().to_string(),
    };
    let today = st == Stage::Done && g.complete(g.save.level);
    let (boxes, button_at) = missing_places(l, n, st != Stage::Name);
    if l.broad {
        let head = if today { "Complete for Today" } else { "Still Missing" };
        p.t(head, r.x, r.y + 25.0 * u, p.fit(head, r.w, 32.0 * u, F::Head), F::Head, INK);
        let left = n - g.slot().spare.len();
        let s = match (st, left) {
            (Stage::Gather, 1) => "One letter to pick up".to_string(),
            (Stage::Gather, k) => format!("{} letters to pick up", number(k)),
            (Stage::Name, _) => "One word, in pieces".into(),
            _ => "Found, and well done".into(),
        };
        p.t(&s, r.x, r.y + 48.0 * u, p.fit(&s, r.w, 20.0 * u, F::Ital), F::Ital, INK);
        rule(r.x, r.y + 58.0 * u, r.right(), r.y + 58.0 * u, 1.8 * u);
        rule(r.x, r.y + 61.5 * u, r.right(), r.y + 61.5 * u, 0.7 * u);
        let mut size = 22.0 * u;
        while p.wrap(&text, r.w, size, F::Reg).len() as f32 * size * 1.25 > 106.0 * u {
            size *= 0.96;
        }
        for (i, s) in p.wrap(&text, r.w, size, F::Reg).iter().enumerate() {
            p.t(s, r.x, r.y + 88.0 * u + i as f32 * size * 1.25, size, F::Reg, INK);
        }
    } else {
        let mid = r.x + r.w / 2.0;
        p.tc(if today { "Complete for Today" } else { "The Missing Word" }, mid, r.y + 18.0 * u, 21.0 * u, F::Head, INK);
        if st != Stage::Name {
            let mut size = 15.0 * u;
            while p.wrap(&text, r.w, size, F::Ital).len() > 2 {
                size *= 0.96;
            }
            for (i, s) in p.wrap(&text, r.w, size, F::Ital).iter().enumerate() {
                p.tc(s, mid, r.y + (36.0 + 17.0 * i as f32) * u, size, F::Ital, INK);
            }
        }
    }
    let spare: Vec<u8> = if st == Stage::Done { g.puzzle.secret.bytes().collect() } else { g.slot().spare.iter().map(|&i| g.puzzle.grid[i]).collect() };
    for (i, b) in boxes.iter().enumerate() {
        frame(*b, 0.9 * u);
        if let Some(&c) = spare.get(i) {
            p.tc(&(c as char).to_string(), b.x + b.w / 2.0, b.y + b.h / 2.0 + b.w * 0.27, b.w * 0.76, F::Bold, INK);
        }
    }
    if st == Stage::Name {
        button(p, button_at, &label(g, Btn::Solve, 0.0, true), u, true, g.hover == Some(Btn::Solve));
    }
}

/// The sheet for the missing word: the boxes and the words round them. The letters
/// themselves lie on top of it.
fn draw_name(sh: &mut Sheet, p: &Pen, g: &Game, u: f32) {
    sh.on(&sh.marks);
    sh.on(&sh.ink);
    let (w, mid) = (sh.w, sh.w / 2.0);
    let (m, cw) = (24.0 * u, w - 48.0 * u);
    let n = g.free.len();
    let l = name_lay(w, sh.h, u, n);
    if l.mast {
        p.tc(NAME, mid, 42.0 * u, p.fit(NAME, cw, 30.0 * u, F::Black), F::Black, INK);
        rule(m, 56.0 * u, w - m, 56.0 * u, 2.4 * u);
        rule(m, 60.0 * u, w - m, 60.0 * u, 0.8 * u);
    }
    p.tc("The Missing Word", mid, l.title.0, p.fit("The Missing Word", cw, l.title.1, F::Head), F::Head, INK);
    let sub = format!("{} letters, to do with {}", number(n), themes()[g.slot().theme].name);
    p.tc(&sub, mid, l.sub, p.fit(&sub, cw, 18.0 * u, F::Ital), F::Ital, INK);
    let (text, f) = if g.solved() {
        ("That's it!".to_string(), F::Bold)
    } else if g.wrong.is_some() {
        ("Not quite. Try them in another order.".to_string(), F::Bold)
    } else if g.slot().hinted {
        (format!("Nana's hint: {}", g.hint()), F::Reg)
    } else {
        ("Tap a letter to put it in the next box, or drag it to the one you want.".to_string(), F::Reg)
    };
    let mut size = 18.0 * u;
    while p.wrap(&text, cw, size, f).len() as f32 * size * 1.25 > l.text.h {
        size *= 0.96;
    }
    let lines = p.wrap(&text, cw, size, f);
    let top = l.text.y + (l.text.h - lines.len() as f32 * size * 1.25) / 2.0;
    for (i, s) in lines.iter().enumerate() {
        p.tc(s, mid, top + size * (0.92 + 1.25 * i as f32), size, f, INK);
    }
    for b in &l.slots {
        draw_rectangle(b.x, b.y, b.w, b.h, Color::new(0.86, 0.84, 0.80, 1.0));
        frame(*b, 0.9 * u);
    }
    let (a, b) = (l.slots[0], l.slots[n - 1]);
    rule(a.x, a.bottom() + 7.0 * u, b.right(), a.bottom() + 7.0 * u, 1.6 * u);
    if !g.solved() {
        for (b, r) in l.buttons {
            button(p, r, &label(g, b, 0.0, true), u, false, g.hover == Some(b));
        }
    }
}

/// Behind the letters of the words, once they are all found.
const SHADE: Color = Color::new(0.86, 0.74, 0.68, 1.0);

fn tint(a: Color, b: Color, k: f32) -> Color {
    Color::new(a.r + (b.r - a.r) * k, a.g + (b.g - a.g) * k, a.b + (b.b - a.b) * k, 1.0)
}

fn draw_marks(sh: &Sheet, p: &Pen, g: &Game, l: &Lay, now: f64) {
    sh.on(&sh.marks);
    let n = g.puzzle.size;
    let s = l.grid.w / n as f32;
    let at = |c| cell_mid(l, n, c);
    if g.stage() != Stage::Find && !g.puzzle.secret.is_empty() {
        // every square of every word is shaded, so what is left stands out
        let k = ((now - g.listed - 0.4) / 0.6).clamp(0.0, 1.0) as f32;
        for i in (0..g.puzzle.grid.len()).filter(|i| !g.free.contains(i)) {
            let c = at((i as i32 % n, i as i32 / n));
            draw_rectangle(c.x - s / 2.0, c.y - s / 2.0, s, s, tint(WHITE, SHADE, k));
        }
        for (j, &i) in g.slot().spare.iter().enumerate() {
            let c = at((i as i32 % n, i as i32 / n));
            let k = ((now - g.spare_at[j]) / 0.3).clamp(0.0, 1.0) as f32;
            draw_poly(c.x, c.y, 40, s * 0.40 * k, 0.0, Color::new(0.80, 0.89, 1.0, 1.0));
            circle_word(c - vec2(0.2, 0.0), c + vec2(0.2, 0.0), s * 0.40, (s * 0.075).clamp(1.8, 4.2), j as f32 * 2.3 + 40.0, k, WAX_BLUE);
        }
    }
    if let Some((a, b, t)) = g.miss.filter(|m| now - m.2 < 0.35) {
        // (it fades back to what was under it)
        let under = if g.stage() == Stage::Find { WHITE } else { SHADE };
        capsule(at(a), at(b), s * 0.40, tint(under, Color::new(1.0, 0.66, 0.58, 1.0), 1.0 - ((now - t) / 0.35) as f32));
    }
    if let Some(a) = g.sel {
        capsule(at(a), at(g.to), s * 0.42, BLUSH);
    }
    let rows = word_rows(p, l, &g.puzzle.words);
    if g.asking {
        for (i, r) in rows.iter().enumerate().filter(|(i, _)| !g.slot().found.contains(i)) {
            let on = g.pick == Some(i);
            let q = Rect::new(r.x, r.y + 1.5 * l.u, r.w - 3.0 * l.u, r.h - 3.0 * l.u);
            draw_rectangle(q.x, q.y, q.w, q.h, if on { Color::new(0.62, 0.76, 0.95, 1.0) } else { Color::new(0.88, 0.93, 0.99, 1.0) });
            draw_rectangle_lines(q.x, q.y, q.w, q.h, if on { 4.0 } else { 1.6 } * l.u, WAX_BLUE);
        }
    } else if let Some(i) = g.ringed() {
        let c = at(g.puzzle.words[i].a);
        // it beats a few times, so the eye goes to it
        let t = (now - g.shown) as f32;
        let beat = if (0.0..4.0).contains(&t) { 0.16 * (t * 5.5).sin().abs() * (1.0 - t / 4.0) } else { 0.0 };
        draw_circle(c.x, c.y, s * (0.44 + beat), Color::new(0.80, 0.88, 0.98, 1.0));
        for ring in 0..2 {
            draw_poly_lines(c.x + ring as f32, c.y, 40, s * (0.42 + beat + 0.05 * ring as f32), 0.0, s * 0.07, WAX_BLUE);
        }
        // and the word it belongs to is marked in the list
        let r = rows[i];
        let (x, y, size, w) = word_places(p, l, &g.puzzle.words)[i];
        draw_rectangle(r.x, r.y + 1.5 * l.u, (w + 10.0 * l.u).min(r.w), r.h - 3.0 * l.u, Color::new(0.80, 0.88, 0.98, 1.0));
        draw_line(x, y + size * 0.16, x + w, y + size * 0.16, 2.2 * l.u, WAX_BLUE);
    }
    let places = word_places(p, l, &g.puzzle.words);
    let w = (s * 0.075).clamp(1.8, 4.2);
    for &i in &g.slot().found {
        let k = ((now - g.found_at[i]) / LOOP_T).clamp(0.0, 1.0) as f32;
        let k = k * k * (3.0 - 2.0 * k);
        let q = &g.puzzle.words[i];
        circle_word(at(q.a), at(q.b), s * 0.415, w, i as f32 * 3.7 + 1.0, k, pen::RED);
        if g.stage() != Stage::Find && !g.puzzle.secret.is_empty() {
            continue;
        }
        let (x, y, size, ww) = places[i];
        cross_out(x, x + ww, y - size * 0.30, 2.3 * l.u, i as f32 * 1.9, k);
    }
}

/// How much of the special edition's width the words get: on a sideways phone the
/// picture goes beside them, not below.
fn extra_split(w: f32, h: f32, u: f32) -> f32 {
    if h < 400.0 * u { (w * 0.60).round() } else { w }
}

/// The special edition that spins in when the last word is found.
fn extra_buttons(w: f32, h: f32, u: f32, main: Btn) -> [(Btn, Rect); 2] {
    let (m, bh) = (24.0 * u, 44.0 * u);
    let bw = (w - 2.0 * m - 10.0 * u) / 2.0;
    [(main, Rect::new(m, h - m - bh, bw, bh)), (Btn::Back, Rect::new(m + bw + 10.0 * u, h - m - bh, bw, bh))]
}

fn draw_extra(sh: &mut Sheet, p: &Pen, g: &Game, u: f32) {
    sh.on(&sh.marks);
    sh.on(&sh.ink);
    let h = sh.h;
    let w = extra_split(sh.w, h, u);
    let beside = w < sh.w;
    let (m, mid, cw) = (24.0 * u, w / 2.0, w - 48.0 * u);
    p.tc(NAME, mid, 44.0 * u, p.fit(NAME, cw, 30.0 * u, F::Black), F::Black, INK);
    rule(m, 56.0 * u, w - m, 56.0 * u, 2.4 * u);
    rule(m, 60.0 * u, w - m, 60.0 * u, 0.8 * u);
    let n = g.puzzle.words.len();
    let word = &g.puzzle.secret;
    let clues = match g.clues() {
        0 => "without a single hint".to_string(),
        1 => "with one hint".to_string(),
        n => format!("with {} hints", number(n).to_lowercase()),
    };
    let line = format!("{} puzzle solved in {}, {clues}", LEVELS.get(g.save.level).map_or("New", |l| l.name), clock(g.slot().secs));
    let rec = if g.save.level == EXTRA {
        match g.save.extras {
            0 | 1 => "Your first new puzzle".to_string(),
            n => format!("{n} new puzzles solved so far"),
        }
    } else if g.record { "A new record for these pages".to_string() } else { format!("Best time remains {}", clock(g.best().unwrap_or(0.0))) };
    let mut y;
    if word.is_empty() {
        let s = p.fit("Extra! Extra!", cw, 90.0 * u, F::Head);
        p.tc("Extra! Extra!", mid, 66.0 * u + s * 0.86, s, F::Head, INK);
        y = 66.0 * u + s * 1.12;
        rule(m, y, w - m, y, 0.8 * u);
        let head = format!("Reader Finds All {} Words", number(n));
        p.tc(&head, mid, y + 34.0 * u, p.fit(&head, cw, 34.0 * u, F::Head), F::Head, INK);
    } else {
        p.tc("Extra! Extra! The missing word is found", mid, 86.0 * u, p.fit("Extra! Extra! The missing word is found", cw, 22.0 * u, F::Ital), F::Ital, INK);
        let s = p.fit(word, cw, if beside { 74.0 } else { 96.0 } * u, F::Head);
        p.tc(word, mid, 94.0 * u + s * 0.84, s, F::Head, INK);
        y = 94.0 * u + s * 1.02;
        p.tc(g.hint(), mid, y + 14.0 * u, p.fit(g.hint(), cw, 19.0 * u, F::Ital), F::Ital, INK);
        y += 27.0 * u;
        rule(m, y, w - m, y, 0.8 * u);
        let head = format!("Reader Finds All {} Words, and One More", number(n));
        p.tc(&head, mid, y + 34.0 * u, p.fit(&head, cw, 30.0 * u, F::Head), F::Head, INK);
    }
    p.tc(&line, mid, y + 60.0 * u, p.fit(&line, cw, 18.0 * u, F::Ital), F::Ital, INK);
    p.tc(&rec, mid, y + 83.0 * u, 17.0 * u, F::Bold, INK);
    y += 98.0 * u;
    let bs = extra_buttons(w, h, u, Btn::Next);
    let pic = if beside { Rect::new(w, m, sh.w - w - m, h - 2.0 * m) } else { Rect::new(m, y, cw, bs[0].1.y - 16.0 * u - y) };
    if pic.h > 40.0 {
        sh.picture(g.plate(), pic, 3.6 * u.max(0.8));
        frame(pic, 1.1 * u);
        if !word.is_empty() {
            // a place for the stamp, then the stamp
            let r = (pic.h * 0.36).min(pic.w * 0.22).min(92.0 * u);
            let at = vec2(pic.right() - r * 1.02, pic.bottom() - r * 1.02);
            draw_poly(at.x, at.y, 60, r * 1.10, 0.0, WHITE);
            sh.on(&sh.marks);
            party::stamp(p, at, r, pen::RED);
            sh.over(&sh.ink);
        }
    }
    for (b, r) in bs {
        button(p, r, &label(g, b, 0.0, true), u, b == Btn::Next, g.hover == Some(b));
    }
}

/// Side by side, or one above the other on the narrow sheet a phone gets.
fn press_buttons(w: f32, h: f32, u: f32) -> [(Btn, Rect); 2] {
    if w > 450.0 * u {
        return extra_buttons(w, h, u, Btn::Check);
    }
    let (m, bh) = (24.0 * u, 50.0 * u);
    let at = |k: f32| Rect::new(m, h - m - bh * (k + 1.0) - 10.0 * u * k, w - 2.0 * m, bh);
    [(Btn::Check, at(1.0)), (Btn::Back, at(0.0))]
}

/// Stop Press: which version this is, and whether there's a newer one.
fn draw_press(sh: &mut Sheet, p: &Pen, g: &Game, u: f32) {
    use update::State::*;
    sh.on(&sh.marks);
    sh.on(&sh.ink);
    let (w, h) = (sh.w, sh.h);
    let (m, mid, cw) = (24.0 * u, w / 2.0, w - 48.0 * u);
    p.tc(NAME, mid, 44.0 * u, 30.0 * u, F::Black, INK);
    rule(m, 56.0 * u, w - m, 56.0 * u, 2.4 * u);
    rule(m, 60.0 * u, w - m, 60.0 * u, 0.8 * u);
    p.tc("Stop Press", mid, 116.0 * u, 56.0 * u, F::Head, INK);
    let line = format!("You are reading version {}", update::VERSION);
    p.tc(&line, mid, 144.0 * u, 18.0 * u, F::Ital, INK);
    rule(m, 158.0 * u, w - m, 158.0 * u, 0.8 * u);
    let state = update::state();
    let (head, text) = match &state {
        Idle if !update::saved() => ("Still being saved", "This copy is being put away on your device. When that is done, it will play without the internet."),
        Idle => ("All yours to keep", "The whole game is on this device and never needs the internet. It looks for a newer version only if you ask."),
        Checking => ("Asking at the office", "This takes a few seconds at most."),
        Fetching(_) => ("New version arriving", "It is being checked page by page. Yours stays as it is until all of it is here."),
        Latest => ("Nothing newer", "You have the latest version."),
        Newer(_) => ("There is a new version", "The download page will open in your browser. Your games and best times are kept."),
        Ready(_) => ("The new version is in", "It is saved on this device and ready to open. Your games and best times are kept."),
        Away => ("Nobody answered", "The office can't be reached just now. No matter: your copy goes on working without it, for as long as you like."),
        Direct => ("Fresh from the site", "This browser reads the game from its website each time, so it is always the latest. It isn't kept for playing offline."),
        Spoiled => ("That copy was no good", "What arrived wasn't a sound copy of the game, so it was thrown away. Yours hasn't been touched."),
    };
    let head = match &state {
        Newer(v) => format!("Version {v} is out"),
        Ready(v) if !v.is_empty() => format!("Version {v} is in"),
        _ => head.to_string(),
    };
    p.tc(&head, mid, 198.0 * u, p.fit(&head, cw, 29.0 * u, F::Head), F::Head, INK);
    for (i, s) in p.wrap(text, cw - 16.0 * u, 18.5 * u, F::Reg).iter().enumerate() {
        p.tc(s, mid, (228.0 + 24.0 * i as f32) * u, 18.5 * u, F::Reg, INK);
    }
    if let Fetching(k) = state {
        let bar = Rect::new(m + 40.0 * u, if w > 450.0 * u { 288.0 } else { 312.0 } * u, cw - 80.0 * u, 14.0 * u);
        frame(bar, 1.2 * u);
        draw_rectangle(bar.x + 3.0 * u, bar.y + 3.0 * u, (bar.w - 6.0 * u) * k as f32 / 100.0, bar.h - 6.0 * u, INK);
    }
    for (b, r) in press_buttons(w, h, u) {
        button(p, r, &label(g, b, 0.0, true), u, b == Btn::Check && !state.busy(), g.hover == Some(b));
    }
}

/// Put the ink and pencil onto the paper, if either has changed.
fn print(sh: &mut Sheet, s: &Shaders) {
    if !std::mem::take(&mut sh.stale) {
        return;
    }
    sh.on(&sh.out);
    clear_background(BLANK);
    s.paper.set_uniform("Res", vec2(sh.w, sh.h));
    s.paper.set_uniform("Seed", sh.seed);
    s.paper.set_texture("Marks", sh.marks.texture.clone());
    gl_use_material(&s.paper);
    draw_texture_ex(&sh.ink.texture, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(sh.w, sh.h)), ..Default::default() });
    gl_use_default_material();
}

/// Lay a sheet on the desk, shadow first.
fn lay_down(sh: &Sheet, s: &Shaders, c: Vec2, scale: f32, rot: f32, lift: f32) {
    let (w, h) = (sh.w * scale, sh.h * scale);
    let soft = 26.0 + 60.0 * lift;
    s.shadow.set_uniform("Res", vec2(w, h));
    s.shadow.set_uniform("Seed", soft);
    gl_use_material(&s.shadow);
    let o = vec2(5.0, 9.0) * (1.0 + 5.0 * lift);
    let (sw, sh_) = (w + 2.0 * soft, h + 2.0 * soft);
    // (render targets are stored bottom row first)
    let whole = |w: f32, h: f32| DrawTextureParams { dest_size: Some(vec2(w, h)), rotation: rot, flip_y: true, ..Default::default() };
    draw_texture_ex(&sh.out.texture, c.x - sw / 2.0 + o.x, c.y - sh_ / 2.0 + o.y, Color::new(1.0, 1.0, 1.0, 0.72), whole(sw, sh_));
    gl_use_default_material();
    draw_texture_ex(&sh.out.texture, c.x - w / 2.0, c.y - h / 2.0, WHITE, whole(w, h));
}

/// Under a finger the letters are hidden, so the word is spelled out large at the very
/// top of the page: always the same place, and above the grid, where no hand is.
fn slip(p: &Pen, word: &str, l: &Lay, o: Vec2) {
    let u = l.u;
    let (y, h) = (l.mast.y + o.y, l.strip.bottom() - l.mast.y - 1.0 * u);
    let size = p.fit(word, l.mast.w - 40.0 * u, h * 0.80, F::Bold);
    // (wide enough from the start that it doesn't jump about with every letter)
    let w = (p.w(word, size, F::Bold) + 40.0 * u).max(l.grid.w * 0.62).min(l.mast.w);
    let x = (l.grid.center().x + o.x - w / 2.0).clamp(l.mast.x + o.x, (l.mast.right() + o.x - w).max(l.mast.x + o.x));
    for i in 0..6 {
        let g = (6.0 - i as f32) * u;
        draw_rectangle(x - g + 2.0 * u, y - g + 5.0 * u, w + 2.0 * g, h + 2.0 * g, Color::new(0.05, 0.02, 0.0, 0.08));
    }
    draw_rectangle(x, y, w, h, Color::new(0.98, 0.96, 0.90, 1.0));
    draw_rectangle_lines(x, y, w, h, 3.0 * u, INK);
    draw_rectangle_lines(x + 4.0 * u, y + 4.0 * u, w - 8.0 * u, h - 8.0 * u, 1.6 * u, INK);
    p.tc(word, x + w / 2.0, y + h / 2.0 + size * 0.35, size, F::Bold, INK);
}

/// Test aid (`--bot`): plays through the real mouse code, by drag and by click in turn.
fn bot(g: &Game, l: &Lay, o: Vec2, t: f64, step: &mut (u32, f64)) -> Input {
    let mut i = Input::default();
    // the letters: a click for each
    let target = match g.stage() {
        Stage::Gather if t - g.listed > 1.0 => g.free.iter().find(|i| !g.slot().spare.contains(i)).map(|&i| cell_mid(l, g.puzzle.size, (i as i32 % g.puzzle.size, i as i32 / g.puzzle.size)) + o),
        Stage::Name if g.naming.is_some_and(|n| t > n + 1.0) => {
            let k = (0..g.tiles.len()).find(|k| !g.tiles.iter().any(|t| t.slot == Some(*k)));
            k.and_then(|k| g.tiles.iter().find(|t| t.slot.is_none() && t.ch == g.puzzle.secret.as_bytes()[k] as char)).map(|t| t.pos)
        }
        _ => None,
    };
    if g.stage() != Stage::Find {
        let Some(pos) = target else { return i };
        i.pos = pos;
        if t - step.1 > 0.12 {
            step.1 = t;
            step.0 += 1;
            i.pressed = step.0 % 2 == 1;
            i.released = !i.pressed;
        }
        i.down = step.0 % 2 == 1;
        return i;
    }
    let next = (0..g.puzzle.words.len()).find(|k| !g.slot().found.contains(k));
    let Some(k) = next else { return i };
    let w = &g.puzzle.words[k];
    let (a, b) = (cell_mid(l, g.puzzle.size, w.a) + o, cell_mid(l, g.puzzle.size, w.b) + o);
    if t - step.1 < 0.06 {
        i.pos = if step.0 % 8 < 2 { a } else { b };
        i.down = matches!(step.0 % 8, 1..=3);
        return i;
    }
    step.1 = t;
    step.0 += 1;
    let clicks = k % 2 == 1;
    let (pos, pressed, down, released) = match (step.0 % 8, clicks) {
        (1, _) => (a, true, true, false),
        (2, true) => (a, false, false, true),
        (3, true) => (b, true, true, false),
        (2 | 3, false) => (b, false, true, false),
        (4, _) => (b, false, false, true),
        (0, _) => (a, false, false, false),
        _ => (b, false, false, false),
    };
    Input { pos, pressed, down, released, cancel: false }
}

fn main() {
    #[cfg(windows)]
    {
        let opened = std::panic::catch_unwind(|| macroquad::Window::from_config(conf(), run()));
        if opened.is_err() && !STARTED.load(std::sync::atomic::Ordering::Relaxed) {
            software_graphics();
        }
        return;
    }
    #[cfg(not(windows))]
    macroquad::Window::from_config(conf(), run());
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn quad_main() {
    main();
}

#[cfg(windows)]
static STARTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// A Windows PC with no 3D driver (a virtual machine, remote desktop) can't open the
/// window. The installer puts a second copy next to a software OpenGL: use that one.
#[cfg(windows)]
fn software_graphics() {
    let Ok(me) = std::env::current_exe() else { return };
    let Some(dir) = me.parent() else { return };
    let soft = dir.join("softgl").join("newshound.exe");
    if dir.ends_with("softgl") || !soft.exists() {
        return;
    }
    let run = std::process::Command::new(soft).args(std::env::args_os().skip(1)).env("GALLIUM_DRIVER", "llvmpipe").status();
    std::process::exit(run.ok().and_then(|s| s.code()).unwrap_or(1));
}

async fn run() {
    #[cfg(windows)]
    STARTED.store(true, std::sync::atomic::Ordering::Relaxed);
    let shaders = Shaders::load();
    let mut pen = Pen::new();
    let snd = Sounds::load().await;
    let pencil = pencil_sprite();
    let blocks = [party::block_sprite(false), party::block_sprite(true)];
    let shot = arg("--shot").map(|f| (f, arg("--at").and_then(|s| s.parse().ok()).unwrap_or(2.0f64)));
    let botting = arg("--bot").is_some();
    let mut step = (0u32, 0.0f64);
    let mut fullscreen = false;

    if let Some(file) = arg("--icon") {
        // packaging: the app icon, a corner of the puzzle with one letter found
        let mut sh = Sheet::new(1024.0, 1024.0, 2.0, 1.0);
        for _ in 0..3 {
            sh.on(&sh.ink);
            for (i, c) in "WESTNOUTH".chars().enumerate() {
                let (x, y) = (i % 3, i / 3);
                let at = vec2(512.0 + (x as f32 - 1.0) * 505.0, 512.0 + (y as f32 - 1.0) * 505.0);
                if i == 4 {
                    pen.tc("N", at.x, at.y + 205.0, 640.0, F::Black, INK);
                } else {
                    pen.tc(&c.to_string(), at.x, at.y + 118.0, 340.0, F::Bold, Color::new(0.62, 0.60, 0.56, 1.0));
                }
            }
            sh.on(&sh.marks);
            circle_word(vec2(511.0, 512.0), vec2(513.0, 512.0), 350.0, 44.0, 3.0, 1.0, pen::RED);
            sh.stale = true;
            print(&mut sh, &shaders);
            next_frame().await;
        }
        sh.out.texture.get_texture_data().export_png(&file);
        return;
    }

    let save = Save::load();
    let level = arg("--level").and_then(|l| l.parse().ok()).unwrap_or(if (0..=EXTRA).all(|k| save.game(k).is_none()) { 0 } else { save.level }).min(EXTRA);
    let level = if level == EVENING && !platform::evening() { 0 } else { level };
    let mut g = Game {
        save,
        puzzle: Puzzle { size: 1, grid: vec![65], words: vec![], secret: String::new() },
        found_at: vec![],
        sel: None,
        to: (0, 0),
        anchored: false,
        miss: None,
        won: None,
        press: None,
        naming: None,
        free: vec![],
        spare_at: vec![],
        listed: -9.0,
        tiles: vec![],
        drag: None,
        wrong: None,
        party: None,
        party_over: -9.0,
        sweep: None,
        record: false,
        confirm: -9.0,
        asking: false,
        pick: None,
        shown: -9.0,
        early: -9.0,
        slide: 0.0,
        active: 0.0,
        saved: 0.0,
        hover: None,
    };
    show_mouse(false);
    next_frame().await;
    let start = get_time();
    g.open(level, false, start);
    if let Some(n) = arg("--found").and_then(|n| n.parse::<usize>().ok()) {
        let n = n.min(g.puzzle.words.len());
        g.slot_mut().found = (0..n).collect();
        g.naming = None;
        g.slot_mut().spare.clear();
        g.spare_at.clear();
        if let Some(k) = arg("--gathered").and_then(|n| n.parse::<usize>().ok()) {
            g.slot_mut().spare = g.free.iter().copied().take(k).collect();
            g.spare_at = vec![-9.0; k.min(g.free.len())];
        }
        if g.stage() == Stage::Name && arg("--closed").is_none() {
            g.naming = Some(start + 0.6);
        }
        if g.solved() {
            g.won = Some(start + 0.2);
            g.record = true;
        }
    }
    if arg("--press").is_some() {
        g.press = Some(start);
        if arg("--press").as_deref() == Some("check") {
            update::check();
        }
    }
    if arg("--clue").is_some() {
        match arg("--clue").and_then(|n| n.parse::<usize>().ok()) {
            Some(n) => g.point_out(n, start),
            None => g.clue(start, &snd),
        }
    }

    let mut front: Option<Sheet> = None;
    let mut under: Option<Sheet> = None;
    let mut extra: Option<Sheet> = None;
    let mut landed = false;
    let mut lying: Option<Pop> = None;
    // how many of the party's notes and bangs have been heard
    let (mut rung, mut banged, mut blown) = (0usize, 0usize, false);
    let mut wood: Option<RenderTarget> = None;
    let mut finger = platform::HANDHELD;
    // where the pointer was, in the screen's own dots, and how often it has moved since a finger
    let (mut spot, mut nudges) = (mouse_position(), 0);

    loop {
        let now = get_time();
        let dt = get_frame_time().min(0.1);
        let dense = platform::density();
        let (sw, sh) = ((screen_width() / dense).max(200.0), (screen_height() / dense).max(200.0));
        let dpi = miniquad::window::dpi_scale();
        let screen = dense * dpi;
        // draw finer than the screen, as far as the screen and the graphics chip call for
        let finer = if platform::HANDHELD {
            (4000.0 / (sw.max(sh) * screen)).clamp(1.0, if screen > 1.4 { 1.35 } else { 2.0 })
        } else if sh.min(sw) * screen > 1700.0 {
            1.0
        } else {
            2.0
        };
        pen.ss = finer * dense;
        let px = finer * screen;

        // the sheet: nearly fills the window, but never wider than a newspaper opened flat
        let edge = (sw.min(sh) * 0.022).clamp(5.0, 26.0);
        let h = (sh - 2.0 * edge).round();
        let w = (sw - 2.0 * edge).min(h * if sh < 520.0 { 2.2 } else { 1.72 }).round();
        let o = vec2(((sw - w) / 2.0).round(), ((sh - h) / 2.0).round());
        let l = Lay::new(w, h, g.puzzle.words.len());

        if front.as_ref().map_or(true, |f| (f.w, f.h, f.px) != (w, h, px)) {
            front = Some(Sheet::new(w, h, px, screen));
            under = None;
        }

        // input
        let (mx, my) = mouse_position();
        let mut i = Input {
            pos: vec2(mx, my) / dense,
            pressed: is_mouse_button_pressed(MouseButton::Left),
            down: is_mouse_button_down(MouseButton::Left),
            released: is_mouse_button_released(MouseButton::Left),
            cancel: is_mouse_button_pressed(MouseButton::Right) || is_key_pressed(KeyCode::Escape),
        };
        if botting && now - start > 1.2 {
            i = bot(&g, &l, o, now, &mut step);
        }
        // test aid: a finger resting at the end of the longest word
        if arg("--hold").is_some() && now - start > 1.0 {
            let w = g.puzzle.words.iter().max_by_key(|w| w.text.len()).unwrap();
            let first = g.sel.is_none();
            i.pos = cell_mid(&l, g.puzzle.size, if first { w.a } else { w.b }) + o;
            (i.pressed, i.down) = (first, true);
        }
        // On a phone or tablet the pencil waits for a mouse that keeps moving. A browser can send
        // one stray mouse event, and mouse_delta_position() also changes when the page is resized.
        let moved = (mx, my) != spot;
        spot = (mx, my);
        if !touches().is_empty() {
            (finger, nudges) = (true, 0);
        } else {
            nudges += (moved && !i.released) as u32;
            if !platform::HANDHELD || nudges > 3 {
                finger = false;
            }
        }
        if arg("--finger").is_some() {
            finger = true;
        }
        if mouse_delta_position() != Vec2::ZERO || i.pressed || botting {
            g.active = now;
        }
        let on = !g.save.muted;
        let settled = now - g.slide > 0.55;
        let mut act: Option<Btn> = None;

        // a sheet on top of the page: only its own buttons work
        let typed: Vec<char> = std::iter::from_fn(get_char_pressed).collect();
        let pop = g.pop(now);
        let up = pop.is_some() || g.party.is_some();
        let (won, press, name) = (pop == Some(Pop::Extra), pop == Some(Pop::Press), pop == Some(Pop::Name));
        if pop != lying {
            lying = pop;
            extra = None;
            landed = false;
        }
        let narrow = sw < 560.0 && sw < sh;
        let (ew, eh, eu) = if name {
            name_size(sw, sh)
        } else {
            let (bw, bh) = match (press, narrow) {
                (true, true) => (390.0, 480.0),
                (true, false) => (540.0, 400.0),
                (false, true) => (400.0, 650.0),
                _ if sh < 520.0 => (800.0, 372.0),
                _ => (560.0, 690.0),
            };
            let eu = (sw / (bw + 24.0)).min(sh / (bh + if bh > 680.0 { 70.0 } else { 20.0 })).min(1.5);
            ((bw * eu).round(), (bh * eu).round(), eu)
        };
        let eo = vec2(((sw - ew) / 2.0).round(), ((sh - eh) / 2.0).round());
        let nl = name.then(|| name_lay(ew, eh, eu, g.free.len()));
        let over = |v: &[(Btn, Rect)]| v.iter().find(|b| b.1.contains(i.pos - eo)).map(|b| b.0);
        let hover = match pop {
            Some(Pop::Press) if g.press.is_some_and(|t| now > t + 0.25) => over(&press_buttons(ew, eh, eu)),
            Some(Pop::Extra) if g.won.is_some_and(|t| now > t + 1.0) => over(&extra_buttons(extra_split(ew, eh, eu), eh, eu, Btn::Next)),
            Some(Pop::Name) if g.party.is_none() && g.drag.is_none() && g.naming.is_some_and(|t| now > t + 0.25) => over(&nl.as_ref().unwrap().buttons),
            None if !up && g.sel.is_none() && settled => {
                let solve = (g.stage() == Stage::Name).then(|| (Btn::Solve, missing_places(&l, g.free.len(), false).1));
                l.buttons.iter().chain(&solve).find(|b| b.1.contains(i.pos - o)).map(|b| b.0)
            }
            _ => None,
        };
        g.hover = hover;
        if i.pressed && hover.is_some() {
            act = hover;
        } else if !up && settled && g.stage() == Stage::Gather {
            // tap the letters that are left, or sweep over several
            let n = g.puzzle.size;
            let q = (i.pos - o - vec2(l.grid.x, l.grid.y)) / (l.grid.w / n as f32);
            let c = (q.x.floor() as i32, q.y.floor() as i32);
            let inside = c.0 >= 0 && c.1 >= 0 && c.0 < n && c.1 < n;
            if i.pressed && inside {
                if !g.gather(c, now, &snd) {
                    g.miss = Some((c, c, now));
                    play(&snd.thud, on);
                }
                g.sweep = Some(c);
            } else if i.down && inside && g.sweep.is_some_and(|s| s != c) {
                g.gather(c, now, &snd);
                g.sweep = Some(c);
            } else if !i.down {
                g.sweep = None;
            }
        } else if !up && settled && g.asking && g.stage() == Stage::Find && !(i.pressed && l.grid.contains(i.pos - o)) {
            // slide along the list to the word, and let go
            let rows = word_rows(&pen, &l, &g.puzzle.words);
            let hit = rows.iter().position(|r| r.contains(i.pos - o)).filter(|k| !g.slot().found.contains(k));
            let was = g.pick;
            if i.released {
                if let Some(k) = hit.or(g.pick) {
                    g.point_out(k, now);
                    play(&snd.scratch, on);
                }
            } else {
                g.pick = if finger && !i.down { None } else { hit };
                if g.pick != was && g.pick.is_some() && i.down {
                    play(&snd.tick, on);
                }
            }
            if i.cancel {
                g.asking = false;
            }
        } else if !up && settled && g.won.is_none() && g.stage() == Stage::Find {
            g.asking &= !i.pressed;
            let n = g.puzzle.size;
            let s = l.grid.w / n as f32;
            let q = i.pos - o - vec2(l.grid.x, l.grid.y);
            let c = ((q.x / s).floor() as i32, (q.y / s).floor() as i32);
            let inside = c.0 >= 0 && c.1 >= 0 && c.0 < n && c.1 < n;
            if i.pressed && g.sel.is_none() && inside {
                g.sel = Some(c);
                g.to = c;
                g.anchored = false;
                play(&snd.tick, on);
            }
            if let Some(a) = g.sel {
                let d = (i.pos - o - cell_mid(&l, n, a)) / s;
                let to = if d.length() < 0.5 { a } else { g.puzzle.snap(a, d.x, d.y) };
                if to != g.to {
                    g.to = to;
                    play(&snd.tick, on);
                }
                if i.released {
                    if to != a {
                        g.sel = None;
                        g.mark(a, to, now, &snd);
                    } else if g.anchored {
                        g.sel = None;
                    } else {
                        g.anchored = true;
                    }
                }
                if i.cancel {
                    g.sel = None;
                }
            }
        }
        // the letters of the missing word
        if let Some(nl) = &nl {
            if g.tiles.is_empty() {
                g.deal(eo + vec2(ew, eh) / 2.0);
            }
            let mid = |r: Rect| eo + vec2(r.x + r.w / 2.0, r.y + r.h / 2.0);
            let free = g.party.is_none();
            if free && i.pressed && act.is_none() {
                let hit = g.tiles.iter().position(|t| !t.fixed && (i.pos - t.pos).abs().cmple(vec2(t.size * 0.56, t.size * 0.64)).all());
                g.drag = hit.map(|k| (k, g.tiles[k].pos - i.pos, i.pos, false));
            }
            if let (Some((k, hold, from, moved)), true) = (g.drag, free) {
                let moved = moved || i.pos.distance(from) > 9.0;
                g.drag = Some((k, hold, from, moved));
                if i.released || !i.down {
                    g.drag = None;
                    if moved {
                        // into the nearest box, or back among the loose ones
                        let at = i.pos + hold;
                        let near = (0..nl.slots.len()).min_by(|a, b| mid(nl.slots[*a]).distance(at).total_cmp(&mid(nl.slots[*b]).distance(at))).unwrap();
                        let d = (at - mid(nl.slots[near])).abs();
                        let r = nl.slots[near];
                        g.put(k, (d.x < r.w && d.y < r.h * 0.85).then_some(near), now, &snd);
                    } else if g.tiles[k].slot.is_some() {
                        g.put(k, None, now, &snd);
                    } else {
                        let gap = (0..nl.slots.len()).find(|s| !g.tiles.iter().any(|t| t.slot == Some(*s)));
                        g.put(k, gap, now, &snd);
                    }
                }
            }
            if free {
                for c in typed.iter().filter_map(|c| c.is_ascii_alphabetic().then(|| c.to_ascii_uppercase())) {
                    let gap = (0..nl.slots.len()).find(|s| !g.tiles.iter().any(|t| t.slot == Some(*s)));
                    let tile = g.tiles.iter().position(|t| t.slot.is_none() && t.ch == c);
                    if let (Some(gap), Some(k), true) = (gap, tile, g.party.is_none()) {
                        g.put(k, Some(gap), now, &snd);
                    }
                }
                if is_key_pressed(KeyCode::Backspace) {
                    let last = (0..g.tiles.len()).filter(|&k| !g.tiles[k].fixed && g.tiles[k].slot.is_some()).max_by_key(|&k| g.tiles[k].slot);
                    if let Some(k) = last {
                        g.put(k, None, now, &snd);
                    }
                }
                if is_key_pressed(KeyCode::Escape) {
                    act = Some(Btn::Back);
                }
            }
            let (held, ease) = (g.drag, 1.0 - (-dt * 15.0).exp());
            for (k, t) in g.tiles.iter_mut().enumerate() {
                let r = t.slot.map_or(nl.bank[t.home], |s| nl.slots[s]);
                match held {
                    Some((j, hold, _, true)) if j == k => t.pos = i.pos + hold,
                    _ => t.pos = t.pos.lerp(mid(r), ease),
                }
                let size = r.w * if t.slot.is_some() { 0.94 } else { 1.0 };
                t.size += (size - t.size) * ease;
            }
        }
        // the party can be cut short
        if let (Some(t), Some(w)) = (g.party, g.won) {
            if now > t + party::BURST + 1.2 && now < w && (i.pressed || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Space)) {
                g.won = Some(now);
            }
        }
        if press && now > g.press.unwrap() + 0.25 {
            if is_key_pressed(KeyCode::Enter) {
                act = Some(Btn::Check);
            }
            if is_key_pressed(KeyCode::Escape) {
                act = Some(Btn::Back);
            }
        }
        if !up {
            for (k, b) in [(KeyCode::Key1, Btn::Level(0)), (KeyCode::Key2, Btn::Level(1)), (KeyCode::Key3, Btn::Level(2)), (KeyCode::C, Btn::Clue), (KeyCode::M, Btn::Sound), (KeyCode::N, Btn::New), (KeyCode::U, Btn::Press)] {
                if settled && is_key_pressed(k) {
                    act = Some(b);
                }
            }
        }
        if is_key_pressed(KeyCode::F11) {
            fullscreen = !fullscreen;
            set_fullscreen(fullscreen);
        }

        // buttons
        if let Some(b) = act {
            play(&snd.tick, on);
            let mut turn = None;
            match b {
                Btn::Level(k) if g.shut(k) => g.early = now,
                Btn::Level(k) if k != g.save.level || g.solved() && !g.complete(k) => turn = Some((k, false)),
                Btn::Level(_) => {}
                Btn::Clue => {
                    if !g.solved() {
                        g.clue(now, &snd)
                    }
                }
                Btn::Solve => g.naming = Some(now),
                Btn::Hint => g.help(now, &snd),
                Btn::Mix => g.mix(),
                Btn::Sound => {
                    g.save.muted = !g.save.muted;
                    g.save.store();
                }
                // an extra puzzle: the one that was begun, or, from there, another
                Btn::New if g.save.level != EXTRA => turn = Some((EXTRA, false)),
                Btn::New if g.slot().found.is_empty() || g.solved() || now < g.confirm => turn = Some((EXTRA, true)),
                Btn::New => g.confirm = now + 3.0,
                Btn::Next => turn = Some((EXTRA, false)),
                Btn::Press => {
                    g.sel = None;
                    g.press = Some(now);
                }
                Btn::Check => match update::state() {
                    update::State::Newer(_) => update::go(),
                    update::State::Ready(_) => {
                        g.save.store();
                        update::go();
                    }
                    _ => update::check(),
                },
                Btn::Back if press => g.press = None,
                Btn::Back if name => {
                    g.naming = None;
                    g.tiles.clear();
                }
                Btn::Back => g.won = None,
            }
            if b == Btn::Next || b == Btn::Back {
                if g.party.take().is_some() {
                    g.party_over = now;
                }
                g.naming = None;
            }
            if let Some((k, fresh)) = turn {
                // the new sheet slides in over the old one
                under = front.take();
                front = Some(Sheet::new(w, h, px, screen));
                g.open(k, fresh, now);
                play(&snd.paper, on);
                next_frame().await;
                continue;
            }
        }

        // the clock stops when the game is won, or when nobody has moved for a minute
        if settled && !press && !g.solved() && now - g.active < 60.0 {
            g.slot_mut().secs += dt;
        }
        if now - g.saved > 5.0 {
            g.saved = now;
            g.save.store();
        }

        // print: only what has changed since the last frame
        let f = front.as_mut().unwrap();
        f.seed = (g.slot().issue % 17) as f32 + 1.0;
        let key = format!("{} {} {} {} {:?} {:?} {} {} {}", g.slot().seed, g.save.level, g.slot().found.len(), g.slot().spare.len(), g.stage(), g.hover, g.slot().secs as u32, now < g.confirm, g.save.muted) + if g.asking { "?" } else { "" } + &format!("{:?}", [0, 1, 2].map(|k| (g.complete(k), g.shut(k))));
        if f.ink_key != key || f.again {
            f.again = f.ink_key != key;
            let first = f.ink_key.is_empty();
            draw_ink(f, &pen, &g, &l, now);
            f.ink_key = key;
            f.stale = true;
            if first && now - g.slide < 0.1 {
                g.slide = get_time(); // cutting the engraving took a moment: slide from here
            }
        }
        let moving = g.found_at.iter().any(|t| now - t < LOOP_T + 0.1) || g.miss.is_some_and(|m| now - m.2 < 0.45) || now - g.listed < 1.2 || now - g.shown < 4.1 || g.spare_at.iter().any(|t| now - t < 0.4);
        let key = format!("{} {:?} {:?} {:?} {:?} {:?} {}", g.slot().seed, g.slot().spare, g.sel, g.to, g.slot().found, (&g.slot().clues, g.asking, g.pick), if moving { now } else { 0.0 });
        if f.marks_key != key {
            draw_marks(f, &pen, &g, &l, now);
            f.marks_key = key;
            f.stale = true;
        }
        print(f, &shaders);
        if pop.is_some() {
            if extra.as_ref().map_or(true, |x| (x.w, x.h, x.px) != (ew, eh, px)) {
                extra = Some(Sheet::new(ew, eh, px, screen));
            }
            let x = extra.as_mut().unwrap();
            let key = match pop {
                Some(Pop::Press) => format!("{:?} {:?} {}", g.hover, update::state(), update::saved()),
                Some(Pop::Name) => format!("{:?} {} {} {}", g.hover, g.slot().hinted, g.wrong.is_some(), g.solved()),
                _ => format!("{:?}", g.hover),
            };
            if x.ink_key != key || x.again {
                x.again = x.ink_key != key;
                let first = x.ink_key.is_empty();
                if press {
                    draw_press(x, &pen, &g, eu);
                } else if name {
                    draw_name(x, &pen, &g, eu);
                } else {
                    draw_extra(x, &pen, &g, eu);
                }
                x.ink_key = key;
                x.seed = 9.0;
                x.stale = true;
                if first && !landed && !(name && g.party.is_some()) {
                    *if press { &mut g.press } else if name { &mut g.naming } else { &mut g.won } = Some(get_time());
                }
            }
            print(x, &shaders);
        }

        // the desk
        let size = vec2((sw * screen).round(), (sh * screen).round());
        if wood.as_ref().map_or(true, |w| w.texture.size() != size) {
            let rt = render_target(size.x as u32, size.y as u32);
            rt.texture.set_filter(FilterMode::Linear);
            set_camera(&Camera2D { render_target: Some(rt.clone()), ..Camera2D::from_display_rect(Rect::new(0.0, 0.0, sw, sh)) });
            shaders.desk.set_uniform("Res", vec2(sw, sh));
            shaders.desk.set_uniform("Seed", 0.0f32);
            gl_use_material(&shaders.desk);
            draw_rectangle(0.0, 0.0, sw, sh, WHITE);
            gl_use_default_material();
            wood = Some(rt);
        }
        let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, sw, sh));
        cam.zoom.y = -cam.zoom.y; // (that is made for render targets: the screen is the other way up)
        set_camera(&cam);
        clear_background(BLACK);
        let whole = DrawTextureParams { dest_size: Some(vec2(sw, sh)), flip_y: true, ..Default::default() };
        draw_texture_ex(&wood.as_ref().unwrap().texture, 0.0, 0.0, WHITE, whole);
        let c = o + vec2(w, h) / 2.0;
        let k = ((now - g.slide) / 0.55).clamp(0.0, 1.0) as f32;
        let ease = 1.0 - (1.0 - k).powi(3);
        if k >= 1.0 {
            under = None;
        }
        if let Some(x) = &under {
            lay_down(x, &shaders, c, 1.0, 0.0, 0.0);
        }
        let f = front.as_ref().unwrap();
        lay_down(f, &shaders, c + vec2(sw * 1.05, -sh * 0.10) * (1.0 - ease), 1.0, 0.16 * (1.0 - ease), 1.0 - ease);
        if let (Some(x), true, Some(t)) = (&extra, press || name, if name { g.naming } else { g.press }) {
            // laid down flat: the spin is for winning
            let k = ((now - t) / 0.25).clamp(0.0, 1.0) as f32;
            let e = 1.0 - (1.0 - k).powi(3);
            draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.04, 0.02, 0.01, 0.50 * k));
            lay_down(x, &shaders, eo + vec2(ew, eh) / 2.0 - vec2(0.0, 26.0) * (1.0 - e), 1.0 + 0.10 * (1.0 - e), 0.0, 0.35 + 0.6 * (1.0 - e));
        }

        // the party: the letters turn to gold, a sunburst opens, and up they go
        let since = g.party.map_or(-1.0, |t| (now - t - party::BURST) as f32);
        let shut = ((now - g.party_over) / 0.45) as f32;
        let open = if since > 0.0 { 1.0 - (1.0 - (since / 0.7).min(1.0)).powi(3) } else { (1.0 - shut).clamp(0.0, 1.0) };
        if open > 0.0 {
            shaders.burst.set_uniform("Res", vec2(sw, sh));
            shaders.burst.set_uniform("Seed", (now % 3600.0) as f32);
            gl_use_material(&shaders.burst);
            draw_rectangle(0.0, 0.0, sw, sh, Color::new(1.0, 1.0, 1.0, open));
            gl_use_default_material();
        }
        if since > 0.0 {
            party::fireworks(since, sw, sh, g.slot().issue);
        }
        if name || g.party.is_some() {
            let n = g.tiles.len();
            let late = g.won.map_or(0.0, |t| (now - t).max(0.0)) as f32;
            let shake = g.wrong.map_or(0.0, |t| { let q = (now - t) as f32; (q * 46.0).sin() * 7.0 * (-q * 6.0).exp() });
            // the one being held goes on top
            let mut order: Vec<usize> = (0..n).collect();
            order.sort_by_key(|&k| g.drag.is_some_and(|d| d.0 == k));
            let shown = g.naming.map_or(1.0, |t| ((now - t) / 0.3).clamp(0.0, 1.0) as f32);
            for k in order {
                let t = &g.tiles[k];
                let held = g.drag.is_some_and(|d| d.0 == k && d.3);
                let Some(p0) = g.party else {
                    if shown > 0.05 {
                        let at = t.pos + vec2(if t.slot.is_some() { shake } else { 0.0 }, 0.0);
                        party::block(&pen, &blocks[t.fixed as usize], t.ch, at, t.size * shown * if held { 1.12 } else { 1.0 }, eu * 58.0, 0.0, 1.0, if held { 1.0 } else { 0.0 }, t.fixed);
                    }
                    continue;
                };
                let i = t.slot.unwrap_or(k);
                // one after another they hop and turn over
                let q = ((now - p0 - 0.15 - i as f64 * 0.085) / 0.34).clamp(0.0, 1.0) as f32;
                let gold = q >= 0.5 || t.fixed;
                let hop = (q * std::f32::consts::PI).sin();
                let (mut at, mut w, mut rot) = (t.pos - vec2(0.0, hop * t.size * 0.55), t.size, 0.0);
                // then they fly up to make the banner
                let f = ((since - 0.05 - i as f32 * 0.045) / 0.62).clamp(0.0, 1.0);
                if f > 0.0 {
                    let (to, bw, br) = party::banner(i, n, since, sw, sh);
                    let e = 1.0 + 2.3 * (f - 1.0).powi(3) + 1.3 * (f - 1.0).powi(2);
                    at = at.lerp(to, e);
                    w += (bw - w) * e;
                    rot = br * e + (1.0 - f) * f * 2.4 * if i % 2 == 0 { 1.0 } else { -1.0 };
                }
                // and out of the way of the special edition
                at.y -= late * late * sh * 3.0;
                if at.y > -w {
                    let big = party::banner(0, n, 0.0, sw, sh).1;
                    party::block(&pen, &blocks[gold as usize], t.ch, at, w, if since > 0.0 { big } else { eu * 58.0 }, rot, (q * std::f32::consts::PI).cos(), hop + f * 0.6, gold);
                }
            }
        }
        if since > 0.0 {
            let k = party::banner(0, g.tiles.len().max(1), 0.0, sw, sh).1;
            let late = g.won.map_or(0.0, |t| (now - t).max(0.0)) as f32;
            if late < 0.12 {
                party::words(&pen, since, sw, sh, party::PRAISE[g.slot().seed as usize / 11 % party::PRAISE.len()], k);
            }
        }
        if let (Some(x), true, Some(t)) = (&extra, won, g.won) {
            let k = ((now - t) / 1.0).clamp(0.0, 1.0) as f32;
            let e = 1.0 - (1.0 - k).powi(3);
            draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.04, 0.02, 0.01, if g.party.is_some() { 0.22 } else { 0.50 } * k));
            lay_down(x, &shaders, eo + vec2(ew, eh) / 2.0, 0.04 + 0.96 * e, -(1.0 - e) * 4.0 * std::f32::consts::PI, 0.35 + (1.0 - e));
            if k >= 1.0 && !landed {
                landed = true;
                play(&snd.bell, on);
            }
        }
        if let (Some(p0), Some(w)) = (g.party, g.won) {
            party::confetti(since - 0.1, sw, sh, 21);
            party::confetti((now - w - 0.8) as f32, sw, sh, 77);
            let notes = g.tiles.len().min(((now - p0 - 0.15) / 0.085).max(0.0) as usize + 1);
            while rung < notes && now > p0 + 0.15 {
                play(&snd.notes[rung % snd.notes.len()], on);
                rung += 1;
            }
            if since > 0.0 && !blown {
                blown = true;
                play(&snd.fanfare, on);
            }
            while banged < party::ROCKETS && since > party::bang(banged) {
                play(&snd.pop, on);
                banged += 1;
            }
        } else {
            (rung, banged, blown) = (0, 0, false);
        }

        // the pencil
        let len = (sh * 0.24).clamp(110.0, 230.0);
        let wide = len * 80.0 / 860.0;
        let press = i.down as i32 as f32;
        let tip = |d: Vec2, col: Color, rot: f32| {
            let q = i.pos + d;
            draw_texture_ex(&pencil, q.x - wide / 2.0, q.y, col, DrawTextureParams { dest_size: Some(vec2(wide, len)), rotation: rot, pivot: Some(q), ..Default::default() });
        };
        let held = i.down && g.sel.is_some();
        if let Some(line) = g.slip_line(now).filter(|_| !up && !held) {
            slip(&pen, &line, &l, o);
        }
        if !finger {
            let away = 1.0 - 0.7 * press;
            tip(vec2(5.0, 7.0) * away, Color::new(0.0, 0.0, 0.0, 0.22), -0.66 - 0.05);
            tip(vec2(3.0, 4.0) * away, Color::new(0.0, 0.0, 0.0, 0.22), -0.66 - 0.03);
            tip(Vec2::ZERO, WHITE, -0.66 - 0.06 * press);
        } else if let (Some(a), true, false) = (g.sel, i.down, up) {
            let d = ((g.to.0 - a.0).signum(), (g.to.1 - a.1).signum());
            let n = (g.to.0 - a.0).abs().max((g.to.1 - a.1).abs());
            let word: String = (0..=n).map(|k| g.puzzle.at((a.0 + d.0 * k, a.1 + d.1 * k)) as char).collect();
            slip(&pen, &word, &l, o);
        }

        if let Some((file, at)) = &shot {
            if now - start > *at {
                get_screen_data().export_png(file);
                println!("grid {:?}", Rect::new(l.grid.x + o.x, l.grid.y + o.y, l.grid.w, l.grid.h));
                println!("found {}/{} spare {}/{} {:?} fps {}", g.slot().found.len(), g.puzzle.words.len(), g.slot().spare.len(), g.free.len(), g.stage(), get_fps());
                return;
            }
        }
        next_frame().await
    }
}
