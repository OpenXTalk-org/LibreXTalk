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
    "truewordoffset",
    "segmentoffset",
    "sentenceoffset",
    "paragraphoffset",
    "tokenoffset",
    "toupper",
    "tolower",
    "numtochar",
    "chartonum",
    "numtocodepoint",
    "codepointtonum",
    "baseconvert",
    "isnumber",
    "seconds",
    "ticks",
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
        "length" | "len" | "offset" | "wordoffset" | "itemoffset" | "lineoffset"
        | "truewordoffset" | "segmentoffset" | "sentenceoffset" | "paragraphoffset"
        | "tokenoffset" | "chartonum" | "codepointtonum" | "paramcount" => Some(Kind::Integer),
        "isnumber" => Some(Kind::Boolean),
        _ => None,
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
        "seconds" | "ticks" | "milliseconds" | "microseconds" | "paramcount" | "params"
    )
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
        "round" => Ok(ctx.number_format.format(one_number(name, args)?.round())),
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
