//! The inks (PRT-19): how an object's pixels are combined with what is under
//! it. The names are OpenXTalk's, in the order its stack files number them,
//! as observed by saving a stack with each (OXT-Beyond, 2026-12-20).

/// `INKS[n]` is the ink a stack file keeps as `n`.
pub const INKS: [&str; 50] = [
    "clear",
    "srcAnd",
    "srcAndReverse",
    "srcCopy",
    "notSrcAnd",
    "noop",
    "srcXor",
    "srcOr",
    "notSrcAndReverse",
    "notSrcXor",
    "reverse",
    "srcOrReverse",
    "notSrcCopy",
    "notSrcOr",
    "notSrcOrReverse",
    "set",
    "srcBic",
    "notSrcBic",
    "blend",
    "addPin",
    "addOver",
    "subPin",
    "transparent",
    "addMax",
    "subOver",
    "adMin",
    "blendClear",
    "blendSrc",
    "blendDst",
    "blendSrcOver",
    "blendDstOver",
    "blendSrcIn",
    "blendDstIn",
    "blendSrcOut",
    "blendDstOut",
    "blendSrcAtop",
    "blendDstAtop",
    "blendXor",
    "blendPlus",
    "blendMultiply",
    "blendScreen",
    "blendOverlay",
    "blendDarken",
    "blendLighten",
    "blendDodge",
    "blendBurn",
    "blendHardLight",
    "blendSoftLight",
    "blendDifference",
    "blendExclusion",
];

/// An ink as a stack file numbers it, whatever its case.
pub fn number(name: &str) -> Option<usize> {
    INKS.iter().position(|i| i.eq_ignore_ascii_case(name))
}

/// The CSS `mix-blend-mode` that draws an ink, for SVG. `None` for those
/// drawn as they are.
pub(crate) fn css(name: &str) -> Option<&'static str> {
    Some(match name.to_lowercase().as_str() {
        "blendplus" => "plus-lighter",
        "blendmultiply" => "multiply",
        "blendscreen" => "screen",
        "blendoverlay" => "overlay",
        "blenddarken" => "darken",
        "blendlighten" => "lighten",
        "blenddodge" => "color-dodge",
        "blendburn" => "color-burn",
        "blendhardlight" => "hard-light",
        "blendsoftlight" => "soft-light",
        "blenddifference" => "difference",
        "blendexclusion" => "exclusion",
        _ => return None,
    })
}
