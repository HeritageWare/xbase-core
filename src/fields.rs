//! Fixed-width field bytes and common ASCII field encodings.

use std::fmt;

/// A borrowed field within a physical record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldSlice<'a> {
    bytes: &'a [u8],
}

impl<'a> FieldSlice<'a> {
    /// Borrow a nonempty span from a record. The offset is relative to the
    /// start of the record, including any leading status byte.
    pub fn new(record: &'a [u8], offset: usize, width: usize) -> Option<Self> {
        if width == 0 {
            return None;
        }
        let bytes = record.get(offset..)?.get(..width)?;
        Some(Self { bytes })
    }

    /// Return the original field bytes, including padding.
    pub const fn as_bytes(self) -> &'a [u8] {
        self.bytes
    }
}

/// An invalid field value or width.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldError {
    InvalidNumeric,
    InvalidLogical(u8),
    InvalidNumericLayout { width: usize, decimals: usize },
    ValueTooWide { width: usize },
    AllocationFailed { width: usize },
}

impl fmt::Display for FieldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InvalidNumeric => f.write_str("expected an ASCII decimal number"),
            Self::InvalidLogical(byte) => write!(f, "invalid logical byte 0x{byte:02X}"),
            Self::InvalidNumericLayout { width, decimals } => {
                write!(
                    f,
                    "numeric width {width} cannot hold {decimals} decimal places"
                )
            }
            Self::ValueTooWide { width } => write!(f, "value does not fit field width {width}"),
            Self::AllocationFailed { width } => {
                write!(f, "could not allocate field width {width}")
            }
        }
    }
}

impl std::error::Error for FieldError {}

/// Remove trailing ASCII spaces while preserving all other bytes.
pub fn trim_right_spaces(bytes: &[u8]) -> &[u8] {
    match bytes.iter().rposition(|&byte| byte != b' ') {
        Some(last) => &bytes[..=last],
        None => &bytes[..0],
    }
}

/// Right-align bytes in a space-filled field. Oversized values return an error.
pub fn pad_left_bytes(value: &[u8], width: usize) -> Result<Vec<u8>, FieldError> {
    let start = width
        .checked_sub(value.len())
        .ok_or(FieldError::ValueTooWide { width })?;
    let mut field = space_filled(width)?;
    field[start..].copy_from_slice(value);
    Ok(field)
}

/// Left-align bytes in a space-filled field. Oversized values return an error.
pub fn pad_right_bytes(value: &[u8], width: usize) -> Result<Vec<u8>, FieldError> {
    if value.len() > width {
        return Err(FieldError::ValueTooWide { width });
    }
    let mut field = space_filled(width)?;
    field[..value.len()].copy_from_slice(value);
    Ok(field)
}

fn space_filled(width: usize) -> Result<Vec<u8>, FieldError> {
    let mut field = Vec::new();
    field
        .try_reserve_exact(width)
        .map_err(|_| FieldError::AllocationFailed { width })?;
    field.resize(width, b' ');
    Ok(field)
}

/// Validate and borrow an ASCII decimal after trimming surrounding ASCII
/// whitespace. Blank input returns `Ok(None)`. Decimal values allow a leading
/// sign and one decimal point, with at least one digit. The returned text
/// preserves the original digits and sign. Exponents and overflow markers
/// are outside this decimal syntax.
pub fn parse_ascii_numeric(bytes: &[u8]) -> Result<Option<&str>, FieldError> {
    let bytes = bytes.trim_ascii();
    if bytes.is_empty() {
        return Ok(None);
    }
    let text = str::from_utf8(bytes).map_err(|_| FieldError::InvalidNumeric)?;
    let unsigned = text.strip_prefix(['-', '+']).unwrap_or(text);
    let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
    if (whole.is_empty() && fraction.is_empty())
        || !whole
            .bytes()
            .chain(fraction.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return Err(FieldError::InvalidNumeric);
    }
    Ok(Some(text))
}

