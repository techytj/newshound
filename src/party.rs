//! The missing word's letters, and what happens when it is found.
//! Everything that flies is worked out from the time alone, so nothing has to be kept.
use crate::engrave::{noise, smooth};
use crate::pen::{Pen, F};
use macroquad::prelude::*;

/// When things happen, in seconds after the last letter went in.
pub const BURST: f64 = 1.35;
pub const EXTRA: f64 = 6.0;

const GOLD: Color = Color::new(0.98, 0.80, 0.40, 1.0);
const CREAM: Color = Color::new(0.97, 0.93, 0.83, 1.0);

pub const PRAISE: [&str; 6] = ["Nana is so proud of you!", "Sharp as a tack!", "Clever as a fox!", "Nana knew you could do it!", "Bright as a button!", "Give yourself a biscuit!"];

fn dice(i: usize, k: u32) -> f32 {
    let mut z = (i as u32).wrapping_mul(0x9E37_79B9) ^ k.wrapping_mul(0x85EB_CA6B);
    z = (z ^ (z >> 15)).wrapping_mul(0x2C1B_3C6D);
    z = (z ^ (z >> 12)).wrapping_mul(0x297A_2D39);
    ((z ^ (z >> 15)) % 10007) as f32 / 10007.0
}

/// A printer's block, in boxwood or in gold: 0.12 taller than it is wide.
pub fn block_sprite(gold: bool) -> Texture2D {
    const W: usize = 150;
    const H: usize = 168;
    let mut img = Image::gen_image_color(W as u16, H as u16, BLANK);
    let round = |x: f32, y: f32, w: f32, h: f32, r: f32| {
        let q = vec2((x - w / 2.0).abs() - w / 2.0 + r, (y - h / 2.0).abs() - h / 2.0 + r);
        q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - r
    };
    for y in 0..H {
        for x in 0..W {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let a = smooth(0.7, -0.7, round(fx - 1.0, fy - 1.0, W as f32 - 2.0, H as f32 - 2.0, 20.0));
            if a <= 0.0 {
                continue;
            }
            // the face, and below it the front edge of the block
            let face = round(fx - 1.0, fy - 1.0, W as f32 - 2.0, H as f32 - 16.0, 20.0);
            let on = smooth(0.8, -0.8, face);
            let (u, v) = (fx / W as f32, fy / H as f32);
            let mut c = if gold {
                let sheen = 0.5 + 0.5 * ((u * 0.8 + v * 1.5) * 5.2).sin();
                vec3(0.80, 0.53, 0.16).lerp(vec3(1.0, 0.88, 0.52), sheen * 0.75) * (1.05 - 0.16 * v)
            } else {
                let grain = noise(fx * 0.018 + 0.6 * noise(fy * 0.02, 3.0), 7.0) * 0.5 + noise(fx * 0.20 + fy * 0.012, 4.0) * 0.5;
                vec3(0.93, 0.83, 0.64).lerp(vec3(0.84, 0.70, 0.48), grain) * (1.04 - 0.10 * v)
            };
            // light from the upper left catches the rim
            let rim = smooth(-9.0, -1.0, face);
            let lit = if fx + fy < (W + H) as f32 * 0.5 { 0.24 } else { -0.20 };
            c += Vec3::ONE * rim * lit * if gold { 1.2 } else { 0.8 };
            let side = if gold { vec3(0.50, 0.29, 0.07) } else { vec3(0.52, 0.37, 0.21) };
            c = side.lerp(c, on).clamp(Vec3::ZERO, Vec3::ONE);
            img.set_pixel(x as u32, y as u32, Color::new(c.x, c.y, c.z, a));
        }
    }
    let t = Texture2D::from_image(&img);
    t.set_filter(FilterMode::Linear);
    t
}

