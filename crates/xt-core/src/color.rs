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
//! list (X11/MIT license), checked against the file and completed from it
//! (2026-12-17).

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

    /// `r,g,b`, each 0 to 255: the form OpenXTalk gives scripts for a color
    /// nobody set (THM-7). The alpha is left out, as OXT-Beyond's effective
    /// colors are always three numbers (observed 2026-12-23).
    pub fn to_rgb_text(self) -> String {
        let c = |v: f64| Self::channel(v, 255);
        format!("{},{},{}", c(self.r), c(self.g), c(self.b))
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
        // X11's own values, which aren't a plain rounding (gray50 is 127).
        digits.parse::<u32>().ok().filter(|n| plain && *n <= 100)?;
    }
    NAMES
        .iter()
        .find(|(n, _)| *n == key)
        .map(|(_, [r, g, b])| Color::rgb8(*r, *g, *b))
}

/// The color names known, one per line, for `the colorNames` (CLR-4).
pub fn names() -> String {
    // Alphabetical, whatever the table's order.
    let mut names: Vec<&str> = NAMES.iter().map(|(n, _)| *n).collect();
    names.sort_unstable();
    names.join("\n")
}

/// Names and their 8-bit values (CLR-3): first every name OpenXTalk knows,
/// with its values, as observed in OXT-Beyond 2026-12-17 (`the colorNames`,
/// and each one's `backPixel`). These are MetaCard's early-1990s values and
/// differ from today's X11 `rgb.txt` for many names (`brown` is 152,5,23;
/// `gray50` is 128). Then names OpenXTalk lacks, with X11's `rgb.txt`
/// values (X.Org, X11/MIT license, read 2026-12-17) or CSS's.
const NAMES: &[(&str, [u8; 3])] = &[
    ("aliceblue", [239, 247, 255]),
    ("antiquewhite", [249, 232, 210]),
    ("antiquewhite1", [254, 237, 214]),
    ("antiquewhite2", [235, 219, 197]),
    ("antiquewhite3", [200, 185, 166]),
    ("antiquewhite4", [129, 116, 104]),
    ("aquamarine", [67, 183, 186]),
    ("aquamarine1", [127, 255, 212]),
    ("aquamarine2", [118, 238, 198]),
    ("aquamarine3", [102, 205, 170]),
    ("aquamarine4", [65, 124, 100]),
    ("azure", [239, 255, 255]),
    ("azure1", [239, 255, 255]),
    ("azure2", [222, 236, 236]),
    ("azure3", [188, 199, 199]),
    ("azure4", [122, 125, 125]),
    ("beige", [245, 243, 215]),
    ("bisque", [255, 228, 196]),
    ("bisque1", [253, 224, 188]),
    ("bisque2", [234, 208, 174]),
    ("bisque3", [199, 175, 146]),
    ("bisque4", [129, 110, 89]),
    ("black", [0, 0, 0]),
    ("blanchedalmond", [254, 232, 198]),
    ("blue", [0, 0, 255]),
    ("blue1", [21, 53, 255]),
    ("blue2", [21, 49, 236]),
    ("blue3", [21, 40, 199]),
    ("blue4", [21, 27, 126]),
    ("blueviolet", [138, 43, 226]),
    ("brown", [152, 5, 23]),
    ("brown1", [246, 53, 38]),
    ("brown2", [228, 45, 23]),
    ("brown3", [194, 34, 23]),
    ("brown4", [126, 5, 23]),
    ("burlywood", [216, 175, 121]),
    ("burlywood1", [252, 206, 142]),
    ("burlywood2", [234, 190, 131]),
    ("burlywood3", [198, 160, 109]),
    ("burlywood4", [128, 99, 65]),
    ("cadetblue", [87, 134, 147]),
    ("cadetblue1", [152, 245, 255]),
    ("cadetblue2", [142, 226, 236]),
    ("cadetblue3", [119, 191, 199]),
    ("cadetblue4", [76, 120, 126]),
    ("chartreuse", [127, 255, 0]),
    ("chartreuse1", [127, 255, 0]),
    ("chartreuse2", [118, 238, 0]),
    ("chartreuse3", [102, 205, 0]),
    ("chartreuse4", [67, 124, 23]),
    ("chocolate", [200, 90, 23]),
    ("chocolate1", [248, 114, 23]),
    ("chocolate2", [229, 103, 23]),
    ("chocolate3", [195, 86, 23]),
    ("chocolate4", [126, 49, 23]),
    ("coral", [247, 101, 65]),
    ("coral1", [247, 101, 65]),
    ("coral2", [229, 91, 60]),
    ("coral3", [195, 74, 44]),
    ("coral4", [126, 40, 23]),
    ("cornflowerblue", [100, 149, 237]),
    ("cornsilk", [255, 247, 215]),
    ("cornsilk1", [255, 247, 215]),
    ("cornsilk2", [236, 229, 198]),
    ("cornsilk3", [200, 194, 167]),
    ("cornsilk4", [129, 122, 104]),
    ("cyan", [0, 255, 255]),
    ("cyan1", [87, 254, 255]),
    ("cyan2", [80, 235, 236]),
    ("cyan3", [70, 199, 199]),
    ("cyan4", [48, 125, 126]),
    ("darkblue", [0, 0, 139]),
    ("darkcyan", [0, 139, 139]),
    ("darkgoldenrod", [175, 120, 23]),
    ("darkgoldenrod1", [251, 177, 23]),
    ("darkgoldenrod2", [232, 163, 23]),
    ("darkgoldenrod3", [197, 137, 23]),
    ("darkgoldenrod4", [127, 82, 23]),
    ("darkgray", [169, 169, 169]),
    ("darkgreen", [0, 100, 0]),
    ("darkkhaki", [183, 173, 89]),
    ("darkmagenta", [139, 0, 139]),
    ("darkolivegreen", [74, 65, 23]),
    ("darkolivegreen1", [202, 255, 112]),
    ("darkolivegreen2", [188, 233, 84]),
    ("darkolivegreen3", [160, 197, 68]),
    ("darkolivegreen4", [102, 124, 38]),
    ("darkorange", [248, 128, 23]),
    ("darkorange1", [248, 114, 23]),
    ("darkorange2", [229, 103, 23]),
    ("darkorange3", [195, 86, 23]),
    ("darkorange4", [126, 49, 23]),
    ("darkorchid", [125, 27, 126]),
    ("darkorchid1", [176, 65, 255]),
    ("darkorchid2", [162, 59, 236]),
    ("darkorchid3", [139, 49, 199]),
    ("darkorchid4", [104, 34, 139]),
    ("darkred", [139, 0, 0]),
    ("darksalmon", [225, 139, 107]),
    ("darkseagreen", [139, 179, 129]),
    ("darkseagreen1", [193, 255, 193]),
    ("darkseagreen2", [180, 238, 180]),
    ("darkseagreen3", [153, 198, 142]),
    ("darkseagreen4", [105, 139, 105]),
    ("darkslateblue", [43, 56, 86]),
    ("darkslategray", [37, 56, 60]),
    ("darkslategray1", [151, 255, 255]),
    ("darkslategray2", [141, 238, 238]),
    ("darkslategray3", [120, 199, 199]),
    ("darkslategray4", [76, 125, 126]),
    ("darkturquoise", [59, 156, 156]),
    ("darkviolet", [132, 45, 206]),
    ("deeppink", [245, 40, 135]),
    ("deeppink1", [255, 20, 147]),
    ("deeppink2", [228, 40, 124]),
    ("deeppink3", [193, 34, 103]),
    ("deeppink4", [125, 5, 63]),
    ("deepskyblue", [0, 191, 255]),
    ("deepskyblue1", [59, 185, 255]),
    ("deepskyblue2", [0, 178, 238]),
    ("deepskyblue3", [0, 154, 205]),
    ("deepskyblue4", [0, 104, 139]),
    ("dimgray", [70, 62, 65]),
    ("dodgerblue", [21, 137, 255]),
    ("dodgerblue1", [30, 144, 255]),
    ("dodgerblue2", [28, 134, 238]),
    ("dodgerblue3", [24, 116, 205]),
    ("dodgerblue4", [16, 78, 139]),
    ("firebrick", [128, 5, 23]),
    ("firebrick1", [246, 40, 23]),
    ("firebrick2", [228, 34, 23]),
    ("firebrick3", [193, 27, 23]),
    ("firebrick4", [126, 5, 23]),
    ("floralwhite", [255, 249, 238]),
    ("forestgreen", [34, 139, 34]),
    ("gainsboro", [216, 217, 215]),
    ("ghostwhite", [247, 247, 255]),
    ("gold", [212, 160, 23]),
    ("gold1", [253, 208, 23]),
    ("gold2", [234, 193, 23]),
    ("gold3", [199, 163, 23]),
    ("gold4", [128, 101, 23]),
    ("goldenrod", [218, 165, 32]),
    ("goldenrod1", [251, 185, 23]),
    ("goldenrod2", [233, 171, 23]),
    ("goldenrod3", [198, 142, 23]),
    ("goldenrod4", [128, 88, 23]),
    ("gray", [190, 190, 190]),
    ("gray0", [0, 0, 0]),
    ("gray1", [3, 3, 3]),
    ("gray10", [26, 26, 26]),
    ("gray100", [255, 255, 255]),
    ("gray11", [28, 28, 28]),
    ("gray12", [31, 31, 31]),
    ("gray13", [33, 33, 33]),
    ("gray14", [36, 36, 36]),
    ("gray15", [38, 38, 38]),
    ("gray16", [41, 41, 41]),
    ("gray17", [43, 43, 43]),
    ("gray18", [46, 46, 46]),
    ("gray19", [48, 48, 48]),
    ("gray2", [5, 5, 5]),
    ("gray20", [51, 51, 51]),
    ("gray21", [54, 54, 54]),
    ("gray22", [56, 56, 56]),
    ("gray23", [59, 59, 59]),
    ("gray24", [61, 61, 61]),
    ("gray25", [64, 64, 64]),
    ("gray26", [66, 66, 66]),
    ("gray27", [69, 69, 69]),
    ("gray28", [71, 71, 71]),
    ("gray29", [74, 74, 74]),
    ("gray3", [8, 8, 8]),
    ("gray30", [77, 77, 77]),
    ("gray31", [79, 79, 79]),
    ("gray32", [82, 82, 82]),
    ("gray33", [84, 84, 84]),
    ("gray34", [87, 87, 87]),
    ("gray35", [89, 89, 89]),
    ("gray36", [92, 92, 92]),
    ("gray37", [94, 94, 94]),
    ("gray38", [97, 97, 97]),
    ("gray39", [99, 99, 99]),
    ("gray4", [10, 10, 10]),
    ("gray40", [102, 102, 102]),
    ("gray41", [105, 105, 105]),
    ("gray42", [107, 107, 107]),
    ("gray43", [110, 110, 110]),
    ("gray44", [112, 112, 112]),
    ("gray45", [115, 115, 115]),
    ("gray46", [117, 117, 117]),
    ("gray47", [120, 120, 120]),
    ("gray48", [122, 122, 122]),
    ("gray49", [125, 125, 125]),
    ("gray5", [13, 13, 13]),
    ("gray50", [128, 128, 128]),
    ("gray51", [130, 130, 130]),
    ("gray52", [133, 133, 133]),
    ("gray53", [135, 135, 135]),
    ("gray54", [138, 138, 138]),
    ("gray55", [140, 140, 140]),
    ("gray56", [143, 143, 143]),
    ("gray57", [145, 145, 145]),
    ("gray58", [148, 148, 148]),
    ("gray59", [150, 150, 150]),
    ("gray6", [15, 15, 15]),
    ("gray60", [153, 153, 153]),
    ("gray61", [156, 156, 156]),
    ("gray62", [158, 158, 158]),
    ("gray63", [161, 161, 161]),
    ("gray64", [163, 163, 163]),
    ("gray65", [166, 166, 166]),
    ("gray66", [168, 168, 168]),
    ("gray67", [171, 171, 171]),
    ("gray68", [173, 173, 173]),
    ("gray69", [176, 176, 176]),
    ("gray7", [18, 18, 18]),
    ("gray70", [179, 179, 179]),
    ("gray71", [181, 181, 181]),
    ("gray72", [184, 184, 184]),
    ("gray73", [186, 186, 186]),
    ("gray74", [189, 189, 189]),
    ("gray75", [191, 191, 191]),
    ("gray76", [194, 194, 194]),
    ("gray77", [196, 196, 196]),
    ("gray78", [199, 199, 199]),
    ("gray79", [201, 201, 201]),
    ("gray8", [20, 20, 20]),
    ("gray80", [204, 204, 204]),
    ("gray81", [207, 207, 207]),
    ("gray82", [209, 209, 209]),
    ("gray83", [212, 212, 212]),
    ("gray84", [214, 214, 214]),
    ("gray85", [217, 217, 217]),
    ("gray86", [219, 219, 219]),
    ("gray87", [222, 222, 222]),
    ("gray88", [224, 224, 224]),
    ("gray89", [227, 227, 227]),
    ("gray9", [23, 23, 23]),
    ("gray90", [230, 230, 230]),
    ("gray91", [232, 232, 232]),
    ("gray92", [235, 235, 235]),
    ("gray93", [237, 237, 237]),
    ("gray94", [240, 240, 240]),
    ("gray95", [242, 242, 242]),
    ("gray96", [245, 245, 245]),
    ("gray97", [247, 247, 247]),
    ("gray98", [250, 250, 250]),
    ("gray99", [252, 252, 252]),
    ("green", [0, 255, 0]),
    ("green1", [95, 251, 23]),
    ("green2", [0, 238, 0]),
    ("green3", [0, 205, 0]),
    ("green4", [0, 139, 0]),
    ("greenyellow", [173, 255, 47]),
    ("honeydew", [240, 254, 238]),
    ("honeydew1", [240, 255, 240]),
    ("honeydew2", [222, 235, 220]),
    ("honeydew3", [188, 199, 185]),
    ("honeydew4", [122, 125, 116]),
    ("hotpink", [246, 96, 171]),
    ("hotpink1", [246, 101, 171]),
    ("hotpink2", [228, 94, 157]),
    ("hotpink3", [194, 82, 131]),
    ("hotpink4", [125, 34, 82]),
    ("indianred", [205, 92, 92]),
    ("indianred1", [247, 93, 89]),
    ("indianred2", [229, 84, 81]),
    ("indianred3", [194, 70, 65]),
    ("indianred4", [126, 34, 23]),
    ("ivory", [255, 255, 238]),
    ("ivory1", [255, 255, 238]),
    ("ivory2", [236, 236, 220]),
    ("ivory3", [201, 199, 185]),
    ("ivory4", [129, 125, 116]),
    ("khaki", [173, 169, 110]),
    ("khaki1", [255, 243, 128]),
    ("khaki2", [237, 226, 117]),
    ("khaki3", [201, 190, 98]),
    ("khaki4", [130, 120, 57]),
    ("lavender", [227, 228, 250]),
    ("lavenderblush", [253, 238, 244]),
    ("lavenderblush1", [255, 240, 245]),
    ("lavenderblush2", [235, 221, 226]),
    ("lavenderblush3", [200, 187, 190]),
    ("lavenderblush4", [129, 118, 121]),
    ("lawngreen", [124, 252, 0]),
    ("lemonchiffon", [255, 248, 198]),
    ("lemonchiffon1", [255, 250, 205]),
    ("lemonchiffon2", [238, 233, 191]),
    ("lemonchiffon3", [205, 201, 165]),
    ("lemonchiffon4", [139, 137, 112]),
    ("lightblue", [173, 216, 230]),
    ("lightblue1", [189, 237, 255]),
    ("lightblue2", [175, 220, 236]),
    ("lightblue3", [149, 185, 199]),
    ("lightblue4", [104, 131, 139]),
    ("lightcoral", [231, 116, 113]),
    ("lightcyan", [224, 255, 255]),
    ("lightcyan1", [224, 255, 255]),
    ("lightcyan2", [207, 236, 236]),
    ("lightcyan3", [175, 199, 199]),
    ("lightcyan4", [113, 125, 125]),
    ("lightgoldenrod", [236, 216, 114]),
    ("lightgoldenrod1", [255, 232, 124]),
    ("lightgoldenrod2", [236, 214, 114]),
    ("lightgoldenrod3", [200, 181, 96]),
    ("lightgoldenrod4", [129, 115, 57]),
    ("lightgoldenrodyellow", [250, 248, 204]),
    ("lightgray", [160, 159, 157]),
    ("lightgreen", [144, 238, 144]),
    ("lightpink", [250, 175, 186]),
    ("lightpink1", [249, 167, 176]),
    ("lightpink2", [231, 153, 163]),
    ("lightpink3", [196, 129, 137]),
    ("lightpink4", [127, 78, 82]),
    ("lightsalmon", [249, 150, 107]),
    ("lightsalmon1", [255, 160, 122]),
    ("lightsalmon2", [231, 138, 97]),
    ("lightsalmon3", [196, 116, 81]),
    ("lightsalmon4", [127, 70, 44]),
    ("lightseagreen", [32, 178, 170]),
    ("lightskyblue", [130, 202, 250]),
    ("lightskyblue1", [173, 223, 255]),
    ("lightskyblue2", [160, 207, 236]),
    ("lightskyblue3", [135, 175, 199]),
    ("lightskyblue4", [86, 109, 126]),
    ("lightslateblue", [115, 106, 255]),
    ("lightslategray", [109, 123, 141]),
    ("lightsteelblue", [114, 143, 206]),
    ("lightsteelblue1", [198, 222, 255]),
    ("lightsteelblue2", [183, 206, 236]),
    ("lightsteelblue3", [154, 173, 199]),
    ("lightsteelblue4", [100, 109, 126]),
    ("lightyellow", [255, 254, 220]),
    ("lightyellow1", [255, 255, 224]),
    ("lightyellow2", [237, 235, 203]),
    ("lightyellow3", [201, 199, 170]),
    ("lightyellow4", [130, 125, 107]),
    ("limegreen", [50, 205, 50]),
    ("linen", [249, 238, 226]),
    ("magenta", [244, 62, 255]),
    ("magenta1", [255, 0, 255]),
    ("magenta2", [226, 56, 236]),
    ("magenta3", [192, 49, 199]),
    ("magenta4", [125, 27, 126]),
    ("maroon", [129, 5, 65]),
    ("maroon1", [245, 53, 170]),
    ("maroon2", [227, 49, 157]),
    ("maroon3", [193, 34, 131]),
    ("maroon4", [125, 5, 82]),
    ("mediumaquamarine", [102, 205, 170]),
    ("mediumblue", [0, 0, 205]),
    ("mediumforestgreen", [52, 114, 53]),
    ("mediumgoldenrod", [204, 185, 84]),
    ("mediumorchid", [176, 72, 181]),
    ("mediumorchid1", [212, 98, 255]),
    ("mediumorchid2", [196, 90, 236]),
    ("mediumorchid3", [167, 74, 199]),
    ("mediumorchid4", [106, 40, 126]),
    ("mediumpurple", [132, 103, 215]),
    ("mediumpurple1", [171, 130, 255]),
    ("mediumpurple2", [159, 121, 238]),
    ("mediumpurple3", [137, 104, 205]),
    ("mediumpurple4", [93, 71, 139]),
    ("mediumseagreen", [48, 103, 84]),
    ("mediumslateblue", [123, 104, 238]),
    ("mediumspringgreen", [0, 250, 154]),
    ("mediumturquoise", [72, 204, 205]),
    ("mediumvioletred", [199, 21, 133]),
    ("midnightblue", [21, 27, 84]),
    ("mintcream", [245, 255, 249]),
    ("mistyrose", [253, 225, 221]),
    ("mistyrose1", [255, 228, 225]),
    ("mistyrose2", [234, 208, 204]),
    ("mistyrose3", [198, 175, 172]),
    ("mistyrose4", [128, 111, 108]),
    ("moccasin", [253, 224, 172]),
    ("navajowhite", [253, 218, 163]),
    ("navajowhite1", [255, 222, 173]),
    ("navajowhite2", [234, 201, 149]),
    ("navajowhite3", [199, 170, 125]),
    ("navajowhite4", [128, 106, 75]),
    ("navy", [0, 0, 128]),
    ("navyblue", [0, 0, 128]),
    ("oldlace", [252, 243, 226]),
    ("olivedrab", [101, 128, 23]),
    ("olivedrab1", [192, 255, 62]),
    ("olivedrab2", [179, 238, 58]),
    ("olivedrab3", [153, 197, 23]),
    ("olivedrab4", [105, 139, 34]),
    ("orange", [248, 122, 23]),
    ("orange1", [250, 155, 23]),
    ("orange2", [231, 142, 23]),
    ("orange3", [197, 119, 23]),
    ("orange4", [127, 72, 23]),
    ("orangered", [246, 56, 23]),
    ("orangered1", [255, 69, 0]),
    ("orangered2", [228, 49, 23]),
    ("orangered3", [194, 40, 23]),
    ("orangered4", [126, 5, 23]),
    ("orchid", [218, 112, 214]),
    ("orchid1", [246, 125, 250]),
    ("orchid2", [228, 115, 231]),
    ("orchid3", [193, 96, 195]),
    ("orchid4", [125, 56, 124]),
    ("palegoldenrod", [237, 228, 158]),
    ("palegreen", [121, 216, 103]),
    ("palegreen1", [154, 255, 154]),
    ("palegreen2", [144, 238, 144]),
    ("palegreen3", [124, 205, 124]),
    ("palegreen4", [78, 124, 65]),
    ("paleturquoise", [174, 235, 236]),
    ("paleturquoise1", [187, 255, 255]),
    ("paleturquoise2", [173, 235, 236]),
    ("paleturquoise3", [146, 199, 199]),
    ("paleturquoise4", [102, 139, 139]),
    ("palevioletred", [209, 101, 135]),
    ("palevioletred1", [247, 120, 161]),
    ("palevioletred2", [229, 110, 148]),
    ("palevioletred3", [194, 90, 124]),
    ("palevioletred4", [126, 53, 77]),
    ("papayawhip", [254, 236, 207]),
    ("peachpuff", [252, 213, 176]),
    ("peachpuff1", [255, 218, 185]),
    ("peachpuff2", [234, 197, 163]),
    ("peachpuff3", [198, 166, 136]),
    ("peachpuff4", [128, 103, 82]),
    ("peru", [197, 119, 38]),
    ("pink", [250, 175, 190]),
    ("pink1", [255, 181, 197]),
    ("pink2", [231, 161, 176]),
    ("pink3", [196, 135, 147]),
    ("pink4", [127, 82, 93]),
    ("plum", [185, 59, 143]),
    ("plum1", [249, 183, 255]),
    ("plum2", [230, 169, 236]),
    ("plum3", [195, 142, 199]),
    ("plum4", [126, 88, 126]),
    ("powderblue", [173, 220, 227]),
    ("purple", [142, 53, 239]),
    ("purple1", [137, 59, 255]),
    ("purple2", [127, 56, 236]),
    ("purple3", [108, 45, 199]),
    ("purple4", [70, 27, 126]),
    ("red", [255, 0, 0]),
    ("red1", [246, 34, 23]),
    ("red2", [228, 27, 23]),
    ("red3", [193, 27, 23]),
    ("red4", [126, 5, 23]),
    ("rosybrown", [179, 132, 129]),
    ("rosybrown1", [251, 187, 185]),
    ("rosybrown2", [232, 173, 170]),
    ("rosybrown3", [197, 144, 142]),
    ("rosybrown4", [127, 90, 88]),
    ("royalblue", [43, 96, 222]),
    ("royalblue1", [48, 110, 255]),
    ("royalblue2", [43, 101, 236]),
    ("royalblue3", [37, 84, 199]),
    ("royalblue4", [21, 49, 126]),
    ("saddlebrown", [126, 49, 23]),
    ("salmon", [225, 139, 107]),
    ("salmon1", [248, 129, 88]),
    ("salmon2", [230, 116, 81]),
    ("salmon3", [195, 98, 65]),
    ("salmon4", [126, 56, 23]),
    ("sandybrown", [238, 154, 77]),
    ("seagreen", [46, 139, 87]),
    ("seagreen1", [106, 251, 146]),
    ("seagreen2", [100, 233, 134]),
    ("seagreen3", [67, 205, 128]),
    ("seagreen4", [46, 139, 87]),
    ("seashell", [254, 243, 235]),
    ("seashell1", [255, 245, 238]),
    ("seashell2", [238, 229, 222]),
    ("seashell3", [205, 197, 191]),
    ("seashell4", [139, 134, 130]),
    ("sienna", [160, 82, 45]),
    ("sienna1", [248, 116, 49]),
    ("sienna2", [230, 108, 44]),
    ("sienna3", [195, 88, 23]),
    ("sienna4", [126, 53, 23]),
    ("skyblue", [102, 152, 255]),
    ("skyblue1", [130, 202, 255]),
    ("skyblue2", [121, 186, 236]),
    ("skyblue3", [101, 158, 199]),
    ("skyblue4", [65, 98, 126]),
    ("slateblue", [106, 90, 205]),
    ("slateblue1", [115, 105, 255]),
    ("slateblue2", [105, 96, 236]),
    ("slateblue3", [105, 89, 205]),
    ("slateblue4", [52, 45, 126]),
    ("slategray", [101, 115, 131]),
    ("slategray1", [194, 223, 255]),
    ("slategray2", [180, 207, 236]),
    ("slategray3", [152, 175, 199]),
    ("slategray4", [108, 123, 139]),
    ("snow", [255, 249, 250]),
    ("snow1", [255, 250, 250]),
    ("snow2", [236, 231, 230]),
    ("snow3", [200, 196, 194]),
    ("snow4", [129, 124, 123]),
    ("springgreen", [0, 255, 127]),
    ("springgreen1", [94, 251, 110]),
    ("springgreen2", [0, 238, 118]),
    ("springgreen3", [0, 205, 102]),
    ("springgreen4", [0, 139, 69]),
    ("steelblue", [70, 130, 180]),
    ("steelblue1", [92, 179, 255]),
    ("steelblue2", [86, 165, 236]),
    ("steelblue3", [72, 138, 199]),
    ("steelblue4", [43, 84, 126]),
    ("tan", [210, 180, 140]),
    ("tan1", [250, 155, 60]),
    ("tan2", [231, 142, 53]),
    ("tan3", [197, 119, 38]),
    ("tan4", [127, 72, 23]),
    ("thistle", [210, 185, 211]),
    ("thistle1", [252, 223, 255]),
    ("thistle2", [233, 207, 236]),
    ("thistle3", [198, 174, 199]),
    ("thistle4", [128, 109, 126]),
    ("tomato", [247, 84, 49]),
    ("tomato1", [255, 99, 71]),
    ("tomato2", [229, 76, 44]),
    ("tomato3", [194, 62, 23]),
    ("tomato4", [126, 34, 23]),
    ("transparent", [21, 5, 23]),
    ("turquoise", [64, 224, 208]),
    ("turquoise1", [0, 245, 255]),
    ("turquoise2", [0, 229, 238]),
    ("turquoise3", [0, 197, 205]),
    ("turquoise4", [0, 134, 139]),
    ("violet", [141, 56, 201]),
    ("violetred", [208, 32, 144]),
    ("violetred1", [246, 53, 138]),
    ("violetred2", [228, 49, 127]),
    ("violetred3", [193, 40, 105]),
    ("violetred4", [125, 5, 65]),
    ("wheat", [243, 218, 169]),
    ("wheat1", [254, 228, 177]),
    ("wheat2", [235, 211, 163]),
    ("wheat3", [200, 177, 137]),
    ("wheat4", [129, 111, 84]),
    ("white", [255, 255, 255]),
    ("whitesmoke", [244, 244, 243]),
    ("yellow", [255, 255, 0]),
    ("yellow1", [255, 255, 0]),
    ("yellow2", [238, 233, 23]),
    ("yellow3", [202, 197, 23]),
    ("yellow4", [130, 124, 23]),
    ("yellowgreen", [154, 205, 50]),
    // Not in OpenXTalk: X11's x11/web pairs, and CSS-only names.
    ("x11gray", [190, 190, 190]),
    ("webgray", [128, 128, 128]),
    ("aqua", [0, 255, 255]),
    ("lime", [0, 255, 0]),
    ("x11green", [0, 255, 0]),
    ("webgreen", [0, 128, 0]),
    ("x11maroon", [176, 48, 96]),
    ("webmaroon", [128, 0, 0]),
    ("fuchsia", [255, 0, 255]),
    ("x11purple", [160, 32, 240]),
    ("webpurple", [128, 0, 128]),
    ("crimson", [220, 20, 60]),
    ("indigo", [75, 0, 130]),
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
        assert_eq!(hex("Light Steel Blue"), "#728FCE");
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
