//! Where everything goes on the sheet. Three deliberate arrangements:
//! a wide sheet (desktop), a tall single column (phone) and a small sideways one.
use macroquad::prelude::Rect;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Btn {
    Level(usize),
    Clue,
    Sound,
    New,
    /// Stop Press: the sheet about updates, and its one action
    Press,
    Check,
    /// The missing word: open its sheet, take a hint, mix the letters
    Solve,
    Hint,
    Mix,
    /// On the "Extra!" sheet
    Next,
    Back,
}

pub struct Lay {
    pub w: f32,
    /// one unit of type: everything scales with it
    pub u: f32,
    pub mast: Rect,
    pub strip: Rect,
    pub title: Rect,
    pub grid: Rect,
    pub notice: Option<Rect>,
    pub words: Rect,
    pub buttons: Vec<(Btn, Rect)>,
    pub broad: bool,
}

const LEVELS: [Btn; 3] = [Btn::Level(0), Btn::Level(1), Btn::Level(2)];
const FOUR: [Btn; 4] = [Btn::Clue, Btn::Sound, Btn::Press, Btn::New];

/// The second row where space is short: each as wide as its words need.
fn four(r: Rect, gap: f32) -> [(Btn, Rect); 4] {
    let mut x = r.x;
    [0, 1, 2, 3].map(|i| {
        let w = (r.w - 3.0 * gap) * [0.19, 0.25, 0.25, 0.31][i];
        x += w + gap;
        (FOUR[i], Rect::new(x - w - gap, r.y, w, r.h))
    })
}

impl Lay {
    pub fn new(w: f32, h: f32, n: usize) -> Lay {
        if w < h * 1.05 {
            Self::tall(w, h, n)
        } else {
            Self::wide(w, h)
        }
    }

    fn wide(w: f32, h: f32) -> Lay {
        let full = h >= 520.0 && w >= 860.0;
        let u = if full { (w / 1360.0).min(h / 860.0).clamp(0.62, 4.0) } else { (h / 400.0).clamp(0.72, 1.3) };
        let m = if full { 28.0 } else { 13.0 } * u;
        let (mast_h, strip_h, title_h) = if full { (62.0 * u, 28.0 * u, 46.0 * u) } else { (32.0 * u, 18.0 * u, 28.0 * u) };
        let mast = Rect::new(m, m * 0.7, w - 2.0 * m, mast_h);
        let strip = Rect::new(m, mast.y + mast_h, w - 2.0 * m, strip_h);
        let top = strip.y + strip_h + if full { 10.0 } else { 5.0 } * u;
        let bh = h - m - top;
        let side = (bh - title_h).min((w - 2.0 * m) * if full { 0.60 } else { 0.5 });
        let gap = if full { 34.0 } else { 16.0 } * u;
        let gx = m;
        let rx = gx + side + gap;
        let rw = w - m - rx;
        // (never too small for a finger: this is also a tablet on its side)
        let bh1 = if full { 44.0f32.max(50.0 * u) } else { 34.0f32.max(30.0 * u) };
        let bg = 7.0 * u;
        let rows: &[&[Btn]] = if full { &[&LEVELS, &[Btn::Clue, Btn::Sound, Btn::Press], &[Btn::New]] } else { &[&LEVELS, &FOUR] };
        let by = h - m - rows.len() as f32 * (bh1 + bg) + bg;
        let mut buttons = vec![];
        for (j, row) in rows.iter().enumerate() {
            let y = by + j as f32 * (bh1 + bg);
            if row.len() == 4 {
                buttons.extend(four(Rect::new(rx, y, rw, bh1), bg));
                continue;
            }
            let bw = (rw - bg * (row.len() - 1) as f32) / row.len() as f32;
            for (i, b) in row.iter().enumerate() {
                buttons.push((*b, Rect::new(rx + i as f32 * (bw + bg), y, bw, bh1)));
            }
        }
        let grid = Rect::new(gx, top + title_h, side, side);
        let under = grid.y + side + 18.0 * u;
        let left = h - m - under;
        Lay {
            w, u, mast, strip, grid, buttons,
            words: Rect::new(rx, top, rw, by - 14.0 * u - top),
            title: Rect::new(gx, top, side, title_h),
            notice: (full && left > 62.0 * u).then(|| Rect::new(gx, under, side, left)),
            broad: full,
        }
    }

