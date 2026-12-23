//! Numbers as they leave the tool: a comma as the decimal separator and a
//! non-breaking space between thousands, the way a Russian reader expects them.

/// The character between thousands.
const THOUSANDS: char = '\u{00A0}';

/// Digits after the comma of a force in the document and on the screen.
///
/// The value is the one `docs/contracts/report.md` asks for; a caller writes
/// `format_number(value, FORCE_DIGITS)` and not a number of its own.
pub const FORCE_DIGITS: usize = 4;

/// Digits after the comma of a percentage.
pub const PERCENT_DIGITS: usize = 1;

/// Digits after the comma of a count of rows or elements.
pub const COUNT_DIGITS: usize = 0;

/// Digits after the comma of the index `S` of a row.
///
/// `S` is a sum of shares, not a force and not a percentage, and a reader
/// compares two rows by it: three digits keep that comparison possible.
pub const SCORE_DIGITS: usize = 3;

/// Digits after the comma of a ratio of two values, such as `σ/ср`.
pub const RATIO_DIGITS: usize = 2;

/// Digits after the comma of a force on the screen.
///
/// The window is a different reader from the document: it answers "how much of
/// the conclusion hangs on one row", and two digits are enough for that
/// comparison. A
/// screen that writes its own number of digits is a defect, so the value lives
/// here with the rest of the precision.
pub const SCREEN_DIGITS: usize = 2;

/// The sign of a percentage, with the space that keeps the number and the sign
/// apart when the line wraps.
const PERCENT: char = '%';

/// Formats a share of the whole as a percentage.
///
/// `share` is `0..=1`: the multiplication by a hundred happens here, so a
/// caller cannot forget it. The first version of the extreme command did, and
/// every margin came out as `0,0 %`.
///
/// A share that is not finite is written as an em dash without the sign: the
/// value is not there, and a bare dash reads as one.
pub fn format_share(share: f64) -> String {
    if !share.is_finite() {
        return "—".to_string();
    }
    format!(
        "{}\u{00A0}{PERCENT}",
        format_number(share * 100.0, PERCENT_DIGITS)
    )
}

/// Formats a change of a value as a percentage, with a sign always written.
///
/// A comparison column says whether a file is heavier or lighter than the first
/// one, and a bare number does not: `+3,2 %` and `3,2 %` are the same value to a
/// reader who is not looking for the sign. A change of zero is written `+0,0 %`
/// rather than `0,0 %` for the same reason — the sign says that the column is a
/// difference and that this file is the base. The original tool writes the same
/// (`pct` in the original tool: `%+.1f`).
pub fn format_delta(change: f64) -> String {
    let text = format_share(change);
    if text.starts_with(|character: char| character.is_ascii_digit()) {
        format!("+{text}")
    } else {
        text
    }
}

/// Formats `value` with `decimals` digits after the comma.
///
/// A value that is not finite is written as an em dash: the report has cells
/// with no data, and they must stay visibly empty rather than read as zero.
pub fn format_number(value: f64, decimals: usize) -> String {
    if !value.is_finite() {
        return "—".to_string();
    }
    let text = format!("{value:.decimals$}");
    let (sign, rest) = match text.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", text.as_str()),
    };
    let (whole, fraction) = match rest.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (rest, None),
    };
    let mut grouped = String::new();
    for (index, digit) in whole.chars().rev().enumerate() {
        if index > 0 && index % 3 == 0 {
            grouped.push(THOUSANDS);
        }
        grouped.push(digit);
    }
    let whole: String = grouped.chars().rev().collect();
    match fraction {
        Some(fraction) => format!("{sign}{whole},{fraction}"),
        None => format!("{sign}{whole}"),
    }
}

/// Digits after the comma of a file size in kilobytes or megabytes.
pub const SIZE_DIGITS: usize = 1;

