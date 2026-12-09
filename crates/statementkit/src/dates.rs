//! Statement date forms: IB prints `September 8, 2026` and ranges of it.

const MONTHS: [(&str, u32); 12] = [
    ("january", 1),
    ("february", 2),
    ("march", 3),
    ("april", 4),
    ("may", 5),
    ("june", 6),
    ("july", 7),
    ("august", 8),
    ("september", 9),
    ("october", 10),
    ("november", 11),
    ("december", 12),
];

/// `September 8, 2026` -> `Some("2026-09-08")`.
pub fn stated_to_iso(text: &str) -> Option<String> {
    let text = text.trim();
    let (month_word, rest) = text.split_once(' ')?;
    let (day, year) = rest.rsplit_once(' ')?;
    let day: u32 = day.strip_suffix(',')?.parse().ok()?;
    let year: u32 = year.parse().ok()?;
    let month = MONTHS
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(month_word))?
        .1;
    if !(1..=31).contains(&day) || !(1900..=2999).contains(&year) {
        return None;
    }
    Some(format!("{year:04}-{month:02}-{day:02}"))
}

/// The year of any IB-printed date form: `20260315`,
/// `2026-03-15[, time]`, `March 15, 2026`, `2026, March`.
pub fn year(text: &str) -> Option<String> {
    let t = text.trim();
    let four = |s: &str| s.len() == 4 && s.bytes().all(|b| b.is_ascii_digit());
    if t.len() >= 8 && t[..8].bytes().all(|b| b.is_ascii_digit()) {
        return Some(t[..4].to_string());
    }
    if four(&t[..t.len().min(4)]) && t.as_bytes().get(4) == Some(&b'-') {
        return Some(t[..4].to_string());
    }
    if let Some(iso) = stated_to_iso(t) {
        return Some(iso[..4].to_string());
    }
    if let Some(head) = t.split_once(", ").map(|(h, _)| h) {
        if four(head) {
            return Some(head.to_string());
        }
    }
    None
}

/// Month number from a month word or a >=3-letter prefix of one
/// (case-insensitive): `January`, `Jan`, `sep`.
fn month_of(word: &str) -> Option<u32> {
    let w = word.trim().to_ascii_lowercase();
    if w.len() < 3 {
        return None;
    }
    MONTHS
        .iter()
        .find(|(name, _)| *name == w || name.starts_with(&w))
        .map(|(_, i)| *i)
}

/// ISO first and last day of the month a label names: `Jan 2024`,
/// `January 2024`, `202401` -> `("2024-01-01", "2024-01-31")`.
/// Analysis-export series sections print labels in these forms.
pub fn month_bounds(text: &str) -> Option<(String, String)> {
    let t = text.trim();
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    let (y, m) = if t.len() == 6 && digits(t) {
        (t[..4].parse::<u32>().ok()?, t[4..].parse::<u32>().ok()?)
    } else {
        let (word, y) = t.rsplit_once(' ')?;
        (y.parse::<u32>().ok()?, month_of(word)?)
    };
    if !(1900..=2999).contains(&y) || !(1..=12).contains(&m) {
        return None;
    }
    let first = format!("{y:04}-{m:02}-01");
    let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    let next = format!("{ny:04}-{nm:02}-01");
    let last = days_to_iso(iso_to_days(&next)? - 1);
    Some((first, last))
}

/// Date cell of a portfolio-analysis series section: month forms
/// (`Jan 2026`, `202601`) first, then daily forms — slash (`01/26/26`)
/// and an 8-digit compact (`20260126`). Returns (first ISO day, last
/// ISO day, printed grain); a daily label yields one equal pair.
pub fn series_date(text: &str) -> Option<(String, String, &'static str)> {
    if let Some((first, last)) = month_bounds(text) {
        return Some((first, last, "monthly"));
    }
    if let Some(day) = slash_to_iso(text) {
        return Some((day.clone(), day, "daily"));
    }
    if text.trim().len() == 8 {
        if let Some(day) = compact_to_iso(text) {
            return Some((day.clone(), day, "daily"));
        }
    }
    None
}

