//! Dates and times (CLAUDE.md open question 9; rules DAT-1 to DAT-6).
//!
//! Pure calendar arithmetic on seconds since 1970-01-01 00:00 UTC, with no
//! dependencies: the proleptic Gregorian calendar, by Howard Hinnant's
//! public-domain day-number algorithms. The engine has no clock and no time
//! zone of its own: the host gives the time (`Host::now`) and the local
//! offset from UTC (`Host::utc_offset`), so everything here takes them.
//!
//! The formats are LiveCode's English ones, as remembered (to check against
//! OXT's documentation):
//!
//! | format | example |
//! |---|---|
//! | short date (`the date`) | `11/29/26` |
//! | abbreviated date | `Sun, Nov 29, 2026` |
//! | long date | `Sunday, November 29, 2026` |
//! | short time (`the time`) | `3:05 PM`, or `15:05` (24-hour) |
//! | long time | `3:05:12 PM`, or `15:05:12` |
//! | internet date | `Sun, 29 Nov 2026 15:05:12 -0800` |
//! | dateItems | `2026,11,29,15,5,12,1` (weekday 1 is Sunday) |
//! | system date, time (DAT-9) | the host's own, else the English ones |
//! | seconds | `1795964712` |

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const DAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

/// Two-digit years at or below this are 20xx, above it 19xx (DAT-4), until a
/// script sets `the centuryCutoff` (DAT-12).
pub const CENTURY_CUTOFF: i64 = 35;

/// A format to show a date or time in (DAT-1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Format {
    Seconds,
    DateItems,
    ShortDate,
    AbbrevDate,
    LongDate,
    ShortTime,
    AbbrevTime,
    LongTime,
    InternetDate,
    /// `the system date` and its relatives (DAT-9): a date or time in the
    /// person's own language and order, which the host gives; this English
    /// format when it gives none.
    System(SystemForm),
    /// `the english date` and its relatives: English also while the
    /// useSystemDate is true (DAT-14).
    English(SystemForm),
}

/// The date and time forms that have a system version (DAT-9).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SystemForm {
    ShortDate,
    AbbrevDate,
    LongDate,
    ShortTime,
    AbbrevTime,
    LongTime,
}

impl SystemForm {
    /// The English format a system form falls back to.
    pub fn english(self) -> Format {
        match self {
            SystemForm::ShortDate => Format::ShortDate,
            SystemForm::AbbrevDate => Format::AbbrevDate,
            SystemForm::LongDate => Format::LongDate,
            SystemForm::ShortTime => Format::ShortTime,
            SystemForm::AbbrevTime => Format::AbbrevTime,
            SystemForm::LongTime => Format::LongTime,
        }
    }
}

impl Format {
    /// DAT-14: this form as the person's system writes it, for those that
    /// have a system version.
    pub fn of_system(self) -> Format {
        Format::System(match self {
            Format::ShortDate => SystemForm::ShortDate,
            Format::AbbrevDate => SystemForm::AbbrevDate,
            Format::LongDate => SystemForm::LongDate,
            Format::ShortTime => SystemForm::ShortTime,
            Format::AbbrevTime => SystemForm::AbbrevTime,
            Format::LongTime => SystemForm::LongTime,
            other => return other,
        })
    }
}

