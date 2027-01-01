//! Pictures in pure black and pure white, drawn in an object's own colors
//! (TWO-1 to TWO-3).
//!
//! Line art from the black-and-white days is ink on paper: its black is the
//! foreground color and its white the background color, so it suits a dark
//! look and a button's own colors. Only what is drawn changes, never the
//! picture an image holds. One gray, one color, or a gradient, and a picture
//! isn't line art: these functions then give `None`, and it is drawn as it is.

use crate::paint::Pixels;

/// Anything that colors in a way this doesn't follow, or that isn't a
/// drawing: a picture inside it, a moving color, a mask's brightness.
const NOT_LINE_ART: [&str; 12] = [
    "<image",
    "<foreignobject",
    "<lineargradient",
    "<radialgradient",
    "<pattern",
    "<filter",
    "<mask",
    "<animate",
    "<set",
    "<script",
    "<!entity",
    "@import",
];

/// The properties of SVG that hold a color.
const PAINTS: [&str; 3] = ["fill", "stroke", "color"];

/// Those that make black and white gray, unless they are 1 or 0.
const OPACITIES: [&str; 3] = ["opacity", "fill-opacity", "stroke-opacity"];

/// A color of line art: `Some(true)` black, `Some(false)` white.
fn black_or_white(color: &str) -> Option<bool> {
    let color: String = color.to_lowercase().split_whitespace().collect();
    match color.as_str() {
        "black" | "#000" | "#000000" | "rgb(0,0,0)" | "currentcolor" => Some(true),
        "white" | "#fff" | "#ffffff" | "rgb(255,255,255)" => Some(false),
        _ => None,
    }
}

/// An SVG picture with its black as `fore` and its white as `back`, both
/// written as SVG writes colors; `None` if it has anything but those.
pub fn svg(text: &str, fore: &str, back: &str) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    if NOT_LINE_ART.iter().any(|t| lower.contains(t)) {
        return None;
    }
    let mut out = String::with_capacity(text.len() + 64);
    let mut rest = text;
    let (mut in_style, mut rooted) = (false, false);
    while let Some(at) = rest.find('<') {
        // Text between tags: colors are there only in a style sheet.
        let (before, tag) = rest.split_at(at);
        if in_style {
            out.push_str(&recolored(before, fore, back)?);
        } else {
            out.push_str(before);
        }
        if let Some(special) = ["<!--", "<![CDATA["].iter().find(|s| tag.starts_with(**s)) {
            let close = if *special == "<!--" { "-->" } else { "]]>" };
            let end = tag.find(close)? + close.len();
            if in_style {
                out.push_str(&recolored(&tag[..end], fore, back)?);
            } else {
                out.push_str(&tag[..end]);
            }
            rest = &tag[end..];
            continue;
        }
        let end = tag_end(tag)?;
        let whole = &tag[..end];
        let name = whole[1..]
            .split(|c: char| c.is_whitespace() || c == '>')
            .next()?
            .to_ascii_lowercase();
        in_style = name == "style" && !whole.ends_with("/>");
        let mut drawn = recolored(whole, fore, back)?;
        // What says no color is black, from the root on down.
        if name == "svg" && !rooted {
            rooted = true;
            if value_of(whole, "fill").is_none() {
                drawn.insert_str("<svg".len(), &format!(" fill=\"{fore}\""));
            }
        }
        out.push_str(&drawn);
        rest = &tag[end..];
    }
    out.push_str(rest);
    rooted.then_some(out)
}

/// Just past the `>` that ends this tag, not one inside quotes.
fn tag_end(tag: &str) -> Option<usize> {
    let mut quote = None;
    for (i, c) in tag.char_indices() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if c == '"' || c == '\'' => quote = Some(c),
            None if c == '>' => return Some(i + 1),
            None => {}
        }
    }
    None
}

/// Is a name in this place a whole one, not the end of `data-fill`?
fn starts_a_name(text: &str, at: usize) -> bool {
    !text[..at]
        .chars()
        .next_back()
        .is_some_and(|c| c.is_alphanumeric() || c == '-' || c == '_' || c == ':')
}

/// The value of the attribute or style property `name` that starts at `at`:
/// where it is in `text`. Handles `fill="red"`, `fill: red;`, and
/// `style="fill:red"`.
fn value_at(text: &str, at: usize, name: &str) -> Option<(usize, usize)> {
    let after = &text[at + name.len()..];
    let gap = after.len() - after.trim_start().len();
    let sign = after[gap..].chars().next().filter(|c| "=:".contains(*c))?;
    let from = at + name.len() + gap + 1;
    let from = from + (text[from..].len() - text[from..].trim_start().len());
    if sign == '=' {
        let quote = text[from..].chars().next().filter(|c| "\"'".contains(*c))?;
        let end = text[from + 1..].find(quote)?;
        return Some((from + 1, from + 1 + end));
    }
    let end = text[from..]
        .find(|c: char| ";}\"'<".contains(c))
        .unwrap_or(text.len() - from);
    Some((from, from + end))
}

/// Where each value of the property `name` is in `text`.
fn values<'a>(text: &'a str, name: &'a str) -> impl Iterator<Item = (usize, usize)> + 'a {
    text.match_indices(name)
        .filter(|(at, _)| starts_a_name(text, *at))
        .filter_map(move |(at, _)| value_at(text, at, name))
}

fn value_of<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let found = values(text, name).next()?;
    Some(&text[found.0..found.1])
}