/// `12/04/26` or `12/04/2026` (US slash form) ->
/// `Some("2026-12-04")`. Two-digit years pivot at 70: `26` reads 2026,
/// `99` reads 1999. Strict: exact parts, month/day in range.
pub fn slash_to_iso(text: &str) -> Option<String> {
    let t = text.trim();
    let (m, d, y) = match t.split_once('/') {
        Some((m, rest)) => {
            let (d, y) = rest.split_once('/')?;
            (m, d, y)
        }
        None => return None,
    };
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !(digits(m) && digits(d) && (digits(y) && (y.len() == 2 || y.len() == 4))) {
        return None;
    }
    let m: u32 = m.parse().ok()?;
    let d: u32 = d.parse().ok()?;
    let y: u32 = if y.len() == 2 {
        let yy: u32 = y.parse().ok()?;
        if yy < 70 { 2000 + yy } else { 1900 + yy }
    } else {
        y.parse().ok()?
    };
    if !(1900..=2999).contains(&y) || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    Some(format!("{y:04}-{m:02}-{d:02}"))
}

/// Period size of a calendar interval, in SDMX `CL_FREQ` adjective
/// forms: `daily | monthly | quarterly | annual | irregular`.
/// Calendar-aligned endpoints only (first day through last day of the
/// same month/quarter/year); anything else is `irregular`; a
/// non-ISO endpoint is `unknown`.
pub fn frequency(from: &str, to: &str) -> &'static str {
    fn parts(s: &str) -> Option<(u32, u32, u32)> {
        let d = |a: usize, b: usize| s.get(a..b)?.parse().ok();
        let (y, m, dday) = (d(0, 4)?, d(5, 7)?, d(8, 10)?);
        (s.len() == 10 && (1900..=2999).contains(&y) && (1..=12).contains(&m))
            .then_some((y, m, dday))?;
        Some((y, m, dday))
    }
    fn last_day(y: u32, m: u32) -> Option<String> {
        let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
        Some(days_to_iso(
            iso_to_days(&format!("{ny:04}-{nm:02}-01"))? - 1,
        ))
    }
    fn classify(from: &str, to: &str) -> Option<&'static str> {
        let (fy, fm, fd) = parts(from)?;
        let (ty, tm, _) = parts(to)?;
        if from == to {
            return Some("daily");
        }
        if fd != 1 || fy != ty || tm < fm {
            return Some("irregular");
        }
        if to != last_day(ty, tm)? {
            return Some("irregular");
        }
        if fm == tm {
            return Some("monthly");
        }
        if fm % 3 == 1 && tm == fm + 2 {
            return Some("quarterly");
        }
        if fm == 1 && tm == 12 {
            return Some("annual");
        }
        Some("irregular")
    }
    classify(from, to).unwrap_or("unknown")
}

/// [`frequency`] over optional endpoints: absent endpoints are
/// `unknown`.
pub fn frequency_or_unknown(from: Option<&str>, to: Option<&str>) -> &'static str {
    match (from, to) {
        (Some(a), Some(b)) => frequency(a, b),
        _ => "unknown",
    }
}

/// Grain of one printed date cell, as the SDMX `CL_FREQ` adjective:
/// `daily` when the cell carries a day (`20240105`, `1/5/24`,
/// `January 5, 2024`), `monthly` when it names a bare month
/// (`202401`, `Jan 2024`), `None` when unrecognized.
pub fn grain(text: &str) -> Option<&'static str> {
    let t = text.trim();
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if digits(t) {
        if t.len() == 6 {
            let mm: u32 = t[4..].parse().ok()?;
            return (1..=12).contains(&mm).then_some("monthly");
        }
        return compact_to_iso(t).map(|_| "daily");
    }
    if slash_to_iso(t).is_some() || stated_to_iso(t).is_some() || compact_to_iso(t).is_some() {
        return Some("daily");
    }
    if let Some((word, year)) = t.rsplit_once(' ') {
        let w = word.to_ascii_lowercase();
        if w.len() >= 3
            && year.len() == 4
            && digits(year)
            && MONTHS.iter().any(|(n, _)| n.starts_with(&w))
        {
            return Some("monthly");
        }
    }
    None
}

