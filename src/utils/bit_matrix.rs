/// 2D bit matrix for barcode encoding
///
/// Stores a 2D matrix of bits efficiently using u32 chunks

use super::BitArray;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BitMatrix {
    width: usize,
    height: usize,
    row_size: usize,
    bits: Vec<u32>,
}

impl BitMatrix {
    /// Create a square bit matrix
    pub fn new_square(dimension: usize) -> Result<Self, String> {
        Self::new(dimension, dimension)
    }

    /// Create a bit matrix with specified dimensions
    pub fn new(width: usize, height: usize) -> Result<Self, String> {
        if width < 1 || height < 1 {
            return Err("Both dimensions must be greater than 0".to_string());
        }

        let row_size = (width + 31) / 32;
        let bits = vec![0; row_size * height];

        Ok(Self {
            width,
            height,
            row_size,
            bits,
        })
    }

    /// Get bit at (x, y)
    pub fn get(&self, x: usize, y: usize) -> bool {
        if x >= self.width || y >= self.height {
            return false;
        }
        let offset = (y * self.row_size) + (x / 32);
        ((self.bits[offset] >> (x % 32)) & 1) != 0
    }

    /// Set bit at (x, y) to 1
    pub fn set(&mut self, x: usize, y: usize) {
        let offset = (y * self.row_size) + (x / 32);
        self.bits[offset] |= 1 << (x % 32);
    }

    /// Set bit at (x, y) to 0
    pub fn unset(&mut self, x: usize, y: usize) {
        let offset = (y * self.row_size) + (x / 32);
        self.bits[offset] &= !(1 << (x % 32));
    }

    /// Flip bit at (x, y)
    pub fn flip(&mut self, x: usize, y: usize) {
        let offset = (y * self.row_size) + (x / 32);
        self.bits[offset] ^= 1 << (x % 32);
    }

    /// Flip all bits
    pub fn flip_all(&mut self) {
        for bit in &mut self.bits {
            *bit = !*bit;
        }
    }

    /// XOR with another matrix
    pub fn xor(&mut self, mask: &BitMatrix) -> Result<(), String> {
        if self.width != mask.width || self.height != mask.height || self.row_size != mask.row_size
        {
            return Err("Input matrix dimensions do not match".to_string());
        }

        for y in 0..self.height {
            let b_offset = y * self.row_size;
            let m_offset = y * mask.row_size;
            for x in 0..self.row_size {
                self.bits[b_offset + x] ^= mask.bits[m_offset + x];
            }
        }

        Ok(())
    }

    /// Clear all bits
    pub fn clear(&mut self) {
        for bit in &mut self.bits {
            *bit = 0;
        }
    }

    /// Set a rectangular region
    pub fn set_region(
        &mut self,
        left: usize,
        top: usize,
        width: usize,
        height: usize,
    ) -> Result<(), String> {
        if height < 1 || width < 1 {
            return Err("Height and width must be at least 1".to_string());
        }

        let right = left + width;
        let bottom = top + height;

        if bottom > self.height || right > self.width {
            return Err("The region must fit inside the matrix".to_string());
        }

        for y in top..bottom {
            let offset = y * self.row_size;
            for x in left..right {
                self.bits[offset + (x / 32)] |= 1 << (x % 32);
            }
        }

        Ok(())
    }

    /// Get a row as BitArray
    pub fn get_row(&self, y: usize, row: Option<BitArray>) -> BitArray {
        let mut row = if let Some(r) = row {
            if r.get_size() < self.width {
                BitArray::new(self.width)
            } else {
                let mut r = r;
                r.clear();
                r
            }
        } else {
            BitArray::new(self.width)
        };

        let offset = y * self.row_size;
        for x in 0..self.row_size {
            row.set_bulk(x * 32, self.bits[offset + x]);
        }

        row
    }

    /// Set a row from BitArray
    pub fn set_row(&mut self, y: usize, row: &BitArray) {
        let offset = y * self.row_size;
        let src = row.get_bit_array();
        self.bits[offset..offset + self.row_size].copy_from_slice(&src[..self.row_size]);
    }

    /// Rotate matrix 180 degrees
    pub fn rotate_180(&mut self) {
        let height = self.height;
        let row_size = self.row_size;

        for i in 0..height / 2 {
            let top_offset = i * row_size;
            let bottom_offset = (height - i) * row_size - 1;
            for j in 0..row_size {
                let top = top_offset + j;
                let bottom = bottom_offset - j;
                self.bits.swap(top, bottom);
            }
        }

        if height % 2 != 0 {
            let offset = row_size * (height - 1) / 2;
            for j in 0..row_size / 2 {
                let left = offset + j;
                let right = offset + row_size - 1 - j;
                self.bits.swap(left, right);
            }
        }

        if self.width % 32 != 0 {
            let shift = self.width % 32;
            for i in 0..height {
                let offset = row_size * i;
                self.bits[offset] = self.bits[offset].reverse_bits() >> (32 - shift);
                for j in 1..row_size {
                    let cur_bits = self.bits[offset + j].reverse_bits();
                    self.bits[offset + j - 1] |= cur_bits << shift;
                    self.bits[offset + j] = cur_bits >> (32 - shift);
                }
            }
        }
    }

