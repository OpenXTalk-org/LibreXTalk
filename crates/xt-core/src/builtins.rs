//! Built-in functions: numbers, text, time, and the parameters of the
//! running handler (spec section 6, FUN-1 to FUN-5).
//!
//! A user-defined function with the same name takes precedence, so the VM
//! only comes here when no handler of that name exists.

use crate::ast::ChunkKind;
use crate::error::XtError;
use crate::interp::to_number;

/// What a built-in function can see of the running script.
pub struct CallContext<'a> {
    /// The name of the handler that is running.
    pub handler_name: &'a str,
    /// The arguments that handler was called with.
    pub args: &'a [String],
    /// Whether that handler was called as a function (for `the params`).
    pub in_function: bool,
    /// A random number for `random`.
    pub rand: u64,
    /// The time now, since 1970, from the host (`Host::now`).
    pub now: std::time::Duration,
    /// The delimiters (DLM-1), for `itemOffset` and `lineOffset`.
    pub delims: &'a crate::chunk::Delims,
    /// `the numberFormat` of the calling handler (NUM-1).
    pub number_format: &'a crate::interp::NumberFormat,
    /// `the caseSensitive` and `the wholeMatches` of the calling handler.
    pub text_rules: crate::interp::TextRules,
}

const NAMES: &[&str] = &[
    "abs",
    "round",
    "trunc",
    "sqrt",
    "sin",
    "cos",
    "tan",
    "atan",
    "asin",
    "acos",
    "atan2",
    "ln",
    "exp",
    "exp2",
    "exp10",
    "log2",
    "log10",
    "min",
    "max",
    "average",
    "avg",
    "sum",
    "median",
    "variance",
    "populationvariance",
    "standarddeviation",
    "populationstandarddeviation",
    "averagedeviation",
    "geometricmean",
    "harmonicmean",
    "ceiling",
    "floor",
    "statround",
    "annuity",
    "compound",
    "exp1",
    "ln1",
    "random",
    "mod",
    "div",
    "length",
    "len",
    "format",
    "offset",
    "wordoffset",
    "itemoffset",
    "lineoffset",
    "byteoffset",
    "codepointoffset",
    "codeunitoffset",
    "truewordoffset",
    "segmentoffset",
    "sentenceoffset",
    "paragraphoffset",
    "tokenoffset",
    "toupper",
    "fontsizes",
    "fontstyles",
    "tolower",
    "numtochar",
    "chartonum",
    "numtocodepoint",
    "codepointtonum",
    "mactoiso",
    "isotomac",
    "numtonativechar",
    "nativechartonum",
    "uniencode",
    "unidecode",
    "baseconvert",
    "isnumber",
    "seconds",
    "ticks",
    "heapspace",
    "milliseconds",
    "microseconds",
    "long microseconds",
    "long seconds",
    "long ticks",
    "long milliseconds",
    "param",
    "paramcount",
    "params",
];

/// The names of the native built-in functions, lowercase (for the
/// dictionary's coverage check, DIC-2).
pub fn names() -> &'static [&'static str] {
    NAMES
}

/// SYN-1: other names for built-in functions, as OpenXTalk accepts them
/// (its `the functionNames`, observed in OXT-Beyond 2026-12-23), each to
/// the name the engine keeps. `the secs` is `the seconds`. `second` is not
/// here: `the second word of x` is an ordinal.
const SYNONYMS: &[(&str, &str)] = &[
    ("secs", "seconds"),
    ("sec", "seconds"),
    ("millisecs", "milliseconds"),
    ("millisec", "milliseconds"),
    ("millisecond", "milliseconds"),
    ("tick", "ticks"),
    // SYN-6: the statistics functions' other names, as OXT-Beyond's
    // dictionary gives them (2026-12-23).
    ("ceil", "ceiling"),
    ("stddev", "standarddeviation"),
    ("sampstddev", "standarddeviation"),
    ("samplestandarddeviation", "standarddeviation"),
    ("popstddev", "populationstandarddeviation"),
    ("sampvariance", "variance"),
    ("samplevariance", "variance"),
    ("popvariance", "populationvariance"),
    ("avgdev", "averagedeviation"),
    ("arithmeticmean", "average"),
    ("mean", "average"),
    // OXT-Beyond 9.7.1, 2026-12-25.
    ("upper", "toupper"),
    ("lower", "tolower"),
];

/// The name the engine keeps for a built-in function, lowercase (SYN-1).
pub fn canonical_name(name: &str) -> String {
    let lower = name.to_lowercase();
    SYNONYMS
        .iter()
        .find(|(short, _)| *short == lower)
        .map_or(lower, |(_, long)| long.to_string())
}