/// `YYYY-MM` for any IB-printed date form (see [`year`]).
pub fn month_key(text: &str) -> Option<String> {
    let t = text.trim();
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if t.len() >= 8 && digits(&t[..8]) {
        return Some(format!("{}-{}", &t[..4], &t[4..6]));
    }
    if t.len() == 6 && digits(t) {
        let mm: u32 = t[4..].parse().ok()?;
        if (1..=12).contains(&mm) {
            return Some(format!("{}-{}", &t[..4], &t[4..]));
        }
        return None;
    }
    if t.len() >= 7 && t.as_bytes().get(4) == Some(&b'-') && digits(&t[..4]) && digits(&t[5..7]) {
        return Some(t[..7].to_string());
    }
    if let Some(iso) = stated_to_iso(t).or_else(|| slash_to_iso(t)) {
        return Some(iso[..7].to_string());
    }
    if let Some((y, m)) = t.split_once(", ") {
        if y.len() == 4 && digits(y) {
            if let Some(mm) = MONTHS
                .iter()
                .find(|(n, _)| n.eq_ignore_ascii_case(m.trim()))
                .map(|(_, i)| *i)
            {
                return Some(format!("{y}-{mm:02}"));
            }
        }
    }
    None
}

/// Days since 1970-01-01 for any IB-printed date form.
pub fn date_to_days(text: &str) -> Option<i64> {
    let t = text.trim();
    let iso = if t.len() >= 8 && t[..8].bytes().all(|b| b.is_ascii_digit()) {
        format!("{}-{}-{}", &t[..4], &t[4..6], &t[6..8])
    } else if t.len() >= 10 && t.as_bytes()[4] == b'-' && t.as_bytes()[7] == b'-' {
        t[..10].to_string()
    } else if let Some(iso) = stated_to_iso(t).or_else(|| slash_to_iso(t)) {
        iso
    } else {
        t.to_string()
    };
    iso_to_days(&iso)
}

/// Days since 1970-01-01 for an ISO `YYYY-MM-DD` date (civil algorithm).
pub fn iso_to_days(iso: &str) -> Option<i64> {
    let y: i64 = iso.get(0..4)?.parse().ok()?;
    let m: i64 = iso.get(5..7)?.parse().ok()?;
    let d: i64 = iso.get(8..10)?.parse().ok()?;
    if iso.len() != 10 || iso.as_bytes()[4] != b'-' || iso.as_bytes()[7] != b'-' {
        return None;
    }
    let y = y - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146097 + doe - 719468)
}

