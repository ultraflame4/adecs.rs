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

    /// Number of blocks in this instance
    fn len(&self) -> usize {
        self.data.len() / self.block_size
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
