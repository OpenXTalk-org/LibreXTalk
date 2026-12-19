//! Pictures with few colors (IMG-12): a palette made from a picture, and a
//! picture matched to a palette, for GIF files and `export ... with
//! palette`.

use std::collections::HashMap;
use xt_core::Pixels;

type Rgb = [u8; 3];

/// Which colors a picture may keep.
pub enum Palette {
    /// A fixed set that covers all colors evenly.
    Standard,
    /// The best colors for the picture, at most this many.
    Best(usize),
    /// These, at most 256.
    These(Vec<Rgb>),
}

/// A picture whose pixels are places in a list of colors.
pub struct Indexed {
    pub colors: Vec<Rgb>,
    pub pixels: Vec<u8>,
    /// The place that stands for clear pixels.
    pub clear: Option<u8>,
}

/// Half clear or more counts as clear: a palette has no partly clear pixels.
fn is_clear(px: &[u8; 4]) -> bool {
    px[3] < 128
}

/// Match a picture to a palette. Clear pixels take one of the 256 places.
pub fn index(p: &Pixels, palette: &Palette) -> Indexed {
    let rgba = p.rgba.as_chunks::<4>().0;
    let has_clear = rgba.iter().any(is_clear);
    let most = if has_clear { 255 } else { 256 };
    let mut colors = match palette {
        Palette::Standard => standard(),
        Palette::Best(n) => {
            let n = (*n).clamp(1, 256);
            let n = if has_clear { (n - 1).max(1) } else { n };
            best(rgba, n)
        }
        Palette::These(list) => list.clone(),
    };
    colors.truncate(most);
    if colors.is_empty() {
        colors.push([0, 0, 0]);
    }
    let clear = has_clear.then(|| {
        colors.push([0, 0, 0]);
        (colors.len() - 1) as u8
    });
    let choices = &colors[..colors.len() - usize::from(has_clear)];
    // Each color is looked up once, however many pixels have it.
    let mut known: HashMap<Rgb, u8> = HashMap::new();
    let pixels = rgba
        .iter()
        .map(|px| match clear {
            Some(place) if is_clear(px) => place,
            _ => {
                let c = [px[0], px[1], px[2]];
                *known.entry(c).or_insert_with(|| nearest(choices, c))
            }
        })
        .collect();
    Indexed {
        colors,
        pixels,
        clear,
    }
}

impl Indexed {
    /// The pixels again, with only the palette's colors.
    pub fn to_pixels(&self, width: usize, height: usize) -> Pixels {
        let mut p = Pixels::new(width, height);
        for (px, &i) in p.rgba.as_chunks_mut::<4>().0.iter_mut().zip(&self.pixels) {
            if Some(i) != self.clear {
                let [r, g, b] = self.colors[i as usize];
                *px = [r, g, b, 255];
            }
        }
        p
    }
}

/// The place of the color nearest to this one; the first of equals.
fn nearest(colors: &[Rgb], c: Rgb) -> u8 {
    let away = |o: &Rgb| -> i32 {
        (0..3)
            .map(|i| (i32::from(o[i]) - i32::from(c[i])).pow(2))
            .sum()
    };
    let best = (0..colors.len()).min_by_key(|&i| away(&colors[i]));
    best.unwrap_or(0) as u8
}

/// 216 colors, six steps each of red, green, and blue, and 40 grays.
fn standard() -> Vec<Rgb> {
    let mut colors = Vec::with_capacity(256);
    for r in 0..6 {
        for g in 0..6 {
            for b in 0..6 {
                colors.push([r * 51, g * 51, b * 51]);
            }
        }
    }
    colors.extend((1..=40u32).map(|i| [(i * 255 / 41) as u8; 3]));
    colors
}

