//! Colors (CLAUDE.md 5.22, rules CLR-1 to CLR-5).
//!
//! A color is four channels, red, green, blue, and alpha, each kept as a
//! ratio from 0.0 to 1.0 and used like a percentage: a backend multiplies
//! it by the range its output has (255 for 8 bits a channel, 65535 for 16),
//! rounding down, so one stored color serves 8-bit, 16-bit, and HDR output.
//!
//! Color properties keep the text a script set (so `navy` reads back as
//! `navy`); this module checks that text and turns it into channels.
//!
//! The names are the X11 color names that MetaCard and its descendants use
//! (where X11 and CSS differ, X11 wins: `gray` is 190,190,190 and `green`
//! is 0,255,0), plus a few CSS-only names. Written from the X11 `rgb.txt`
//! list (X11/MIT license) as remembered; to check against the file.

use crate::error::XtError;

/// A color as ratios from 0.0 to 1.0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: f64,
    pub g: f64,
    pub b: f64,
    pub a: f64,
}

impl Color {
    pub fn rgb8(r: u8, g: u8, b: u8) -> Self {
        Color {
            r: f64::from(r) / 255.0,
            g: f64::from(g) / 255.0,
            b: f64::from(b) / 255.0,
            a: 1.0,
        }
    }

    /// One channel in a range of 0 to `max` (255 for 8 bits, 65535 for
    /// 16): the ratio times `max`, rounded down (CLR-2). The tiny tolerance
    /// makes whole numbers come back exactly: 127 set as 0-255 is stored as
    /// 127/255 and must give 127 again, not 126 from floating-point error.
    pub fn channel(ratio: f64, max: u32) -> u32 {
        let v = (ratio.clamp(0.0, 1.0) * f64::from(max) + 1e-7).floor();
        v as u32
    }

    /// `#RRGGBB`, or `#RRGGBBAA` when not fully opaque.
    pub fn to_hex(self) -> String {
        let c = |v: f64| Self::channel(v, 255);
        let mut s = format!("#{:02X}{:02X}{:02X}", c(self.r), c(self.g), c(self.b));
        if c(self.a) != 255 {
            s.push_str(&format!("{:02X}", c(self.a)));
        }
        s
    }
}

/// Read a color (CLR-1). Empty text is no color (`Ok(None)`): a color
/// property that is empty inherits (5.25). Accepted forms:
///
/// - a name, ignoring case and spaces: `red`, `Light Steel Blue`, `gray50`;
/// - hexadecimal: `#RGB`, `#RRGGBB`, `#RRGGBBAA`;
/// - whole numbers 0 to 255: `255,0,0` or, with alpha, `255,0,0,128`;
/// - ratios 0.0 to 1.0, as in LCB, when any part has a decimal point:
///   `1.0,0,0,0.5` is full red at half opacity.
pub fn parse(text: &str) -> Result<Option<Color>, XtError> {
    let t = text.trim();
    if t.is_empty() {
        return Ok(None);
    }
    let bad = || {
        XtError::new(format!(
            "\"{t}\" isn't a color. Use a name such as red, or #FF0000, 255,0,0, or 1.0,0,0"
        ))
    };
    if let Some(hex) = t.strip_prefix('#') {
        return parse_hex(hex).map(Some).ok_or_else(bad);
    }
    if t.contains(',') {
        let parts: Vec<&str> = t.split(',').map(str::trim).collect();
        if parts.len() != 3 && parts.len() != 4 {
            return Err(bad());
        }
        let ratios = parts.iter().any(|p| p.contains('.'));
        let mut v = [0.0, 0.0, 0.0, 1.0];
        for (i, p) in parts.iter().enumerate() {
            let n: f64 = p.parse().map_err(|_| bad())?;
            let (ratio, max) = if ratios { (n, 1.0) } else { (n / 255.0, 255.0) };
            if !(0.0..=1.0).contains(&ratio) || (!ratios && n.fract() != 0.0) {
                return Err(XtError::new(format!(
                    "\"{t}\" has a part out of range: each must be 0 to {max}"
                )));
            }
            v[i] = ratio;
        }
        return Ok(Some(Color {
            r: v[0],
            g: v[1],
            b: v[2],
            a: v[3],
        }));
    }
    named(t).map(Some).ok_or_else(bad)
}

fn parse_hex(hex: &str) -> Option<Color> {
    if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let digits: Vec<u8> = match hex.len() {
        // #RGB: each digit doubled, F becoming FF.
        3 => hex
            .chars()
            .map(|c| c.to_digit(16).unwrap_or(0) as u8 * 17)
            .collect(),
        6 | 8 => (0..hex.len() / 2)
            .map(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).unwrap_or(0))
            .collect(),
        _ => return None,
    };
    let mut c = Color::rgb8(digits[0], digits[1], digits[2]);
    if let Some(&a) = digits.get(3) {
        c.a = f64::from(a) / 255.0;
    }
    Some(c)
}