/// A tag or a style sheet with its colors changed.
fn recolored(text: &str, fore: &str, back: &str) -> Option<String> {
    for name in OPACITIES {
        for (a, b) in values(text, name) {
            let n: f64 = text[a..b].trim().parse().ok()?;
            if n != 0.0 && n != 1.0 {
                return None;
            }
        }
    }
    let mut changes = Vec::new();
    for name in PAINTS {
        for (a, b) in values(text, name) {
            let value = text[a..b].trim_end_matches("!important").trim();
            if ["none", "inherit", "transparent", ""]
                .iter()
                .any(|v| value.eq_ignore_ascii_case(v))
            {
                continue;
            }
            changes.push((a, a + value.len(), black_or_white(value)?));
        }
    }
    changes.sort_unstable();
    let mut out = String::with_capacity(text.len());
    let mut done = 0;
    for (a, b, black) in changes {
        out.push_str(&text[done..a]);
        out.push_str(if black { fore } else { back });
        done = b;
    }
    out.push_str(&text[done..]);
    Some(out)
}

/// Is every pixel that shows pure black or pure white? An edge that is
/// partly clear keeps its clearness, so smooth line art counts.
pub fn is_two_color(pixels: &Pixels) -> bool {
    let mut shows = false;
    let line_art = pixels.rgba.as_chunks::<4>().0.iter().all(|p| match p {
        [_, _, _, 0] => true,
        [0, 0, 0, _] | [255, 255, 255, _] => {
            shows = true;
            true
        }
        _ => false,
    });
    line_art && shows
}

/// The same for pixels: black as `fore` and white as `back`, red, green,
/// blue, and how solid it is.
pub fn pixels(picture: &Pixels, fore: [u8; 4], back: [u8; 4]) -> Option<Pixels> {
    if !is_two_color(picture) {
        return None;
    }
    let mut out = Pixels::new(picture.width, picture.height);
    for (to, from) in out
        .rgba
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(picture.rgba.as_chunks::<4>().0)
    {
        let c = if from[0] == 0 { fore } else { back };
        let solid = (u32::from(from[3]) * u32::from(c[3]) + 127) / 255;
        to.copy_from_slice(&[c[0], c[1], c[2], solid as u8]);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FORE: &str = "#EEEEEE";
    const BACK: &str = "#111111";

    fn drawn(inside: &str) -> Option<String> {
        svg(&format!("<svg>{inside}</svg>"), FORE, BACK)
    }

    #[test]
    fn two_1_svg_line_art_takes_the_colors() {
        // No color at all is black, from the root.
        assert_eq!(
            drawn("<path d='M0,0z'/>").unwrap(),
            "<svg fill=\"#EEEEEE\"><path d='M0,0z'/></svg>"
        );
        assert_eq!(
            drawn("<g fill=\"#FFF\" stroke='black' fill-rule=\"evenodd\"/>").unwrap(),
            "<svg fill=\"#EEEEEE\"><g fill=\"#111111\" stroke='#EEEEEE' fill-rule=\"evenodd\"/></svg>"
        );
        assert_eq!(
            drawn("<path style=\"fill: #000000; stroke:white\" fill='none'/>").unwrap(),
            "<svg fill=\"#EEEEEE\"><path style=\"fill: #EEEEEE; stroke:#111111\" fill='none'/></svg>"
        );
        // A style sheet, as Illustrator writes one, and words that only look
        // like colors in a comment or a title.
        assert_eq!(
            drawn("<!-- fill: red --><title>fill: red</title><style>.a{fill:#fff}</style>")
                .unwrap(),
            "<svg fill=\"#EEEEEE\"><!-- fill: red --><title>fill: red</title><style>.a{fill:#111111}</style></svg>"
        );
        // The root's own color is changed, not said twice.
        assert_eq!(
            svg("<svg fill=\"white\"/>", FORE, BACK).unwrap(),
            "<svg fill=\"#111111\"/>"
        );
    }

    #[test]
    fn two_1_any_gray_color_or_gradient_leaves_it_alone() {
        for inside in [
            "<path fill=\"#010101\"/>",
            "<path fill=\"red\"/>",
            "<path style='stroke:#808080'/>",
            "<style>.a{fill:#123456}</style>",
            "<path fill=\"url(#g)\"/>",
            "<path opacity=\".5\"/>",
            "<linearGradient/>",
            "<image href='a.png'/>",
        ] {
            assert_eq!(drawn(inside), None, "{inside}");
        }
        assert_eq!(svg("not a drawing", FORE, BACK), None);
    }

    #[test]
    fn two_1_pixels_take_the_colors_and_keep_their_edges() {
        let mut p = Pixels::new(2, 2);
        p.set(0, 0, [0, 0, 0, 255]);
        p.set(1, 0, [255, 255, 255, 255]);
        p.set(0, 1, [0, 0, 0, 100]);
        let (fore, back) = ([9, 8, 7, 255], [1, 2, 3, 255]);
        let out = pixels(&p, fore, back).unwrap();
        assert_eq!(out.get(0, 0), [9, 8, 7, 255]);
        assert_eq!(out.get(1, 0), [1, 2, 3, 255]);
        assert_eq!(out.get(0, 1), [9, 8, 7, 100]);
        assert_eq!(out.get(1, 1)[3], 0);
        p.set(1, 1, [1, 0, 0, 255]);
        assert_eq!(pixels(&p, fore, back), None);
        // Nothing but clear pixels is no line art.
        assert!(!is_two_color(&Pixels::new(2, 2)));
    }
}