/// Every other name of a built-in function (SYN-1), for the dictionary.
pub fn synonym_names() -> impl Iterator<Item = (&'static str, &'static str)> {
    SYNONYMS.iter().copied()
}

pub fn is_builtin(name: &str) -> bool {
    NAMES.contains(&canonical_name(name).as_str())
}

/// Is this one of the built-in functions' own names, not a synonym? For
/// EXP-7, so a variable `sec` in `char sec of x` stays a variable.
pub fn is_builtin_name(name: &str) -> bool {
    NAMES.contains(&name.to_lowercase().as_str())
}

/// What kind of value a built-in function gives, for `is strictly`
/// (TYP-3), as OpenXTalk tags them (observed in OXT-Beyond 9.7.1,
/// 2026-12-11): math and time are reals, even `trunc`, `round`, `random`
/// and `the ticks`; counts and positions are integers; the rest give
/// strings (`None`).
pub fn kind(name: &str) -> Option<crate::value::Kind> {
    use crate::value::Kind;
    match canonical_name(name).as_str() {
        "abs"
        | "round"
        | "trunc"
        | "sqrt"
        | "sin"
        | "cos"
        | "tan"
        | "atan"
        | "asin"
        | "acos"
        | "atan2"
        | "statround"
        | "ln"
        | "exp"
        | "exp2"
        | "exp10"
        | "log2"
        | "log10"
        | "min"
        | "max"
        | "random"
        | "mod"
        | "div"
        | "average"
        | "avg"
        | "sum"
        | "median"
        | "variance"
        | "populationvariance"
        | "standarddeviation"
        | "populationstandarddeviation"
        | "averagedeviation"
        | "geometricmean"
        | "harmonicmean"
        | "ceiling"
        | "floor"
        | "annuity"
        | "compound"
        | "exp1"
        | "ln1"
        | "seconds"
        | "ticks"
        | "milliseconds"
        | "microseconds"
        | "long microseconds"
        | "long seconds"
        | "long ticks"
        | "long milliseconds" => Some(Kind::Real),
        "length" | "len" | "offset" | "wordoffset" | "itemoffset" | "lineoffset" | "byteoffset"
        | "codepointoffset" | "codeunitoffset" | "truewordoffset" | "segmentoffset"
        | "sentenceoffset" | "paragraphoffset" | "tokenoffset" | "chartonum" | "codepointtonum"
        | "nativechartonum" | "paramcount" | "heapspace" => Some(Kind::Integer),
        "isnumber" => Some(Kind::Boolean),
        _ => None,
    }
}

/// UNI-9: OpenXTalk's deprecated `uniEncode` and `uniDecode`, between
/// single-byte text and UTF-16, as its dictionary describes them. Bytes
/// are characters 0 to 255 both ways (BIN-2, BIN-3), so the results work
/// with `textDecode` and the byte chunks. UTF-16 is little-endian, as on
/// the Intel and ARM machines OpenXTalk runs on. With no language, a byte
/// gains a zero byte after it, and `uniDecode` keeps the first byte of each
/// pair (an odd last byte is left out). A language reads or writes the
/// single-byte side in its set: "English" and "ANSI" CP1252, "Roman"
/// MacRoman, "UTF8" UTF-8; "Unicode" and "w" are UTF-16 already, so the
/// bytes are kept. The Asian, Cyrillic, Greek, and other sets aren't built.
fn uni_code(name: &str, input: &str, language: Option<&str>) -> Result<String, XtError> {
    use crate::charsets::Charset;
    let bytes = crate::value::text_bytes(input);
    let as_text = |b: &[u8]| -> String { b.iter().map(|&x| char::from(x)).collect() };
    let lang = language.map(|l| l.trim().to_lowercase());
    enum Side {
        Bytes,
        Set(Charset),
        Utf8,
        Utf16,
    }
    let side = match lang.as_deref() {
        None | Some("") => Side::Bytes,
        Some("english") | Some("ansi") => Side::Set(Charset::Cp1252),
        Some("roman") => Side::Set(Charset::MacRoman),
        Some("utf8") | Some("utf-8") => Side::Utf8,
        Some("unicode") | Some("w") => Side::Utf16,
        Some(_) => {
            let other = language.unwrap_or_default().trim();
            return Err(XtError::new(format!(
                "{name}: the {other} language's encoding isn't built; use \"English\", \"Roman\", \"UTF8\", or \"Unicode\""
            )));
        }
    };
    let utf16 =
        |text: &str| -> Vec<u8> { text.encode_utf16().flat_map(u16::to_le_bytes).collect() };
    if name.eq_ignore_ascii_case("uniencode") {
        Ok(as_text(&match side {
            Side::Bytes => bytes.iter().flat_map(|&b| [b, 0]).collect(),
            Side::Set(set) => utf16(&set.decode(&bytes)),
            // UTF-8 bytes, or, when they aren't valid UTF-8, the text itself
            // (`uniEncode("é", "UTF8")`: "é" alone is the byte 0xE9, BIN-3).
            Side::Utf8 => match std::str::from_utf8(&bytes) {
                Ok(text) => utf16(text),
                Err(_) => utf16(input),
            },
            Side::Utf16 => bytes.into_owned(),
        }))
    } else {
        let pairs = bytes.as_chunks::<2>().0;
        let text = || {
            let units: Vec<u16> = pairs.iter().map(|&p| u16::from_le_bytes(p)).collect();
            String::from_utf16_lossy(&units)
        };
        Ok(as_text(&match side {
            Side::Bytes => pairs.iter().map(|p| p[0]).collect(),
            Side::Set(set) => set.encode(&text()),
            Side::Utf8 => text().into_bytes(),
            Side::Utf16 => bytes.into_owned(),
        }))
    }
}

