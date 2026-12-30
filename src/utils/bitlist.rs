/// Dense bit list optimized for sequential writes and bitwise operations.
use std::iter::FusedIterator;

const WORD_BITS: usize = 32;
const WORD_MASK: usize = WORD_BITS - 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bitlist {
    words: Vec<u32>,
    len: usize,
}

impl Bitlist {
    /// Create an empty bit list with zero capacity.
    #[inline]
    pub fn new() -> Self {
        Self {
            words: Vec::new(),
            len: 0,
        }
    }

    /// Create a zero-initialised bit list with the requested logical length.
    pub fn with_len(bits: usize) -> Self {
        let word_len = required_words(bits);
        Self {
            words: vec![0; word_len],
            len: bits,
        }
    }

    /// Reserve storage for at least `bits` bits without changing the logical length.
    #[inline]
    pub fn with_capacity(bits: usize) -> Self {
        let capacity = required_words(bits);
        Self {
            words: Vec::with_capacity(capacity),
            len: 0,
        }
    }

    /// Logical length in bits.
    #[inline]
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` when no bits are tracked.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Number of whole words used to store the current bit sequence.
    #[inline]
    pub fn word_len(&self) -> usize {
        self.words.len()
    }

    /// Number of bytes necessary to store the bit sequence.
    #[inline]
    pub fn size_in_bytes(&self) -> usize {
        self.len.div_ceil(8)
    }

    /// Returns an immutable view of the underlying words (little-endian within each word).
    #[inline]
    pub fn words(&self) -> &[u32] {
        &self.words
    }

    /// Returns a mutable view of the underlying words.
    #[inline]
    pub fn words_mut(&mut self) -> &mut [u32] {
        &mut self.words
    }

    /// Resize the logical length. Newly created bits are zeroed unless `fill_with_one` is true.
    pub fn resize(&mut self, new_len: usize, fill_with_one: bool) {
        if new_len == self.len {
            return;
        }

        if new_len < self.len {
            self.len = new_len;
            self.words.truncate(required_words(new_len));
            self.mask_tail();
            return;
        }

        let old_len = self.len;
        self.ensure_capacity(new_len);
        self.len = new_len;
        if fill_with_one {
            self.set_range(old_len, new_len);
        }
    }

    /// Reset the logical length to zero and releases backing storage.
    pub fn reset(&mut self) {
        self.len = 0;
        self.words.clear();
    }

    /// Clear all bits to 0 but keep length/capacity intact.
    pub fn clear(&mut self) {
        self.words.fill(0);
    }

    /// Return the bit at `index`.
    pub fn get(&self, index: usize) -> bool {
        assert!(index < self.len, "index {index} out of bounds {}", self.len);
        ((self.words[index / WORD_BITS] >> (index & WORD_MASK)) & 1) != 0
    }

    /// Set or reset the bit at `index`.
    pub fn set_bit(&mut self, index: usize, value: bool) {
        assert!(index < self.len, "index {index} out of bounds {}", self.len);
        let word = &mut self.words[index / WORD_BITS];
        let mask = 1u32 << (index & WORD_MASK);
        if value {
            *word |= mask;
        } else {
            *word &= !mask;
        }
    }

    /// Flip the bit at `index`.
    pub fn flip(&mut self, index: usize) {
        assert!(index < self.len, "index {index} out of bounds {}", self.len);
        self.words[index / WORD_BITS] ^= 1u32 << (index & WORD_MASK);
    }

    /// Append a single bit to the end of the list.
    #[inline]
    pub fn append_bit(&mut self, bit: bool) {
        self.append_chunk_raw(bit as u32, 1);
    }

    /// Append multiple bits stored in `value`. Bits are consumed from MSB to LSB.
    pub fn append_bits(&mut self, value: u32, bit_count: usize) {
        assert!(
            bit_count <= WORD_BITS,
            "bit_count {bit_count} exceeds {WORD_BITS}"
        );
        if bit_count == 0 {
            return;
        }

        let chunk = (value.reverse_bits() >> (WORD_BITS - bit_count)) & bit_mask(bit_count);
        self.append_chunk_raw(chunk, bit_count);
    }

    /// Append the contents of another bit list.
    pub fn append_bitlist(&mut self, other: &Bitlist) {
        if other.len == 0 {
            return;
        }

        let mut src_bit = 0;
        while src_bit < other.len {
            let word_index = src_bit / WORD_BITS;
            let bit_offset = src_bit & WORD_MASK;
            let bits_available = (WORD_BITS - bit_offset).min(other.len - src_bit);
            let chunk = (other.words[word_index] >> bit_offset) & bit_mask(bits_available);
            self.append_chunk_raw(chunk, bits_available);
            src_bit += bits_available;
        }
    }

    /// Append bytes encoded least-significant-bit first within each byte.
    pub fn append_bytes(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.append_chunk_raw(byte as u32, 8);
        }
    }

    /// Remove and return the last bit, if any.
    pub fn pop(&mut self) -> Option<bool> {
        if self.len == 0 {
            return None;
        }

        let idx = self.len - 1;
        let bit = self.get(idx);
        self.set_bit(idx, false);
        self.len -= 1;
        self.words.truncate(required_words(self.len));
        Some(bit)
    }

    /// Count 1-bits.
    pub fn count_ones(&self) -> usize {
        self.words
            .iter()
            .map(|word| word.count_ones() as usize)
            .sum()
    }

    /// XOR the current bit list in place with another list of the same logical length.
    pub fn xor_in_place(&mut self, other: &Bitlist) {
        assert_eq!(
            self.len, other.len,
            "bitlists must have identical lengths to XOR"
        );

        for (lhs, rhs) in self.words.iter_mut().zip(other.words.iter()) {
            *lhs ^= *rhs;
        }
    }

    /// Returns the index of the next set bit at or after `from`.
    pub fn next_set(&self, from: usize) -> Option<usize> {
        if from >= self.len {
            return None;
        }

        let mut word_index = from / WORD_BITS;
        let mut word = self.words[word_index] & (!0u32 << (from & WORD_MASK));

        while word == 0 {
            word_index += 1;
            if word_index >= self.words.len() {
                return None;
            }
            word = self.words[word_index];
        }

        let bit = word.trailing_zeros() as usize;
        let index = word_index * WORD_BITS + bit;
        if index < self.len {
            Some(index)
        } else if index == self.len && !self.len.is_multiple_of(WORD_BITS) {
            // When the logical length does not align to a word boundary, the unused tail bits in the
            // last word are always masked to 0. Treat the first such bit as the next clear bit.
            Some(self.len)
        } else {
            None
        }
    }

    /// Returns the index of the next clear bit at or after `from`.
    pub fn next_unset(&self, from: usize) -> Option<usize> {
        if from >= self.len {
            return None;
        }

        let mut word_index = from / WORD_BITS;
        let mut word = !self.words[word_index] & (!0u32 << (from & WORD_MASK));

        while word == 0 {
            word_index += 1;
            if word_index >= self.words.len() {
                return if self.len.is_multiple_of(WORD_BITS) {
                    None
                } else {
                    Some(self.len)
                };
            }
            word = !self.words[word_index];
        }

        let bit = word.trailing_zeros() as usize;
        let index = word_index * WORD_BITS + bit;
        if index < self.len { Some(index) } else { None }
    }

    /// Set every bit in [start, end) to 1.
    pub fn set_range(&mut self, start: usize, end: usize) {
        self.range_operation(start, end, true, |word, mask| *word |= mask);
    }

    /// Clear every bit in [start, end).
    pub fn clear_range(&mut self, start: usize, end: usize) {
        self.range_operation(start, end, false, |word, mask| *word &= !mask);
    }

    /// Check whether all bits in [start, end) match `value`.
    pub fn is_range(&self, start: usize, end: usize, value: bool) -> bool {
        assert!(start <= end && end <= self.len, "invalid range");
        if start == end {
            return true;
        }

        let mut offset = start;
        while offset < end {
            let word_index = offset / WORD_BITS;
            let bit_offset = offset & WORD_MASK;
            let segment = (end - offset).min(WORD_BITS - bit_offset);
            let mask = bit_mask(segment) << bit_offset;
            let word = self.words[word_index] & mask;
            if value {
                if word != mask {
                    return false;
                }
            } else if word != 0 {
                return false;
            }
            offset += segment;
        }

        true
    }

    /// Bulk write 32 bits starting at `offset`. Offset must be word aligned for efficiency.
    pub fn set_bulk(&mut self, offset: usize, value: u32) {
        debug_assert_eq!(
            offset & WORD_MASK,
            0,
            "set_bulk expects offsets aligned to 32-bit boundaries"
        );
        let word_index = offset / WORD_BITS;
        self.ensure_word(word_index);
        self.words[word_index] = value;
    }

    /// Copy the current bit list into a byte buffer (LSB-first within each byte).
    pub fn write_bytes(&self, buffer: &mut [u8]) {
        assert!(
            buffer.len() >= self.size_in_bytes(),
            "buffer too small for {} bits",
            self.len
        );

        for (byte_idx, byte) in buffer.iter_mut().enumerate() {
            let bit_offset = byte_idx * 8;
            if bit_offset >= self.len {
                *byte = 0;
                continue;
            }

            let mut value = 0u8;
            let mut bit = 0;
            while bit < 8 && bit_offset + bit < self.len {
                if self.get(bit_offset + bit) {
                    value |= 1 << bit;
                }
                bit += 1;
            }
            *byte = value;
        }
    }

    /// Returns an iterator over the bits.
    #[inline]
    pub fn iter(&self) -> BitIter<'_> {
        BitIter {
            bitlist: self,
            index: 0,
        }
    }

    /// Internal helper for operations that act on a contiguous range.
    fn range_operation<F>(&mut self, start: usize, end: usize, fill: bool, mut op: F)
    where
        F: FnMut(&mut u32, u32),
    {
        assert!(start <= end && end <= self.len, "invalid range");
        if start == end {
            return;
        }

        if fill {
            self.ensure_capacity(end);
        }

        let mut offset = start;
        while offset < end {
            let word_index = offset / WORD_BITS;
            let bit_offset = offset & WORD_MASK;
            let segment = (end - offset).min(WORD_BITS - bit_offset);
            let mask = bit_mask(segment) << bit_offset;
            op(&mut self.words[word_index], mask);
            offset += segment;
        }
    }

    /// Ensure enough storage for `bits` bits without altering the logical length.
    fn ensure_capacity(&mut self, bits: usize) {
        let required = required_words(bits);
        if self.words.len() < required {
            self.words.resize(required, 0);
        }
    }

    fn ensure_word(&mut self, index: usize) {
        if self.words.len() <= index {
            self.words.resize(index + 1, 0);
        }
    }

    fn append_chunk_raw(&mut self, mut chunk: u32, mut bits: usize) {
        if bits == 0 {
            return;
        }

        self.ensure_capacity(self.len + bits);
        chunk &= bit_mask(bits);

        while bits > 0 {
            let word_index = self.len / WORD_BITS;
            let bit_offset = self.len & WORD_MASK;
            let free = WORD_BITS - bit_offset;
            let take = bits.min(free);
            let mask = bit_mask(take);
            self.words[word_index] |= (chunk & mask) << bit_offset;
            self.len += take;
            bits -= take;
            // Avoid overflow: shifting by 32 is undefined, so only shift if take < 32
            if take < WORD_BITS {
                chunk >>= take;
            }
        }
    }

    fn mask_tail(&mut self) {
        if self.len == 0 {
            return;
        }

        let remainder = self.len & WORD_MASK;
        if self.len.is_multiple_of(WORD_BITS) {
            return;
        }

        let idx = self.len / WORD_BITS;
        if idx < self.words.len() {
            self.words[idx] &= bit_mask(remainder);
        }
    }
}

impl Default for Bitlist {
    fn default() -> Self {
        Self::new()
    }
}

impl FromIterator<bool> for Bitlist {
    fn from_iter<T: IntoIterator<Item = bool>>(iter: T) -> Self {
        let mut bitlist = Bitlist::new();
        bitlist.extend(iter);
        bitlist
    }
}

impl Extend<bool> for Bitlist {
    fn extend<T: IntoIterator<Item = bool>>(&mut self, iter: T) {
        for bit in iter {
            self.append_bit(bit);
        }
    }
}

pub struct BitIter<'a> {
    bitlist: &'a Bitlist,
    index: usize,
}

impl<'a> Iterator for BitIter<'a> {
    type Item = bool;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= self.bitlist.len {
            return None;
        }
        let bit = self.bitlist.get(self.index);
        self.index += 1;
        Some(bit)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.bitlist.len - self.index;
        (remaining, Some(remaining))
    }
}

impl<'a> FusedIterator for BitIter<'a> {}

impl<'a> ExactSizeIterator for BitIter<'a> {}

#[inline]
const fn required_words(bits: usize) -> usize {
    if bits == 0 {
        0
    } else {
        bits.div_ceil(WORD_BITS)
    }
}

#[inline]
const fn bit_mask(bits: usize) -> u32 {
    if bits == 0 {
        0
    } else if bits >= WORD_BITS {
        u32::MAX
    } else {
        (1u32 << bits) - 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let bl = Bitlist::new();
        assert_eq!(bl.len(), 0);
        assert!(bl.is_empty());
        assert_eq!(bl.word_len(), 0);
    }

    #[test]
    fn test_with_len() {
        let bl = Bitlist::with_len(100);
        assert_eq!(bl.len(), 100);
        assert!(!bl.is_empty());
        assert_eq!(bl.word_len(), 4); // 100 bits = 4 words
        assert_eq!(bl.count_ones(), 0);
    }

    #[test]
    fn test_with_capacity() {
        let bl = Bitlist::with_capacity(64);
        assert_eq!(bl.len(), 0);
        assert!(bl.is_empty());
    }

    #[test]
    fn test_append_bit() {
        let mut bl = Bitlist::new();
        bl.append_bit(true);
        bl.append_bit(false);
        bl.append_bit(true);
        assert_eq!(bl.len(), 3);
        assert!(bl.get(0));
        assert!(!bl.get(1));
        assert!(bl.get(2));
    }

    #[test]
    fn test_append_bits() {
        let mut bl = Bitlist::new();
        bl.append_bits(0b1010, 4);
        assert_eq!(bl.len(), 4);
        assert!(bl.get(0)); // MSB first
        assert!(!bl.get(1));
        assert!(bl.get(2));
        assert!(!bl.get(3));
    }

    #[test]
    fn test_set_bit() {
        let mut bl = Bitlist::with_len(10);
        bl.set_bit(5, true);
        assert!(bl.get(5));
        bl.set_bit(5, false);
        assert!(!bl.get(5));
    }

    #[test]
    fn test_flip() {
        let mut bl = Bitlist::with_len(5);
        bl.flip(2);
        assert!(bl.get(2));
        bl.flip(2);
        assert!(!bl.get(2));
    }

    #[test]
    fn test_pop() {
        let mut bl = Bitlist::new();
        bl.append_bit(true);
        bl.append_bit(false);
        assert_eq!(bl.pop(), Some(false));
        assert_eq!(bl.pop(), Some(true));
        assert_eq!(bl.pop(), None);
    }

    #[test]
    fn test_resize_grow() {
        let mut bl = Bitlist::with_len(5);
        bl.resize(10, true);
        assert_eq!(bl.len(), 10);
        assert!(bl.get(7)); // Filled with 1s
    }

    #[test]
    fn test_resize_shrink() {
        let mut bl = Bitlist::with_len(10);
        bl.resize(5, false);
        assert_eq!(bl.len(), 5);
    }

    #[test]
    fn test_resize_shrinks_to_whole_word_then_empty() {
        let mut bits = Bitlist::new();
        bits.resize(35, true);
        bits.resize(32, false);
        assert_eq!(bits.words(), &[u32::MAX]);
        bits.resize(0, false);
        assert!(bits.is_empty());
        assert!(bits.words().is_empty());
    }

    #[test]
    fn test_reset() {
        let mut bl = Bitlist::with_len(100);
        bl.reset();
        assert_eq!(bl.len(), 0);
        assert_eq!(bl.word_len(), 0);
    }

    #[test]
    fn test_clear() {
        let mut bl = Bitlist::with_len(10);
        bl.set_bit(5, true);
        bl.clear();
        assert_eq!(bl.count_ones(), 0);
        assert_eq!(bl.len(), 10);
    }

    #[test]
    fn test_append_bitlist() {
        let mut bl1 = Bitlist::new();
        bl1.append_bit(true);
        let mut bl2 = Bitlist::new();
        bl2.append_bit(false);
        bl1.append_bitlist(&bl2);
        assert_eq!(bl1.len(), 2);
        assert!(bl1.get(0));
        assert!(!bl1.get(1));
    }

    #[test]
    fn test_append_bytes() {
        let mut bl = Bitlist::new();
        bl.append_bytes(&[0b10101010]);
        assert_eq!(bl.len(), 8);
        assert!(!bl.get(0)); // LSB first
        assert!(bl.get(1));
    }

    #[test]
    fn test_count_ones() {
        let mut bl = Bitlist::with_len(10);
        bl.set_bit(2, true);
        bl.set_bit(5, true);
        bl.set_bit(8, true);
        assert_eq!(bl.count_ones(), 3);
    }

    #[test]
    fn test_xor_in_place() {
        let mut bl1 = Bitlist::with_len(8);
        bl1.set_bit(0, true);
        bl1.set_bit(3, true);
        let mut bl2 = Bitlist::with_len(8);
        bl2.set_bit(0, true);
        bl2.set_bit(5, true);
        bl1.xor_in_place(&bl2);
        assert!(!bl1.get(0)); // 1 XOR 1 = 0
        assert!(bl1.get(3)); // 1 XOR 0 = 1
        assert!(bl1.get(5)); // 0 XOR 1 = 1
    }

    #[test]
    fn test_next_set() {
        let mut bl = Bitlist::with_len(10);
        bl.set_bit(3, true);
        bl.set_bit(7, true);
        assert_eq!(bl.next_set(0), Some(3));
        assert_eq!(bl.next_set(4), Some(7));
        assert_eq!(bl.next_set(8), None);
    }

    #[test]
    fn test_next_unset() {
        let mut bl = Bitlist::with_len(10);
        bl.set_bit(0, true);
        bl.set_bit(1, true);
        assert_eq!(bl.next_unset(0), Some(2));
    }

    #[test]
    fn test_set_range() {
        let mut bl = Bitlist::with_len(20);
        bl.set_range(5, 10);
        assert!(!bl.get(4));
        assert!(bl.get(5));
        assert!(bl.get(9));
        assert!(!bl.get(10));
    }

    #[test]
    fn test_clear_range() {
        let mut bl = Bitlist::with_len(0);
        bl.resize(20, true); // Create 20 bits all set to 1
        bl.clear_range(5, 10);
        assert!(bl.get(4));
        assert!(!bl.get(5));
        assert!(!bl.get(9));
        assert!(bl.get(10));
    }

    #[test]
    fn test_is_range() {
        let mut bl = Bitlist::with_len(20);
        bl.set_range(5, 10);
        assert!(bl.is_range(5, 10, true));
        assert!(bl.is_range(0, 5, false));
    }

    #[test]
    fn test_set_bulk() {
        let mut bl = Bitlist::with_len(64);
        bl.set_bulk(0, 0xFFFFFFFF);
        assert_eq!(bl.words()[0], 0xFFFFFFFF);
    }

    #[test]
    fn test_write_bytes() {
        let mut bl = Bitlist::new();
        bl.append_bytes(&[0xAB]);
        let mut buffer = vec![0u8; 1];
        bl.write_bytes(&mut buffer);
        assert_eq!(buffer[0], 0xAB);
    }

    #[test]
    fn test_iter() {
        let mut bl = Bitlist::new();
        bl.append_bit(true);
        bl.append_bit(false);
        bl.append_bit(true);
        let bits: Vec<bool> = bl.iter().collect();
        assert_eq!(bits, vec![true, false, true]);
    }

    #[test]
    fn test_from_iter() {
        let bl: Bitlist = vec![true, false, true].into_iter().collect();
        assert_eq!(bl.len(), 3);
        assert!(bl.get(0));
        assert!(!bl.get(1));
        assert!(bl.get(2));
    }

    #[test]
    fn test_extend() {
        let mut bl = Bitlist::new();
        bl.extend(vec![true, false]);
        assert_eq!(bl.len(), 2);
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn test_get_out_of_bounds() {
        let bl = Bitlist::with_len(5);
        bl.get(10);
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn test_set_bit_out_of_bounds() {
        let mut bl = Bitlist::with_len(5);
        bl.set_bit(10, true);
    }

    #[test]
    #[should_panic(expected = "exceeds")]
    fn test_append_bits_too_many() {
        let mut bl = Bitlist::new();
        bl.append_bits(0, 33);
    }

    #[test]
    fn test_size_in_bytes() {
        let bl = Bitlist::with_len(17);
        assert_eq!(bl.size_in_bytes(), 3); // 17 bits = 3 bytes
    }

    #[test]
    fn test_default() {
        let bl = Bitlist::default();
        assert_eq!(bl.len(), 0);
        assert!(bl.is_empty());
    }

    #[test]
    fn test_words_and_words_mut() {
        let mut bl = Bitlist::with_len(64);
        assert_eq!(bl.words().len(), 2);
        bl.words_mut()[0] = 0xFFFFFFFF;
        assert_eq!(bl.words()[0], 0xFFFFFFFF);
    }

    #[test]
    fn test_append_bits_zero_count() {
        let mut bl = Bitlist::new();
        bl.append_bits(0xFF, 0); // Should not append anything
        assert_eq!(bl.len(), 0);
    }

    #[test]
    fn test_zero_width_chunk_leaves_partial_word_unchanged() {
        let mut bits = Bitlist::new();
        bits.append_bytes(&[0x5a]);
        bits.append_chunk_raw(u32::MAX, 0);
        assert_eq!(bits.len(), 8);
        assert_eq!(bits.words(), &[0x5a]);
    }

    #[test]
    fn test_append_bitlist_empty() {
        let mut bl1 = Bitlist::new();
        bl1.append_bit(true);
        let bl2 = Bitlist::new();
        bl1.append_bitlist(&bl2); // Append empty list
        assert_eq!(bl1.len(), 1);
    }

    #[test]
    fn test_append_bitlist_multiple_words() {
        let mut bl1 = Bitlist::new();
        let mut bl2 = Bitlist::new();
        // Append 70 bits (spans multiple words) to test word boundary handling
        for _ in 0..70 {
            bl2.append_bit(true);
        }
        bl1.append_bitlist(&bl2);
        assert_eq!(bl1.len(), 70);
        assert_eq!(bl1.count_ones(), 70);
    }

    #[test]
    fn test_pop_empty() {
        let mut bl = Bitlist::new();
        assert_eq!(bl.pop(), None);
    }

    #[test]
    fn test_next_set_out_of_bounds() {
        let bl = Bitlist::with_len(10);
        assert_eq!(bl.next_set(10), None);
        assert_eq!(bl.next_set(15), None);
    }

    #[test]
    fn test_next_unset_out_of_bounds() {
        let bl = Bitlist::with_len(10);
        assert_eq!(bl.next_unset(10), None);
    }

    #[test]
    fn test_next_set_across_words() {
        let mut bl = Bitlist::with_len(100);
        bl.set_bit(35, true);
        bl.set_bit(70, true);
        assert_eq!(bl.next_set(0), Some(35));
        assert_eq!(bl.next_set(36), Some(70));
    }

    #[test]
    fn test_next_unset_across_words() {
        let mut bl = Bitlist::with_len(0);
        bl.resize(100, true); // Fill all with 1s
        bl.set_bit(35, false);
        bl.set_bit(70, false);
        assert_eq!(bl.next_unset(0), Some(35));
        assert_eq!(bl.next_unset(36), Some(70));
    }

    #[test]
    fn test_is_range_empty_range() {
        let bl = Bitlist::with_len(20);
        assert!(bl.is_range(5, 5, true)); // Empty range should return true
        assert!(bl.is_range(5, 5, false));
    }

    #[test]
    fn test_is_range_false_values() {
        let mut bl = Bitlist::with_len(20);
        bl.set_range(5, 10);
        assert!(!bl.is_range(5, 10, false)); // Should be false (bits are set)
        assert!(bl.is_range(5, 10, true));
    }

    #[test]
    fn test_write_bytes_partial() {
        let mut bl = Bitlist::new();
        bl.append_bits(0b1010, 4); // Only 4 bits, MSB first: 1010 -> bits are stored LSB within word
        let mut buffer = vec![0u8; 1];
        bl.write_bytes(&mut buffer);
        // append_bits stores MSB first, so 1010 becomes bits [1,0,1,0]
        // write_bytes reads LSB first within byte, so we get: 0101 = 5
        assert_eq!(buffer[0], 0b00000101);
    }

    #[test]
    fn test_write_bytes_large_buffer() {
        let mut bl = Bitlist::new();
        bl.append_bytes(&[0xAB]);
        let mut buffer = vec![0u8; 5]; // Larger than needed
        bl.write_bytes(&mut buffer);
        assert_eq!(buffer[0], 0xAB);
        assert_eq!(buffer[1], 0); // Rest should be 0
    }

    #[test]
    #[should_panic(expected = "buffer too small")]
    fn test_write_bytes_small_buffer() {
        let mut bl = Bitlist::new();
        bl.append_bytes(&[0xFF, 0xFF]);
        let mut buffer = vec![0u8; 1]; // Too small
        bl.write_bytes(&mut buffer);
    }

    #[test]
    fn test_iter_size_hint() {
        let mut bl = Bitlist::new();
        bl.append_bit(true);
        bl.append_bit(false);
        bl.append_bit(true);
        let iter = bl.iter();
        assert_eq!(iter.size_hint(), (3, Some(3)));
    }

    #[test]
    fn test_iter_exact_size() {
        let mut bl = Bitlist::new();
        bl.append_bit(true);
        bl.append_bit(false);
        let iter = bl.iter();
        assert_eq!(iter.len(), 2);
    }

    #[test]
    fn test_resize_same_size() {
        let mut bl = Bitlist::with_len(10);
        bl.resize(10, false); // Same size, should do nothing
        assert_eq!(bl.len(), 10);
    }

    #[test]
    fn test_bit_mask_edge_cases() {
        assert_eq!(bit_mask(0), 0);
        assert_eq!(bit_mask(32), u32::MAX);
        assert_eq!(bit_mask(1), 1);
        assert_eq!(bit_mask(8), 0xFF);
    }

    #[test]
    fn test_required_words_edge_cases() {
        assert_eq!(required_words(0), 0);
        assert_eq!(required_words(1), 1);
        assert_eq!(required_words(32), 1);
        assert_eq!(required_words(33), 2);
        assert_eq!(required_words(64), 2);
    }

    #[test]
    fn test_append_bits_full_word() {
        let mut bl = Bitlist::new();
        // append_bits uses reverse_bits, so we need to test with a smaller number
        bl.append_bits(0xAAAA, 16);
        assert_eq!(bl.len(), 16);
    }

    #[test]
    fn test_set_bulk_word_alignment() {
        let mut bl = Bitlist::new();
        bl.resize(64, false);
        bl.set_bulk(32, 0xDEADBEEF);
        assert_eq!(bl.words()[1], 0xDEADBEEF);
    }

    #[test]
    fn test_next_set_at_boundary() {
        let mut bl = Bitlist::with_len(64);
        bl.set_bit(31, true); // Last bit of first word
        bl.set_bit(32, true); // First bit of second word
        assert_eq!(bl.next_set(31), Some(31));
        assert_eq!(bl.next_set(32), Some(32));
    }

    #[test]
    fn test_search_in_partial_bulk_word() {
        let mut bits = Bitlist::with_len(35);
        // A bulk write can populate padding beyond the three logical bits.
        // The end sentinel is only returned for the immediate boundary.
        bits.set_bulk(32, 0b1000);
        assert_eq!(bits.next_set(0), Some(35));
        bits.set_bulk(32, 0b10000);
        assert_eq!(bits.next_set(0), None);

        bits.set_bulk(32, u32::MAX);
        assert_eq!(bits.next_unset(32), Some(35));
        assert_eq!(bits.len(), 35);
    }

    #[test]
    fn test_xor_same_bitlist() {
        let mut bl = Bitlist::with_len(10);
        bl.set_bit(3, true);
        bl.set_bit(7, true);
        let bl_copy = bl.clone();
        bl.xor_in_place(&bl_copy);
        assert_eq!(bl.count_ones(), 0); // XOR with itself should give 0
    }

    #[test]
    #[should_panic(expected = "bitlists must have identical lengths")]
    fn test_xor_different_lengths() {
        let mut bl1 = Bitlist::with_len(10);
        let bl2 = Bitlist::with_len(5);
        bl1.xor_in_place(&bl2);
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn test_flip_out_of_bounds() {
        let mut bl = Bitlist::with_len(5);
        bl.flip(10);
    }

    #[test]
    fn test_append_bytes_multiple() {
        let mut bl = Bitlist::new();
        bl.append_bytes(&[0x12, 0x34, 0x56]);
        assert_eq!(bl.len(), 24);
        let mut buffer = vec![0u8; 3];
        bl.write_bytes(&mut buffer);
        assert_eq!(buffer, vec![0x12, 0x34, 0x56]);
    }

    #[test]
    fn test_clear_all_bits() {
        let mut bl = Bitlist::with_len(0);
        bl.resize(100, true); // Start from 0 and fill with 1s
        assert_eq!(bl.count_ones(), 100);
        bl.clear();
        assert_eq!(bl.count_ones(), 0);
        assert_eq!(bl.len(), 100); // Length unchanged
    }

    #[test]
    fn test_set_range_across_words() {
        let mut bl = Bitlist::with_len(100);
        bl.set_range(30, 70); // Spans multiple words
        assert!(!bl.get(29));
        assert!(bl.get(30));
        assert!(bl.get(69));
        assert!(!bl.get(70));
    }

    #[test]
    fn test_clear_range_single_bit() {
        let mut bl = Bitlist::with_len(0);
        bl.resize(10, true); // Fill with 1s
        bl.clear_range(5, 6); // Clear just one bit
        assert!(bl.get(4));
        assert!(!bl.get(5));
        assert!(bl.get(6));
    }

    #[test]
    fn test_next_unset_word_aligned_all_set() {
        // Test case for line 248-249: next_unset when length is word-aligned and all bits are set
        let mut bl = Bitlist::with_len(64); // Exactly 2 words (64 bits = 2*32)
        // Fill all bits with 1s
        for i in 0..64 {
            bl.set_bit(i, true);
        }
        // When all words are fully set and length is word-aligned, should return None
        assert_eq!(bl.next_unset(0), None); // Line 249
    }

    #[test]
    fn test_next_unset_non_word_aligned_all_set() {
        // Test case: next_unset when length is NOT word-aligned and all bits are set
        let mut bl = Bitlist::with_len(70); // Not word-aligned (70 % 32 != 0)
        // Fill all bits with 1s
        for i in 0..70 {
            bl.set_bit(i, true);
        }
        // All bits within [0, 70) are set; unused bits beyond len in the last word
        // are unset but index >= self.len so the function correctly returns None
        assert_eq!(bl.next_unset(0), None);
    }

    #[test]
    fn test_is_range_partial_match() {
        // Test case for line 288: is_range returning false when value=true but not all bits are set
        let mut bl = Bitlist::with_len(100);
        bl.set_range(10, 50);
        // Check range where only some bits are set (should fail)
        bl.set_bit(30, false); // Clear one bit in the middle
        assert!(!bl.is_range(10, 50, true)); // Line 288: word != mask
    }

    #[test]
    fn test_range_operation_empty_range() {
        let mut bl = Bitlist::with_len(20);
        bl.set_range(10, 10);
        assert_eq!(bl.count_ones(), 0);
        bl.set_bit(10, true);
        bl.clear_range(10, 10);
        assert!(bl.get(10));
    }

    #[test]
    fn test_ensure_word_expansion() {
        // Test case for line 382: ensure_word when words.len() <= index
        let mut bl = Bitlist::new();
        // set_bulk will call ensure_word to expand storage
        bl.set_bulk(64, 0xABCDEF12); // This requires word index 2 (64/32 = 2)
        assert!(bl.words().len() >= 3); // Should have expanded to at least 3 words
        assert_eq!(bl.words()[2], 0xABCDEF12);
    }
}