/// One block with its letter. `flip` turns it over (1 is face on), `cut` as in `Pen::tilted`.
#[allow(clippy::too_many_arguments)]
pub fn block(p: &Pen, t: &Texture2D, ch: char, mid: Vec2, w: f32, cut: f32, rot: f32, flip: f32, lift: f32, gold: bool) {
    let (ww, h) = (w * flip.abs().max(0.04), w * 1.12);
    let put = |at: Vec2, c: Color, grow: f32| {
        let s = vec2(ww + grow, h + grow);
        draw_texture_ex(t, at.x - s.x / 2.0, at.y - s.y / 2.0, c, DrawTextureParams { dest_size: Some(s), rotation: rot, ..Default::default() });
    };
    for i in 0..4 {
        put(mid + vec2(0.03, 0.06) * w * (1.0 + 3.0 * lift), Color::new(0.0, 0.0, 0.0, 0.10), (i as f32 * 0.05 - 0.02) * w * (1.0 + lift));
    }
    put(mid, WHITE, 0.0);
    if flip.abs() < 0.55 {
        return;
    }
    let face = mid - vec2(0.0, w * 0.045);
    let (ink, glint) = if gold { (Color::new(0.30, 0.13, 0.02, 1.0), Color::new(1.0, 0.95, 0.75, 0.65)) } else { (Color::new(0.13, 0.09, 0.06, 1.0), Color::new(1.0, 0.97, 0.88, 0.5)) };
    let s = ch.to_string();
    p.tilted(&s, face + vec2(0.012, 0.018) * w, w * 0.72, cut * 0.72, F::Head, glint, rot);
    p.tilted(&s, face, w * 0.72, cut * 0.72, F::Head, ink, rot);
}

/// Where each letter of the winning word hangs: middle, width, angle.
pub fn banner(i: usize, n: usize, t: f32, sw: f32, sh: f32) -> (Vec2, f32, f32) {
    let w = (sw * 0.93 / (n as f32 * 1.07)).min(sh * 0.22).min(150.0);
    let k = i as f32 - (n as f32 - 1.0) / 2.0;
    let arch = k * k / (n as f32 * n as f32 / 4.0) * w * 0.55;
    let bob = (t * 2.6 + i as f32 * 0.6).sin() * w * 0.045;
    (vec2(sw / 2.0 + k * w * 1.07, sh * 0.42 + arch + bob), w, k / n as f32 * 0.24)
}

/// A paper ribbon with folded ends that unrolls from the middle.
fn ribbon(p: &Pen, text: &str, mid: Vec2, size: f32, f: F, red: bool, k: f32) {
    if k <= 0.0 {
        return;
    }
    let e = 1.0 + 2.0 * (k - 1.0).powi(3) + 1.0 * (k - 1.0).powi(2);
    let (hw, hh) = ((p.w(text, size, f) / 2.0 + size * 0.75) * e, size * 0.80);
    let (face, tail, fold, ink) = if red {
        (Color::new(0.74, 0.11, 0.09, 1.0), Color::new(0.55, 0.07, 0.06, 1.0), Color::new(0.28, 0.02, 0.02, 1.0), CREAM)
    } else {
        (Color::new(0.96, 0.92, 0.82, 1.0), Color::new(0.80, 0.72, 0.56, 1.0), Color::new(0.38, 0.29, 0.18, 1.0), Color::new(0.13, 0.08, 0.06, 1.0))
    };
    for i in 0..4 {
        let g = i as f32 * size * 0.07;
        draw_rectangle(mid.x - hw - g, mid.y - hh + size * 0.16 - g, 2.0 * (hw + g), 2.0 * (hh + g), Color::new(0.0, 0.0, 0.0, 0.09));
    }
    let (out, drop) = (size * 0.75, size * 0.30);
    for d in [-1.0f32, 1.0] {
        let (x0, x1) = (mid.x + d * (hw - size * 0.5), mid.x + d * (hw + out));
        let (y0, y1) = (mid.y - hh + drop, mid.y + hh + drop);
        let notch = vec2(x1 - d * size * 0.45, (y0 + y1) / 2.0);
        draw_triangle(vec2(x0, y0), vec2(x1, y0), notch, tail);
        draw_triangle(vec2(x0, y1), vec2(x1, y1), notch, tail);
        draw_triangle(vec2(x0, y0), vec2(x0, y1), notch, tail);
        draw_triangle(vec2(mid.x + d * hw, mid.y + hh), vec2(x0, mid.y + hh), vec2(x0, y1), fold);
    }
    draw_rectangle(mid.x - hw, mid.y - hh, 2.0 * hw, 2.0 * hh, face);
    let i = size * 0.11;
    for y in [mid.y - hh + i, mid.y + hh - i] {
        draw_line(mid.x - hw, y, mid.x + hw, y, (size * 0.035).max(1.0), Color { a: 0.55, ..ink });
    }
    if k > 0.55 {
        p.tilted(text, mid, size, size, f, Color { a: ((k - 0.55) / 0.3).min(1.0), ..ink }, 0.0);
    }
}

