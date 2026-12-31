//! The Newshound: a word search printed like an old newspaper.
//!
//! The sheet is drawn in two layers, ink and red pencil, finer than the screen; the
//! paper shader then multiplies both onto aged newsprint. That is only done when
//! something on the sheet has changed, so an idle page costs next to nothing.
#![cfg_attr(windows, windows_subsystem = "windows")]
mod audio;
mod editions;
mod engrave;
mod layout;
mod pen;
mod platform;
mod puzzle;
mod save;
mod shaders;
mod update;

use audio::{play, Sounds};
use editions::{Edition, DESKS};
use layout::{Btn, Lay};
use macroquad::prelude::*;
use pen::*;
use puzzle::{Cell, Puzzle, LEVELS};
use save::{Save, Slot};
use shaders::Shaders;

const NAME: &str = "The Newshound";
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

struct Game {
    story: Edition,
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
    record: bool,
    confirm: f64,
    slide: f64,
    active: f64,
    saved: f64,
    hover: Option<Btn>,
}

fn clock(s: f32) -> String {
    format!("{}:{:02}", s as u32 / 60, s as u32 % 60)
}
fn number(n: usize) -> &'static str {
    ["No", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten", "Eleven", "Twelve", "Thirteen", "Fourteen", "Fifteen", "Sixteen"][n]
}

