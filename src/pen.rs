//! Type and pencil: everything that puts a mark on the sheet.
use crate::engrave::noise;
use macroquad::prelude::*;

pub const INK: Color = Color::new(0.105, 0.095, 0.085, 1.0);
pub const RED: Color = Color::new(0.80, 0.13, 0.11, 1.0);
pub const WAX_BLUE: Color = Color::new(0.16, 0.33, 0.66, 1.0);
pub const BLUSH: Color = Color::new(1.0, 0.80, 0.74, 1.0);

#[derive(Clone, Copy)]
pub enum F {
    Black,
    Head,
    Reg,
    Bold,
    Ital,
}

pub struct Pen {
    fonts: [Font; 5],
    /// texture pixels per logical pixel, before the display's own scaling
    pub ss: f32,
}

impl Pen {
    pub fn new() -> Pen {
        let f = |b: &[u8]| {
            let mut f = load_ttf_font_from_bytes(b).expect("font");
            f.set_filter(FilterMode::Linear);
            f
        };
        Pen {
            fonts: [
                f(include_bytes!("../assets/UnifrakturCook-Bold.ttf")),
                f(include_bytes!("../assets/AbrilFatface-Regular.ttf")),
                f(include_bytes!("../assets/OldStandard-Regular.ttf")),
                f(include_bytes!("../assets/OldStandard-Bold.ttf")),
                f(include_bytes!("../assets/OldStandard-Italic.ttf")),
            ],
            ss: 2.0,
        }
    }
    fn raster(&self, size: f32) -> (u16, f32) {
        let r = (size * self.ss).round().max(4.0);
        (r as u16, size / r)
    }
    pub fn w(&self, s: &str, size: f32, f: F) -> f32 {
        let (r, k) = self.raster(size);
        measure_text(s, Some(&self.fonts[f as usize]), r, k).width
    }
    pub fn t(&self, s: &str, x: f32, y: f32, size: f32, f: F, color: Color) {
        let (font_size, font_scale) = self.raster(size);
        draw_text_ex(s, x, y, TextParams { font: Some(&self.fonts[f as usize]), font_size, font_scale, color, ..Default::default() });
    }
    pub fn tc(&self, s: &str, cx: f32, y: f32, size: f32, f: F, c: Color) {
        self.t(s, cx - self.w(s, size, f) / 2.0, y, size, f, c);
    }
    pub fn tr(&self, s: &str, x: f32, y: f32, size: f32, f: F, c: Color) {
        self.t(s, x - self.w(s, size, f), y, size, f, c);
    }
    /// One letter or a word about its own middle, at any angle. `cut` is the size it is
    /// cut at: keep that the same while `size` changes, or each step makes new glyphs.
    pub fn tilted(&self, s: &str, mid: Vec2, size: f32, cut: f32, f: F, color: Color, rot: f32) {
        let (font_size, k) = self.raster(cut);
        let font_scale = k * size / cut;
        let font = Some(&self.fonts[f as usize]);
        let w = measure_text(s, font, font_size, font_scale).width;
        let at = mid + Vec2::from_angle(rot).rotate(vec2(-w / 2.0, size * 0.35));
        draw_text_ex(s, at.x, at.y, TextParams { font, font_size, font_scale, color, rotation: rot, ..Default::default() });
    }
    /// The biggest size up to `max` at which `s` is no wider than `w`.
    pub fn fit(&self, s: &str, w: f32, max: f32, f: F) -> f32 {
        max.min(max * w / self.w(s, max, f).max(1.0))
    }
    pub fn wrap(&self, s: &str, w: f32, size: f32, f: F) -> Vec<String> {
        let mut out: Vec<String> = vec![String::new()];
        for word in s.split(' ') {
            let line = out.last_mut().unwrap();
            let next = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if !line.is_empty() && self.w(&next, size, f) > w {
                out.push(word.to_string());
            } else {
                *line = next;
            }
        }
        out
    }
    /// A headline set as large as fits the box.
    pub fn headline(&self, s: &str, w: f32, h: f32, max: f32) -> (f32, Vec<String>) {
        let mut size = max;
        loop {
            let l = self.wrap(s, w, size, F::Head);
            if size < 9.0 || (l.len() as f32 * size * 1.06 <= h && l.iter().all(|x| self.w(x, size, F::Head) <= w)) {
                return (size, l);
            }
            size *= 0.96;
        }
    }
    /// A justified column with a dropped capital, set so the story fills the space.
    pub fn column(&self, s: &str, r: Rect, min: f32, max: f32) {
        let mut size = max;
        let (first, rest) = s.split_at(1);
        loop {
            let lead = size * 1.24;
            let cap = (lead * 2.0 + size * 0.68) / 0.70;
            let indent = self.w(first, cap, F::Head) + size * 0.35;
            let (mut lines, mut cur, mut curw): (Vec<Vec<(&str, f32)>>, Vec<(&str, f32)>, f32) = (vec![], vec![], 0.0);
            let space = self.w("n n", size, F::Reg) - self.w("nn", size, F::Reg);
            for word in rest.split(' ') {
                let ww = self.w(word, size, F::Reg);
                let lim = r.w - if lines.len() < 3 { indent } else { 0.0 };
                if !cur.is_empty() && curw + space + ww > lim {
                    lines.push(std::mem::take(&mut cur));
                    curw = 0.0;
                }
                curw += ww + if cur.is_empty() { 0.0 } else { space };
                cur.push((word, ww));
            }
            lines.push(cur);
            let cap_lines = (r.h / lead) as usize;
            if lines.len() > cap_lines && size > min {
                size *= 0.975;
                continue;
            }
            if cap_lines < 4 {
                return;
            }
            let cut = lines.len() > cap_lines;
            let total = if cut { cap_lines - 1 } else { lines.len() };
            // spread any last bit of slack between the lines
            let lead = if cut { lead } else { (r.h / total as f32).min(lead * 1.12) };
            self.t(first, r.x, r.y + lead * 2.0 + size * 0.80, cap * (lead * 2.0 + size * 0.68) / (size * 3.16), F::Head, INK);
            for (i, line) in lines.iter().take(total).enumerate() {
                let x0 = r.x + if i < 3 { indent } else { 0.0 };
                let words: f32 = line.iter().map(|w| w.1).sum();
                let gaps = (line.len() - 1).max(1) as f32;
                let g = if i + 1 == lines.len() { space } else { (r.right() - x0 - words) / gaps };
                let mut x = x0;
                for (w, ww) in line {
                    self.t(w, x, r.y + size * 0.80 + i as f32 * lead, size, F::Reg, INK);
                    x += ww + g;
                }
            }
            if cut {
                self.tr("Continued on page 7", r.right(), r.y + size * 0.8 + total as f32 * lead, size, F::Ital, INK);
            }
            return;
        }
    }
}