pub fn words(p: &Pen, t: f32, sw: f32, sh: f32, praise: &str, w: f32) {
    let mid = sh * 0.42;
    let k = |from: f32| ((t - from) / 0.45).clamp(0.0, 1.0);
    let top = p.fit("The missing word is", sw * 0.62, (sh * 0.042).clamp(15.0, 30.0), F::Ital);
    ribbon(p, "The missing word is", vec2(sw / 2.0, mid - w * 0.66 - top * 2.0), top, F::Ital, true, k(0.45));
    let big = p.fit(praise, sw * 0.76, (sh * 0.085).clamp(22.0, 62.0), F::Head);
    ribbon(p, praise, vec2(sw / 2.0, mid + w * 1.15 + big * 1.35), big, F::Head, false, k(1.0));
}

/// When each rocket goes off, on the same clock as `fireworks`.
pub fn bang(i: usize) -> f32 {
    0.30 + i as f32 * 0.40 + 0.22 * dice(i, 1)
}
pub const ROCKETS: usize = 13;

pub fn fireworks(t: f32, sw: f32, sh: f32, seed: u32) {
    let big = sw.min(sh);
    for i in 0..ROCKETS {
        let a = t - bang(i);
        if !(-0.55..1.9).contains(&a) {
            continue;
        }
        let side = if i % 2 == 0 { 0.06 + 0.34 * dice(i, seed) } else { 0.60 + 0.34 * dice(i, seed) };
        // where there is dark sky: along the top, and below the letters on a tall screen
        let tall = sh > sw * 1.1 && i % 3 == 1;
        let c = vec2(sw * side, sh * if tall { 0.68 + 0.18 * dice(i, seed + 1) } else { 0.08 + 0.20 * dice(i, seed + 1) });
        let hue = [GOLD, CREAM, Color::new(1.0, 0.62, 0.52, 1.0), Color::new(0.62, 0.84, 1.0, 1.0), GOLD][(dice(i, seed + 2) * 5.0) as usize % 5];
        if a < 0.0 {
            // on its way up
            let y = |a: f32| c.y + (sh - c.y) * (a / 0.55).powi(2);
            for k in 0..6 {
                let q = a - k as f32 * 0.018;
                draw_circle(c.x + (q * 40.0).sin() * 2.0, y(q.max(-0.55)), 2.4 - 0.3 * k as f32, Color { a: 0.9 - 0.14 * k as f32, ..GOLD });
            }
            continue;
        }
        let reach = big * (0.27 + 0.14 * dice(i, seed + 3));
        let fade = (1.0 - a / 1.9).powf(1.3);
        if a < 0.12 {
            draw_circle(c.x, c.y, reach * 0.35 * (a / 0.12), Color { a: 0.5 * (1.0 - a / 0.12), ..CREAM });
        }
        for j in 0..52 {
            let ang = j as f32 / 52.0 * std::f32::consts::TAU + dice(i, 9);
            let far = reach * if j % 2 == 0 { 0.92 + 0.10 * dice(j, 5) } else { 0.50 + 0.12 * dice(j, 6) };
            let at = |a: f32| c + Vec2::from_angle(ang) * far * (1.0 - (-3.0 * a).exp()) + vec2(0.0, big * 0.10 * a * a);
            let (p, q) = (at((a - 0.10).max(0.0)), at(a));
            let twinkle = if a > 0.9 { 0.45 + 0.55 * (a * 38.0 + j as f32 * 2.1).sin().abs() } else { 1.0 };
            let col = if j % 2 == 0 { hue } else { CREAM };
            draw_line(p.x, p.y, q.x, q.y, (big * 0.0062).clamp(2.2, 6.0), Color { a: fade * twinkle, ..col });
            draw_circle(q.x, q.y, (big * 0.0050).clamp(1.8, 4.6), Color { a: fade * twinkle, ..CREAM });
        }
    }
}