/// How a system writes dates and times (DAT-9), as a host describes it with
/// names and texts: a pattern for each form (`date.short`, `date.abbr`,
/// `date.long`, `time.short`, `time.long`), with codes as `the dateFormat`
/// has them, and the names, one a line (`date.months.abbr`,
/// `date.months.long`, `date.days.abbr`, `date.days.long`, `time.halves`).
/// `None` if the host doesn't say how this form is written.
pub fn by_pattern<'a>(
    utc: i64,
    offset: i64,
    form: SystemForm,
    told: impl Fn(&str) -> Option<&'a str>,
) -> Option<String> {
    let pattern = told(match form {
        SystemForm::ShortDate => "date.short",
        SystemForm::AbbrevDate => "date.abbr",
        SystemForm::LongDate => "date.long",
        SystemForm::ShortTime | SystemForm::AbbrevTime => "time.short",
        SystemForm::LongTime => "time.long",
    })?;
    let p = parts_of(utc + offset);
    let day_of_week = weekday(days_from_civil(p.year, p.month, p.day));
    let name = |list: &str, n: usize| told(list)?.lines().nth(n);
    let number = |n: i64, short: bool| match short {
        true => n.to_string(),
        false => format!("{n:02}"),
    };
    let mut out = String::new();
    let mut chars = pattern.chars();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        let mut code = chars.next()?;
        let short = code == '#';
        if short {
            code = chars.next()?;
        }
        let month = (p.month - 1) as usize;
        out.push_str(&match code {
            'd' => number(p.day, short),
            'm' => number(p.month, short),
            'y' => number(p.year.rem_euclid(100), false),
            'Y' => p.year.to_string(),
            'H' => number(p.hour, short),
            'I' => number((p.hour + 11) % 12 + 1, short),
            'M' => number(p.minute, short),
            'S' => number(p.second, short),
            'b' => name("date.months.abbr", month)?.to_string(),
            'B' => name("date.months.long", month)?.to_string(),
            'a' => name("date.days.abbr", day_of_week - 1)?.to_string(),
            'A' => name("date.days.long", day_of_week - 1)?.to_string(),
            'p' => name("time.halves", usize::from(p.hour >= 12))?.to_string(),
            '%' => "%".to_string(),
            _ => return None,
        });
    }
    Some(out)
}

/// DAT-10: the names of the months and days, one a line, as OpenXTalk
/// gives them (observed in OXT-Beyond 2026-12-23): `long` (the default)
/// is the whole name, `abbr` its first three letters, `short` the number.
pub fn names(months: bool, form: &str) -> String {
    let list: &[&str] = if months { &MONTHS } else { &DAYS };
    list.iter()
        .enumerate()
        .map(|(i, name)| match form {
            "abbr" => name[..3].to_string(),
            "short" => (i + 1).to_string(),
            _ => name.to_string(),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// DAT-11: `the dateFormat` and its forms, the strftime-like patterns
/// OpenXTalk gives (observed in OXT-Beyond 2026-12-23).
pub fn date_format_pattern(form: &str) -> &'static str {
    match form {
        "long" => "%A, %B %#d, %#Y",
        "abbr" => "%a, %b %#d, %#Y",
        _ => "%#m/%#d/%y",
    }
}

/// A wall-clock moment, in some time zone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Parts {
    pub year: i64,
    pub month: i64,
    pub day: i64,
    pub hour: i64,
    pub minute: i64,
    pub second: i64,
}

/// Days since 1970-01-01 for a date (any month or day, normalized).
pub fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    // Month overflow rolls into years first.
    let y0 = year + (month - 1).div_euclid(12);
    let m = (month - 1).rem_euclid(12) + 1;
    let y = if m <= 2 { y0 - 1 } else { y0 };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468 + (day - 1)
}

/// The date of a day number.
pub fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

/// 1 for Sunday to 7 for Saturday.
pub fn weekday(days: i64) -> usize {
    // 1970-01-01 was a Thursday.
    ((days + 4).rem_euclid(7) + 1) as usize
}

pub fn parts_of(local_seconds: i64) -> Parts {
    let days = local_seconds.div_euclid(86_400);
    let secs = local_seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    Parts {
        year,
        month,
        day,
        hour: secs / 3600,
        minute: secs % 3600 / 60,
        second: secs % 60,
    }
}

/// Wall-clock parts to seconds; any part may be out of range and rolls
/// over, so dateItems can do date arithmetic (DAT-3).
pub fn seconds_of(p: Parts) -> i64 {
    days_from_civil(p.year, p.month, p.day) * 86_400 + p.hour * 3600 + p.minute * 60 + p.second
}