    fn tall(w: f32, h: f32, n: usize) -> Lay {
        let u = (w / 400.0).min(h / 820.0).clamp(0.74, 4.0);
        let m = 16.0 * u;
        let cw = w - 2.0 * m;
        let mast = Rect::new(m, 12.0 * u, cw, 50.0 * u);
        let strip = Rect::new(m, mast.y + mast.h, cw, 20.0 * u);
        let title_h = 34.0 * u;
        let bh = 42.0f32.max(42.0 * u);
        let bg = 7.0 * u;
        let by = h - m - 2.0 * bh - bg;
        // (six rows at least: the missing word needs that much later on)
        let rows = n.div_ceil(3).max(6) as f32;
        let top = strip.y + strip.h + 6.0 * u;
        let room = by - top - title_h - rows * 23.0 * u - 26.0 * u;
        let side = room.min(cw);
        let grid = Rect::new((w - side) / 2.0, top + title_h, side, side);
        let wy = grid.y + side + 14.0 * u;
        let bw = (cw - 2.0 * bg) / 3.0;
        let mut buttons: Vec<_> = LEVELS.iter().enumerate().map(|(i, b)| (*b, Rect::new(m + i as f32 * (bw + bg), by, bw, bh))).collect();
        buttons.extend(four(Rect::new(m, by + bh + bg, cw, bh), bg));
        Lay {
            w, u, mast, strip, grid, buttons,
            title: Rect::new(m, top, cw, title_h),
            notice: None,
            words: Rect::new(m, wy, cw, by - 10.0 * u - wy),
            broad: false,
        }
    }
}

/// The panel that takes the place of the word list once every word is found:
/// a box for each letter of the missing word, and the button under them.
pub fn missing_places(l: &Lay, n: usize, text: bool) -> (Vec<Rect>, Rect) {
    let (r, u) = (l.words, l.u);
    let gap = 4.0 * u;
    let s = ((r.w - gap * (n - 1) as f32) / n as f32).min(if l.broad { 58.0 } else { 35.0 } * u);
    let y = r.y + if l.broad { 196.0 } else if text { 60.0 } else { 27.0 } * u;
    let x = if l.broad { r.x } else { r.x + (r.w - s * n as f32 - gap * (n - 1) as f32) / 2.0 };
    let boxes = (0..n).map(|i| Rect::new(x + i as f32 * (s + gap), y, s, s * 1.12)).collect();
    let by = y + s * 1.12 + 9.0 * u;
    let bw = r.w.min(if l.broad { 420.0 } else { 330.0 } * u);
    let bx = if l.broad { r.x } else { r.x + (r.w - bw) / 2.0 };
    (boxes, Rect::new(bx, by, bw, (if l.broad { 54.0 } else { 42.0 } * u).max(40.0)))
}

/// The sheet where the letters are put in order.
pub struct NameLay {
    /// baseline and size of the title, then the baseline of the line under it
    pub title: (f32, f32),
    pub sub: f32,
    pub text: Rect,
    pub slots: Vec<Rect>,
    pub bank: Vec<Rect>,
    pub buttons: [(Btn, Rect); 3],
    /// room for the paper's own name at the top
    pub mast: bool,
}

/// How big that sheet is on this screen, and its unit.
pub fn name_size(sw: f32, sh: f32) -> (f32, f32, f32) {
    let (w, h) = if sw < 560.0 && sw < sh { (390.0, 590.0) } else if sh < 520.0 { (780.0, 370.0) } else { (640.0, 506.0) };
    let u = (sw / (w + 20.0)).min(sh / (h + 20.0)).min(1.5);
    ((w * u).round(), (h * u).round(), u)
}