/// Two cannons of cut paper from the bottom corners.
pub fn confetti(t: f32, sw: f32, sh: f32, seed: u32) {
    if !(0.0..11.0).contains(&t) {
        return;
    }
    let k = (sh / 800.0).clamp(0.55, 1.6);
    let colours = [Color::new(0.80, 0.13, 0.11, 1.0), GOLD, CREAM, Color::new(0.20, 0.40, 0.74, 1.0), Color::new(0.94, 0.90, 0.80, 1.0), Color::new(0.90, 0.62, 0.20, 1.0)];
    for i in 0..190 {
        let a = t - dice(i, seed) * 0.35;
        if a < 0.0 {
            continue;
        }
        let left = i % 2 == 0;
        let up = sh * (1.1 + 1.5 * dice(i, seed + 1));
        let across = sw * (0.05 + 1.35 * dice(i, seed + 2)) * if left { 1.0 } else { -1.0 };
        let slow = 1.0 - (-1.9 * a).exp();
        let fall = k * (70.0 + 110.0 * dice(i, seed + 3));
        let x = if left { -10.0 } else { sw + 10.0 } + across * slow / 1.35 + (a * (1.6 + 2.0 * dice(i, 4)) + i as f32).sin() * 22.0 * k * slow;
        let y = sh + 10.0 - up * slow * 0.62 + fall * a + 34.0 * k * a * a * 0.5;
        if y > sh + 24.0 || y < -60.0 {
            continue;
        }
        let spin = a * (3.0 + 6.0 * dice(i, 5)) + i as f32;
        let (w, h) = (k * (7.0 + 6.0 * dice(i, 6)), k * (9.0 + 9.0 * dice(i, 7)));
        let c = colours[(dice(i, 8) * 6.0) as usize % 6];
        let shade = 0.72 + 0.28 * spin.cos().abs();
        draw_rectangle_ex(x, y, w, h * spin.cos().abs().max(0.10), DrawRectangleParams { offset: vec2(0.5, 0.5), rotation: a * (dice(i, 9) - 0.5) * 7.0, color: Color::new(c.r * shade, c.g * shade, c.b * shade, 1.0) });
    }
}

/// The rubber stamp on the special edition, for the red layer of the sheet.
pub fn stamp(p: &Pen, mid: Vec2, r: f32, c: Color) {
    let n = 28;
    for i in 0..n {
        let q = mid + Vec2::from_angle(i as f32 / n as f32 * std::f32::consts::TAU) * r * 0.93;
        draw_circle(q.x, q.y, r * 0.105, c);
    }
    draw_poly(mid.x, mid.y, 60, r * 0.95, 0.0, c);
    draw_poly(mid.x, mid.y, 60, r * 0.83, 0.0, WHITE);
    draw_poly(mid.x, mid.y, 60, r * 0.78, 0.0, c);
    let turn = Vec2::from_angle(-0.20);
    p.tilted("Nana's", mid + turn.rotate(vec2(0.0, -r * 0.20)), r * 0.42, r * 0.42, F::Black, WHITE, -0.20);
    p.tilted("CLEVER ONE", mid + turn.rotate(vec2(0.0, r * 0.16)), r * 0.215, r * 0.215, F::Bold, WHITE, -0.20);
    for k in [-1.0, 0.0, 1.0f32] {
        let q = mid + turn.rotate(vec2(k * r * 0.24, r * 0.46));
        star(q, r * 0.095, WHITE);
    }
}

fn star(c: Vec2, r: f32, col: Color) {
    let at = |i: usize| c + Vec2::from_angle(i as f32 * std::f32::consts::PI / 5.0 - std::f32::consts::FRAC_PI_2 - 0.20) * if i % 2 == 0 { r } else { r * 0.42 };
    for i in 0..10 {
        draw_triangle(c, at(i), at(i + 1), col);
    }
}