/// Show a moment (seconds since 1970, UTC) in a format, in the time zone
/// `offset` seconds east of UTC (DAT-1).
pub fn format(utc: i64, offset: i64, fmt: Format, twelve_hour: bool) -> String {
    let local = utc + offset;
    let p = parts_of(local);
    let wd = weekday(local.div_euclid(86_400));
    let day_name = DAYS[wd - 1];
    let month_name = MONTHS[(p.month - 1) as usize];
    let time = |seconds: bool| {
        let s = if seconds {
            format!(":{:02}", p.second)
        } else {
            String::new()
        };
        if twelve_hour {
            let h = match p.hour % 12 {
                0 => 12,
                h => h,
            };
            let ampm = if p.hour < 12 { "AM" } else { "PM" };
            format!("{h}:{:02}{s} {ampm}", p.minute)
        } else {
            format!("{}:{:02}{s}", p.hour, p.minute)
        }
    };
    match fmt {
        Format::Seconds => utc.to_string(),
        Format::DateItems => format!(
            "{},{},{},{},{},{},{}",
            p.year, p.month, p.day, p.hour, p.minute, p.second, wd
        ),
        Format::ShortDate => format!("{}/{}/{:02}", p.month, p.day, p.year.rem_euclid(100)),
        Format::AbbrevDate => format!(
            "{}, {} {}, {}",
            &day_name[..3],
            &month_name[..3],
            p.day,
            p.year
        ),
        Format::LongDate => format!("{day_name}, {month_name} {}, {}", p.day, p.year),
        // DAT-9: with no locale from the host, the English form.
        Format::System(form) | Format::English(form) => {
            format(utc, offset, form.english(), twelve_hour)
        }
        Format::ShortTime | Format::AbbrevTime => time(false),
        Format::LongTime => time(true),
        Format::InternetDate => {
            let sign = if offset < 0 { '-' } else { '+' };
            let off = offset.abs();
            format!(
                "{}, {} {} {} {:02}:{:02}:{:02} {sign}{:02}{:02}",
                &day_name[..3],
                p.day,
                &month_name[..3],
                p.year,
                p.hour,
                p.minute,
                p.second,
                off / 3600,
                off % 3600 / 60
            )
        }
    }
}

fn month_number(word: &str) -> Option<i64> {
    let w = word.to_lowercase();
    if w.len() < 3 {
        return None;
    }
    // A full name, or any prefix of at least three letters: Nov, Sept.
    MONTHS
        .iter()
        .position(|m| m.to_lowercase().starts_with(&w))
        .map(|i| i as i64 + 1)
}

fn is_day_name(word: &str) -> bool {
    let w = word.to_lowercase();
    w.len() >= 3 && DAYS.iter().any(|d| d.to_lowercase().starts_with(&w))
}

fn full_year(y: i64, digits: usize, cutoff: i64) -> i64 {
    if digits <= 2 {
        if y <= cutoff {
            2000 + y
        } else {
            1900 + y
        }
    } else {
        y
    }
}

fn int(s: &str) -> Option<i64> {
    if s.is_empty() || !s.chars().all(|c| c.is_ascii_digit() || c == '-') {
        return None;
    }
    s.parse().ok()
}

/// Read a date, a time, or both, in any format above (and ISO
/// `2026-11-29`), as seconds since 1970 UTC (DAT-2). A time with no date is
/// today's (`now_utc`); a date with no time is midnight. The text is in the
/// time zone `offset`, unless it names its own (`-0800`). `None` if it is
/// not a date.
pub fn parse(text: &str, offset: i64, now_utc: i64) -> Option<i64> {
    parse_with_cutoff(text, offset, now_utc, CENTURY_CUTOFF)
}