pub fn rule(x0: f32, y0: f32, x1: f32, y1: f32, t: f32) {
    draw_line(x0, y0, x1, y1, t, INK);
}
pub fn frame(r: Rect, t: f32) {
    draw_rectangle_lines(r.x, r.y, r.w, r.h, t * 2.0, INK);
}

/// A waxy stroke through the points, pressing harder and softer as it goes.
fn stroke(pts: &[Vec2], w: f32, seed: f32, c: Color) {
    for (i, p) in pts.windows(2).enumerate() {
        let t = w * (0.72 + 0.55 * noise(i as f32 * 0.065, seed));
        draw_line(p[0].x, p[0].y, p[1].x, p[1].y, t, c);
        draw_circle(p[1].x, p[1].y, t / 2.0, c);
    }
}

/// The loop drawn round a found word, `k` of the way through being drawn.
pub fn circle_word(a: Vec2, b: Vec2, r: f32, w: f32, seed: f32, k: f32, c: Color) {
    let d = b - a;
    let len = d.length().max(0.001);
    let (dir, nor) = (d / len, vec2(-d.y, d.x) / len);
    let half = std::f32::consts::PI * r;
    let per = 2.0 * len + 2.0 * half;
    let start = len * 0.18;
    let n = (per / (r * 0.13)) as usize + 8;
    let total = per * 1.07;
    let pts: Vec<Vec2> = (0..=n)
        .take_while(|&i| i as f32 / n as f32 <= k)
        .map(|i| {
            let f = i as f32 / n as f32;
            let mut s = (start + f * total) % per;
            // a hand drifts: the end never quite meets the beginning
            let rr = r * (0.94 + 0.13 * f + 0.14 * (noise(f * 7.0, seed) - 0.5));
            let p = if s < len {
                a + dir * s - nor * rr
            } else if { s -= len; s < half } {
                let q = s / r;
                b - nor * rr * q.cos() + dir * rr * q.sin()
            } else if { s -= half; s < len } {
                b - dir * s + nor * rr
            } else {
                let q = (s - len) / r;
                a + nor * rr * q.cos() - dir * rr * q.sin()
            };
            p + vec2(noise(f * 9.0, seed + 5.0) - 0.5, noise(f * 9.0, seed + 9.0) - 0.5) * r * 0.10
        })
        .collect();
    stroke(&pts, w, seed, c);
}

