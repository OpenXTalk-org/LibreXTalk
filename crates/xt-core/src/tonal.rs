//! libreXTalk's own tonal brushes (PNT-29, maintainer 2026-12-23): twelve
//! brushes whose pixels are partly covered, so a stroke has texture, made
//! here in code from simple shapes and a hashed noise. No outside art or
//! code was used (CLEANROOM.md, "original").
//!
//! They are numbered 210001 to 210012. The MetaCard Guide tells authors to
//! give their own brush images six-digit ids, so a stack's images stay out
//! of the way of the built-in numbers; these follow that advice. An image
//! with one of these ids comes first, as any image brush does.

/// The first tonal brush's number.
pub const FIRST: i64 = 210_001;

/// Their names, in number order, as the dictionary lists them.
pub const NAMES: [&str; 12] = [
    "chalk",
    "charcoal",
    "bristle fan",
    "splatter",
    "stipple",
    "halftone dot",
    "soft round",
    "grass",
    "leaf",
    "star",
    "hatching",
    "cloud",
];

/// A tonal brush: a square of `size` pixels, each covered 0.0 to 1.0,
/// row by row. Its middle is the mouse.
#[derive(Debug, Clone, PartialEq)]
pub struct Tone {
    pub size: usize,
    pub cover: Vec<f32>,
}

impl Tone {
    /// The pixels it covers at all, as offsets from the middle with how
    /// much, as the paint tools stamp them.
    pub fn offsets(&self) -> Vec<(i64, i64, f32)> {
        let mid = (self.size / 2) as i64;
        let mut out = Vec::new();
        for y in 0..self.size {
            for x in 0..self.size {
                let c = self.cover[y * self.size + x];
                if c > 0.0 {
                    out.push((x as i64 - mid, y as i64 - mid, c));
                }
            }
        }
        out
    }
}

/// Whether `number` is one of the tonal brushes.
pub fn is_tonal(number: i64) -> bool {
    (FIRST..FIRST + NAMES.len() as i64).contains(&number)
}

/// Tonal brush `number` (210001 to 210012), or `None`.
pub fn brush(number: i64) -> Option<Tone> {
    if !is_tonal(number) {
        return None;
    }
    let n = (number - FIRST) as usize;
    let size = [24, 24, 32, 32, 24, 24, 24, 32, 24, 24, 24, 32][n];
    let c = size as f64 / 2.0;
    let cover: Vec<f32> = (0..size * size)
        .map(|i| {
            let (x, y) = ((i % size) as f64 + 0.5, (i / size) as f64 + 0.5);
            let (dx, dy) = (x - c, y - c);
            let d = dx.hypot(dy);
            let v = match n {
                0 => chalk(x, y, d, c),
                1 => charcoal(x, y, dx, dy, d, c),
                2 => smooth(|sx, sy| bristles(sx - c, sy - c, c), x, y),
                3 => splatter(x, y, c),
                4 => stipple(x, y, d, c),
                5 => halftone(dx, dy, c),
                6 => (-(d * d) / (2.0 * (c / 2.2).powi(2))).exp() * edge(d, c),
                7 => smooth(|sx, sy| grass(sx - c, sy - c, c), x, y),
                8 => leaf(dx, dy, c),
                9 => smooth(|sx, sy| star(sx - c, sy - c, c), x, y) * 0.9,
                10 => hatching(x, y, d, c),
                _ => cloud(x, y, c),
            };
            v.clamp(0.0, 1.0) as f32
        })
        .collect();
    Some(Tone { size, cover })
}

/// A number 0 to 1 that looks random but is always the same for the same
/// place and seed: an integer hash, so the brushes are the same everywhere.
fn noise(x: i64, y: i64, seed: u32) -> f64 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343)
        ^ (y as u32).wrapping_mul(0xd816_3841)
        ^ seed.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h % 10_000) as f64 / 10_000.0
}

/// 1 inside the circle of radius `c`, fading over its last pixel.
fn edge(d: f64, c: f64) -> f64 {
    (c - d).clamp(0.0, 1.0)
}

/// How much of a pixel a shape covers, from 4 by 4 points in it, so
/// shapes' edges are smooth.
fn smooth(inside: impl Fn(f64, f64) -> bool, x: f64, y: f64) -> f64 {
    let mut n = 0;
    for j in 0..4 {
        for i in 0..4 {
            let (sx, sy) = (
                x - 0.5 + (i as f64 + 0.5) / 4.0,
                y - 0.5 + (j as f64 + 0.5) / 4.0,
            );
            if inside(sx, sy) {
                n += 1;
            }
        }
    }
    n as f64 / 16.0
}

/// Chalk: a round dab with grains missing and the rest partly covered.
fn chalk(x: f64, y: f64, d: f64, c: f64) -> f64 {
    let g = noise(x as i64, y as i64, 1);
    let grain = if g < 0.35 { 0.0 } else { 0.35 + 0.6 * g };
    grain * edge(d, c - 1.0)
}

/// Charcoal: dark streaks across, with a rough edge.
fn charcoal(x: f64, y: f64, dx: f64, dy: f64, d: f64, c: f64) -> f64 {
    let angle = dy.atan2(dx);
    let rough = c - 1.5 - 2.5 * noise((angle * 6.0) as i64, 0, 2);
    let streak = 0.45 + 0.5 * noise(x as i64 / 3, y as i64, 3);
    streak * edge(d, rough)
}