pub fn name_lay(w: f32, h: f32, u: f32, n: usize) -> NameLay {
    let (short, narrow) = (h < 400.0 * u, w < 450.0 * u);
    let m = 24.0 * u;
    let cw = w - 2.0 * m;
    let row = |n: usize, gap: f32, most: f32, y: f32| -> Vec<Rect> {
        let s = ((cw - gap * (n - 1) as f32) / n as f32).min(most);
        let x = (w - s * n as f32 - gap * (n - 1) as f32) / 2.0;
        (0..n).map(|i| Rect::new(x + i as f32 * (s + gap), y, s, s * 1.12)).collect()
    };
    let most = if short { 54.0 } else { 62.0 } * u;
    let slots = row(n, 6.0 * u, most, if short { 98.0 } else { 204.0 } * u);
    let y = slots[0].bottom() + if short { 26.0 } else { 32.0 } * u;
    let bank = if narrow && n > 6 {
        let mut b = row(n.div_ceil(2), 12.0 * u, 58.0 * u, y);
        let under = b[0].bottom() + 12.0 * u;
        let s = b[0].w;
        b.extend(row(n / 2, 12.0 * u, s, under));
        b
    } else {
        row(n, 8.0 * u, most * 0.95, y)
    };
    let bg = 10.0 * u;
    let buttons = if narrow {
        let bh = 50.0 * u;
        let half = (cw - bg) / 2.0;
        let y = h - m - 2.0 * bh - bg;
        [(Btn::Hint, Rect::new(m, y, half, bh)), (Btn::Mix, Rect::new(m + half + bg, y, half, bh)), (Btn::Back, Rect::new(m, y + bh + bg, cw, bh))]
    } else {
        let bw = (cw - 2.0 * bg) / 3.0;
        [Btn::Hint, Btn::Mix, Btn::Back].map(|b| {
            let i = [Btn::Hint, Btn::Mix, Btn::Back].iter().position(|x| *x == b).unwrap();
            (b, Rect::new(m + i as f32 * (bw + bg), h - m - 44.0 * u, bw, 44.0 * u))
        })
    };
    let (title, sub, text) = if short { ((40.0, 34.0), 62.0, (68.0, 24.0)) } else { ((108.0, 46.0), 134.0, (146.0, 48.0)) };
    NameLay {
        title: (title.0 * u, title.1 * u),
        sub: sub * u,
        text: Rect::new(m, text.0 * u, cw, text.1 * u),
        slots,
        bank,
        buttons,
        mast: !short,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_overlaps_or_leaves_the_sheet() {
        for (w, h) in [(1280., 720.), (1366., 768.), (1500., 1000.), (1880., 1040.), (2500., 1400.), (900., 800.), (960., 540.), (390., 844.), (360., 640.), (820., 1180.), (768., 1024.), (1024., 1366.), (1180., 820.), (844., 390.), (667., 375.)] {
            for n in [8, 10, 13, 16, 21, 26] {
                let l = Lay::new(w, h, n);
                let mut all = vec![("mast", l.mast), ("strip", l.strip), ("title", l.title), ("grid", l.grid), ("words", l.words)];
                all.extend(l.notice.map(|r| ("notice", r)));
                all.extend(l.buttons.iter().map(|b| ("button", b.1)));
                for (k, text) in [(5, true), (5, false), (10, true), (10, false)] {
                    let (boxes, button) = missing_places(&l, k, text);
                    let end = if text { boxes[0].bottom() } else { button.bottom() };
                    assert!(boxes[0].x >= l.words.x - 0.1 && boxes[k - 1].right() <= l.words.right() + 0.1, "{w}x{h} n{n}: boxes too wide");
                    assert!(end <= l.words.bottom() + 0.1, "{w}x{h} n{n} k{k}: the missing word needs {end}, has {}", l.words.bottom());
                }
                for (i, (a, r)) in all.iter().enumerate() {
                    assert!(r.w > 20.0 && r.h > 10.0, "{w}x{h} n{n}: {a} is too small {r:?}");
                    assert!(r.x >= 0.0 && r.y >= 0.0 && r.right() <= w + 0.1 && r.bottom() <= h + 0.1, "{w}x{h}: {a} off the sheet {r:?}");
                    for (b, q) in &all[i + 1..] {
                        let (ox, oy) = (r.right().min(q.right()) - r.x.max(q.x), r.bottom().min(q.bottom()) - r.y.max(q.y));
                        assert!(ox <= 0.1 || oy <= 0.1, "{w}x{h} n{n}: {a} and {b} overlap");
                    }
                }
            }
        }
    }

    #[test]
    fn the_letters_have_room() {
        for (sw, sh) in [(1280., 720.), (1920., 1080.), (390., 844.), (360., 640.), (320., 568.), (820., 1180.), (1180., 820.), (844., 390.), (667., 375.)] {
            for n in 5..=10 {
                let (w, h, u) = name_size(sw, sh);
                assert!(w <= sw && h <= sh);
                let l = name_lay(w, h, u, n);
                assert!(l.slots.len() == n && l.bank.len() == n);
                let mut all = vec![l.text];
                all.extend(&l.slots);
                all.extend(&l.bank);
                all.extend(l.buttons.iter().map(|b| b.1));
                for (i, r) in all.iter().enumerate() {
                    assert!(r.x >= 0.0 && r.y >= 0.0 && r.right() <= w && r.bottom() <= h, "{sw}x{sh} n{n}: off the sheet {r:?}");
                    for q in &all[i + 1..] {
                        let (ox, oy) = (r.right().min(q.right()) - r.x.max(q.x), r.bottom().min(q.bottom()) - r.y.max(q.y));
                        assert!(ox <= 0.1 || oy <= 0.1, "{sw}x{sh} n{n}: {r:?} and {q:?} overlap");
                    }
                }
                assert!(l.bank[0].w >= 34.0, "{sw}x{sh} n{n}: letters too small for a finger: {}", l.bank[0].w);
            }
        }
    }
}