pub fn cross_out(x0: f32, x1: f32, y: f32, w: f32, seed: f32, k: f32) {
    let n = 26;
    let tilt = (noise(seed, 2.0) - 0.5) * 5.0 * w / 2.0;
    let pts: Vec<Vec2> = (0..=n)
        .take_while(|&i| i as f32 / n as f32 <= k)
        .map(|i| {
            let f = i as f32 / n as f32;
            vec2(x0 - w * 2.0 + (x1 - x0 + w * 4.0) * f, y + tilt * (0.5 - f) + (noise(f * 5.0, seed) - 0.5) * w * 2.2)
        })
        .collect();
    stroke(&pts, w, seed, RED);
}

pub fn capsule(a: Vec2, b: Vec2, r: f32, c: Color) {
    draw_line(a.x, a.y, b.x, b.y, r * 2.0, c);
    draw_poly(a.x, a.y, 40, r, 0.0, c);
    draw_poly(b.x, b.y, 40, r, 0.0, c);
}

/// The red editor's pencil that stands in for the mouse pointer: tip at the top middle.
pub fn pencil_sprite() -> Texture2D {
    const W: usize = 80;
    const H: usize = 860;
    let mut img = Image::gen_image_color(W as u16, H as u16, Color::new(0.5, 0.1, 0.08, 0.0));
    let smooth = crate::engrave::smooth;
    for y in 0..H {
        for x in 0..W {
            let (fx, fy) = ((x as f32 + 0.5 - 40.0) / 36.0, y as f32);
            let cone = 150.0;
            let hw = if fy < cone { 0.07 + 0.93 * fy / cone } else { 1.0 };
            let a = smooth(0.03, -0.03, fx.abs() - hw);
            if a <= 0.0 {
                continue;
            }
            // the paint ends in three scallops where the sharpener cut it
            let facet = if fx < -0.42 { 0 } else if fx < 0.46 { 1 } else { 2 };
            let mid = [-0.71, 0.02, 0.73][facet];
            let hem = cone - 26.0 + 95.0 * (fx - mid).powi(2) * if facet == 1 { 1.0 } else { 2.2 };
            let t = fx / hw;
            let c = if fy < 46.0 {
                // wax core
                let l = 0.95 - 0.45 * smooth(-0.2, 1.0, t) + 0.25 * smooth(0.3, 0.0, (t + 0.4).abs());
                vec3(0.80, 0.13, 0.10) * l
            } else if fy < hem {
                let g = 0.93 + 0.10 * noise(fx * 12.0, fy * 0.03);
                vec3(0.90, 0.72, 0.50) * (1.04 - 0.42 * smooth(-0.3, 1.0, t)) * g
            } else {
                let base = [0.98, 0.80, 0.46][facet];
                let edge = (fx + 0.42).abs().min((fx - 0.46).abs());
                let gleam = 0.55 * smooth(0.07, 0.0, (fx + 0.20).abs()) + 0.18 * smooth(0.05, 0.0, edge);
                let mut c = vec3(0.69, 0.10, 0.09) * base + vec3(1.0, 0.85, 0.8) * gleam * 0.55;
                if (690.0..702.0).contains(&fy) || (712.0..770.0).contains(&fy) || (780.0..792.0).contains(&fy) {
                    c = vec3(0.86, 0.68, 0.34) * (base * 0.95 + gleam * 0.8);
                }
                if fy > 838.0 {
                    c *= 0.55;
                }
                c
            };
            let end = smooth(H as f32 - 1.0, H as f32 - 5.0, fy + 3.0 * fx * fx);
            img.set_pixel(x as u32, y as u32, Color::new(c.x.min(1.0), c.y.min(1.0), c.z.min(1.0), a * end));
        }
    }
    let t = Texture2D::from_image(&img);
    t.set_filter(FilterMode::Linear);
    t
}