/// SYN-3: a long time as OXT-Beyond writes it, six decimal places with
/// the trailing zeros left off (`1798005067364.09082`, observed
/// 2026-12-23), whatever the numberFormat.
fn six_places(n: f64) -> String {
    let text = format!("{n:.6}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// DAT-8: `the long microseconds` of a time since 1970: whole
/// microseconds, then the clock's fraction of one, trailing zeros left off.
pub(crate) fn long_microseconds(now: std::time::Duration) -> String {
    let micros = now.as_micros();
    let nanos = now.subsec_nanos() % 1000;
    if nanos == 0 {
        micros.to_string()
    } else {
        let frac = format!("{nanos:03}");
        format!("{micros}.{}", frac.trim_end_matches('0'))
    }
}

/// Functions that can be written as `the name` with no arguments.
pub fn takes_no_args(name: &str) -> bool {
    matches!(
        canonical_name(name).as_str(),
        "seconds"
            | "ticks"
            | "milliseconds"
            | "microseconds"
            | "paramcount"
            | "params"
            | "heapspace"
    )
}

/// Where `find` first is in `all`, from 0.
fn place_of<T: PartialEq>(find: &[T], all: &[T]) -> Option<usize> {
    if find.is_empty() {
        return None;
    }
    all.windows(find.len()).position(|w| w == find)
}

/// NUM-15: `statRound`, as OpenXTalk does it (observed in OXT-Beyond 9.7.1,
/// 2026-12-25): to a whole number, or to tens and up, a half goes to the
/// even one (2.5 to 2, 3.5 to 4); to decimal places it goes away from zero
/// (1.25 to 1.3).
fn stat_round(n: f64, places: f64) -> f64 {
    let scale = 10f64.powf(places.trunc().abs());
    if places >= 1.0 {
        (n * scale).round() / scale
    } else {
        (n / scale).round_ties_even() * scale
    }
}

/// NUM-13: the numbers given to a list function (`min`, `max`, `average`):
/// each argument may itself be a list of numbers separated by commas, as
/// in HyperCard, so `max(tScores)` works as well as `max(3, 1, 2)`.
/// Empty items are skipped; there must be at least one number.
fn number_list(name: &str, args: &[String]) -> Result<Vec<f64>, XtError> {
    let mut numbers = Vec::new();
    for arg in args {
        for item in arg.split(',') {
            if !item.trim().is_empty() {
                numbers.push(to_number(item)?);
            }
        }
    }
    if numbers.is_empty() {
        return Err(XtError::new(format!("{name} needs at least one number")));
    }
    Ok(numbers)
}

/// NUM-14: the numbers given to a statistics function, as `number_list`
/// reads them, but with none at all allowed, as OpenXTalk allows it.
fn stats_list(args: &[String]) -> Result<Vec<f64>, XtError> {
    let mut numbers = Vec::new();
    for arg in args {
        for item in arg.split(',') {
            if !item.trim().is_empty() {
                numbers.push(to_number(item)?);
            }
        }
    }
    Ok(numbers)
}

fn mean(n: &[f64]) -> f64 {
    if n.is_empty() {
        0.0
    } else {
        n.iter().sum::<f64>() / n.len() as f64
    }
}

/// The spread of the numbers around their mean: divided by one less than
/// the count for a sample, by the count for a whole population. Fewer than
/// two numbers have none (OpenXTalk gives 0).
fn variance(n: &[f64], sample: bool) -> f64 {
    let count = n.len() as f64 - if sample { 1.0 } else { 0.0 };
    if n.len() < 2 || count <= 0.0 {
        return 0.0;
    }
    let m = mean(n);
    n.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / count
}

fn arity(name: &str, args: &[String], min: usize, max: usize) -> Result<(), XtError> {
    if args.len() >= min && args.len() <= max {
        return Ok(());
    }
    let expected = if min == max {
        format!("{min}")
    } else if max == usize::MAX {
        format!("{min} or more")
    } else {
        format!("{min} to {max}")
    };
    Err(XtError::new(format!(
        "{name} expects {expected} argument(s) but got {}",
        args.len()
    )))
}

/// The optional third argument of the offset functions: how many to skip.
fn skip_count(name: &str, args: &[String]) -> Result<usize, XtError> {
    match args.get(2) {
        None => Ok(0),
        Some(s) => {
            let n = to_number(s)?;
            if n < 0.0 {
                return Err(XtError::new(format!("{name} can't skip a negative number")));
            }
            Ok(n.trunc() as usize)
        }
    }
}

fn one_number(name: &str, args: &[String]) -> Result<f64, XtError> {
    arity(name, args, 1, 1)?;
    to_number(&args[0])
}

fn two_numbers(name: &str, args: &[String]) -> Result<(f64, f64), XtError> {
    arity(name, args, 2, 2)?;
    Ok((to_number(&args[0])?, to_number(&args[1])?))
}

/// Call a built-in function. The caller has checked `is_builtin`.
pub fn call(name: &str, args: &[String], ctx: &CallContext) -> Result<String, XtError> {
    match canonical_name(name).as_str() {
        "abs" => Ok(ctx.number_format.format(one_number(name, args)?.abs())),
        // With places, as in LiveCode; fewer than none rounds to tens,
        // hundreds, and so on (NUM-16).
        "round" => {
            arity(name, args, 1, 2)?;
            let n = to_number(&args[0])?;
            let places = args.get(1).map_or(Ok(0.0), |p| to_number(p))?;
            let scale = 10f64.powi(places.clamp(-300.0, 300.0) as i32);
            let scaled = n * scale;
            // Too large to have any decimals: as it is.
            let rounded = if scaled.is_finite() {
                scaled.round() / scale
            } else {
                n
            };
            Ok(ctx.number_format.format(rounded))
        }
        "trunc" => Ok(ctx.number_format.format(one_number(name, args)?.trunc())),
        "sqrt" => {
            let n = one_number(name, args)?;
            if n < 0.0 {
                return Err(XtError::new(
                    "Can't take the square root of a negative number",
                ));
            }
            Ok(ctx.number_format.format(n.sqrt()))
        }
        "sin" => Ok(ctx.number_format.format(one_number(name, args)?.sin())),
        "cos" => Ok(ctx.number_format.format(one_number(name, args)?.cos())),
        "tan" => Ok(ctx.number_format.format(one_number(name, args)?.tan())),
        "atan" => Ok(ctx.number_format.format(one_number(name, args)?.atan())),
        "asin" | "acos" => {
            let n = one_number(name, args)?;
            if !(-1.0..=1.0).contains(&n) {
                return Err(XtError::new(format!("{name} needs a number from -1 to 1")));
            }
            let angle = if name.eq_ignore_ascii_case("asin") {
                n.asin()
            } else {
                n.acos()
            };
            Ok(ctx.number_format.format(angle))
        }
        "atan2" => {
            let (y, x) = two_numbers(name, args)?;
            Ok(ctx.number_format.format(y.atan2(x)))
        }
        "statround" => {
            arity(name, args, 1, 2)?;
            let n = to_number(&args[0])?;
            let places = args.get(1).map_or(Ok(0.0), |p| to_number(p))?;
            Ok(ctx.number_format.format(stat_round(n, places)))
        }
        "exp" => Ok(ctx.number_format.format(one_number(name, args)?.exp())),
        // 2 or 10 raised to a power, as in LiveCode (NUM-2).
        "exp2" => Ok(ctx.number_format.format(one_number(name, args)?.exp2())),
        "exp10" => Ok(ctx
            .number_format
            .format(10f64.powf(one_number(name, args)?))),
        "log2" | "log10" => {
            let n = one_number(name, args)?;
            if n <= 0.0 {
                return Err(XtError::new(format!("{name} needs a number above 0")));
            }
            Ok(ctx
                .number_format
                .format(if name.eq_ignore_ascii_case("log2") {
                    n.log2()
                } else {
                    n.log10()
                }))
        }
        "ln" => {
            let n = one_number(name, args)?;
            if n <= 0.0 {
                return Err(XtError::new(
                    "Can't take the logarithm of a number that is not positive",
                ));
            }
            Ok(ctx.number_format.format(n.ln()))
        }
        "min" | "max" => {
            let numbers = number_list(name, args)?;
            let mut best = numbers[0];
            for &n in &numbers[1..] {
                if name.eq_ignore_ascii_case("min") {
                    best = best.min(n);
                } else {
                    best = best.max(n);
                }
            }
            Ok(ctx.number_format.format(best))
        }
        // NUM-10: HyperCard 1.0's average, and `avg` as OpenXION and
        // LiveCode spell it.
        "average" | "avg" => {
            let numbers = number_list(name, args)?;
            let total: f64 = numbers.iter().sum();
            Ok(ctx.number_format.format(total / numbers.len() as f64))
        }
        // NUM-14: the statistics functions, as OXT-Beyond computes them
        // (observed 2026-12-23): empty items are skipped and no numbers at
        // all give 0; the sample forms divide by one less than the count.
        "sum" => Ok(ctx.number_format.format(stats_list(args)?.iter().sum())),
        "median" => {
            let mut n = stats_list(args)?;
            n.sort_by(f64::total_cmp);
            let m = match n.len() {
                0 => 0.0,
                len if len % 2 == 1 => n[len / 2],
                len => (n[len / 2 - 1] + n[len / 2]) / 2.0,
            };
            Ok(ctx.number_format.format(m))
        }
        "variance" => Ok(ctx.number_format.format(variance(&stats_list(args)?, true))),
        "populationvariance" => Ok(ctx
            .number_format
            .format(variance(&stats_list(args)?, false))),
        "standarddeviation" => Ok(ctx
            .number_format
            .format(variance(&stats_list(args)?, true).sqrt())),
        "populationstandarddeviation" => Ok(ctx
            .number_format
            .format(variance(&stats_list(args)?, false).sqrt())),
        "averagedeviation" => {
            let n = stats_list(args)?;
            let mean = mean(&n);
            let spread = if n.is_empty() {
                0.0
            } else {
                n.iter().map(|x| (x - mean).abs()).sum::<f64>() / n.len() as f64
            };
            Ok(ctx.number_format.format(spread))
        }
        "geometricmean" => {
            let n = stats_list(args)?;
            let g = if n.is_empty() {
                0.0
            } else {
                n.iter().product::<f64>().powf(1.0 / n.len() as f64)
            };
            Ok(ctx.number_format.format(g))
        }
        "harmonicmean" => {
            let n = stats_list(args)?;
            let h = if n.is_empty() {
                0.0
            } else {
                n.len() as f64 / n.iter().map(|x| 1.0 / x).sum::<f64>()
            };
            Ok(ctx.number_format.format(h))
        }
        // NUM-14: the nearest whole number up, and down, as in OpenXTalk.
        "ceiling" => Ok(ctx.number_format.format(one_number(name, args)?.ceil())),
        "floor" => Ok(ctx.number_format.format(one_number(name, args)?.floor())),
        // NUM-11: HyperCard 1.0's money functions. `annuity(rate, periods)`
        // is the present value of one payment a period, (1 - (1+rate)^-n) / rate;
        // `compound(rate, periods)` is what one unit grows to, (1+rate)^n.
        "annuity" => {
            let (rate, periods) = two_numbers(name, args)?;
            let value = if rate == 0.0 {
                // The limit as the rate goes to 0: one payment per period.
                periods
            } else {
                (1.0 - (1.0 + rate).powf(-periods)) / rate
            };
            Ok(ctx.number_format.format(value))
        }
        "compound" => {
            let (rate, periods) = two_numbers(name, args)?;
            Ok(ctx.number_format.format((1.0 + rate).powf(periods)))
        }
        // NUM-12: e^x - 1 and ln(1 + x), exact for small x (HyperCard 1.0).
        "exp1" => Ok(ctx.number_format.format(one_number(name, args)?.exp_m1())),
        "ln1" => {
            let n = one_number(name, args)?;
            if n <= -1.0 {
                return Err(XtError::new("ln1 needs a number above -1"));
            }
            Ok(ctx.number_format.format(n.ln_1p()))
        }
        "random" => {
            let limit = one_number(name, args)?.trunc();
            if limit < 1.0 {
                return Err(XtError::new("random needs a number of 1 or more"));
            }
            let limit = limit as u64;
            Ok(((ctx.rand % limit) + 1).to_string())
        }
        "mod" | "div" => {
            let (a, b) = two_numbers(name, args)?;
            if b == 0.0 {
                return Err(XtError::new("Can't divide by zero"));
            }
            if name.eq_ignore_ascii_case("mod") {
                Ok(ctx.number_format.format(a % b))
            } else {
                Ok(ctx.number_format.format((a / b).trunc()))
            }
        }
        // `len` is LiveCode's synonym (FN-1).
        "length" | "len" => {
            arity(name, args, 1, 1)?;
            Ok(args[0].chars().count().to_string())
        }
        "format" => {
            arity(name, args, 1, usize::MAX)?;
            crate::printf::format(&args[0], &args[1..])
        }
        "offset" => {
            // offset(find, text [, skip]): where `find` first appears after
            // the first `skip` characters, counted from there (TXT-3).
            arity(name, args, 2, 3)?;
            let skip = skip_count(name, args)?;
            let case = ctx.text_rules.case_sensitive;
            let fold = |s: &str| {
                if case {
                    s.to_string()
                } else {
                    s.to_lowercase()
                }
            };
            let needle = fold(&args[0]);
            let rest: String = fold(&args[1]).chars().skip(skip).collect();
            if needle.is_empty() {
                return Ok("0".to_string());
            }
            match rest.find(&needle) {
                Some(byte_index) => Ok((rest[..byte_index].chars().count() + 1).to_string()),
                None => Ok("0".to_string()),
            }
        }
        // TXT-5: as OpenXTalk (observed in OXT-Beyond 9.7.1, 2026-12-25):
        // bytes are always compared exactly, and counted after the skipped
        // ones, as `offset` counts; codepoints and codeunits are counted
        // from the start of the text, whatever is skipped.
        "byteoffset" => {
            arity(name, args, 2, 3)?;
            let skip = skip_count(name, args)?;
            let find = crate::value::text_bytes(&args[0]);
            let bytes = crate::value::text_bytes(&args[1]);
            let rest = bytes.get(skip..).unwrap_or_default();
            Ok(place_of(&find, rest).map_or(0, |i| i + 1).to_string())
        }
        "codepointoffset" | "codeunitoffset" => {
            arity(name, args, 2, 3)?;
            let skip = skip_count(name, args)?;
            // Folded a character at a time, so the counts stay the text's.
            let fold = |s: &str| -> String {
                s.chars()
                    .map(|c| match c.to_lowercase().next() {
                        Some(small) if !ctx.text_rules.case_sensitive => small,
                        _ => c,
                    })
                    .collect()
            };
            let (find, text) = (fold(&args[0]), fold(&args[1]));
            let found = if name.eq_ignore_ascii_case("codeunitoffset") {
                let units = |s: &str| s.encode_utf16().collect::<Vec<u16>>();
                place_of(&units(&find), units(&text).get(skip..).unwrap_or_default())
            } else {
                let points = |s: &str| s.chars().collect::<Vec<char>>();
                place_of(
                    &points(&find),
                    points(&text).get(skip..).unwrap_or_default(),
                )
            };
            Ok(found.map_or(0, |i| i + skip + 1).to_string())
        }
        "wordoffset" | "itemoffset" | "lineoffset" | "truewordoffset" | "segmentoffset"
        | "sentenceoffset" | "paragraphoffset" | "tokenoffset" => {
            // The number of the first word, item, or line that contains
            // `find`, ignoring case, after the first `skip` of them, counted
            // from there; 0 if none does (TXT-3). The same for the newer
            // chunks (CHK-26, observed in OXT-Beyond 2026-12-23): a sentence
            // keeps its trailing spaces, so with the wholeMatches the text
            // must have them too.
            arity(name, args, 2, 3)?;
            let skip = skip_count(name, args)?;
            let kind = match name.to_lowercase().as_str() {
                "wordoffset" => ChunkKind::Word,
                "itemoffset" => ChunkKind::Item,
                "truewordoffset" => ChunkKind::TrueWord,
                "segmentoffset" => ChunkKind::Segment,
                "sentenceoffset" => ChunkKind::Sentence,
                "paragraphoffset" => ChunkKind::Paragraph,
                "tokenoffset" => ChunkKind::Token,
                _ => ChunkKind::Line,
            };
            let case = ctx.text_rules.case_sensitive;
            let fold = |s: &str| {
                if case {
                    s.to_string()
                } else {
                    s.to_lowercase()
                }
            };
            let needle = fold(&args[0]);
            if needle.is_empty() {
                return Ok("0".to_string());
            }
            let text = &args[1];
            // With the wholeMatches, the piece must be the text; otherwise
            // it need only contain it (TXT-4).
            let whole = ctx.text_rules.whole_matches;
            let found = crate::chunk::spans(text, kind, ctx.delims)
                .into_iter()
                .skip(skip)
                .position(|(a, b)| {
                    let piece = fold(&text[a..b]);
                    if whole {
                        piece == needle
                    } else {
                        piece.contains(&needle)
                    }
                });
            Ok(found.map_or(0, |i| i + 1).to_string())
        }
        // FNT-7: every font here can be drawn at any size, which OpenXTalk's
        // dictionary writes as 0, and in these styles, one per line.
        "fontsizes" => {
            arity(name, args, 1, 1)?;
            Ok("0".to_string())
        }
        "fontstyles" => {
            arity(name, args, 2, 3)?;
            // The faces of a family (OXT-Beyond's own) aren't known here.
            if args.len() == 3 {
                return Ok(String::new());
            }
            Ok("plain\nbold\nitalic\nbold-italic".to_string())
        }
        "toupper" => {
            arity(name, args, 1, 1)?;
            Ok(args[0].to_uppercase())
        }
        "tolower" => {
            arity(name, args, 1, 1)?;
            Ok(args[0].to_lowercase())
        }
        // Characters are Unicode already, so `numToCodepoint` and
        // `codepointToNum` (VAL-17), LiveCode 7's names, are the same.
        "numtochar" | "numtocodepoint" => {
            let n = one_number(name, args)?.trunc();
            match u32::try_from(n as i64).ok().and_then(char::from_u32) {
                Some(c) => Ok(c.to_string()),
                None => Err(XtError::new(format!(
                    "{} is not a character code",
                    ctx.number_format.format(n)
                ))),
            }
        }
        // `baseConvert("3E", 16, 10)` (VAL-18): a whole number from one base
        // to another, 2 to 36, with capital letters, as in OpenXTalk.
        "baseconvert" => {
            arity(name, args, 3, 3)?;
            let base = |i: usize| -> Result<u32, XtError> {
                let n: f64 = args[i].trim().parse().unwrap_or(0.0);
                if n.fract() == 0.0 && (2.0..=36.0).contains(&n) {
                    Ok(n as u32)
                } else {
                    Err(XtError::new(format!(
                        "baseConvert: {} is not a base from 2 to 36",
                        args[i]
                    )))
                }
            };
            let (from, to) = (base(1)?, base(2)?);
            let digits = args[0].trim();
            let mut n = u64::from_str_radix(digits, from).map_err(|_| {
                XtError::new(format!(
                    "baseConvert: \"{digits}\" is not a number in base {from}"
                ))
            })?;
            if n == 0 {
                return Ok("0".to_string());
            }
            let mut out = Vec::new();
            while n > 0 {
                let d = (n % u64::from(to)) as u32;
                out.push(char::from_digit(d, to).unwrap_or('0').to_ascii_uppercase());
                n /= u64::from(to);
            }
            Ok(out.into_iter().rev().collect())
        }
        // `isNumber(x)` (TYP-5): `x is a number` as a function.
        "isnumber" => {
            arity(name, args, 1, 1)?;
            Ok(crate::interp::parse_num(&args[0]).is_some().to_string())
        }
        // UNI-7: Mac text and ISO-8859-1. Characters 0 to 255 stand for bytes,
        // as binary data does as text (BIN-2): `macToISO` reads each as a
        // MacRoman byte and gives the character it means (138 is ä, 228, as
        // OXT-Beyond gives it); `isoToMac` gives each character's MacRoman
        // byte, `?` for one MacRoman lacks. Wider characters pass through
        // `macToISO` as they are.
        "mactoiso" => {
            arity(name, args, 1, 1)?;
            Ok(args[0]
                .chars()
                .map(|c| match u8::try_from(c as u32) {
                    Ok(b) => crate::charsets::mac_roman_char(b),
                    Err(_) => c,
                })
                .collect())
        }
        "isotomac" => {
            arity(name, args, 1, 1)?;
            Ok(crate::charsets::Charset::MacRoman
                .encode(&args[0])
                .into_iter()
                .map(char::from)
                .collect())
        }
        // UNI-8: the platform's native set (UNI-5): MacRoman on a Mac.
        "numtonativechar" => {
            let n = one_number(name, args)?.trunc();
            let native = crate::charsets::native_for(&crate::interp::platform());
            match u8::try_from(n as i64) {
                Ok(b) => Ok(native.char_of(b).to_string()),
                Err(_) => Err(XtError::new(format!(
                    "{} is not a native character code (0 to 255)",
                    ctx.number_format.format(n)
                ))),
            }
        }
        "nativechartonum" => {
            arity(name, args, 1, 1)?;
            let native = crate::charsets::native_for(&crate::interp::platform());
            match args[0].chars().next() {
                // A character the native set lacks is `?`, 63, as
                // OXT-Beyond's dictionary says.
                Some(c) => Ok(native.byte_of(c).unwrap_or(b'?').to_string()),
                None => Err(XtError::new("nativeCharToNum needs a character")),
            }
        }
        "uniencode" | "unidecode" => {
            arity(name, args, 1, 2)?;
            uni_code(name, &args[0], args.get(1).map(String::as_str))
        }
        "chartonum" | "codepointtonum" => {
            arity(name, args, 1, 1)?;
            match args[0].chars().next() {
                Some(c) => Ok((c as u32).to_string()),
                None => Err(XtError::new("charToNum needs a character")),
            }
        }
        "seconds" => {
            arity(name, args, 0, 0)?;
            Ok(ctx.now.as_secs().to_string())
        }
        "ticks" => {
            arity(name, args, 0, 0)?;
            Ok(((ctx.now.as_secs_f64() * 60.0) as u64).to_string())
        }
        // MHC-31: HyperCard's free memory, in bytes. Stacks ask whether
        // there is enough for a picture or a sound, and there is: always
        // the largest number HyperCard could have given.
        "heapspace" => {
            arity(name, args, 0, 0)?;
            Ok(i32::MAX.to_string())
        }
        "milliseconds" => {
            arity(name, args, 0, 0)?;
            Ok(ctx.now.as_millis().to_string())
        }
        // DAT-8: whole microseconds since 1970, as HyperXTalk and
        // OXT-Beyond give them. The host's clock decides how fine they
        // are: a browser counts in whole milliseconds, or coarser.
        "microseconds" => {
            arity(name, args, 0, 0)?;
            Ok(ctx.now.as_micros().to_string())
        }
        // `the long microseconds`: with the fraction of a microsecond the
        // clock has (nanoseconds / 1000), trailing zeros left off.
        // DAT-7, SYN-3: the seconds, ticks, and milliseconds with their
        // fraction, as OXT-Beyond gives them (observed 2026-12-23).
        "long seconds" => {
            arity(name, args, 0, 0)?;
            Ok(six_places(ctx.now.as_secs_f64()))
        }
        "long ticks" => {
            arity(name, args, 0, 0)?;
            Ok(six_places(ctx.now.as_secs_f64() * 60.0))
        }
        "long milliseconds" => {
            arity(name, args, 0, 0)?;
            Ok(six_places(ctx.now.as_secs_f64() * 1000.0))
        }
        "long microseconds" => {
            arity(name, args, 0, 0)?;
            Ok(long_microseconds(ctx.now))
        }
        "param" => {
            let n = one_number(name, args)?.trunc() as i64;
            if n == 0 {
                Ok(ctx.handler_name.to_string())
            } else if n >= 1 && (n as usize) <= ctx.args.len() {
                Ok(ctx.args[(n - 1) as usize].clone())
            } else {
                Ok(String::new())
            }
        }
        "paramcount" => {
            arity(name, args, 0, 0)?;
            Ok(ctx.args.len().to_string())
        }
        // HND-22: as OpenXTalk documents it (OXT-Beyond's Dictionary,
        // 2026-12-16): the handler's name, then each argument in quotes,
        // separated by commas; after a space in a message handler
        // (`myHandler "2","A"`), in parentheses in a function handler
        // (`myFunction("red","green")`). Before this, only the arguments.
        "params" => {
            arity(name, args, 0, 0)?;
            let quoted: Vec<String> = ctx.args.iter().map(|a| format!("\"{a}\"")).collect();
            let list = quoted.join(",");
            Ok(if ctx.in_function {
                format!("{}({list})", ctx.handler_name)
            } else if list.is_empty() {
                ctx.handler_name.to_string()
            } else {
                format!("{} {list}", ctx.handler_name)
            })
        }
        _ => Err(XtError::new(format!("Unknown function '{name}'"))),
    }
}