/// `parse`, with the last two-digit year that is in the 2000s (DAT-12).
pub fn parse_with_cutoff(text: &str, offset: i64, now_utc: i64, cutoff: i64) -> Option<i64> {
    let t = text.trim();
    if t.is_empty() {
        return None;
    }
    // Seconds.
    if let Ok(n) = t.parse::<f64>() {
        return n.is_finite().then_some(n.trunc() as i64);
    }
    // dateItems: three to seven whole numbers and commas only.
    if t.contains(',')
        && t.chars()
            .all(|c| c.is_ascii_digit() || c == ',' || c == '-' || c == ' ')
    {
        let n: Vec<i64> = t.split(',').map(|s| int(s.trim())).collect::<Option<_>>()?;
        if !(3..=7).contains(&n.len()) {
            return None;
        }
        let p = Parts {
            year: n[0],
            month: n[1],
            day: n[2],
            hour: *n.get(3).unwrap_or(&0),
            minute: *n.get(4).unwrap_or(&0),
            second: *n.get(5).unwrap_or(&0),
        };
        return Some(seconds_of(p) - offset);
    }
    let mut zone = None;
    let mut time: Option<(i64, i64, i64)> = None;
    let mut pm: Option<bool> = None;
    let mut month = None;
    let mut numbers: Vec<(i64, usize)> = Vec::new();
    let mut ymd: Option<(i64, i64, i64)> = None;
    for word in t
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|w| !w.is_empty())
    {
        let lower = word.to_lowercase();
        if lower == "am" || lower == "pm" {
            pm = Some(lower == "pm");
        } else if (word.starts_with('+') || word.starts_with('-')) && word.len() == 5 {
            let n = int(&word[1..])?;
            let secs = (n / 100) * 3600 + (n % 100) * 60;
            zone = Some(if word.starts_with('-') { -secs } else { secs });
        } else if word.contains(':') {
            let n: Vec<i64> = word.split(':').map(int).collect::<Option<_>>()?;
            if n.len() < 2
                || n.len() > 3
                || n[0] > 23
                || n[1] > 59
                || n.get(2).is_some_and(|s| *s > 59)
            {
                return None;
            }
            time = Some((n[0], n[1], *n.get(2).unwrap_or(&0)));
        } else if word.contains('/') {
            // M/D/Y
            let n: Vec<&str> = word.split('/').collect();
            if n.len() != 3 {
                return None;
            }
            let (m, d, y) = (int(n[0])?, int(n[1])?, int(n[2])?);
            ymd = Some((full_year(y, n[2].len(), cutoff), m, d));
        } else if word.matches('-').count() == 2
            && word.len() >= 8
            && word.chars().next().is_some_and(|c| c.is_ascii_digit())
        {
            // ISO Y-M-D
            let n: Vec<i64> = word.split('-').map(int).collect::<Option<_>>()?;
            ymd = Some((n[0], n[1], n[2]));
        } else if let Some(m) = month_number(word) {
            month = Some(m);
        } else if is_day_name(word) {
            // A day name says nothing the date doesn't.
        } else {
            // Anything else must be a number (a day or a year).
            let n = int(word)?;
            numbers.push((n, word.len()));
        }
    }
    if let Some(m) = month {
        // `Nov 29 2026` or `29 Nov 2026`: the day is the number up to 31
        // that comes first, the year the other.
        if numbers.len() != 2 {
            return None;
        }
        let (a, b) = (numbers[0], numbers[1]);
        let (day, year) = if a.0 <= 31 && a.1 <= 2 {
            (a, b)
        } else {
            (b, a)
        };
        ymd = Some((full_year(year.0, year.1, cutoff), m, day.0));
    } else if !numbers.is_empty() {
        return None;
    }
    let (year, month, day) = match ymd {
        Some(d) => d,
        None if time.is_some() => {
            let today = parts_of(now_utc + zone.unwrap_or(offset));
            (today.year, today.month, today.day)
        }
        None => return None,
    };
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let (mut hour, minute, second) = time.unwrap_or((0, 0, 0));
    match pm {
        Some(true) if hour < 12 => hour += 12,
        Some(false) if hour == 12 => hour = 0,
        _ => {}
    }
    let local = seconds_of(Parts {
        year,
        month,
        day,
        hour,
        minute,
        second,
    });
    Some(local - zone.unwrap_or(offset))
}

