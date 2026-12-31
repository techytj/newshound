//! The pictures. Each scene gives a tone and a line direction for any point;
//! `engrave` then cuts it into swelling black lines the way a wood engraver would.

use macroquad::prelude::*;

pub fn hash(x: i32, y: i32) -> f32 {
    let mut h = (x.wrapping_mul(374761393)).wrapping_add(y.wrapping_mul(668265263)) as u32;
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0
}
pub fn noise(x: f32, y: f32) -> f32 {
    let (ix, iy) = (x.floor(), y.floor());
    let (fx, fy) = (x - ix, y - iy);
    let (fx, fy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (i, j) = (ix as i32, iy as i32);
    let a = hash(i, j) + (hash(i + 1, j) - hash(i, j)) * fx;
    let b = hash(i, j + 1) + (hash(i + 1, j + 1) - hash(i, j + 1)) * fx;
    a + (b - a) * fy
}
fn fbm(x: f32, y: f32) -> f32 {
    noise(x, y) * 0.5 + noise(x * 2.1 + 7.0, y * 2.1) * 0.3 + noise(x * 4.3, y * 4.3 + 3.0) * 0.2
}
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn circ(x: f32, y: f32, r: f32) -> f32 {
    x.hypot(y) - r
}
fn rect(x: f32, y: f32, hw: f32, hh: f32) -> f32 {
    (x.abs() - hw).max(y.abs() - hh)
}
fn seg(x: f32, y: f32, a: (f32, f32), b: (f32, f32), r: f32) -> f32 {
    let (bx, by) = (b.0 - a.0, b.1 - a.1);
    let t = (((x - a.0) * bx + (y - a.1) * by) / (bx * bx + by * by)).clamp(0.0, 1.0);
    (x - a.0 - bx * t).hypot(y - a.1 - by * t) - r
}
/// A round thing seen from the side: lit from the left, dark on the right, a little bounce at the edge.
fn cyl(t: f32) -> f32 {
    let t = t.clamp(-1.0, 1.0);
    0.97 - 0.85 * smooth(-0.35, 0.8, t) - 0.25 * smooth(-0.6, -1.0, t) + 0.22 * smooth(0.8, 1.0, t)
}

/// Tone (1 is white) and the coordinate the cut lines follow.
struct Ink {
    l: f32,
    c: f32,
}
impl Ink {
    fn put(&mut self, sd: f32, l: f32, c: f32) {
        if sd < 0.0 {
            self.l = if sd > -0.011 { 0.0 } else { l };
            self.c = c;
        }
    }
    fn flat(&mut self, sd: f32, l: f32, c: f32) {
        if sd < 0.0 {
            self.l = l;
            self.c = c;
        }
    }
}

fn cloud(k: &mut Ink, x: f32, y: f32, s: f32, dark: f32) {
    let puffs = [(-0.34, 0.02, 0.15), (-0.14, -0.08, 0.21), (0.12, -0.05, 0.19), (0.32, 0.03, 0.13)];
    for (px, py, r) in puffs {
        let (dx, dy) = ((x / s) - px, (y / s) - py);
        if dy < 0.13 - py {
            let sh = dx * 0.5 + dy * 0.9;
            k.put(circ(dx, dy, r) * s, 1.0 - dark * smooth(-0.05, r, sh), dx.hypot(dy) * s);
        }
    }
}

fn harbour(x: f32, y: f32) -> Ink {
    let (lx, ly) = (0.52, -0.52);
    let ang = (y - ly).atan2(x - lx);
    let mut k = Ink { l: 0.30 + 0.34 * smooth(-1.0, 0.4, y), c: y };
    // the beam
    for (a, w) in [(2.93f32, 0.12f32), (-0.2, 0.12)] {
        let d = (ang - a).sin().abs();
        if (ang - a).cos() > 0.0 && d < w {
            k.l = 1.0 - smooth(0.7, 2.4, (x - lx).hypot(y - ly)) * 0.4;
        }
    }
    let h = circ(x - lx, y - ly, 0.0);
    k.l = k.l.max(1.0 - smooth(0.12, 0.34, h));
    cloud(&mut k, x + 1.0, y + 0.18, 0.75, 0.6);
    if y > 0.28 {
        let depth = (y - 0.28) / 0.72;
        let wave = (x * (15.0 - 9.0 * depth) + (y * 23.0).sin() * 1.3).sin() * 0.022 * (0.3 + depth);
        let c = y + wave;
        let glint = smooth(0.35, 0.0, (x - lx + 0.35).abs()) * 0.3;
        k = Ink { l: 0.62 - 0.36 * depth + glint + 0.45 * ((c * 38.0).sin() * (x * 9.0 + y * 31.0).sin()).max(0.0), c };
    }
    // schooner
    let (sx, sy) = (x + 0.72, y - 0.34);
    k.put(seg(sx, sy, (0.0, -0.62), (0.0, 0.0), 0.009), 0.0, y);
    k.put(seg(sx, sy, (-0.22, -0.5), (-0.22, 0.0), 0.008), 0.0, y);
    let sail = |x0: f32, top: f32, w: f32| (sy + 0.05).max(top - sy).max(x0 - sx).max(sx - x0 - w * (sy - top) / (0.0 - top) - 0.03);
    k.put(sail(0.015, -0.58, 0.27), 0.95 - 1.2 * (sx - 0.015).max(0.0), sx + sy * 0.15);
    k.put(sail(-0.205, -0.47, 0.17), 0.8 - 1.5 * (sx + 0.205).max(0.0), sx + sy * 0.15);
    k.put((sy - 0.075).max(-0.01 - sy).max(sx.abs() - 0.36 + sy * 1.3), 0.15, y);
    // rock
    let r = 0.30 + 0.34 * smooth(0.0, 0.62, (x - lx).abs()) + 0.10 * (fbm(x * 7.0, 2.0) - 0.5);
    if (x - lx).abs() < 0.72 && y > r && y < 0.72 - 0.35 * ((x - lx) / 0.72).powi(2) {
        k = Ink { l: 0.18 + 0.95 * smooth(0.45, 0.75, fbm(x * 9.0 + y * 4.0, y * 7.0)) * smooth(0.5, -0.4, x - lx), c: x * 0.7 + y * 0.5 };
    }
    // tower
    let tx = x - lx;
    let hw = 0.092 + 0.062 * (y + 0.4) / 0.75;
    let band = (((y + 0.4) / 0.19).floor() as i32).rem_euclid(2) == 0;
    let t = tx / hw;
    k.put(rect(tx, y + 0.03, hw, 0.37), cyl(t) * if band { 0.36 } else { 1.05 }, y + 0.03 * (1.0 - t * t).max(0.0).sqrt());
    k.put(rect(tx + 0.02, y - 0.06, 0.018, 0.04), 0.0, y);
    k.put(rect(tx + 0.02, y + 0.24, 0.016, 0.035), 0.0, y);
    k.put(rect(tx, y + 0.42, 0.135, 0.02), 0.2, y);
    k.put(rect(tx, y - ly, 0.068, 0.09), 1.0, y);
    k.flat(rect(tx.abs() - 0.034, y - ly, 0.004, 0.09), 0.0, y);
    k.put((-0.76 - y).max(y + 0.61).max(tx.abs() - 0.6 * (y + 0.77)), 0.25 + 0.5 * smooth(0.0, -0.08, tx), tx);
    k.flat(circ(tx, y + 0.775, 0.018), 0.0, y);
    for (gx, gy, s) in [(-0.15, -0.62, 0.075), (-0.33, -0.48, 0.05), (1.15, -0.2, 0.06)] {
        let (u, v) = ((x - gx) / s, (y - gy) / s);
        if u.abs() < 1.0 && (v + (1.0 - (u.abs() * 2.0 - 1.0).powi(2)) * 0.45).abs() < 0.17 {
            k.l = 0.0;
        }
    }
    k
}

fn railway(x: f32, y: f32) -> Ink {
    let mut k = Ink { l: 0.93 - 0.42 * smooth(0.1, -1.0, y), c: y };
    let hill = 0.12 - 0.22 * fbm(x * 1.3 + 4.0, 1.0);
    if y > hill {
        k = Ink { l: 0.72 - 0.25 * smooth(hill, hill + 0.3, y), c: x * 0.4 + y };
    }
    // smoke rolling back over the train
    for i in 0..15 {
        let f = i as f32 / 14.0;
        let (px, py) = (0.83 - f * 2.3, -0.60 - 0.17 * (f * 3.0).min(1.0) + 0.06 * (f * 17.0).sin());
        let r = 0.09 + 0.18 * f.sqrt() + 0.03 * hash(i, 3);
        let (dx, dy) = (x - px, y - py);
        let wob = 0.02 * (dy.atan2(dx) * 7.0 + i as f32).sin();
        k.put(circ(dx, dy, r + wob), 1.02 - 0.75 * smooth(-0.02, r, dx * 0.45 + dy * 0.85), dx.hypot(dy));
    }
    if y > 0.70 {
        k = Ink { l: 0.55 + 0.6 * (fbm(x * 22.0, y * 26.0) - 0.45), c: x * 0.3 + y };
        k.flat(rect((x * 6.0).rem_euclid(1.0) - 0.5, (y - 0.78) * 6.0, 0.3, 0.2), 0.12, y);
        k.flat(rect(x, y - 0.715, 9.0, 0.018), 0.0, y);
        k.flat(rect(x, y - 0.706, 9.0, 0.005), 1.0, y);
    }
    // carriage
    k.put(rect(x + 1.38, y - 0.18, 0.44, 0.37), 0.34, y);
    k.put(rect(x + 1.38, y + 0.21, 0.47, 0.035), 0.12, y);
    k.put(rect((x + 1.7).rem_euclid(0.23) - 0.115, y - 0.02, 0.075, 0.11).max(rect(x + 1.38, y, 0.4, 1.0)), 0.95, x + y);
    k.flat(rect(x + 1.38, y - 0.24, 0.41, 0.012), 0.95, y);
    // cab
    k.put(rect(x + 0.56, y - 0.12, 0.25, 0.41), 0.22, x);
    k.put(rect(x + 0.56, y + 0.31, 0.32, 0.03), 0.1, y);
    k.put(rect(x + 0.60, y + 0.09, 0.13, 0.12), 0.97, y);
    // boiler
    let t = (y - 0.10) / 0.235;
    k.put(rect(x - 0.32, y - 0.10, 0.64, 0.235), cyl(t) * 0.85, y);
    for bx in [-0.12, 0.14, 0.40, 0.66] {
        k.flat(rect(x - bx, y - 0.10, 0.012, 0.235), 1.15 * cyl(t), y);
    }
    k.put(rect(x - 0.93, y - 0.10, 0.045, 0.255), cyl(t) * 0.45, y);
    // chimney, dome, bell
    let cw = 0.055 + 0.07 * smooth(-0.24, -0.46, y);
    k.put(rect(x - 0.80, y + 0.30, cw, 0.18), cyl((x - 0.80) / cw) * 0.6, x);
    k.put(rect(x - 0.80, y + 0.48, 0.14, 0.022), 0.15, y);
    let d = circ(x - 0.28, (y + 0.14) * 0.85, 0.12).max(y + 0.10);
    k.put(d, cyl((x - 0.28) / 0.12), x);
    k.put(rect(x + 0.08, y + 0.17, 0.05, 0.05), cyl((x + 0.08) / 0.05), x);
    k.put(rect(x - 1.0, y + 0.09, 0.05, 0.065), 0.9, x);
    // running board, cowcatcher
    k.put(rect(x - 0.12, y - 0.36, 0.95, 0.028), 0.2, y);
    let cc = (x - 1.02 - (y - 0.38) * 0.95).max(0.36 - y).max(y - 0.68).max(0.9 - x);
    k.put(cc, if ((x - (y - 0.38) * 0.5) * 34.0).sin() > 0.0 { 0.95 } else { 0.05 }, x);
    // wheels
    let wheel = |k: &mut Ink, wx: f32, r: f32, spokes: f32| {
        let (dx, dy) = (x - wx, y - (0.695 - r));
        let (d, a) = (dx.hypot(dy), dy.atan2(dx));
        if d < r + 0.012 {
            let spoke = ((a * spokes).cos() * d * 0.5 / spokes * 2.0).abs() < 0.014 && d > 0.0;
            let l = if d > r - 0.035 { 0.05 } else if d > r - 0.05 { 1.0 } else if d < r * 0.24 { 0.15 } else if spoke { 0.95 } else { 0.10 };
            *k = Ink { l, c: d };
        }
    };
    for wx in [-1.62, -1.16] {
        wheel(&mut k, wx, 0.13, 4.0);
    }
    for wx in [-0.44, 0.02, 0.48] {
        wheel(&mut k, wx, 0.215, 7.0);
    }
    wheel(&mut k, 0.86, 0.125, 4.0);
    k.put(seg(x, y, (-0.40, 0.55), (0.52, 0.55), 0.024), 0.97, y);
    k.put(rect(x - 0.80, y - 0.46, 0.14, 0.075), 0.5 + 0.4 * cyl((y - 0.46) / 0.075), y);
    k
}

fn heavens(x: f32, y: f32) -> Ink {
    let mut k = Ink { l: 0.07 + 0.30 * smooth(0.0, 0.9, y), c: y };
    let (cx, cy) = ((x * 13.0).floor(), (y * 13.0).floor());
    let h = hash(cx as i32 + 50, cy as i32 + 9);
    if h > 0.80 {
        let (sx, sy) = (x * 13.0 - cx - 0.5, y * 13.0 - cy - 0.5);
        let s = (h - 0.80) * 5.0;
        let star = (sx.abs() * sy.abs()).sqrt() * 2.2 + sx.hypot(sy) * 0.55;
        if star < 0.10 + 0.17 * s {
            k.l = 1.0;
        }
    }
    // comet
    let (dx, dy) = (x + 1.05, y + 0.62);
    let (u, v) = (dx * 0.94 - dy * 0.34, dx * 0.34 + dy * 0.94);
    if u > 0.0 && u < 0.75 && v.abs() < 0.012 + u * 0.10 {
        k = Ink { l: 0.95 - u * 1.05, c: v };
    }
    k.flat(circ(dx, dy, 0.04), 1.0, y);
    // moon
    let (mx, my) = (x - 0.52, y + 0.30);
    let d = mx.hypot(my);
    if d < 0.74 {
        k.l = k.l.max(0.75 * smooth(0.74, 0.5, d));
        k.c = d;
    }
    if d < 0.5 {
        let lim = (1.0 - (d / 0.5).powi(2)).sqrt();
        let mut l = 1.05 - 0.75 * smooth(0.0, 0.5, mx * 0.75 + my * 0.55) - 0.34 * smooth(0.5, 0.62, fbm(mx * 4.5 + 3.0, my * 4.5));
        for i in 0..15 {
            let (a, q) = (hash(i, 77) * 6.28, hash(i, 31).sqrt() * 0.44);
            let r = 0.02 + 0.055 * hash(i, 5);
            let (ex, ey) = ((mx - a.cos() * q) / (0.55 + 0.45 * lim), my - a.sin() * q);
            let e = ex.hypot(ey);
            if e < r {
                l = if ex + ey < 0.0 { 0.12 } else { 0.98 };
            } else if e < r * 1.25 {
                l = 1.0;
            }
        }
        k = Ink { l, c: my + 0.10 * (mx / 0.5).powi(2) };
    }
    // hill and observatory
    let hill = 0.60 + 0.20 * (x + 0.55).powi(2) + 0.02 * fbm(x * 12.0, 0.0);
    if y > hill {
        k = Ink { l: 0.12 + 0.5 * smooth(0.45, 0.7, fbm(x * 8.0, y * 16.0)), c: y - 0.2 * (x + 0.55).powi(2) };
    }
    let ox = x + 0.62;
    k.put(rect(ox, y - 0.51, 0.34, 0.15), cyl(-ox / 0.34) * 0.9, ox);
    for wx in [-0.2, 0.2] {
        k.put(rect(ox - wx, y - 0.51, 0.035, 0.07), 1.0, y);
    }
    k.put(rect(ox, y - 0.54, 0.055, 0.12), 0.0, y);
    k.put(circ(ox, y - 0.36, 0.33).max(y - 0.35), cyl(-(ox + (0.36 - y) * 0.3) / 0.33) * 0.95, ox.hypot(y - 0.36));
    let (tx, ty) = (ox * 0.78 - (y - 0.36) * 0.62, ox * 0.62 + (y - 0.36) * 0.78);
    k.put(rect(tx - 0.17, ty + 0.0, 0.17, 0.062), 0.0, y);
    k.put(rect(tx - 0.29, ty, 0.21, 0.036), 0.95 - 0.6 * smooth(-0.03, 0.03, ty), ty);
    k.put(rect(tx - 0.5, ty, 0.022, 0.048), 0.7, ty);
    k.put(rect(ox, y - 0.365, 0.37, 0.02), 0.9, y);
    k
}

fn garden(x: f32, y: f32) -> Ink {
    let mut k = Ink { l: 0.80 - 0.42 * smooth(0.9, -1.0, y + 0.3 * x), c: y };
    cloud(&mut k, x + 1.12, y + 0.52, 0.72, 0.5);
    // the wall
    if y > 0.42 && x < 0.62 {
        let row = ((y - 0.42) / 0.12).floor();
        let bx = (x + row.rem_euclid(2.0) * 0.14).rem_euclid(0.28);
        let by = (y - 0.42).rem_euclid(0.12);
        let id = hash(((x + row.rem_euclid(2.0) * 0.14) / 0.28).floor() as i32, row as i32);
        k = Ink { l: if bx < 0.014 || by < 0.014 { 1.0 } else { 0.28 + 0.4 * id }, c: y };
        k.flat(0.465 - (0.93 - y), 0.1, y);
    }
    k.put(rect(x + 0.6, y - 0.40, 1.24, 0.035), 0.85, x);
    if x > 0.62 {
        let g = 0.62 + 0.10 * noise(x * 16.0, 0.0);
        if y > g {
            k = Ink { l: 0.2 + 0.6 * noise(x * 30.0, y * 5.0), c: x + y * 0.2 };
        }
    }
    let (fx, fy) = (x - 0.38, y + 0.22);
    // stem and leaves
    let sx = x - 0.40 - 0.05 * (y * 3.0).sin();
    if y > 0.0 {
        k.put(sx.abs() - 0.034, cyl(sx / 0.034) * 0.75, y);
    }
    for (lx, ly, dir) in [(0.44, 0.60, 1.0f32), (0.38, 0.42, -1.0)] {
        let (u, v) = ((x - lx) * dir, y - ly);
        let (u, v) = (u * 0.94 - v * 0.34 * -1.0, v * 0.94 - u * 0.34 * -1.0);
        if u > 0.0 && u < 0.46 {
            let w = 0.135 * (u / 0.46 * 3.14).sin().powf(0.7);
            let l = if v.abs() < 0.007 { 1.0 } else if v < 0.0 { 0.72 } else { 0.30 };
            k.put(v.abs() - w, l, u * 0.7 - v.abs());
        }
    }
    // the flower: three rings of petals, back to front
    let (d, a) = (fx.hypot(fy), fy.atan2(fx));
    for (n, r0, off, dark) in [(17.0f32, 0.66f32, 0.0f32, 0.45f32), (17.0, 0.60, 0.5, 0.18), (13.0, 0.47, 0.2, 0.05)] {
        let s = 6.2832 / n;
        let id = (a / s + off).floor();
        let loc = ((a / s + off).rem_euclid(1.0) - 0.5) * s;
        let r = r0 * (0.93 + 0.12 * hash(id as i32, n as i32));
        let q = ((d - 0.16) / (r - 0.16)).clamp(0.0, 1.0);
        let w = 0.098 * (q.powf(0.65) * 3.14).sin().max(0.0).powf(0.75);
        let v = loc.sin() * d;
        if d > 0.16 && d < r {
            let vein = v.abs() < 0.004 && q < 0.8;
            k.put(v.abs() - w, if vein { 0.1 } else { 1.0 - dark - 0.75 * smooth(0.45, 0.0, q) - 0.3 * smooth(0.0, 0.07, v) }, v * 1.4);
        }
    }
    if d < 0.235 {
        let i = (d * d * 3400.0, a);
        let sp = ((i.1 * 21.0 + d * 62.0).sin() * (i.1 * 21.0 - d * 62.0).sin()) * smooth(0.02, 0.07, d);
        k = Ink { l: if d > 0.22 { 0.0 } else { 0.22 + 0.75 * sp.max(0.0) + 0.25 * smooth(0.1, -0.2, fx + fy) }, c: d };
    }
    // a bee, queuing
    let (bx, by) = (x + 0.62, y + 0.08);
    k.put(circ((bx + 0.02) * 0.8 - by * 0.3, (by + 0.075) * 0.6, 0.045), 1.0, bx);
    k.put(circ((bx - 0.05) * 0.8 + by * 0.3, (by + 0.07) * 0.6, 0.038), 1.0, bx);
    k.put(circ(bx * 0.6, by, 0.05), if (bx * 75.0).sin() > 0.0 { 0.0 } else { 1.0 }, bx);
    k.put(circ(bx - 0.09, by, 0.032), 0.1, bx);
    k
}

fn balloon(x: f32, y: f32) -> Ink {
    let mut k = Ink { l: 0.92 - 0.52 * smooth(0.6, -1.0, y), c: y };
    cloud(&mut k, x + 1.02, y + 0.20, 1.0, 0.62);
    cloud(&mut k, x - 1.18, y + 0.52, 0.85, 0.55);
    // hills
    for (i, (base, amp, l)) in [(0.52f32, 0.20f32, 0.80f32), (0.66, 0.18, 0.58), (0.80, 0.14, 0.34)].into_iter().enumerate() {
        let i = i as f32;
        let h = base - amp * ((x * (1.5 + i * 0.4) + i * 2.1).sin() * 0.5 + 0.5);
        if y > h {
            k = Ink { l: if y < h + 0.011 { 0.0 } else { l + 0.4 * smooth(0.0, 0.18, y - h) }, c: (y - h) * 0.75 + x * (0.35 - 0.3 * i) };
            let f = ((x * 5.0 + i * 3.0).floor(), (x * 5.0 + i * 3.0).rem_euclid(1.0) - 0.5);
            if hash(f.0 as i32, i as i32 + 60) > 0.35 {
                let hx = (f.0 + 0.5 - i * 3.0) / 5.0;
                let hh = base - amp * ((hx * (1.5 + i * 0.4) + i * 2.1).sin() * 0.5 + 0.5);
                let r = 0.03 + 0.015 * i;
                let (dx, dy) = (x - hx, y - hh - 0.06);
                k.put(circ(dx, dy, r), 0.55 - 9.0 * (dx + dy) * 0.4, dx + dy);
            }
        }
    }
    let (bx, by) = (x - 0.10, y + 0.30);
    // ropes and basket
    for s in [-1.0f32, -0.33, 0.33, 1.0] {
        k.flat(seg(bx, by, (0.066 * s, 0.50), (0.095 * s, 0.82), 0.005), 0.0, y);
    }
    let weave = if ((bx * 90.0).sin() * (by * 90.0).sin()) > 0.0 { 0.85 } else { 0.25 };
    k.put(rect(bx, by - 0.90, 0.10, 0.08), weave, y);
    k.put(rect(bx, by - 0.82, 0.115, 0.016), 0.2, y);
    k.put(circ(bx + 0.03, by - 0.745, 0.028), 0.95, y);
    k.put(rect(bx + 0.03, by - 0.72, 0.034, 0.008), 0.0, y);
    k.put(rect(bx + 0.03, by - 0.705, 0.022, 0.018), 0.0, y);
    // envelope: round on top, drawn in to the mouth
    let r = if by < 0.0 { (0.56f32.powi(2) - by * by).max(0.0).sqrt() } else { 0.56 * (1.0 - smooth(-0.25, 0.72, by)).max(0.0) / (1.0 - smooth(-0.25, 0.72, 0.0)) };
    if by > -0.56 && by < 0.53 && bx.abs() < r {
        let t = bx / r;
        let g = t.asin() / 1.5708 * 4.5;
        let gore = (g + 0.5).floor() as i32;
        let base = if gore.rem_euclid(2) == 0 { 1.12 } else { 0.55 };
        let seam = (g + 0.5).rem_euclid(1.0);
        let mut l = cyl(t * 0.95) * base + 0.05;
        if seam < 0.035 {
            l = 0.0;
        }
        let band = by + 0.06 * (1.0 - t * t).sqrt();
        if band.abs() < 0.085 {
            l = if band.abs() > 0.073 { 0.0 } else if (t.asin() * 9.0).cos() * 0.05 > band.abs() { cyl(t) * 0.2 } else { cyl(t) * 1.1 };
        }
        k.put(bx.abs() - r, l, by + 0.10 * (1.0 - t * t).sqrt());
    }
    k
}

fn mountain(x: f32, y: f32) -> Ink {
    let (sx, sy) = (x + 0.95, y + 0.42);
    let d = sx.hypot(sy);
    let ray = (sy.atan2(sx) * 22.0).sin();
    let mut k = Ink { l: 0.70 + 0.35 * smooth(1.6, 0.2, d) * ray - 0.15 * smooth(0.6, 2.2, d), c: y };
    k.put(circ(sx, sy, 0.17), 1.0, y);
    // every peak is its own mountain, painted from the back to the front
    for (i, &(px, py, ls, rs, haze)) in [
        (-1.45f32, -0.12f32, 0.50f32, 0.55f32, 0.42f32), (1.55, -0.30, 0.62, 0.5, 0.42), (-0.62, -0.10, 0.55, 0.5, 0.36),
        (1.02, -0.34, 0.80, 0.85, 0.12), (-0.98, 0.26, 0.42, 0.50, 0.12), (0.30, -0.84, 1.18, 1.05, 0.0), (1.45, 0.24, 0.62, 0.5, 0.0),
    ].iter().enumerate() {
        let sd = i as f32 * 5.3;
        let dx = x - px;
        let rough = 0.10 * (fbm(x * 7.0 + sd, sd) - 0.5) + 0.03 * (noise(x * 30.0, sd) - 0.5);
        let h = py + if dx < 0.0 { -dx * ls } else { dx * rs } + rough * smooth(0.0, 0.12, dx.abs());
        if y > h {
            let down = y - py;
            // the crooked ridge that parts light from shade
            let spine = px + down * 0.10 + 0.34 * (fbm(y * 5.0 + sd, 3.0 + sd) - 0.5) * smooth(0.0, 0.4, down);
            let lit = x < spine;
            // gullies run down the slope, away from the ridge
            let along = if lit { x - spine + down * 0.55 } else { x - spine - down * 0.55 };
            let crag = fbm(along * 11.0 + sd, y * 3.2);
            let line = smooth(0.42, 0.70, down + 0.5 * (crag - 0.5));
            let l = if lit {
                1.05 - 0.75 * smooth(0.56, 0.68, crag) - 0.42 * line
            } else {
                0.24 + 0.55 * smooth(0.56, 0.68, crag) - 0.14 * line
            };
            k = Ink { l: if y < h + 0.012 { 0.0 } else { l.max(0.05) * (1.0 - haze) + haze }, c: if lit { y - x * 0.8 } else { y + x * 1.1 } };
        }
    }
    // foreground snow, pines, tent
    let g = 0.66 + 0.06 * (x * 2.0 + 1.0).sin();
    if y > g {
        k = Ink { l: 1.0 - 0.5 * smooth(0.10, 0.4, y - g + 0.05 * (x * 7.0).sin()), c: y - 0.05 * (x * 2.0).sin() };
    }
    for i in 0..13 {
        let px = -1.75 + i as f32 * 0.29 + 0.12 * hash(i, 8);
        if px > -0.95 && px < -0.1 {
            continue;
        }
        let s = 0.26 + 0.22 * hash(i, 2);
        let py = 0.72 + 0.1 * hash(i, 4);
        let (dx, dy) = (x - px, (y - py) / s + 1.0);
        if dy > 0.0 && dy < 1.0 {
            let w = s * (0.05 + 0.30 * dy) * (0.55 + 0.45 * (dy * 5.0).rem_euclid(1.0));
            k.flat(dx.abs() - w, 0.06 + 0.8 * smooth(0.0, -w, dx) * smooth(0.5, 0.0, (dy * 5.0).rem_euclid(1.0)), dx + y);
        }
        k.flat(rect(dx, y - py - 0.02, 0.012, 0.03), 0.0, y);
    }
    let (tx, ty) = (x + 0.52, y - 0.80);
    k.put((ty.abs() - 0.0).max(-0.26 - ty).max((tx - 0.12).abs() - 0.30 - ty * 0.62).max(-9.0), 0.35, tx - ty);
    k.put((ty).max(-0.26 - ty).max(tx.abs() - 0.02 - (ty + 0.26) * 0.75), 1.0, tx + ty);
    k.put((ty).max(-0.18 - ty).max(tx.abs() - (ty + 0.18) * 0.38), 0.0, tx);
    k
}

fn city(x: f32, y: f32) -> Ink {
    let water = 0.46;
    let (yy, refl) = if y > water { (water - (y - water) * 1.35 + 0.012 * (y * 90.0).sin(), true) } else { (y, false) };
    let xx = if refl { x + 0.018 * (y * 70.0 + x * 5.0).sin() } else { x };
    let mut k = Ink { l: 0.16 + 0.55 * smooth(-1.0, 0.45, yy), c: yy };
    k.flat(circ(xx + 1.12, yy + 0.58, 0.15), 1.0, yy);
    for (i, &(bx, hw, top, tone)) in [
        (-1.55f32, 0.16f32, -0.05f32, 0.55f32), (-1.22, 0.13, -0.22, 0.5), (-0.62, 0.15, -0.34, 0.5), (0.28, 0.14, -0.30, 0.5), (1.00, 0.17, -0.38, 0.5), (1.6, 0.18, -0.1, 0.5),
        (-0.93, 0.14, -0.06, 0.2), (-0.20, 0.19, -0.50, 0.18), (0.62, 0.15, -0.12, 0.2), (1.32, 0.13, 0.0, 0.18), (-1.8, 0.15, 0.1, 0.2),
    ].iter().enumerate() {
        let near = tone < 0.3;
        let mut hit = |cx: f32, hw: f32, t: f32| {
            let dx = xx - cx;
            if dx.abs() < hw && yy > t && yy < water {
                let side = dx > hw * 0.45;
                let (u, v) = ((dx + hw) / 0.052, (yy - t) / 0.075);
                let win = !side && u.fract() > 0.35 && u.fract() < 0.85 && v.fract() > 0.35 && v.fract() < 0.85 && v > 1.0;
                let lit = hash(u.floor() as i32 + i as i32 * 31, v.floor() as i32) > if near { 0.42 } else { 0.6 };
                let l = if win && lit { 1.0 } else if side { 0.03 } else { tone };
                k = Ink { l: if dx.abs() > hw - 0.009 || yy < t + 0.01 { 0.0 } else { l }, c: xx };
            }
        };
        hit(bx, hw, top);
        if i % 3 == 1 {
            hit(bx, hw * 0.62, top - 0.13);
            hit(bx, hw * 0.30, top - 0.24);
        }
        if i == 7 {
            k.flat(seg(xx, yy, (bx, top - 0.42), (bx, top - 0.2), 0.008), 0.0, yy);
        }
    }
    // the bridge
    let deck = 0.33 - 0.03 * (1.0 - (xx / 1.6).powi(2));
    let cable = |c: f32| { let u = ((xx - c) / 0.78).abs(); if u < 1.0 { deck - 0.03 - 0.50 * u * u } else { 9.0 } };
    let cy = cable(0.0).min(cable(-1.56)).min(cable(1.56));
    if (yy - cy).abs() < 0.013 {
        k = Ink { l: 1.0, c: yy };
    }
    if yy > cy && yy < deck && (xx * 16.0).rem_euclid(1.0) < 0.12 {
        k.l = 0.95;
    }
    if (yy - deck - 0.02).abs() < 0.03 {
        k = Ink { l: if (yy - deck - 0.02).abs() > 0.02 { 0.0 } else { 0.95 }, c: yy };
    }
    for t in [-0.78f32, 0.78] {
        let dx = xx - t;
        k.put(rect(dx, yy - 0.12, 0.085, 0.36).max(-rect(dx, yy + 0.02, 0.036, 0.11)).max(-rect(dx, yy - 0.22, 0.036, 0.06)), 1.0 - 0.6 * smooth(-0.02, 0.08, dx), yy);
        k.put(rect(dx, yy + 0.24, 0.10, 0.02), 0.95, yy);
    }
    if refl {
        let q = (y * 62.0 + (x * 8.0).sin() * 1.6).sin();
        k.l = (k.l * 0.75 + 0.05 + 0.22 * q).clamp(0.0, 1.0);
        k.c = y;
        k.flat((y - water).abs() - 0.012, 0.0, y);
    }
    k
}

fn tea(x: f32, y: f32) -> Ink {
    let mut k = Ink { l: 0.36 + 0.42 * smooth(1.5, 0.0, (x + 0.1).hypot(y + 0.1)), c: x };
    // wallpaper sprigs
    let (u, v) = ((x * 3.2).rem_euclid(1.0) - 0.5, (y * 3.2 + (x * 3.2).floor().rem_euclid(2.0) * 0.5).rem_euclid(1.0) - 0.5);
    let (d, a) = (u.hypot(v), v.atan2(u));
    if d < 0.10 + 0.08 * (a * 5.0).cos() {
        k.l = (k.l + 0.35).min(1.0);
    }
    // table and cloth
    if y > 0.44 {
        let ch = ((x / (0.6 + y) * 5.0).floor() + ((y - 0.44).sqrt() * 9.0).floor()).rem_euclid(2.0);
        k = Ink { l: if ch > 0.5 { 0.96 } else { 0.42 }, c: y };
        k.flat(y - 0.455, 0.0, y);
        // shadow
        let s = (((x - 0.20) / 0.98).powi(2) + ((y - 0.72) / 0.17).powi(2)).sqrt();
        k.l *= 1.0 - 0.8 * smooth(1.05, 0.8, s);
    }
    let el = |cx: f32, cy: f32, rx: f32, ry: f32| ((((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2)).sqrt() - 1.0) * ry;
    // saucer
    k.put(el(-0.05, 0.665, 0.84, 0.17), 0.45, y);
    k.put(el(-0.05, 0.64, 0.84, 0.165), 1.0 - 0.5 * smooth(-0.1, 0.8, x), el(-0.05, 0.64, 0.84, 0.165) * 1.4);
    k.flat(el(-0.05, 0.64, 0.75, 0.140).abs() - 0.005, 0.0, y);
    k.flat(el(-0.02, 0.655, 0.50, 0.085), 0.25, y);
    // handle
    let hd = (((x - 0.50) / 0.27).powi(2) + ((y - 0.10) / 0.24).powi(2)).sqrt();
    k.put(((hd - 0.84).abs() - 0.16) * 0.24, 1.0 - 0.75 * smooth(0.76, 0.96, hd), hd * 0.25);
    // cup
    let t = (y + 0.20) / 0.82;
    let hw = 0.60 * (1.0 - t.clamp(0.0, 1.0).powf(2.6)).powf(0.55) + 0.02;
    let cx = x + 0.05;
    if y > -0.20 && y < 0.60 {
        let q = cx / hw.max(0.21);
        let mut l = cyl(q) * 1.05;
        let c = y + 0.10 * (1.0 - q * q).max(0.0).sqrt();
        // painted band of roses
        let band = c - 0.10;
        if band.abs() > 0.093 && band.abs() < 0.108 {
            l = 0.0;
        } else if band.abs() < 0.093 {
            let g = q.clamp(-1.0, 1.0).asin() * 3.6;
            let (ru, rv) = ((g.rem_euclid(1.0) - 0.5) * 0.19, band);
            let (rd, ra) = (ru.hypot(rv), rv.atan2(ru));
            if rd < 0.058 + 0.008 * (ra * 5.0).cos() {
                l = if (rd * 210.0 + ra).sin() > 0.0 { 0.05 } else { 0.8 * cyl(q) + 0.2 };
            } else if (rv - 0.03 * (g * 6.28).cos()).abs() < 0.012 {
                l = 0.1;
            }
        }
        k.put(cx.abs() - hw.max(0.21), l, c);
    }
    k.put(el(-0.05, -0.20, 0.62, 0.115), 1.0, y);
    k.put(el(-0.05, -0.185, 0.555, 0.088), 0.16 + 0.6 * smooth(-0.1, -0.5, x) * smooth(-0.17, -0.22, y), y);
    // steam
    if y < -0.17 {
        let h = -0.17 - y;
        for (i, s) in [-0.24f32, -0.02, 0.2].into_iter().enumerate() {
            let c = s - 0.05 + 0.11 * h.sqrt() * (h * 7.5 + i as f32 * 1.9).sin();
            let w = 0.018 + 0.06 * h;
            let q = (x - c).abs() / w;
            if q < 1.0 {
                k.l = (k.l + 0.75 * (1.0 - q * q) * smooth(0.85, 0.3, h) * smooth(0.0, 0.08, h)).min(1.0);
            }
        }
    }
    k
}

fn scene(id: usize, x: f32, y: f32) -> Ink {
    match id {
        0 => harbour(x, y),
        1 => railway(x, y),
        2 => heavens(x, y),
        3 => garden(x, y),
        4 => balloon(x, y),
        5 => mountain(x, y),
        6 => city(x, y),
        _ => tea(x, y),
    }
}

/// `w`, `h` in texture pixels, `period` the distance between cut lines, also in pixels.
pub fn pixels(id: usize, mirror: bool, w: usize, h: usize, period: f32) -> Vec<u8> {
    let mut px = vec![255u8; w * h * 4];
    // wide or narrow, always keep the middle 2.9 x 2 of the scene in view
    let s = (2.0 / h as f32).min(3.3 / w as f32).max((2.0 / h as f32).min(2.9 / w as f32));
    let threads = if cfg!(target_arch = "wasm32") { 1 } else { std::thread::available_parallelism().map_or(4, |n| n.get()).min(16) };
    let rows = h.div_ceil(threads);
    let cut = |t: usize, chunk: &mut [u8]| {
        for (i, p) in chunk.chunks_mut(4).enumerate() {
            let (px, py) = ((i % w) as f32, (t * rows + i / w) as f32);
            let mut v = 0.0;
            for (ox, oy) in [(0.25, 0.25), (0.75, 0.75)] {
                let x = (px + ox - w as f32 / 2.0) * if mirror { -s } else { s };
                let y = (py + oy - h as f32 / 2.0) * s;
                let k = scene(id, x, y);
                let dark = 1.0 - k.l.clamp(0.0, 1.0);
                // a hand never cuts quite straight or quite even
                let c = k.c / s + 1.3 * noise(px * 0.02, py * 0.02) * period * 0.5;
                let line = |c: f32, d: f32| {
                    let tri = ((c / period).rem_euclid(1.0) - 0.5).abs() * 2.0;
                    smooth(d + 0.9 / period, d - 0.9 / period, tri)
                };
                let d = dark * 1.02 + 0.10 * (noise(px * 0.15, py * 0.15) - 0.5);
                let mut ink = if dark < 0.05 { 0.0 } else if dark > 0.965 { 1.0 } else { line(c, d.min(0.86)) };
                // cross-hatch the deep shade
                if dark > 0.55 && dark <= 0.965 {
                    ink = f32::max(ink, line((px - py) * 0.75, (dark - 0.55) * 1.1));
                }
                v += ink * 0.5;
            }
            p[0] = (255.0 - v * 229.0) as u8;
            p[1] = (255.0 - v * 231.0) as u8;
            p[2] = (255.0 - v * 233.0) as u8;
        }
    };
    if threads == 1 {
        cut(0, &mut px);
    } else {
        std::thread::scope(|sc| {
            for (t, chunk) in px.chunks_mut(rows * w * 4).enumerate() {
                let cut = &cut;
                sc.spawn(move || cut(t, chunk));
            }
        });
    }
    px
}

pub fn engrave(id: usize, mirror: bool, w: usize, h: usize, period: f32) -> Texture2D {
    let t = Texture2D::from_rgba8(w as u16, h as u16, &pixels(id, mirror, w, h, period));
    t.set_filter(FilterMode::Linear);
    t
}