/// A fan of bristles from the bottom middle.
fn bristles(dx: f64, dy: f64, c: f64) -> bool {
    let (fx, fy) = (dx, dy - c + 2.0);
    let r = fx.hypot(fy);
    if r > 2.0 * c - 4.0 || fy > 0.0 {
        return false;
    }
    let a = fx.atan2(-fy);
    if a.abs() > 0.9 {
        return false;
    }
    // Nine bristles, each a thin ray.
    let k = (a / 0.2).round();
    (a - k * 0.2).abs() * r < 0.7
}

/// Splatter: drops of different sizes scattered about the middle.
fn splatter(x: f64, y: f64, c: f64) -> f64 {
    let mut v: f64 = 0.0;
    for i in 0..14 {
        let ang = noise(i, 0, 4) * std::f64::consts::TAU;
        let dist = noise(i, 1, 4).sqrt() * (c - 4.0);
        let r = 1.0 + 2.5 * noise(i, 2, 4);
        let (px, py) = (c + dist * ang.cos(), c + dist * ang.sin());
        let d = (x - px).hypot(y - py);
        v = v.max((r + 0.5 - d).clamp(0.0, 1.0) * (0.6 + 0.4 * noise(i, 3, 4)));
    }
    v
}

/// Stipple: scattered dots, darker in the middle.
fn stipple(x: f64, y: f64, d: f64, c: f64) -> f64 {
    let n = noise(x as i64, y as i64, 5);
    if n < 0.8 {
        return 0.0;
    }
    (0.5 + 0.5 * (1.0 - d / c)) * edge(d, c - 1.0)
}

/// A halftone dot: a grid of dots, larger in the middle.
fn halftone(dx: f64, dy: f64, c: f64) -> f64 {
    let cell = 4.0;
    let (gx, gy) = ((dx / cell).round() * cell, (dy / cell).round() * cell);
    let r = 1.9 * (1.0 - gx.hypot(gy) / (c + 2.0)).max(0.0);
    (r + 0.5 - (dx - gx).hypot(dy - gy)).clamp(0.0, 1.0) * 0.9
}

/// Grass: a few blades up from the bottom, bending, thinner at the tip.
fn grass(dx: f64, dy: f64, c: f64) -> bool {
    (0..7).any(|i| {
        let base = -c + 4.0 + i as f64 * (2.0 * c - 8.0) / 6.0;
        let height = c * (1.2 + 0.7 * noise(i, 0, 6));
        let t = (c - 1.0 - dy) / height;
        if !(0.0..=1.0).contains(&t) {
            return false;
        }
        let lean = (noise(i, 1, 6) - 0.5) * 8.0;
        let x = base + lean * t * t;
        (dx - x).abs() < 1.4 * (1.0 - t) + 0.3
    })
}

/// A leaf: an oval turned 45 degrees, lighter along its vein.
fn leaf(dx: f64, dy: f64, c: f64) -> f64 {
    let s = std::f64::consts::FRAC_1_SQRT_2;
    let (u, v) = ((dx + dy) * s, (dy - dx) * s);
    let (a, b) = (c - 1.0, (c - 1.0) * 0.45);
    let k = (u / a).powi(2) + (v / b).powi(2);
    if k > 1.0 {
        return ((1.0 - k) * b + 1.0).clamp(0.0, 1.0) * 0.85;
    }
    if v.abs() < 0.6 {
        0.45
    } else {
        0.85
    }
}

/// A five-pointed star.
fn star(dx: f64, dy: f64, c: f64) -> bool {
    let r = dx.hypot(dy);
    let a = dy.atan2(dx) + std::f64::consts::FRAC_PI_2;
    let sector = std::f64::consts::TAU / 5.0;
    let t = (a.rem_euclid(sector) / sector - 0.5).abs() * 2.0;
    // From the inner radius at t = 1 to the point at t = 0.
    let outer = c - 1.0;
    let inner = outer * 0.42;
    r <= inner + (outer - inner) * (1.0 - t)
}

/// Hatching: diagonal lines in a round dab.
fn hatching(x: f64, y: f64, d: f64, c: f64) -> f64 {
    let s = (x + y).rem_euclid(5.0);
    let line = (1.2 - (s - 2.5).abs()).clamp(0.0, 1.0);
    line * 0.8 * edge(d, c - 1.0)
}

/// A cloud: soft round puffs.
fn cloud(x: f64, y: f64, c: f64) -> f64 {
    let puffs = [
        (0.0, 0.2, 0.55),
        (-0.45, 0.3, 0.4),
        (0.45, 0.3, 0.42),
        (-0.2, -0.2, 0.45),
        (0.25, -0.15, 0.4),
    ];
    let mut v: f64 = 0.0;
    for &(px, py, r) in &puffs {
        let (cx, cy, r) = (c + px * c, c + py * c, r * c);
        let d = (x - cx).hypot(y - cy) / r;
        v = v.max((1.0 - d * d).max(0.0));
    }
    v * (0.55 + 0.3 * noise(x as i64 / 2, y as i64 / 2, 7))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_are_twelve_and_each_is_partly_covered() {
        for (i, name) in NAMES.iter().enumerate() {
            let tone = brush(FIRST + i as i64).expect(name);
            assert_eq!(tone.cover.len(), tone.size * tone.size, "{name}");
            let partly = tone.cover.iter().filter(|&&c| c > 0.0 && c < 1.0).count();
            assert!(partly > 0, "{name} has pixels between clear and whole");
            assert!(!tone.offsets().is_empty(), "{name} covers something");
        }
        assert!(brush(FIRST - 1).is_none());
        assert!(brush(FIRST + 12).is_none());
    }

    #[test]
    fn they_are_the_same_every_time() {
        assert_eq!(brush(FIRST), brush(FIRST));
        assert_ne!(brush(FIRST), brush(FIRST + 1));
    }
}