/// Formats a file size the way the window reads it: `71 КБ`, `1,2 МБ`.
///
/// A size is a number a reader compares with the size of the document he knows,
/// so it is written here with the rest of the numbers and not by the screen.
/// Below a kilobyte the count of bytes is exact and is written without digits
/// after the comma.
pub fn format_bytes(bytes: u64) -> String {
    let value = bytes as f64;
    let kilobytes = 1024.0;
    let megabytes = kilobytes * 1024.0;
    if value < kilobytes {
        return format!("{} Б", format_number(value, COUNT_DIGITS));
    }
    if value < megabytes {
        return format!("{} КБ", format_number(value / kilobytes, SIZE_DIGITS));
    }
    format!("{} МБ", format_number(value / megabytes, SIZE_DIGITS))
}

/// Rounds `value` to `decimals` digits after the comma.
pub fn round_to(value: f64, decimals: u32) -> f64 {
    let factor = 10f64.powi(decimals as i32);
    (value * factor).round() / factor
}

/// Finds calls of `format_number` whose digits are a literal.
///
/// The precision is written in `docs/contracts/report.md` and held by the
/// constants above; a number of digits written at a call site is a second copy
/// of the contract. A crate that formats a number reads its own sources with
/// this function in a test, and the test reports the literal with its value.
pub fn literal_digits(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (index, _) in source.match_indices("format_number(") {
        let Some(rest) = source.get(index + "format_number(".len()..) else {
            continue;
        };
        let Some((arguments, _)) = rest.split_once(')') else {
            continue;
        };
        let Some((_, digits)) = arguments.rsplit_once(',') else {
            continue;
        };
        let digits = digits.trim();
        if digits.starts_with(|character: char| character.is_ascii_digit()) {
            found.push(digits.to_string());
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::{
        FORCE_DIGITS, PERCENT_DIGITS, SCREEN_DIGITS, format_delta, format_number, format_share,
        literal_digits, round_to,
    };

    #[test]
    fn keeps_the_comma_and_groups_thousands() {
        assert_eq!(format_number(1056.1, FORCE_DIGITS), "1\u{00A0}056,1000");
        assert_eq!(format_number(473.4, PERCENT_DIGITS), "473,4");
        assert_eq!(format_number(-12.3, PERCENT_DIGITS), "-12,3");
        assert_eq!(format_number(0.0, 0), "0");
    }

    #[test]
    fn a_share_of_three_hundredths_is_three_point_two_percent() {
        assert_eq!(format_share(0.0324), "3,2\u{00A0}%");
        assert_eq!(format_share(1.0), "100,0\u{00A0}%");
        assert_eq!(format_share(0.0), "0,0\u{00A0}%");
    }

    #[test]
    fn a_change_carries_its_sign_even_when_it_is_zero() {
        assert_eq!(format_delta(0.0324), "+3,2\u{00A0}%");
        assert_eq!(format_delta(-0.0324), "-3,2\u{00A0}%");
        assert_eq!(format_delta(0.0), "+0,0\u{00A0}%");
        assert_eq!(format_delta(f64::NAN), "—");
    }

    #[test]
    fn a_missing_share_is_a_dash_and_not_a_zero() {
        assert_eq!(format_share(f64::NAN), "—");
        assert_eq!(format_share(f64::INFINITY), "—");
    }

    #[test]
    fn the_screen_writes_a_force_with_two_digits() {
        assert_eq!(
            format_number(1056.1, SCREEN_DIGITS),
            "1\u{00A0}056,10",
            "the window reads a force with two digits"
        );
    }

    #[test]
    fn a_missing_value_is_not_zero() {
        assert_eq!(format_number(f64::NAN, 1), "—");
        assert_eq!(format_number(f64::INFINITY, 2), "—");
    }

    #[test]
    fn rounding_matches_the_report_precision() {
        assert_eq!(round_to(1056.14, 1), 1056.1);
        assert_eq!(round_to(0.05, 1), 0.1);
        assert_eq!(round_to(-0.04, 1), 0.0);
    }

    #[test]
    fn a_planted_literal_is_found_and_a_constant_is_not() {
        assert_eq!(
            literal_digits("format_number(value, 4)"),
            vec!["4".to_string()]
        );
        assert!(literal_digits("format_number(value, FORCE_DIGITS)").is_empty());
        assert!(literal_digits("format_number(value, super::COUNT_DIGITS)").is_empty());
    }
}
