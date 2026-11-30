use crate::storage;

/// Vector of data blocks.
///
/// Each block is a group of bytes of the same size.
///
/// Does not need to know blocksize at compile time.
pub struct BlockVec {
    pub data: Vec<u8>,
    block_size: usize,
}

impl BlockVec {
    pub fn new(block_size: usize) -> Self {
        Self {
            data: vec![],
            block_size,
        }
    }
    pub fn new_with(data: Vec<u8>, block_size: usize) -> Self {
        Self { data, block_size }
    }

    /// Returns the start byte index of the last block
    pub fn _last_block_start(&self) -> usize {
        self.data.len() - self.block_size
    }

    /// Returns the start and end byte indices for the block at `index`
    pub fn bounds_at(&self, index: usize) -> (usize, usize) {
        let start = index * self.block_size;
        let end = (index + 1) * self.block_size;
        (start, end)
    }
}

impl storage::Backend for BlockVec {
    type Data = Vec<u8>;

    type AddData<'a> = &'a [u8];

    fn swap_remove(&mut self, index: usize) -> Self::Data {
        let (start, end) = self.bounds_at(index);
        let last_block = self._last_block_start();
        let len = self.len();
        assert!(
            index < len,
            "index out of bounds. index: {index} len: {}",
            self.len()
        );
        if index != len - 1 {
            let (left, right) = self.data.split_at_mut(last_block);
            // Write swap
            left[start..end].swap_with_slice(&mut right[..self.block_size]);
        }

        // Remove the last item
        let removed = self.data.drain(last_block..).collect();
        removed
    }

    /// Push a new block into the array. Panics if block is not of the correct size.
    fn push(&mut self, value: Self::AddData<'_>) {
        assert!(
            value.len() == self.block_size,
            "Input block size is {}, Expected size {}",
            value.len(),
            self.block_size
        );
        self.data.extend_from_slice(value);
    }

    fn len(&self) -> usize {
        self.data.len() / self.block_size
    }

    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::Backend;

    #[test]
    fn push_and_len() {
        let mut bv = BlockVec::new(4);
        assert_eq!(bv.len(), 0);
        assert!(bv.is_empty());

        bv.push(&[1u8, 2, 3, 4]);
        assert_eq!(bv.len(), 1);
        assert!(!bv.is_empty());

        bv.push(&[5u8, 6, 7, 8]);
        assert_eq!(bv.len(), 2);
    }

    #[test]
    #[should_panic(expected = "Input block size")]
    fn push_wrong_size_panics() {
        let mut bv = BlockVec::new(4);
        bv.push(&[1u8, 2, 3]);
    }

    #[test]
    fn swap_remove_last() {
        let mut bv = BlockVec::new(4);
        bv.push(&[1u8, 2, 3, 4]);
        bv.push(&[5u8, 6, 7, 8]);

        let removed = bv.swap_remove(1);
        assert_eq!(removed, vec![5, 6, 7, 8]);
        assert_eq!(bv.len(), 1);
        assert_eq!(&bv.data, &[1, 2, 3, 4]);
    }

    #[test]
    fn swap_remove_swaps_last() {
        let mut bv = BlockVec::new(4);
        bv.push(&[1u8, 2, 3, 4]);
        bv.push(&[5u8, 6, 7, 8]);
        bv.push(&[9u8, 10, 11, 12]);

        let removed = bv.swap_remove(0);
        assert_eq!(removed, vec![1, 2, 3, 4]);
        assert_eq!(bv.len(), 2);
        // Last block [9,10,11,12] swapped into index 0
        assert_eq!(&bv.data, &[9, 10, 11, 12, 5, 6, 7, 8]);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn swap_remove_out_of_bounds() {
        let mut bv = BlockVec::new(4);
        bv.push(&[1u8, 2, 3, 4]);
        bv.swap_remove(1);
    }

    #[test]
    fn is_empty_after_removes() {
        let mut bv = BlockVec::new(4);
        assert!(bv.is_empty());

        bv.push(&[1u8, 2, 3, 4]);
        assert!(!bv.is_empty());

        bv.swap_remove(0);
        assert!(bv.is_empty());
        assert_eq!(bv.len(), 0);
    }
}