    /// Rotate matrix 90 degrees clockwise
    pub fn rotate_90(&mut self) {
        let new_width = self.height;
        let new_height = self.width;
        let new_row_size = (new_width + 31) / 32;
        let mut new_bits = vec![0u32; new_row_size * new_height];

        for y in 0..self.height {
            for x in 0..self.width {
                let offset = y * self.row_size + (x / 32);
                if ((self.bits[offset] >> (x & 0x1f)) & 1) != 0 {
                    let new_offset = (new_height - 1 - x) * new_row_size + (y / 32);
                    new_bits[new_offset] |= 1 << (y & 0x1f);
                }
            }
        }

        self.width = new_width;
        self.height = new_height;
        self.row_size = new_row_size;
        self.bits = new_bits;
    }

    /// Get enclosing rectangle [left, top, width, height]
    pub fn get_enclosing_rectangle(&self) -> Option<[usize; 4]> {
        let mut left = self.width;
        let mut top = self.height;
        let mut right = 0;
        let mut bottom = 0;

        for y in 0..self.height {
            for x32 in 0..self.row_size {
                let the_bits = self.bits[y * self.row_size + x32];
                if the_bits != 0 {
                    if y < top {
                        top = y;
                    }
                    if y > bottom {
                        bottom = y;
                    }
                    if x32 * 32 < left {
                        let mut bit = 0;
                        while (the_bits << (31 - bit)) == 0 {
                            bit += 1;
                        }
                        if (x32 * 32 + bit) < left {
                            left = x32 * 32 + bit;
                        }
                    }
                    if x32 * 32 + 31 > right {
                        let mut bit = 31;
                        while (the_bits >> bit) == 0 {
                            bit -= 1;
                        }
                        if (x32 * 32 + bit) > right {
                            right = x32 * 32 + bit;
                        }
                    }
                }
            }
        }

        if right < left || bottom < top {
            None
        } else {
            Some([left, top, right - left + 1, bottom - top + 1])
        }
    }

    /// Get top-left on bit [x, y]
    pub fn get_top_left_on_bit(&self) -> Option<[usize; 2]> {
        let mut bits_offset = 0;
        while bits_offset < self.bits.len() && self.bits[bits_offset] == 0 {
            bits_offset += 1;
        }
        if bits_offset == self.bits.len() {
            return None;
        }

        let y = bits_offset / self.row_size;
        let mut x = (bits_offset % self.row_size) * 32;

        let the_bits = self.bits[bits_offset];
        let mut bit = 0;
        while (the_bits << (31 - bit)) == 0 {
            bit += 1;
        }
        x += bit;

        Some([x, y])
    }

    /// Get bottom-right on bit [x, y]
    pub fn get_bottom_right_on_bit(&self) -> Option<[usize; 2]> {
        let mut bits_offset = self.bits.len() as isize - 1;
        while bits_offset >= 0 && self.bits[bits_offset as usize] == 0 {
            bits_offset -= 1;
        }
        if bits_offset < 0 {
            return None;
        }

        let bits_offset = bits_offset as usize;
        let y = bits_offset / self.row_size;
        let mut x = (bits_offset % self.row_size) * 32;

        let the_bits = self.bits[bits_offset];
        let mut bit = 31;
        while (the_bits >> bit) == 0 {
            bit -= 1;
        }
        x += bit;

        Some([x, y])
    }

    /// Get width
    pub fn get_width(&self) -> usize {
        self.width
    }

    /// Get height
    pub fn get_height(&self) -> usize {
        self.height
    }

    /// Get row size
    pub fn get_row_size(&self) -> usize {
        self.row_size
    }

    /// Convert to string with custom set/unset characters
    pub fn to_string_custom(&self, set_str: &str, unset_str: &str) -> String {
        let mut result = String::new();
        for y in 0..self.height {
            for x in 0..self.width {
                result.push_str(if self.get(x, y) { set_str } else { unset_str });
            }
            result.push('\n');
        }
        result
    }
}

impl std::fmt::Display for BitMatrix {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_string_custom("X ", "  "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_matrix() {
        let matrix = BitMatrix::new(10, 20).unwrap();
        assert_eq!(matrix.get_width(), 10);
        assert_eq!(matrix.get_height(), 20);
    }

    #[test]
    fn test_get_set() {
        let mut matrix = BitMatrix::new(10, 10).unwrap();
        assert!(!matrix.get(5, 5));
        matrix.set(5, 5);
        assert!(matrix.get(5, 5));
    }

    #[test]
    fn test_flip() {
        let mut matrix = BitMatrix::new(10, 10).unwrap();
        matrix.flip(3, 3);
        assert!(matrix.get(3, 3));
        matrix.flip(3, 3);
        assert!(!matrix.get(3, 3));
    }

    #[test]
    fn test_set_region() {
        let mut matrix = BitMatrix::new(20, 20).unwrap();
        matrix.set_region(5, 5, 10, 10).unwrap();

        for y in 5..15 {
            for x in 5..15 {
                assert!(matrix.get(x, y), "Bit at ({}, {}) should be set", x, y);
            }
        }

        assert!(!matrix.get(4, 5));
        assert!(!matrix.get(15, 5));
    }

    #[test]
    fn test_clear() {
        let mut matrix = BitMatrix::new(10, 10).unwrap();
        matrix.set(5, 5);
        matrix.set(7, 7);
        matrix.clear();
        assert!(!matrix.get(5, 5));
        assert!(!matrix.get(7, 7));
    }
}
