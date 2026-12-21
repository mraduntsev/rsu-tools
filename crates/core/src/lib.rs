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

/// Rounds `value` to `decimals` digits after the comma.
pub fn round_to(value: f64, decimals: u32) -> f64 {
    let factor = 10f64.powi(decimals as i32);
    (value * factor).round() / factor
}

#[cfg(test)]
mod tests {
    use super::{FORCE_DIGITS, PERCENT_DIGITS, format_number, format_share, round_to};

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
    fn a_missing_share_is_a_dash_and_not_a_zero() {
        assert_eq!(format_share(f64::NAN), "—");
        assert_eq!(format_share(f64::INFINITY), "—");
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
}