/// Format an ASCII decimal as right-aligned field bytes with exactly
/// `decimals` places. Blank input yields spaces. Rounding uses the written
/// digits, with ties away from zero and a positive representation for zero.
/// An invalid layout or a result that exceeds the width returns an error.
pub fn format_numeric_field(
    value: &[u8],
    width: usize,
    decimals: usize,
) -> Result<Vec<u8>, FieldError> {
    let invalid_layout = FieldError::InvalidNumericLayout { width, decimals };
    let fractional_width = if decimals == 0 {
        0
    } else {
        decimals.checked_add(1).ok_or(invalid_layout)?
    };
    let integer_end = width
        .checked_sub(fractional_width)
        .filter(|&length| length > 0)
        .ok_or(invalid_layout)?;
    let Some(text) = parse_ascii_numeric(value)? else {
        return space_filled(width);
    };

    let unsigned = text.strip_prefix(['-', '+']).unwrap_or(text);
    let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
    let whole = whole.trim_start_matches('0');
    let whole = if whole.is_empty() { "0" } else { whole };
    let too_wide = FieldError::ValueTooWide { width };
    let mut start = integer_end.checked_sub(whole.len()).ok_or(too_wide)?;
    let mut field = space_filled(width)?;
    field[start..integer_end].copy_from_slice(whole.as_bytes());
    if decimals != 0 {
        field[integer_end] = b'.';
        let fractional_digits = &mut field[integer_end + 1..];
        let copied = fraction.len().min(decimals);
        fractional_digits[..copied].copy_from_slice(&fraction.as_bytes()[..copied]);
        fractional_digits[copied..].fill(b'0');
    }
    if fraction
        .as_bytes()
        .get(decimals)
        .is_some_and(|&digit| digit >= b'5')
        && round_up(&mut field[start..])
    {
        start = start.checked_sub(1).ok_or(too_wide)?;
        field[start] = b'1';
    }
    if text.starts_with('-') && field[start..].iter().any(|b| matches!(b, b'1'..=b'9')) {
        field[start.checked_sub(1).ok_or(too_wide)?] = b'-';
    }
    Ok(field)
}

// Increment the stored digits and report whether a leading digit is needed.
fn round_up(digits: &mut [u8]) -> bool {
    for digit in digits.iter_mut().rev() {
        match digit {
            b'.' => {}
            b'9' => *digit = b'0',
            _ => {
                *digit += 1;
                return false;
            }
        }
    }
    true
}

/// Decode a logical field byte. A space or `?` represents an unspecified
/// value, whose interpretation is left to the reader.
pub const fn parse_logical_byte(byte: u8) -> Result<Option<bool>, FieldError> {
    match byte {
        b'T' | b't' | b'Y' | b'y' => Ok(Some(true)),
        b'F' | b'f' | b'N' | b'n' => Ok(Some(false)),
        b'?' | b' ' => Ok(None),
        _ => Err(FieldError::InvalidLogical(byte)),
    }
}

/// Encode true, false, or unspecified as `T`, `F`, or `?`, respectively.
pub const fn format_logical_byte(value: Option<bool>) -> u8 {
    match value {
        Some(true) => b'T',
        Some(false) => b'F',
        None => b'?',
    }
}

