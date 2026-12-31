//! Where everything goes on the sheet. Three deliberate arrangements:
//! a broadsheet (desktop), a tall single column (phone) and a small sideways one.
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
    pub story: Option<Rect>,
    pub banner: Option<Rect>,
    pub notice: Option<Rect>,
    pub words: Rect,
    pub cols: usize,
    pub buttons: Vec<(Btn, Rect)>,
    pub broad: bool,
}

const LEVELS: [Btn; 3] = [Btn::Level(0), Btn::Level(1), Btn::Level(2)];

impl Lay {
    pub fn new(w: f32, h: f32, n: usize) -> Lay {
        if w < h * 1.05 {
            Self::tall(w, h, n)
        } else {
            Self::wide(w, h, n)
        }
    }

    fn wide(w: f32, h: f32, n: usize) -> Lay {
        let full = h >= 520.0 && w >= 860.0;
        let u = if full { (w / 1360.0).min(h / 860.0).clamp(0.62, 4.0) } else { (h / 400.0).clamp(0.72, 1.3) };
        let m = if full { 34.0 } else { 14.0 } * u;
        let (mast_h, strip_h, title_h) = if full { (92.0 * u, 26.0 * u, 46.0 * u) } else { (38.0 * u, 18.0 * u, 30.0 * u) };
        let mast = Rect::new(m, m * 0.7, w - 2.0 * m, mast_h);
        let strip = Rect::new(m, mast.y + mast_h, w - 2.0 * m, strip_h);
        let top = strip.y + strip_h + if full { 16.0 } else { 7.0 } * u;
        let bh = h - m - top;
        let side = (bh - title_h).min((w - 2.0 * m) * if full { 0.475 } else { 0.5 });
        let gap = if full { 26.0 } else { 16.0 } * u;
        let rest = w - 2.0 * m - side - 2.0 * gap;
        let lw = rest * 0.55;
        let gx = if full { m + lw + gap } else { m };
        let rx = gx + side + gap;
        let rw = w - m - rx;
        // (never too small for a finger: this is also a tablet on its side)
        let bh1 = if full { 38.0f32.max(36.0 * u) } else { 34.0f32.max(30.0 * u) };
        let bg = 7.0 * u;
        let rows: &[&[Btn]] = if full { &[&LEVELS, &[Btn::Clue, Btn::Sound, Btn::Press], &[Btn::New]] } else { &[&LEVELS, &[Btn::Clue, Btn::Sound, Btn::Press, Btn::New]] };
        let by = h - m - rows.len() as f32 * (bh1 + bg) + bg;
        let mut buttons = vec![];
        for (j, row) in rows.iter().enumerate() {
            let bw = (rw - bg * (row.len() - 1) as f32) / row.len() as f32;
            for (i, b) in row.iter().enumerate() {
                buttons.push((*b, Rect::new(rx + i as f32 * (bw + bg), by + j as f32 * (bh1 + bg), bw, bh1)));
            }
        }
        let grid = Rect::new(gx, top + title_h, side, side);
        let under = grid.y + side + 18.0 * u;
        let left = h - m - under;
        Lay {
            w, u, mast, strip, grid, buttons,
            story: full.then(|| Rect::new(m, top, lw, bh)),
            words: Rect::new(rx, top, rw, by - 14.0 * u - top),
            title: Rect::new(gx, top, side, title_h),
            banner: None,
            notice: (full && left > 62.0 * u).then(|| Rect::new(gx, under, side, left)),
            cols: if full { if n <= 12 { 1 } else { 2 } } else if n <= 8 { 2 } else { 3 },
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
        let cols = 3;
        let rows = n.div_ceil(cols) as f32;
        let top = strip.y + strip.h + 6.0 * u;
        let room = by - top - title_h - rows * 21.0 * u - 26.0 * u;
        // a tablet has width to spare: give some of it up for the headline and the picture
        let side = if w >= 600.0 { room.min(cw).min((room - 128.0 * u).max(cw * 0.62)) } else { room.min(cw) };
        let spare = room - side;
        let bn = if spare > 84.0 * u { (spare - 8.0 * u).min(cw * 0.42) } else { 0.0 };
        let gy = top + if bn > 0.0 { bn + 10.0 * u } else { 0.0 };
        let grid = Rect::new((w - side) / 2.0, gy + title_h, side, side);
        let wy = grid.y + side + 14.0 * u;
        let bw = (cw - 2.0 * bg) / 3.0;
        let buttons = [Btn::Level(0), Btn::Level(1), Btn::Level(2), Btn::Clue, Btn::Sound, Btn::Press, Btn::New]
            .iter()
            .enumerate()
            .map(|(i, b)| {
                if i < 3 {
                    return (*b, Rect::new(m + i as f32 * (bw + bg), by, bw, bh));
                }
                let w4 = (cw - 3.0 * bg) / 4.0;
                (*b, Rect::new(m + (i - 3) as f32 * (w4 + bg), by + bh + bg, w4, bh))
            })
            .collect();
        Lay {
            w, u, mast, strip, grid, cols, buttons,
            title: Rect::new(m, gy, cw, title_h),
            story: None,
            banner: (bn > 0.0).then(|| Rect::new(m, top + 3.0 * u, cw, bn)),
            notice: None,
            words: Rect::new(m, wy, cw, by - 10.0 * u - wy),
            broad: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_overlaps_or_leaves_the_sheet() {
        for (w, h) in [(1280., 720.), (1366., 768.), (1500., 1000.), (1880., 1040.), (2500., 1400.), (900., 800.), (960., 540.), (390., 844.), (360., 640.), (820., 1180.), (768., 1024.), (1024., 1366.), (1180., 820.), (844., 390.), (667., 375.)] {
            for n in [8, 12, 16] {
                let l = Lay::new(w, h, n);
                let mut all = vec![("mast", l.mast), ("strip", l.strip), ("title", l.title), ("grid", l.grid), ("words", l.words)];
                all.extend(l.story.map(|r| ("story", r)));
                all.extend(l.banner.map(|r| ("banner", r)));
                all.extend(l.notice.map(|r| ("notice", r)));
                all.extend(l.buttons.iter().map(|b| ("button", b.1)));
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
}
