//! Borrowed fixed-width physical record storage.

use std::fmt;
use std::slice::ChunksExact;

/// The exact byte region for a table's physical records.
#[derive(Clone, Debug)]
pub struct RecordArea<'a> {
    bytes: &'a [u8],
    width: usize,
}

/// The declared records cannot occupy the supplied area.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordAreaError {
    ZeroWidth,
    SizeOverflow,
    LengthMismatch { expected: usize, actual: usize },
}

impl fmt::Display for RecordAreaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::ZeroWidth => f.write_str("record width must be nonzero"),
            Self::SizeOverflow => f.write_str("declared record size overflows"),
            Self::LengthMismatch { expected, actual } => {
                write!(f, "record area has {actual} bytes, expected {expected}")
            }
        }
    }
}

impl std::error::Error for RecordAreaError {}

impl<'a> RecordArea<'a> {
    /// Validate the exact payload. The caller identifies the region through its
    /// format profile and handles headers, footers, and record visibility.
    pub fn new(
        bytes: &'a [u8],
        record_width: usize,
        record_count: usize,
    ) -> Result<Self, RecordAreaError> {
        if record_width == 0 {
            return Err(RecordAreaError::ZeroWidth);
        }
        let expected = record_width
            .checked_mul(record_count)
            .ok_or(RecordAreaError::SizeOverflow)?;
        if bytes.len() != expected {
            return Err(RecordAreaError::LengthMismatch {
                expected,
                actual: bytes.len(),
            });
        }
        Ok(Self {
            bytes,
            width: record_width,
        })
    }

    /// Walk raw records in physical order, including records marked deleted.
    pub fn iter(&self) -> ChunksExact<'a, u8> {
        self.bytes.chunks_exact(self.width)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn borrows_exact_records_in_physical_order() {
        let bytes = b" Ab*Cd";
        let area = RecordArea::new(bytes, 3, 2).unwrap();
        assert_eq!(area.iter().collect::<Vec<_>>(), [b" Ab", b"*Cd"]);
        assert_eq!(area.iter().next().unwrap().as_ptr(), bytes.as_ptr());
        assert_eq!(RecordArea::new(b"", 1, 0).unwrap().iter().len(), 0);
    }

    #[test]
    fn rejects_invalid_length_without_allocating() {
        for bytes in [b"ab".as_slice(), b"abcd"] {
            assert!(matches!(
                RecordArea::new(bytes, 3, 1),
                Err(RecordAreaError::LengthMismatch { expected: 3, .. })
            ));
        }
        assert_eq!(
            RecordArea::new(b"", 0, 0).unwrap_err(),
            RecordAreaError::ZeroWidth
        );
        assert_eq!(
            RecordArea::new(b"", 2, usize::MAX).unwrap_err(),
            RecordAreaError::SizeOverflow
        );
    }
}