impl Game {
    fn slot(&self) -> &Slot {
        self.save.slots[self.save.level].as_ref().unwrap()
    }
    fn slot_mut(&mut self) -> &mut Slot {
        self.save.slots[self.save.level].as_mut().unwrap()
    }
    /// Which engraving, and which way round.
    fn plate(&self) -> (usize, bool) {
        (self.slot().theme, self.slot().seed / 7 % 2 == 1)
    }
    fn solved(&self) -> bool {
        self.slot().found.len() == self.puzzle.words.len()
    }
    /// Pick up this edition's game where it was left, or print a new one.
    fn open(&mut self, level: usize, fresh: bool, now: f64) {
        self.save.level = level;
        let done = self.save.slots[level].as_ref().map_or(true, |s| s.found.len() >= LEVELS[level].words || s.theme >= DESKS.len());
        if fresh || done {
            self.save.issue += 1;
            let theme = arg("--theme").and_then(|t| t.parse().ok()).unwrap_or((self.save.issue as usize - 1) % DESKS.len());
            let seed = arg("--seed").and_then(|t| t.parse().ok()).unwrap_or((platform::unix_secs() * 1e6) as u64 ^ self.save.issue as u64);
            let pool = editions::word_pool(theme, &self.save.recent, seed);
            self.save.slots[level] = Some(Slot { seed, theme, issue: self.save.issue, pool, ..Default::default() });
        }
        let s = self.slot().clone();
        self.story = editions::write(s.theme, s.seed);
        let pool: Vec<&str> = if s.pool.is_empty() { DESKS[s.theme].words[..26].to_vec() } else { s.pool.iter().map(|w| w.as_str()).collect() };
        self.puzzle = Puzzle::new(&pool, level, s.seed);
        if fresh || done {
            let used: Vec<String> = self.puzzle.words.iter().map(|w| w.text.clone()).collect();
            self.save.recent.retain(|w| !used.contains(w));
            self.save.recent.extend(used);
            let extra = self.save.recent.len().saturating_sub(600);
            self.save.recent.drain(..extra);
        }
        let n = self.puzzle.words.len();
        self.slot_mut().found.retain(|&i| i < n);
        self.slot_mut().clues.retain(|&i| i < n);
        self.found_at = vec![-9.0; n];
        self.sel = None;
        self.anchored = false;
        self.miss = None;
        self.won = None;
        self.confirm = -9.0;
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
                    let (lv, secs) = (self.save.level, self.slot().secs);
                    self.save.solved[lv] += 1;
                    self.record = self.save.best[lv].map_or(true, |b| secs < b);
                    if self.record {
                        self.save.best[lv] = Some(secs);
                    }
                    self.won = Some(now + 1.1);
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
    fn clue(&mut self) {
        let next = (0..self.puzzle.words.len()).find(|i| !self.slot().found.contains(i) && !self.slot().clues.contains(i));
        if let Some(i) = next {
            self.slot_mut().clues.push(i);
            self.save.store();
        }
    }
}

fn label(g: &Game, b: Btn, now: f64, broad: bool) -> String {
    match b {
        Btn::Level(i) => LEVELS[i].name.into(),
        Btn::Clue => "Clue".into(),
        Btn::Sound => if g.save.muted { "Sound off" } else { "Sound on" }.into(),
        Btn::New if now < g.confirm => if broad { "Leave this one? Click again" } else { "Sure?" }.into(),
        Btn::New => if broad { "Print a new edition" } else { "New" }.into(),
        Btn::Press => "Updates".into(),
        Btn::Check => match update::state() {
            update::State::Newer(_) => "Go to the download",
            update::State::Ready(_) => "Open the new version",
            s if s.busy() => "One moment",
            update::State::Idle => "Check for updates",
            _ => "Check again",
        }
        .into(),
        Btn::Next => "Next edition".into(),
        Btn::Back => "Back to the page".into(),
    }
}

fn button(p: &Pen, r: Rect, s: &str, u: f32, lit: bool, hover: bool) {
    let (bg, fg) = if lit { (INK, WHITE) } else if hover { (Color::new(0.80, 0.78, 0.74, 1.0), INK) } else { (WHITE, INK) };
    draw_rectangle(r.x, r.y, r.w, r.h, bg);
    frame(r, 1.4 * u);
    let i = 3.4 * u;
    let inner = Rect::new(r.x + i, r.y + i, r.w - 2.0 * i, r.h - 2.0 * i);
    draw_rectangle_lines(inner.x, inner.y, inner.w, inner.h, 1.2 * u, fg);
    let size = p.fit(s, r.w - 16.0 * u, 17.0 * u, F::Bold);
    p.tc(s, r.x + r.w / 2.0, r.y + r.h / 2.0 + size * 0.31, size, F::Bold, fg);
}

/// Where each word of the list sits: x, baseline, size, width.
fn word_places(p: &Pen, l: &Lay, words: &[puzzle::Word]) -> Vec<(f32, f32, f32, f32)> {
    let head = if l.broad { 74.0 * l.u } else { 0.0 };
    let rows = words.len().div_ceil(l.cols);
    let cw = l.words.w / l.cols as f32;
    let rh = ((l.words.h - head) / rows as f32).min(33.0 * l.u);
    let mut size = (rh * 0.74).min(if l.broad { 21.0 } else { 16.0 } * l.u);
    for w in words {
        size = size.min(p.fit(&w.text, cw - 10.0 * l.u, size, F::Reg));
    }
    let place = |(i, w): (usize, &puzzle::Word)| {
        let (c, r) = (i / rows, i % rows);
        (l.words.x + c as f32 * cw, l.words.y + head + rh * (r as f32 + 0.72), size, p.w(&w.text, size, F::Reg))
    };
    words.iter().enumerate().map(place).collect()
}

fn cell_mid(l: &Lay, n: i32, c: Cell) -> Vec2 {
    let s = l.grid.w / n as f32;
    vec2(l.grid.x + (c.0 as f32 + 0.5) * s, l.grid.y + (c.1 as f32 + 0.5) * s)
}

fn draw_ink(sh: &mut Sheet, p: &Pen, g: &Game, l: &Lay, now: f64) {
    sh.on(&sh.ink);
    let u = l.u;
    let e = &g.story;
    let lv = &LEVELS[g.save.level];
    let mid = l.w / 2.0;

    // masthead
    let ms = p.fit(NAME, l.mast.w * if l.broad { 0.56 } else { 0.96 }, l.mast.h * 0.92, F::Black);
    p.tc(NAME, mid, l.mast.y + l.mast.h * 0.52 + ms * 0.27, ms, F::Black, INK);
    if l.broad {
        let ew = l.mast.w * 0.145;
        let eh = l.mast.h * 0.68;
        for (x, a, b) in [(l.mast.x, "All the words", "fit to be found"), (l.mast.right() - ew, "Weather: fair, with", "scattered letters")] {
            let r = Rect::new(x, l.mast.y + (l.mast.h - eh) * 0.42, ew, eh);
            frame(r, 1.0 * u);
            let i = 3.0 * u;
            frame(Rect::new(r.x + i, r.y + i, r.w - 2.0 * i, r.h - 2.0 * i), 0.5 * u);
            let s = p.fit("Weather: fair, with", ew - 18.0 * u, 18.0 * u, F::Ital);
            p.tc(a, r.x + ew / 2.0, r.y + eh * 0.46, s, F::Ital, INK);
            p.tc(b, r.x + ew / 2.0, r.y + eh * 0.46 + s * 1.2, s, F::Ital, INK);
        }
    }
    // dateline between a thick and a thin rule
    let st = l.strip;
    rule(st.x, st.y, st.right(), st.y, 2.4 * u);
    rule(st.x, st.y + 3.4 * u, st.right(), st.y + 3.4 * u, 0.8 * u);
    rule(st.x, st.bottom(), st.right(), st.bottom(), 0.9 * u);
    let ss = if l.broad { 15.0 } else { 12.5 } * u;
    let sy = st.y + 3.4 * u + (st.h - 3.4 * u) / 2.0 + ss * 0.31;
    p.t(&format!("No. {}", g.slot().issue), st.x + 2.0 * u, sy, ss, F::Reg, INK);
    p.tc(&platform::date(if l.broad { "%A, %B %-d, %Y" } else { "%a, %b %-d, %Y" }), mid, sy, ss, F::Bold, INK);
    p.tr("Price: one pencil", st.right() - 2.0 * u, sy, ss, F::Reg, INK);

    // the story
    if let Some(r) = l.story {
        let mut y = r.y;
        p.t(&e.kicker, r.x, y + 14.0 * u, 17.0 * u, F::Ital, INK);
        y += 24.0 * u;
        let (hs, lines) = p.headline(&e.headline, r.w, 118.0 * u, 40.0 * u);
        for s in &lines {
            p.t(s, r.x, y + hs * 0.80, hs, F::Head, INK);
            y += hs * 1.06;
        }
        y += 7.0 * u;
        rule(r.x, y, r.x + 56.0 * u, y, 1.6 * u);
        p.t(&e.byline, r.x, y + 20.0 * u, 15.5 * u, F::Ital, INK);
        y += 32.0 * u;
        let pic = Rect::new(r.x, y, r.w, r.w * 0.66);
        sh.picture(g.plate(), pic, 3.5 * u.max(0.8));
        frame(pic, 1.1 * u);
        y += pic.h;
        let cs = p.fit(&e.caption, r.w, 14.0 * u, F::Ital);
        p.tc(&e.caption, r.x + r.w / 2.0, y + 17.0 * u, cs, F::Ital, INK);
        y += 29.0 * u;
        p.column(&e.story, Rect::new(r.x, y, r.w, r.bottom() - y), 12.5f32.min(14.0 * u), 19.0 * u);
        for x in [(r.right() + l.grid.x) / 2.0, (l.grid.right() + l.words.x) / 2.0] {
            rule(x, r.y, x, r.bottom(), 0.8 * u);
        }
    }
    if let Some(r) = l.banner {
        let pw = (r.h * 1.5).min(r.w * 0.5);
        let pic = Rect::new(r.right() - pw, r.y, pw, r.h);
        let tw = r.w - pw - 12.0 * u;
        p.t(&e.kicker, r.x, r.y + 11.0 * u, 13.0 * u, F::Ital, INK);
        let (hs, lines) = p.headline(&e.headline, tw, r.h - 20.0 * u, 34.0 * u);
        for (i, s) in lines.iter().enumerate() {
            p.t(s, r.x, r.y + 18.0 * u + hs * (0.84 + 1.06 * i as f32), hs, F::Head, INK);
        }
        let fine = if sh.px > 2.5 { 2.3 } else { 3.2 };
        sh.picture(g.plate(), pic, fine * u.max(0.8));
        frame(pic, 1.0 * u);
    }

    // the puzzle
    let t = l.title;
    let base = t.y + t.h * 0.60;
    let title = format!("The {} Puzzle", lv.name);
    let hs = if l.broad { 30.0 } else { 21.0 } * u;
    p.t(&title, t.x, base, hs, F::Head, INK);
    p.tr(&clock(g.slot().secs), t.right(), base, hs, F::Head, INK);
    let tx = t.x + p.w(&title, hs, F::Head) + 14.0 * u;
    let room = t.right() - p.w("00:00", hs, F::Head) - 14.0 * u - tx;
    let bs = p.fit(lv.blurb, room, 15.5 * u, F::Ital);
    if bs > 10.0 {
        p.t(lv.blurb, tx, base, bs, F::Ital, INK);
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
            p.tc(&ch, c.x, c.y + s * 0.235, s * 0.70, F::Bold, INK);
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

    // the list
    let left = g.puzzle.words.len() - g.slot().found.len();
    if l.broad {
        let w = l.words;
        p.t("Wanted", w.x, w.y + 25.0 * u, 32.0 * u, F::Head, INK);
        let s = match left {
            0 => "All words accounted for".to_string(),
            1 => "One word still at large".to_string(),
            n => format!("{} words still at large", number(n)),
        };
        p.t(&s, w.x, w.y + 48.0 * u, p.fit(&s, w.w, 16.0 * u, F::Ital), F::Ital, INK);
        rule(w.x, w.y + 58.0 * u, w.right(), w.y + 58.0 * u, 1.8 * u);
        rule(w.x, w.y + 61.5 * u, w.right(), w.y + 61.5 * u, 0.7 * u);
    }
    let places = word_places(p, l, &g.puzzle.words);
    for (w, &(x, y, size, _)) in g.puzzle.words.iter().zip(&places) {
        p.t(&w.text, x, y, size, F::Reg, INK);
    }
    if l.broad {
        // records, if the list leaves room for them
        let end = places.iter().map(|w| w.1).fold(0.0, f32::max);
        if l.words.bottom() - end > 54.0 * u {
            let y = l.words.bottom() - 8.0 * u;
            rule(l.words.x, y - 24.0 * u, l.words.right(), y - 24.0 * u, 0.8 * u);
            let k = g.save.level;
            p.t(&format!("Best time {}", g.save.best[k].map_or("not yet set".into(), clock)), l.words.x, y - 3.0 * u, 15.5 * u, F::Ital, INK);
            p.tr(&format!("Solved {}", g.save.solved[k]), l.words.right(), y - 3.0 * u, 15.5 * u, F::Ital, INK);
        }
    }
    for &(b, r) in &l.buttons {
        button(p, r, &label(g, b, now, l.broad), u, b == Btn::Level(g.save.level), g.hover == Some(b));
    }
}

fn draw_marks(sh: &Sheet, p: &Pen, g: &Game, l: &Lay, now: f64) {
    sh.on(&sh.marks);
    let n = g.puzzle.size;
    let s = l.grid.w / n as f32;
    let at = |c| cell_mid(l, n, c);
    if let Some((a, b, t)) = g.miss {
        let k = 1.0 - ((now - t) / 0.35).clamp(0.0, 1.0) as f32;
        capsule(at(a), at(b), s * 0.40, Color::new(1.0, 1.0 - 0.2 * k, 1.0 - 0.26 * k, 1.0));
    }
    if let Some(a) = g.sel {
        capsule(at(a), at(g.to), s * 0.42, BLUSH);
    }
    for &i in &g.slot().clues {
        if !g.slot().found.contains(&i) {
            let c = at(g.puzzle.words[i].a);
            for ring in 0..2 {
                let r = s * (0.40 + 0.05 * ring as f32);
                draw_poly_lines(c.x + ring as f32, c.y, 36, r, 0.0, s * 0.055, WAX_BLUE);
            }
        }
    }
    let places = word_places(p, l, &g.puzzle.words);
    let w = (s * 0.075).clamp(1.8, 4.2);
    for &i in &g.slot().found {
        let k = ((now - g.found_at[i]) / LOOP_T).clamp(0.0, 1.0) as f32;
        let k = k * k * (3.0 - 2.0 * k);
        let q = &g.puzzle.words[i];
        circle_word(at(q.a), at(q.b), s * 0.415, w, i as f32 * 3.7 + 1.0, k);
        let (x, y, size, ww) = places[i];
        cross_out(x, x + ww, y - size * 0.30, 2.3 * l.u, i as f32 * 1.9, k);
    }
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
    let (w, h) = (sh.w, sh.h);
    let (m, mid, cw) = (24.0 * u, w / 2.0, w - 48.0 * u);
    p.tc(NAME, mid, 44.0 * u, 30.0 * u, F::Black, INK);
    rule(m, 56.0 * u, w - m, 56.0 * u, 2.4 * u);
    rule(m, 60.0 * u, w - m, 60.0 * u, 0.8 * u);
    let s = p.fit("Extra! Extra!", cw, 90.0 * u, F::Head);
    p.tc("Extra! Extra!", mid, 66.0 * u + s * 0.86, s, F::Head, INK);
    let mut y = 66.0 * u + s * 1.12;
    rule(m, y, w - m, y, 0.8 * u);
    let n = g.puzzle.words.len();
    let head = format!("Reader Finds All {} Words", number(n));
    let hs = p.fit(&head, cw, 34.0 * u, F::Head);
    p.tc(&head, mid, y + 34.0 * u, hs, F::Head, INK);
    let clues = match g.slot().clues.len() {
        0 => "without a single clue".to_string(),
        1 => "with one clue".to_string(),
        n => format!("with {} clues", number(n).to_lowercase()),
    };
    let line = format!("{} edition solved in {}, {clues}", LEVELS[g.save.level].name, clock(g.slot().secs));
    p.tc(&line, mid, y + 60.0 * u, p.fit(&line, cw, 18.0 * u, F::Ital), F::Ital, INK);
    let rec = if g.record { "A new record for these pages".to_string() } else { format!("Best time remains {}", clock(g.save.best[g.save.level].unwrap_or(0.0))) };
    p.tc(&rec, mid, y + 83.0 * u, 17.0 * u, F::Bold, INK);
    y += 98.0 * u;
    let bs = extra_buttons(w, h, u, Btn::Next);
    let pic = Rect::new(m, y, cw, bs[0].1.y - 16.0 * u - y);
    if pic.h > 40.0 {
        sh.picture(g.plate(), pic, 3.6 * u.max(0.8));
        frame(pic, 1.1 * u);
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

/// Under a finger the letters are hidden: a slip of paper above it spells them out.
fn slip(p: &Pen, word: &str, at: Vec2, sw: f32) {
    let size = 26.0;
    let w = p.w(word, size, F::Bold) + 30.0;
    let x = (at.x - w / 2.0).clamp(6.0, (sw - w - 6.0).max(6.0));
    let y = if at.y > 110.0 { at.y - 98.0 } else { at.y + 54.0 };
    for i in 0..5 {
        let g = 5.0 - i as f32;
        draw_rectangle(x - g + 2.0, y - g + 5.0, w + 2.0 * g, 42.0 + 2.0 * g, Color::new(0.05, 0.02, 0.0, 0.07));
    }
    draw_rectangle(x, y, w, 42.0, Color::new(0.95, 0.92, 0.85, 1.0));
    draw_rectangle_lines(x + 3.0, y + 3.0, w - 6.0, 36.0, 1.6, INK);
    p.tc(word, x + w / 2.0, y + 30.0, size, F::Bold, INK);
}

/// Test aid (`--bot`): plays through the real mouse code, by drag and by click in turn.
fn bot(g: &Game, l: &Lay, o: Vec2, t: f64, step: &mut (u32, f64)) -> Input {
    let mut i = Input::default();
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
            circle_word(vec2(511.0, 512.0), vec2(513.0, 512.0), 350.0, 44.0, 3.0, 1.0);
            sh.stale = true;
            print(&mut sh, &shaders);
            next_frame().await;
        }
        sh.out.texture.get_texture_data().export_png(&file);
        return;
    }

    let save = Save::load();
    let level = arg("--level").and_then(|l| l.parse().ok()).unwrap_or(if save.slots.iter().all(|s| s.is_none()) { 0 } else { save.level }).min(2);
    let mut g = Game {
        story: editions::write(0, 0),
        save,
        puzzle: Puzzle { size: 1, grid: vec![65], words: vec![] },
        found_at: vec![],
        sel: None,
        to: (0, 0),
        anchored: false,
        miss: None,
        won: None,
        press: None,
        record: false,
        confirm: -9.0,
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
        g.clue();
    }

    let mut front: Option<Sheet> = None;
    let mut under: Option<Sheet> = None;
    let mut extra: Option<Sheet> = None;
    let mut landed = false;
    let mut wood: Option<RenderTarget> = None;
    let mut finger = platform::HANDHELD;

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
        if !touches().is_empty() {
            finger = true;
        } else if !platform::HANDHELD || mouse_delta_position().length() > 0.0 && !i.released {
            finger = false;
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

        // "Extra!" is up: only its own two buttons work
        // (so does Stop Press)
        let won = g.won.is_some_and(|t| now >= t);
        let press = g.press.is_some() && !won;
        let up = won || press;
        let narrow = sw < 560.0 && sw < sh;
        let (bw, bh) = if press && narrow { (390.0, 480.0) } else if press { (540.0, 400.0) } else { (560.0, 690.0) };
        let eu = (sw / if press { bw + 24.0 } else { 620.0 }).min(sh / if press { bh + 24.0 } else { 760.0 }).min(1.5);
        let (ew, eh) = ((bw * eu).round(), (bh * eu).round());
        let eo = vec2(((sw - ew) / 2.0).round(), ((sh - eh) / 2.0).round());
        let hover = if up {
            let ready = if press { g.press.is_some_and(|t| now > t + 0.25) } else { g.won.is_some_and(|t| now > t + 1.0) };
            if press { press_buttons(ew, eh, eu) } else { extra_buttons(ew, eh, eu, Btn::Next) }.into_iter().find(|b| ready && b.1.contains(i.pos - eo)).map(|b| b.0)
        } else if g.sel.is_none() && settled {
            l.buttons.iter().find(|b| b.1.contains(i.pos - o)).map(|b| b.0)
        } else {
            None
        };
        g.hover = hover;
        if i.pressed && hover.is_some() {
            act = hover;
        } else if !up && settled && g.won.is_none() && !g.solved() {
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
                Btn::Level(k) if k != g.save.level => turn = Some((k, false)),
                Btn::Level(_) => {}
                Btn::Clue => {
                    if !g.solved() {
                        g.clue()
                    }
                }
                Btn::Sound => {
                    g.save.muted = !g.save.muted;
                    g.save.store();
                }
                Btn::New if g.slot().found.is_empty() || g.solved() || now < g.confirm => turn = Some((g.save.level, true)),
                Btn::New => g.confirm = now + 3.0,
                Btn::Next => turn = Some((g.save.level, true)),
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
                Btn::Back => g.won = None,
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
        let key = format!("{} {} {} {:?} {} {} {}", g.slot().seed, g.save.level, g.slot().found.len(), g.hover, g.slot().secs as u32, now < g.confirm, g.save.muted);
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
        let moving = g.found_at.iter().any(|t| now - t < LOOP_T + 0.1) || g.miss.is_some_and(|m| now - m.2 < 0.45);
        let key = format!("{} {:?} {:?} {:?} {:?} {}", g.slot().seed, g.sel, g.to, g.slot().found, g.slot().clues, if moving { now } else { 0.0 });
        if f.marks_key != key {
            draw_marks(f, &pen, &g, &l, now);
            f.marks_key = key;
            f.stale = true;
        }
        print(f, &shaders);
        if up {
            if extra.as_ref().map_or(true, |x| (x.w, x.h, x.px) != (ew, eh, px)) {
                extra = Some(Sheet::new(ew, eh, px, screen));
            }
            let x = extra.as_mut().unwrap();
            let key = if press { format!("{:?} {:?} {}", g.hover, update::state(), update::saved()) } else { format!("{:?}", g.hover) };
            if x.ink_key != key || x.again {
                x.again = x.ink_key != key;
                let first = x.ink_key.is_empty();
                if press {
                    draw_press(x, &pen, &g, eu);
                } else {
                    draw_extra(x, &pen, &g, eu);
                }
                x.ink_key = key;
                x.seed = 9.0;
                x.stale = true;
                if first && !landed {
                    *if press { &mut g.press } else { &mut g.won } = Some(get_time());
                }
            }
            print(x, &shaders);
        } else {
            extra = None;
            landed = false;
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
        if let (Some(x), true, Some(t)) = (&extra, press, g.press) {
            // laid down flat: the spin is for winning
            let k = ((now - t) / 0.25).clamp(0.0, 1.0) as f32;
            let e = 1.0 - (1.0 - k).powi(3);
            draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.04, 0.02, 0.01, 0.50 * k));
            lay_down(x, &shaders, eo + vec2(ew, eh) / 2.0 - vec2(0.0, 26.0) * (1.0 - e), 1.0 + 0.10 * (1.0 - e), 0.0, 0.35 + 0.6 * (1.0 - e));
        } else if let (Some(x), true, Some(t)) = (&extra, won, g.won) {
            let k = ((now - t) / 1.0).clamp(0.0, 1.0) as f32;
            let e = 1.0 - (1.0 - k).powi(3);
            draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.04, 0.02, 0.01, 0.50 * k));
            lay_down(x, &shaders, eo + vec2(ew, eh) / 2.0, 0.04 + 0.96 * e, -(1.0 - e) * 4.0 * std::f32::consts::PI, 0.35 + (1.0 - e));
            if k >= 1.0 && !landed {
                landed = true;
                play(&snd.bell, on);
            }
        }

        // the pencil
        let len = (sh * 0.24).clamp(110.0, 230.0);
        let wide = len * 80.0 / 860.0;
        let press = i.down as i32 as f32;
        let tip = |d: Vec2, col: Color, rot: f32| {
            let q = i.pos + d;
            draw_texture_ex(&pencil, q.x - wide / 2.0, q.y, col, DrawTextureParams { dest_size: Some(vec2(wide, len)), rotation: rot, pivot: Some(q), ..Default::default() });
        };
        if !finger {
            let away = 1.0 - 0.7 * press;
            tip(vec2(5.0, 7.0) * away, Color::new(0.0, 0.0, 0.0, 0.22), -0.66 - 0.05);
            tip(vec2(3.0, 4.0) * away, Color::new(0.0, 0.0, 0.0, 0.22), -0.66 - 0.03);
            tip(Vec2::ZERO, WHITE, -0.66 - 0.06 * press);
        } else if let (Some(a), true) = (g.sel, i.down) {
            let d = ((g.to.0 - a.0).signum(), (g.to.1 - a.1).signum());
            let n = (g.to.0 - a.0).abs().max((g.to.1 - a.1).abs());
            let word: String = (0..=n).map(|k| g.puzzle.at((a.0 + d.0 * k, a.1 + d.1 * k)) as char).collect();
            slip(&pen, &word, i.pos, sw);
        }

        if let Some((file, at)) = &shot {
            if now - start > *at {
                get_screen_data().export_png(file);
                println!("found {}/{} fps {}", g.slot().found.len(), g.puzzle.words.len(), get_fps());
                return;
            }
        }
        next_frame().await
    }
}