/// A color by name (CLR-3): case and spaces don't matter, and `grey` is
/// `gray`. `gray0` to `gray100` run from black to white.
pub fn named(name: &str) -> Option<Color> {
    let key: String = name
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_lowercase()
        .replace("grey", "gray");
    // `gray0` to `gray100`, written without leading zeros.
    if let Some(digits) = key.strip_prefix("gray").filter(|d| !d.is_empty()) {
        let plain = digits.chars().all(|c| c.is_ascii_digit())
            && (digits == "0" || !digits.starts_with('0'));
        let n: u32 = digits.parse().ok().filter(|n| plain && *n <= 100)?;
        let v = (f64::from(n) * 255.0 / 100.0 + 0.5).floor() as u8;
        return Some(Color::rgb8(v, v, v));
    }
    NAMES
        .iter()
        .find(|(n, _)| *n == key)
        .map(|(_, [r, g, b])| Color::rgb8(*r, *g, *b))
}

/// The color names known, one per line, for `the colorNames` (CLR-4).
pub fn names() -> String {
    NAMES.iter().map(|(n, _)| *n).collect::<Vec<_>>().join("\n")
}

/// Names and their 8-bit values: the X11 names, then CSS-only ones.
const NAMES: &[(&str, [u8; 3])] = &[
    ("aliceblue", [240, 248, 255]),
    ("antiquewhite", [250, 235, 215]),
    ("aquamarine", [127, 255, 212]),
    ("azure", [240, 255, 255]),
    ("beige", [245, 245, 220]),
    ("bisque", [255, 228, 196]),
    ("black", [0, 0, 0]),
    ("blanchedalmond", [255, 235, 205]),
    ("blue", [0, 0, 255]),
    ("blueviolet", [138, 43, 226]),
    ("brown", [165, 42, 42]),
    ("burlywood", [222, 184, 135]),
    ("cadetblue", [95, 158, 160]),
    ("chartreuse", [127, 255, 0]),
    ("chocolate", [210, 105, 30]),
    ("coral", [255, 127, 80]),
    ("cornflowerblue", [100, 149, 237]),
    ("cornsilk", [255, 248, 220]),
    ("cyan", [0, 255, 255]),
    ("darkblue", [0, 0, 139]),
    ("darkcyan", [0, 139, 139]),
    ("darkgoldenrod", [184, 134, 11]),
    ("darkgray", [169, 169, 169]),
    ("darkgreen", [0, 100, 0]),
    ("darkkhaki", [189, 183, 107]),
    ("darkmagenta", [139, 0, 139]),
    ("darkolivegreen", [85, 107, 47]),
    ("darkorange", [255, 140, 0]),
    ("darkorchid", [153, 50, 204]),
    ("darkred", [139, 0, 0]),
    ("darksalmon", [233, 150, 122]),
    ("darkseagreen", [143, 188, 143]),
    ("darkslateblue", [72, 61, 139]),
    ("darkslategray", [47, 79, 79]),
    ("darkturquoise", [0, 206, 209]),
    ("darkviolet", [148, 0, 211]),
    ("deeppink", [255, 20, 147]),
    ("deepskyblue", [0, 191, 255]),
    ("dimgray", [105, 105, 105]),
    ("dodgerblue", [30, 144, 255]),
    ("firebrick", [178, 34, 34]),
    ("floralwhite", [255, 250, 240]),
    ("forestgreen", [34, 139, 34]),
    ("gainsboro", [220, 220, 220]),
    ("ghostwhite", [248, 248, 255]),
    ("gold", [255, 215, 0]),
    ("goldenrod", [218, 165, 32]),
    ("gray", [190, 190, 190]),
    ("green", [0, 255, 0]),
    ("greenyellow", [173, 255, 47]),
    ("honeydew", [240, 255, 240]),
    ("hotpink", [255, 105, 180]),
    ("indianred", [205, 92, 92]),
    ("ivory", [255, 255, 240]),
    ("khaki", [240, 230, 140]),
    ("lavender", [230, 230, 250]),
    ("lavenderblush", [255, 240, 245]),
    ("lawngreen", [124, 252, 0]),
    ("lemonchiffon", [255, 250, 205]),
    ("lightblue", [173, 216, 230]),
    ("lightcoral", [240, 128, 128]),
    ("lightcyan", [224, 255, 255]),
    ("lightgoldenrod", [238, 221, 130]),
    ("lightgoldenrodyellow", [250, 250, 210]),
    ("lightgray", [211, 211, 211]),
    ("lightgreen", [144, 238, 144]),
    ("lightpink", [255, 182, 193]),
    ("lightsalmon", [255, 160, 122]),
    ("lightseagreen", [32, 178, 170]),
    ("lightskyblue", [135, 206, 250]),
    ("lightslateblue", [132, 112, 255]),
    ("lightslategray", [119, 136, 153]),
    ("lightsteelblue", [176, 196, 222]),
    ("lightyellow", [255, 255, 224]),
    ("limegreen", [50, 205, 50]),
    ("linen", [250, 240, 230]),
    ("magenta", [255, 0, 255]),
    ("maroon", [176, 48, 96]),
    ("mediumaquamarine", [102, 205, 170]),
    ("mediumblue", [0, 0, 205]),
    ("mediumorchid", [186, 85, 211]),
    ("mediumpurple", [147, 112, 219]),
    ("mediumseagreen", [60, 179, 113]),
    ("mediumslateblue", [123, 104, 238]),
    ("mediumspringgreen", [0, 250, 154]),
    ("mediumturquoise", [72, 209, 204]),
    ("mediumvioletred", [199, 21, 133]),
    ("midnightblue", [25, 25, 112]),
    ("mintcream", [245, 255, 250]),
    ("mistyrose", [255, 228, 225]),
    ("moccasin", [255, 228, 181]),
    ("navajowhite", [255, 222, 173]),
    ("navy", [0, 0, 128]),
    ("navyblue", [0, 0, 128]),
    ("oldlace", [253, 245, 230]),
    ("olivedrab", [107, 142, 35]),
    ("orange", [255, 165, 0]),
    ("orangered", [255, 69, 0]),
    ("orchid", [218, 112, 214]),
    ("palegoldenrod", [238, 232, 170]),
    ("palegreen", [152, 251, 152]),
    ("paleturquoise", [175, 238, 238]),
    ("palevioletred", [219, 112, 147]),
    ("papayawhip", [255, 239, 213]),
    ("peachpuff", [255, 218, 185]),
    ("peru", [205, 133, 63]),
    ("pink", [255, 192, 203]),
    ("plum", [221, 160, 221]),
    ("powderblue", [176, 224, 230]),
    ("purple", [160, 32, 240]),
    ("red", [255, 0, 0]),
    ("rosybrown", [188, 143, 143]),
    ("royalblue", [65, 105, 225]),
    ("saddlebrown", [139, 69, 19]),
    ("salmon", [250, 128, 114]),
    ("sandybrown", [244, 164, 96]),
    ("seagreen", [46, 139, 87]),
    ("seashell", [255, 245, 238]),
    ("sienna", [160, 82, 45]),
    ("skyblue", [135, 206, 235]),
    ("slateblue", [106, 90, 205]),
    ("slategray", [112, 128, 144]),
    ("snow", [255, 250, 250]),
    ("springgreen", [0, 255, 127]),
    ("steelblue", [70, 130, 180]),
    ("tan", [210, 180, 140]),
    ("thistle", [216, 191, 216]),
    ("tomato", [255, 99, 71]),
    ("turquoise", [64, 224, 208]),
    ("violet", [238, 130, 238]),
    ("violetred", [208, 32, 144]),
    ("wheat", [245, 222, 179]),
    ("white", [255, 255, 255]),
    ("whitesmoke", [245, 245, 245]),
    ("yellow", [255, 255, 0]),
    ("yellowgreen", [154, 205, 50]),
    // CSS-only names, accepted too (Provisional).
    ("aqua", [0, 255, 255]),
    ("crimson", [220, 20, 60]),
    ("fuchsia", [255, 0, 255]),
    ("indigo", [75, 0, 130]),
    ("lime", [0, 255, 0]),
    ("olive", [128, 128, 0]),
    ("rebeccapurple", [102, 51, 153]),
    ("silver", [192, 192, 192]),
    ("teal", [0, 128, 128]),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(t: &str) -> String {
        parse(t).unwrap().unwrap().to_hex()
    }

    #[test]
    fn every_form_reads() {
        assert_eq!(hex("#ff0000"), "#FF0000");
        assert_eq!(hex("#F00"), "#FF0000");
        assert_eq!(hex("#FF000080"), "#FF000080");
        assert_eq!(hex("255, 0, 0"), "#FF0000");
        assert_eq!(hex("255,0,0,128"), "#FF000080");
        assert_eq!(hex("1.0,0,0,0.5"), "#FF00007F");
        assert_eq!(hex("Light Steel Blue"), "#B0C4DE");
        assert_eq!(hex("NAVY"), "#000080");
        assert_eq!(parse("  ").unwrap(), None);
    }

    #[test]
    fn x11_wins_where_it_differs_from_css() {
        assert_eq!(hex("gray"), "#BEBEBE");
        assert_eq!(hex("grey"), "#BEBEBE");
        assert_eq!(hex("green"), "#00FF00");
        assert_eq!(hex("gray0"), "#000000");
        assert_eq!(hex("grey100"), "#FFFFFF");
        assert!(named("gray101").is_none());
        assert!(named("gray007").is_none());
    }

    #[test]
    fn channels_scale_and_round_down() {
        // The maintainer's example: 0.5 at 8 bits is 127; at 16 bits 32767.
        assert_eq!(Color::channel(0.5, 255), 127);
        assert_eq!(Color::channel(0.5, 65535), 32767);
        // Whole numbers come back exactly.
        for n in 0..=255u32 {
            assert_eq!(Color::channel(f64::from(n) / 255.0, 255), n);
        }
    }

    #[test]
    fn bad_colors_are_errors() {
        for t in [
            "blurple",
            "#12345",
            "#GGGGGG",
            "256,0,0",
            "1.5,0,0",
            "1,2",
            "a,b,c",
            "-1,0,0",
            "1.5,0,0,0",
        ] {
            assert!(parse(t).is_err(), "{t}");
        }
    }
}
