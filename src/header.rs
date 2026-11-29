//! DBF header markers and physical record dimensions.

use crate::records::RecordAreaError;

/// Classification of the first DBF header byte. Readers use the rest of the
/// header and their format profile to determine whether a table is supported.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DbfVersion {
    Dbase2,
    Dbase3,
    Dbase3Memo,
    VisualFoxPro,
    VisualFoxProAutoInc,
    /// Visual FoxPro with Varchar, Varbinary, or Blob support.
    VisualFoxProVarchar,
    Unknown(u8),
}

impl DbfVersion {
    /// Classify a raw header byte.
    pub const fn from_byte(byte: u8) -> Self {
        match byte {
            0x02 => Self::Dbase2,
            0x03 => Self::Dbase3,
            0x83 => Self::Dbase3Memo,
            0x30 => Self::VisualFoxPro,
            0x31 => Self::VisualFoxProAutoInc,
            0x32 => Self::VisualFoxProVarchar,
            _ => Self::Unknown(byte),
        }
    }

    /// Return the raw header byte.
    pub const fn to_byte(self) -> u8 {
        match self {
            Self::Dbase2 => 0x02,
            Self::Dbase3 => 0x03,
            Self::Dbase3Memo => 0x83,
            Self::VisualFoxPro => 0x30,
            Self::VisualFoxProAutoInc => 0x31,
            Self::VisualFoxProVarchar => 0x32,
            Self::Unknown(byte) => byte,
        }
    }
}

/// Return whether the record status byte marks a record as deleted.
pub const fn is_deleted_mark(byte: u8) -> bool {
    byte == b'*'
}

/// Return whether the record status byte marks a record as active.
pub const fn is_active_mark(byte: u8) -> bool {
    byte == b' '
}

/// Compute the byte length of the physical record region. The width includes
/// the status byte. A zero width or an overflowing product returns an error.
pub const fn checked_record_area_len(
    record_width: usize,
    record_count: usize,
) -> Result<usize, RecordAreaError> {
    if record_width == 0 {
        return Err(RecordAreaError::ZeroWidth);
    }
    match record_width.checked_mul(record_count) {
        Some(length) => Ok(length),
        None => Err(RecordAreaError::SizeOverflow),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_dbase_and_clipper_dbf_bytes() {
        assert_eq!(DbfVersion::from_byte(0x02), DbfVersion::Dbase2);
        assert_eq!(DbfVersion::from_byte(0x03), DbfVersion::Dbase3);
        assert_eq!(DbfVersion::from_byte(0x83), DbfVersion::Dbase3Memo);
    }

    #[test]
    fn classifies_visual_foxpro_dbf_bytes() {
        assert_eq!(DbfVersion::from_byte(0x30), DbfVersion::VisualFoxPro);
        assert_eq!(DbfVersion::from_byte(0x31), DbfVersion::VisualFoxProAutoInc);
        assert_eq!(DbfVersion::from_byte(0x32), DbfVersion::VisualFoxProVarchar);
    }

    #[test]
    fn preserves_unclassified_version_bytes() {
        for byte in [0, 0x04, 0x8B, 0xF5, 0xFF] {
            assert_eq!(DbfVersion::from_byte(byte), DbfVersion::Unknown(byte));
        }
    }

    #[test]
    fn round_trips_every_version_byte() {
        for byte in u8::MIN..=u8::MAX {
            assert_eq!(DbfVersion::from_byte(byte).to_byte(), byte);
        }
    }

    #[test]
    fn recognizes_only_the_active_and_deleted_marks() {
        for byte in u8::MIN..=u8::MAX {
            assert_eq!(is_deleted_mark(byte), byte == 0x2A);
            assert_eq!(is_active_mark(byte), byte == 0x20);
        }
    }

    #[test]
    fn calculates_record_dimensions_without_header_or_footer_bytes() {
        assert_eq!(checked_record_area_len(13, 7), Ok(91));
        assert_eq!(checked_record_area_len(1, usize::MAX), Ok(usize::MAX));
    }

    #[test]
    fn accepts_empty_areas_with_nonzero_width() {
        assert_eq!(checked_record_area_len(usize::MAX, 0), Ok(0));
    }

    #[test]
    fn rejects_zero_width_even_when_there_are_no_records() {
        for count in [0, 1] {
            assert_eq!(
                checked_record_area_len(0, count),
                Err(RecordAreaError::ZeroWidth)
            );
        }
    }

    #[test]
    fn rejects_overflowing_record_dimensions() {
        assert_eq!(
            checked_record_area_len(2, usize::MAX / 2 + 1),
            Err(RecordAreaError::SizeOverflow)
        );
    }
}