/// ISO `YYYY-MM-DD` for days since 1970-01-01 (inverse of
/// [`iso_to_days`]).
pub fn days_to_iso(days: i64) -> String {
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

/// Compact `20240105` or ISO `2024-01-05` -> `Some("2024-01-05")`.
/// Strict: exact length, digits only, month/day in range.
pub fn compact_to_iso(text: &str) -> Option<String> {
    let t = text.trim();
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let (y, m, d) = if t.len() == 8 && digits(t) {
        (&t[..4], &t[4..6], &t[6..8])
    } else if t.len() == 10
        && digits(&t[..4])
        && digits(&t[5..7])
        && digits(&t[8..10])
        && t.as_bytes()[4] == b'-'
        && t.as_bytes()[7] == b'-'
    {
        (&t[..4], &t[5..7], &t[8..10])
    } else {
        return None;
    };
    let (y, m, d): (u32, u32, u32) = (y.parse().ok()?, m.parse().ok()?, d.parse().ok()?);
    if !(1900..=2999).contains(&y) || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    Some(format!("{y:04}-{m:02}-{d:02}"))
}

/// One period endpoint: stated month-word form or compact/ISO form.
fn endpoint(text: &str) -> Option<String> {
    stated_to_iso(text).or_else(|| compact_to_iso(text))
}

/// A `Period` value: single date or `from - to` range; endpoints are
/// stated month-word (`January 1, 2024`) or compact/ISO (`20240101`,
/// `2024-01-01`). Returns (from, to, is_range); `None` if neither side
/// parses.
pub fn stated_period(text: &str) -> Option<(Option<String>, Option<String>, bool)> {
    if let Some((a, b)) = text.split_once(" - ") {
        let (a, b) = (endpoint(a), endpoint(b));
        let equal = a.is_some() && a == b;
        return Some((a, b, !equal));
    }
    let d = endpoint(text);
    d.as_ref()?;
    Some((d.clone(), d, false))
}

#[cfg(test)]
mod tests {
    use super::{
        date_to_days, days_to_iso, frequency, frequency_or_unknown, grain, iso_to_days,
        month_bounds, month_key, series_date, slash_to_iso, stated_period, stated_to_iso,
    };

    #[test]
    fn grain_reads_the_printed_form() {
        // month-key cells name a bare month
        assert_eq!(grain("202401"), Some("monthly"));
        assert_eq!(grain("Jan 2024"), Some("monthly"));
        assert_eq!(grain("January 2024"), Some("monthly"));
        assert_eq!(grain("sept 2024"), Some("monthly"));
        // day cells carry a day in every printed form
        assert_eq!(grain("20240105"), Some("daily"));
        assert_eq!(grain("2024-01-05"), Some("daily"));
        assert_eq!(grain("1/5/24"), Some("daily"));
        assert_eq!(grain("January 5, 2024"), Some("daily"));
        // unrecognized: no evidence either way
        assert_eq!(grain("202413"), None);
        assert_eq!(grain("20241301"), None);
        assert_eq!(grain("Total"), None);
        assert_eq!(grain("Foo 2024"), None);
        assert_eq!(grain("2024, January"), None);
    }

    #[test]
    fn parses_stated_dates() {
        assert_eq!(
            stated_to_iso("September 8, 2026").as_deref(),
            Some("2026-09-08")
        );
        assert_eq!(
            stated_to_iso(" may 5, 2026 ").as_deref(),
            Some("2026-05-05")
        );
        assert_eq!(stated_to_iso("May 32, 2026"), None);
        assert_eq!(stated_to_iso("Sept 5, 2026"), None);
        assert_eq!(stated_to_iso("May 5 2026"), None);
    }

    #[test]
    fn parses_periods() {
        assert_eq!(
            stated_period("January 1, 2024 - December 31, 2024"),
            Some((Some("2024-01-01".into()), Some("2024-12-31".into()), true))
        );
        assert_eq!(
            stated_period("May 5, 2026"),
            Some((Some("2026-05-05".into()), Some("2026-05-05".into()), false))
        );
        assert_eq!(
            stated_period("May 5, 2026 - May 5, 2026"),
            Some((Some("2026-05-05".into()), Some("2026-05-05".into()), false))
        );
        assert_eq!(stated_period("whenever"), None);
    }

    #[test]
    fn parses_compact_period_endpoints() {
        assert_eq!(
            stated_period("20240101 - 20241231"),
            Some((Some("2024-01-01".into()), Some("2024-12-31".into()), true))
        );
        assert_eq!(
            stated_period("2024-01-01 - 2024-12-31"),
            Some((Some("2024-01-01".into()), Some("2024-12-31".into()), true))
        );
        assert_eq!(
            stated_period("20240101 - March 31, 2024"),
            Some((Some("2024-01-01".into()), Some("2024-03-31".into()), true))
        );
        assert_eq!(
            stated_period("20240105"),
            Some((Some("2024-01-05".into()), Some("2024-01-05".into()), false))
        );
        // strict forms: wrong length, bad month, trailing time — no parse
        assert_eq!(
            stated_period("2024010 - 20241231"),
            Some((None, Some("2024-12-31".into()), true))
        );
        assert_eq!(stated_period("20241301"), None);
        assert_eq!(stated_period("20240105;120000"), None);
        assert_eq!(stated_period("2024-1-05"), None);
    }

    #[test]
    fn iso_dates_to_days() {
        assert_eq!(iso_to_days("1970-01-01"), Some(0));
        assert_eq!(iso_to_days("2000-02-29"), Some(11016));
        assert_eq!(iso_to_days("2026-02-28"), Some(20512));
        assert_eq!(iso_to_days("2026-01-05"), Some(20458));
        assert_eq!(iso_to_days("2026-01-08"), Some(20461));
        assert_eq!(iso_to_days("2026-1-08"), None);
        assert_eq!(iso_to_days("2026-01-08T00:00"), None);
        assert_eq!(days_to_iso(0), "1970-01-01");
        assert_eq!(days_to_iso(20458), "2026-01-05");
        assert_eq!(days_to_iso(-1), "1969-12-31");
        assert_eq!(days_to_iso(20457), "2026-01-04");
    }

    #[test]
    fn month_labels_to_bounds() {
        let mb = month_bounds;
        assert_eq!(
            mb("Jan 2024"),
            Some(("2024-01-01".to_string(), "2024-01-31".to_string()))
        );
        assert_eq!(
            mb(" February 2024 "),
            Some(("2024-02-01".to_string(), "2024-02-29".to_string()))
        );
        assert_eq!(
            mb("sep 2023"),
            Some(("2023-09-01".to_string(), "2023-09-30".to_string()))
        );
        assert_eq!(
            mb("December 2023"),
            Some(("2023-12-01".to_string(), "2023-12-31".to_string()))
        );
        assert_eq!(
            mb("202402"),
            Some(("2024-02-01".to_string(), "2024-02-29".to_string()))
        );
        assert_eq!(
            mb("202302"),
            Some(("2023-02-01".to_string(), "2023-02-28".to_string()))
        );
        // rejects: 2-letter prefixes, unknown words, bad month, no space
        assert_eq!(mb("Fe 2024"), None);
        assert_eq!(mb("Smarch 2024"), None);
        assert_eq!(mb("Jan 2024x"), None);
        assert_eq!(mb("20241"), None);
        assert_eq!(mb("202413"), None);
    }

    #[test]
    fn series_date_grain_per_label() {
        // month forms keep their month bounds (monthly exports unchanged)
        assert_eq!(
            series_date("Jan 2026"),
            Some((
                "2026-01-01".to_string(),
                "2026-01-31".to_string(),
                "monthly"
            ))
        );
        assert_eq!(
            series_date("202601"),
            Some((
                "2026-01-01".to_string(),
                "2026-01-31".to_string(),
                "monthly"
            ))
        );
        // daily exports: slash in perf sections, compact in allocation ones
        assert_eq!(
            series_date("01/26/26"),
            Some(("2026-01-26".to_string(), "2026-01-26".to_string(), "daily"))
        );
        assert_eq!(
            series_date("20260126"),
            Some(("2026-01-26".to_string(), "2026-01-26".to_string(), "daily"))
        );
        // rejects: footers, bad digits, non-D1 forms (10-char ISO)
        assert_eq!(series_date("Total"), None);
        assert_eq!(series_date("20261326"), None);
        assert_eq!(series_date("2026-01-26"), None);
    }

    #[test]
    fn frequency_forms() {
        assert_eq!(frequency("2024-03-05", "2024-03-05"), "daily");
        assert_eq!(frequency("2024-02-01", "2024-02-29"), "monthly");
        assert_eq!(frequency("2023-02-01", "2023-02-28"), "monthly");
        assert_eq!(frequency("2024-01-01", "2024-03-31"), "quarterly");
        assert_eq!(frequency("2024-04-01", "2024-06-30"), "quarterly");
        assert_eq!(frequency("2024-01-01", "2024-12-31"), "annual");
        // not calendar-aligned -> irregular
        assert_eq!(frequency("2024-02-01", "2024-02-28"), "irregular");
        assert_eq!(frequency("2024-01-15", "2024-02-14"), "irregular");
        assert_eq!(frequency("2024-01-01", "2024-02-29"), "irregular");
        assert_eq!(frequency("2024-01-01", "2025-12-31"), "irregular");
        assert_eq!(frequency("nope", "2024-01-31"), "unknown");
        assert_eq!(frequency("2024-13-01", "2024-13-31"), "unknown");
        assert_eq!(frequency_or_unknown(None, Some("2024-01-31")), "unknown");
        assert_eq!(
            frequency_or_unknown(Some("2024-01-01"), Some("2024-01-31")),
            "monthly"
        );
    }

    #[test]
    fn slash_dates_to_iso() {
        assert_eq!(slash_to_iso("12/04/26").as_deref(), Some("2026-12-04"));
        assert_eq!(slash_to_iso("12/04/99").as_deref(), Some("1999-12-04"));
        assert_eq!(slash_to_iso("2/5/26").as_deref(), Some("2026-02-05"));
        assert_eq!(slash_to_iso("12/04/2026").as_deref(), Some("2026-12-04"));
        assert_eq!(slash_to_iso("13/01/26"), None);
        assert_eq!(slash_to_iso("12/32/26"), None);
        assert_eq!(slash_to_iso("12-04-26"), None);
        assert_eq!(slash_to_iso("12/04/202"), None);
        assert_eq!(slash_to_iso("12/04"), None);
        // month_key and date_to_days accept the slash form too
        assert_eq!(month_key("12/04/26").as_deref(), Some("2026-12"));
        assert_eq!(month_key("202512").as_deref(), Some("2025-12"));
        assert_eq!(month_key("202513"), None);
        assert_eq!(date_to_days("12/04/2026"), date_to_days("December 4, 2026"));
    }
}
