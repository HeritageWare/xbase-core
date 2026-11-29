//! Bit access for Visual FoxPro `_NullFlags` fields.

/// Return the bytes required for the given number of bits. In fixed-width
/// Visual FoxPro records there is one bit per nullable field.
pub const fn byte_len(bit_count: usize) -> usize {
    bit_count.div_ceil(8)
}

/// A bitmap backed by bytes such as a shared or mutable record slice. Bit
/// indices are zero-based and start at the least significant bit of each byte.
/// The caller assigns bit indices from the table's descriptors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NullBitmap<Bytes> {
    bytes: Bytes,
    bit_count: usize,
}

impl<Bytes: AsRef<[u8]>> NullBitmap<Bytes> {
    /// Bind the bitmap to bytes of the exact required length. Bits beyond
    /// `bit_count` in the final byte are preserved as padding.
    pub fn new(bytes: Bytes, bit_count: usize) -> Option<Self> {
        (bytes.as_ref().len() == byte_len(bit_count)).then_some(Self { bytes, bit_count })
    }

    /// Read a flag. An index outside the declared bitmap returns `None`.
    pub fn is_null(&self, bit_index: usize) -> Option<bool> {
        if bit_index >= self.bit_count {
            return None;
        }
        let byte = self.bytes.as_ref().get(bit_index / 8)?;
        Some(byte & (1 << (bit_index % 8)) != 0)
    }
}

impl<Bytes: AsRef<[u8]> + AsMut<[u8]>> NullBitmap<Bytes> {
    /// Set or clear one flag while preserving neighboring bits. An index
    /// outside the declared bitmap returns `None` and leaves the bytes intact.
    pub fn set_null(&mut self, bit_index: usize, is_null: bool) -> Option<()> {
        if bit_index >= self.bit_count {
            return None;
        }
        let byte = self.bytes.as_mut().get_mut(bit_index / 8)?;
        let mask = 1 << (bit_index % 8);
        if is_null {
            *byte |= mask;
        } else {
            *byte &= !mask;
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_bitmap_length_up_to_whole_bytes() {
        for (bits, bytes) in [(0, 0), (1, 1), (7, 1), (8, 1), (9, 2), (16, 2), (17, 3)] {
            assert_eq!(byte_len(bits), bytes);
        }
    }

    #[test]
    fn calculates_bitmap_length_at_usize_max() {
        assert_eq!(byte_len(usize::MAX), usize::MAX / 8 + 1);
    }

    #[test]
    fn accepts_the_empty_bitmap() {
        let mut bitmap = NullBitmap::new(&mut [][..], 0).unwrap();
        assert_eq!(bitmap.is_null(0), None);
        assert_eq!(bitmap.set_null(0, true), None);
    }

    #[test]
    fn requires_the_exact_storage_length() {
        assert!(NullBitmap::new(&[0][..], 9).is_none());
        assert!(NullBitmap::new(&[0, 0][..], 8).is_none());
        assert!(NullBitmap::new(&[0][..], usize::MAX).is_none());
    }

    #[test]
    fn reads_flags_least_significant_bit_first_across_bytes() {
        let bytes = [0x81, 0x02];
        let bitmap = NullBitmap::new(bytes.as_slice(), 10).unwrap();
        let flags: Vec<_> = (0..10).map(|bit| bitmap.is_null(bit).unwrap()).collect();
        assert_eq!(
            flags,
            [
                true, false, false, false, false, false, false, true, false, true
            ]
        );
    }

    #[test]
    fn updates_flags_across_byte_boundaries() {
        let mut bytes = [0x01, 0x02, 0x00];
        {
            let mut bitmap = NullBitmap::new(bytes.as_mut_slice(), 17).unwrap();
            assert_eq!(bitmap.set_null(7, true), Some(()));
            assert_eq!(bitmap.set_null(8, true), Some(()));
            assert_eq!(bitmap.set_null(9, false), Some(()));
            assert_eq!(bitmap.set_null(16, true), Some(()));
            assert_eq!(bitmap.is_null(16), Some(true));
        }
        assert_eq!(bytes, [0x81, 0x01, 0x01]);
    }

    #[test]
    fn rejects_padding_bits_and_preserves_them_when_writing() {
        let mut bytes = [0x00, 0xFE];
        {
            let mut bitmap = NullBitmap::new(bytes.as_mut_slice(), 9).unwrap();
            assert_eq!(bitmap.is_null(8), Some(false));
            assert_eq!(bitmap.is_null(9), None);
            assert_eq!(bitmap.is_null(usize::MAX), None);
            assert_eq!(bitmap.set_null(9, false), None);
            assert_eq!(bitmap.set_null(usize::MAX, true), None);
            assert_eq!(bitmap.set_null(8, true), Some(()));
        }
        assert_eq!(bytes, [0x00, 0xFF]);
    }
}