#[cfg(test)]
mod tests {
    use super::*;

    // 2026-11-29 15:05:12 UTC, a Sunday.
    const T: i64 = 1_795_964_712;

    #[test]
    fn day_numbers_round_trip() {
        for days in [-800_000, -1, 0, 1, 59, 60, 365, 11_016, 20_421, 2_932_896] {
            let (y, m, d) = civil_from_days(days);
            assert_eq!(days_from_civil(y, m, d), days, "{y}-{m}-{d}");
        }
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(days_from_civil(2000, 2, 29), 11_016);
        assert_eq!(weekday(0), 5, "1970-01-01 was a Thursday");
    }

    #[test]
    fn every_format_shows() {
        let f = |fmt| format(T, 0, fmt, true);
        assert_eq!(f(Format::ShortDate), "11/29/26");
        assert_eq!(f(Format::AbbrevDate), "Sun, Nov 29, 2026");
        assert_eq!(f(Format::LongDate), "Sunday, November 29, 2026");
        assert_eq!(f(Format::ShortTime), "3:05 PM");
        assert_eq!(f(Format::LongTime), "3:05:12 PM");
        assert_eq!(f(Format::DateItems), "2026,11,29,15,5,12,1");
        assert_eq!(f(Format::InternetDate), "Sun, 29 Nov 2026 15:05:12 +0000");
        assert_eq!(format(T, 0, Format::LongTime, false), "15:05:12");
        assert_eq!(
            format(T, -8 * 3600, Format::InternetDate, true),
            "Sun, 29 Nov 2026 07:05:12 -0800"
        );
        assert_eq!(
            format(T - 15 * 3600, 0, Format::ShortTime, true),
            "12:05 AM"
        );
    }

    #[test]
    fn every_format_reads_back() {
        for fmt in [Format::Seconds, Format::DateItems, Format::InternetDate] {
            assert_eq!(
                parse(&format(T, 3600, fmt, true), 3600, T),
                Some(T),
                "{fmt:?}"
            );
        }
        let midnight = T - (15 * 3600 + 5 * 60 + 12);
        for text in [
            "11/29/26",
            "11/29/2026",
            "Sun, Nov 29, 2026",
            "Sunday, November 29, 2026",
            "2026-11-29",
            "29 Nov 2026",
            "november 29 2026",
        ] {
            assert_eq!(parse(text, 0, T), Some(midnight), "{text}");
        }
        assert_eq!(parse("Sunday, November 29, 2026 3:05:12 PM", 0, T), Some(T));
        assert_eq!(parse("15:05:12", 0, T), Some(T), "a time alone is today");
        assert_eq!(parse("12:00 AM", 0, T), Some(midnight));
    }

    #[test]
    fn date_items_roll_over() {
        // November 29 plus 40 days is January 8.
        let later = parse("2026,11,69", 0, T).unwrap();
        assert_eq!(format(later, 0, Format::ShortDate, true), "1/8/27");
    }

    #[test]
    fn two_digit_years_use_the_cutoff() {
        assert_eq!(
            format(parse("1/1/35", 0, T).unwrap(), 0, Format::LongDate, true),
            "Monday, January 1, 2035"
        );
        assert_eq!(
            format(parse("1/1/36", 0, T).unwrap(), 0, Format::LongDate, true),
            "Wednesday, January 1, 1936"
        );
    }

    #[test]
    fn non_dates_are_refused() {
        for text in [
            "", "hello", "13/1/26", "2/30x/26", "25:00", "Nov 2026", "1,2",
        ] {
            assert_eq!(parse(text, 0, T), None, "{text}");
        }
    }
}