/// The best `n` colors for these pixels: all of them when there are no
/// more, in the order they appear; else by cutting the box of colors in two
/// until there are `n` boxes ("median cut", Heckbert 1982), each of which
/// gives its average.
fn best(rgba: &[[u8; 4]], n: usize) -> Vec<Rgb> {
    let mut seen: HashMap<Rgb, ()> = HashMap::new();
    let mut order = Vec::new();
    for px in rgba.iter().filter(|px| !is_clear(px)) {
        let c = [px[0], px[1], px[2]];
        if seen.insert(c, ()).is_none() {
            order.push(c);
            if order.len() > n {
                break;
            }
        }
    }
    if order.len() <= n {
        return order;
    }
    // Colors are gathered 8 steps at a time: 32,768 at most, however large
    // the picture. Each has its pixels' number and the sum of their colors.
    let mut groups: HashMap<u16, (u64, [u64; 3])> = HashMap::new();
    for px in rgba.iter().filter(|px| !is_clear(px)) {
        let key = u16::from(px[0] >> 3) << 10 | u16::from(px[1] >> 3) << 5 | u16::from(px[2] >> 3);
        let group = groups.entry(key).or_default();
        group.0 += 1;
        for i in 0..3 {
            group.1[i] += u64::from(px[i]);
        }
    }
    let mut groups: Vec<(u16, (u64, [u64; 3]))> = groups.into_iter().collect();
    // The same picture always gives the same palette.
    groups.sort_unstable_by_key(|g| g.0);
    let mean = |g: &(u64, [u64; 3]), i: usize| g.1[i] / g.0;
    let mut boxes: Vec<Vec<(u64, [u64; 3])>> = vec![groups.into_iter().map(|g| g.1).collect()];
    while boxes.len() < n {
        // The box with the most to gain: wide, and with many pixels.
        let widest = |b: &[(u64, [u64; 3])]| {
            (0..3)
                .map(|i| {
                    let all = || b.iter().map(|g| mean(g, i));
                    (all().max().unwrap_or(0) - all().min().unwrap_or(0), i)
                })
                .max_by_key(|w| w.0)
                .unwrap_or((0, 0))
        };
        let pixels = |b: &[(u64, [u64; 3])]| b.iter().map(|g| g.0).sum::<u64>();
        let next = (0..boxes.len())
            .filter(|&i| boxes[i].len() > 1)
            .max_by_key(|&i| widest(&boxes[i]).0 * pixels(&boxes[i]));
        let Some(next) = next else {
            break;
        };
        let mut cut = boxes.swap_remove(next);
        let (_, side) = widest(&cut);
        cut.sort_by_key(|g| mean(g, side));
        let half = pixels(&cut) / 2;
        let mut so_far = 0;
        let at = cut.iter().position(|g| {
            so_far += g.0;
            so_far > half
        });
        // At least one color on each side.
        let rest = cut.split_off(at.unwrap_or(1).clamp(1, cut.len() - 1));
        boxes.push(cut);
        boxes.push(rest);
    }
    boxes
        .iter()
        .map(|b| {
            let pixels: u64 = b.iter().map(|g| g.0).sum();
            [0, 1, 2].map(|i| (b.iter().map(|g| g.1[i]).sum::<u64>() / pixels.max(1)) as u8)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gradient() -> Pixels {
        let mut p = Pixels::new(64, 32);
        for y in 0..32 {
            for x in 0..64 {
                p.set(x, y, [x as u8 * 4, y as u8 * 8, 128, 255]);
            }
        }
        p
    }

    #[test]
    fn few_colors_are_kept_exactly_and_many_are_cut_to_the_number() {
        let p = gradient();
        for n in [1, 2, 16, 200, 256] {
            let made = index(&p, &Palette::Best(n));
            assert_eq!(made.colors.len(), n);
            assert!(made.pixels.iter().all(|&i| usize::from(i) < n));
        }
        let few = index(&p, &Palette::Best(4)).to_pixels(64, 32);
        assert_eq!(index(&few, &Palette::Best(256)).colors.len(), 4);
        assert_eq!(
            index(&few, &Palette::Best(256)).to_pixels(64, 32).rgba,
            few.rgba
        );
    }

    #[test]
    fn clear_pixels_take_one_place() {
        let mut p = gradient();
        p.set(0, 0, [9, 9, 9, 0]);
        let made = index(&p, &Palette::Best(256));
        assert_eq!((made.colors.len(), made.clear), (256, Some(255)));
        let list = vec![[255, 0, 0]; 256];
        let made = index(&p, &Palette::These(list));
        assert_eq!((made.colors.len(), made.clear), (256, Some(255)));
        assert_eq!(made.to_pixels(64, 32).get(0, 0)[3], 0);
        assert_eq!(made.to_pixels(64, 32).get(1, 0), [255, 0, 0, 255]);
        assert_eq!(standard().len(), 256);
    }
}
