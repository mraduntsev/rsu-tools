//! Numbers as they leave the tool: a comma as the decimal separator and a
//! non-breaking space between thousands, the way a Russian reader expects them.

/// The character between thousands.
const THOUSANDS: char = '\u{00A0}';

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
    use super::{format_number, round_to};

    #[test]
    fn keeps_the_comma_and_groups_thousands() {
        assert_eq!(format_number(1056.1, 1), "1\u{00A0}056,1");
        assert_eq!(format_number(473.4, 1), "473,4");
        assert_eq!(format_number(-12.3, 1), "-12,3");
        assert_eq!(format_number(0.0, 0), "0");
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