/// Validate eight ASCII digits for a Gregorian calendar date in `YYYYMMDD`
/// form. Empty-date sentinels are handled by the table's format profile.
pub fn validate_yyyymmdd_date(bytes: &[u8]) -> bool {
    let Ok(digits) = <&[u8; 8]>::try_from(bytes) else {
        return false;
    };
    if !digits.iter().all(u8::is_ascii_digit) {
        return false;
    }
    let parse_digits = |digits: &[u8]| {
        digits
            .iter()
            .fold(0_u16, |value, digit| value * 10 + u16::from(digit - b'0'))
    };
    let year = parse_digits(&digits[..4]);
    let month = parse_digits(&digits[4..6]);
    let day = parse_digits(&digits[6..]);
    let leap_year =
        year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let last_day = match month {
        2 if leap_year => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return false,
    };
    year > 0 && (1..=last_day).contains(&day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn borrows_exact_dbase_ii_character_bytes() {
        let record = b"*DOS";
        let field = FieldSlice::new(record, 1, 3).unwrap();
        assert_eq!(field.as_bytes(), b"DOS");
        assert_eq!(field.as_bytes().as_ptr(), record[1..].as_ptr());
    }

    #[test]
    fn borrows_fields_at_both_record_boundaries() {
        assert_eq!(FieldSlice::new(b"AB", 0, 2).unwrap().as_bytes(), b"AB");
        assert_eq!(FieldSlice::new(b"AB", 1, 1).unwrap().as_bytes(), b"B");
    }

    #[test]
    fn rejects_empty_truncated_and_overflowing_field_spans() {
        for (offset, width) in [(0, 0), (1, 2), (2, 1), (usize::MAX, 1), (1, usize::MAX)] {
            assert_eq!(FieldSlice::new(b"AB", offset, width), None);
        }
        assert_eq!(FieldSlice::new(b"", 0, 1), None);
    }

    #[test]
    fn trims_only_trailing_spaces() {
        assert_eq!(trim_right_spaces(b" \x82\t\0  "), b" \x82\t\0");
        assert_eq!(trim_right_spaces(b"   "), b"");
        assert_eq!(trim_right_spaces(b""), b"");
    }

    #[test]
    fn pads_dbase_iii_character_bytes_without_transcoding() {
        assert_eq!(pad_right_bytes(b"\x82", 4).unwrap(), b"\x82   ");
        assert_eq!(pad_left_bytes(b"\x82", 4).unwrap(), b"   \x82");
    }

    #[test]
    fn pads_values_at_zero_exact_and_maximum_character_widths() {
        for pad in [pad_left_bytes, pad_right_bytes] {
            assert_eq!(pad(b"", 0).unwrap(), b"");
            assert_eq!(pad(b"x", 1).unwrap(), b"x");
            assert_eq!(pad(b"", 254).unwrap(), [b' '; 254]);
            assert_eq!(pad(&[0xFE; 254], 254).unwrap(), [0xFE; 254]);
        }
    }

    #[test]
    fn rejects_truncation_when_padding() {
        for pad in [pad_left_bytes, pad_right_bytes] {
            assert_eq!(pad(b"AB", 1), Err(FieldError::ValueTooWide { width: 1 }));
            assert_eq!(pad(b"A", 0), Err(FieldError::ValueTooWide { width: 0 }));
        }
    }

    #[test]
    fn rejects_impossible_padding_allocations() {
        for pad in [pad_left_bytes, pad_right_bytes] {
            assert_eq!(
                pad(b"", usize::MAX),
                Err(FieldError::AllocationFailed { width: usize::MAX })
            );
        }
    }

    #[test]
    fn parses_exact_ascii_digits_in_a_padded_numeric_field() {
        let bytes = b" +9007199254740993.125 ";
        let number = parse_ascii_numeric(bytes).unwrap().unwrap();
        assert_eq!(number, "+9007199254740993.125");
        assert_eq!(number.as_ptr(), bytes[1..].as_ptr());
    }

    #[test]
    fn parses_clipper_dbfntx_integer_and_fractional_spellings() {
        for (bytes, expected) in [
            (b" -42 \t".as_slice(), "-42"),
            (b"   .25", ".25"),
            (b" 12.  ", "12."),
            (b"0001", "0001"),
        ] {
            assert_eq!(parse_ascii_numeric(bytes), Ok(Some(expected)));
        }
    }

    #[test]
    fn distinguishes_blank_numbers_from_zero() {
        assert_eq!(parse_ascii_numeric(b"   "), Ok(None));
        assert_eq!(parse_ascii_numeric(b""), Ok(None));
        assert_eq!(parse_ascii_numeric(b" 0 "), Ok(Some("0")));
        assert_eq!(format_numeric_field(b"", 5, 2).unwrap(), b"     ");
        assert_eq!(format_numeric_field(b"0", 5, 2).unwrap(), b" 0.00");
    }

    #[test]
    fn rejects_malformed_numbers_and_unsupported_notation() {
        for bytes in [
            b"+".as_slice(),
            b".",
            b"-.",
            b"1.2.3",
            b"1e3",
            b"**",
            b"1 2",
            b"1,2",
            b"\xff",
            "１２".as_bytes(),
        ] {
            assert_eq!(parse_ascii_numeric(bytes), Err(FieldError::InvalidNumeric));
        }
        assert_eq!(
            format_numeric_field(b"1.2.3", 20, 2),
            Err(FieldError::InvalidNumeric)
        );
    }

    #[test]
    fn formats_dbase_iii_numbers_beyond_binary64_integer_precision() {
        assert_eq!(
            format_numeric_field(b"9007199254740993.125", 20, 2).unwrap(),
            b" 9007199254740993.13"
        );
    }

    #[test]
    fn formats_exact_width_and_fills_missing_decimal_digits() {
        assert_eq!(format_numeric_field(b"7", 1, 0).unwrap(), b"7");
        assert_eq!(format_numeric_field(b" +0007.2 ", 4, 2).unwrap(), b"7.20");
        assert_eq!(format_numeric_field(b"-.5", 6, 3).unwrap(), b"-0.500");
    }

    #[test]
    fn rounds_ties_away_from_zero_at_integer_and_fractional_precisions() {
        for (value, width, decimals, expected) in [
            (b" 4.5".as_slice(), 2, 0, b" 5".as_slice()),
            (b"-4.5", 2, 0, b"-5"),
            (b"1.234999", 5, 2, b" 1.23"),
            (b"1.235000", 5, 2, b" 1.24"),
            (b"-1.235", 5, 2, b"-1.24"),
        ] {
            assert_eq!(
                format_numeric_field(value, width, decimals).unwrap(),
                expected
            );
        }
    }

    #[test]
    fn rounds_with_carry_across_decimal_point_and_extra_digit() {
        assert_eq!(format_numeric_field(b"-.995", 5, 2).unwrap(), b"-1.00");
        assert_eq!(format_numeric_field(b"99.995", 7, 2).unwrap(), b" 100.00");
        assert_eq!(format_numeric_field(b"9.5", 2, 0).unwrap(), b"10");
    }

    #[test]
    fn normalizes_negative_zero_after_rounding() {
        assert_eq!(format_numeric_field(b"-0", 1, 0).unwrap(), b"0");
        assert_eq!(format_numeric_field(b"-.004", 4, 2).unwrap(), b"0.00");
        assert_eq!(format_numeric_field(b"-.005", 5, 2).unwrap(), b"-0.01");
    }

    #[test]
    fn reports_overflow_from_digits_sign_or_rounding() {
        for bytes in [b"12345".as_slice(), b"-1234", b"9999.5", b"-999.5"] {
            assert_eq!(
                format_numeric_field(bytes, 4, 0),
                Err(FieldError::ValueTooWide { width: 4 })
            );
        }
        assert_eq!(
            format_numeric_field(b"99999999999999999.995", 20, 2),
            Err(FieldError::ValueTooWide { width: 20 })
        );
    }

    #[test]
    fn rejects_zero_width_and_unrepresentable_numeric_precision() {
        for (width, decimals) in [
            (0, 0),
            (2, 1),
            (5, 5),
            (5, usize::MAX),
            (usize::MAX, usize::MAX - 1),
        ] {
            assert_eq!(
                format_numeric_field(b"", width, decimals),
                Err(FieldError::InvalidNumericLayout { width, decimals })
            );
        }
    }

    #[test]
    fn parses_dbase_clipper_and_visual_foxpro_logical_bytes() {
        for &byte in b"TtYy" {
            assert_eq!(parse_logical_byte(byte), Ok(Some(true)));
        }
        for &byte in b"FfNn" {
            assert_eq!(parse_logical_byte(byte), Ok(Some(false)));
        }
        assert_eq!(parse_logical_byte(b'?'), Ok(None));
        assert_eq!(parse_logical_byte(b' '), Ok(None));
    }

    #[test]
    fn rejects_invalid_logical_bytes() {
        for byte in [0, b'1', b'X', 0xFF] {
            assert_eq!(
                parse_logical_byte(byte),
                Err(FieldError::InvalidLogical(byte))
            );
        }
    }

    #[test]
    fn formats_canonical_logical_bytes_and_round_trips_them() {
        for (value, byte) in [(Some(true), b'T'), (Some(false), b'F'), (None, b'?')] {
            assert_eq!(format_logical_byte(value), byte);
            assert_eq!(parse_logical_byte(byte), Ok(value));
        }
    }

    #[test]
    fn validates_gregorian_leap_years_and_year_bounds() {
        for date in [
            b"00010101",
            b"16000229",
            b"20000229",
            b"20240229",
            b"99991231",
        ] {
            assert!(validate_yyyymmdd_date(date));
        }
        for date in [b"00000101", b"19000229", b"20230229", b"21000229"] {
            assert!(!validate_yyyymmdd_date(date));
        }
    }

    #[test]
    fn rejects_invalid_months_and_days() {
        for date in [
            b"20240100",
            b"20240015",
            b"20241315",
            b"20240431",
            b"20240631",
            b"20240132",
        ] {
            assert!(!validate_yyyymmdd_date(date));
        }
    }

    #[test]
    fn rejects_non_date_bytes_and_leaves_blank_sentinels_to_the_caller() {
        for date in [
            b"".as_slice(),
            b"        ",
            b"00000000",
            b"2024011",
            b"2024-01-01",
            b"2024011\xff",
        ] {
            assert!(!validate_yyyymmdd_date(date));
        }
    }
}
