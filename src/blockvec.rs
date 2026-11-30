use crate::storage;

/// Vector of data blocks.
///
/// Eaach block has the same size.
/// Does not need to know blocksize at compile time.
pub struct BlockVec{
    data: Vec<u8>,
    block_size: usize
}

impl BlockVec{
    pub fn new(block_size: usize) -> Self{
        Self { data: vec![], block_size }
    }
    pub fn new_with(data: Vec<u8>, block_size: usize) -> Self{
        Self { data, block_size }
    }
}

impl storage::Backend for BlockVec{
    type Data = Vec<u8>;

    type AddData<'a> = &'a [u8];

    fn swap_remove(&mut self, index: usize) -> Self::Data {
        let start = index * self.block_size;
        let end = (index + 1) * self.block_size;

        let src_start = (self.len() - 1) * self.block_size;

        assert!(index < self.len(), "index out of bounds. index: {index} len: {}", self.len());
        if index != self.len() - 1{
            let (left,right) = self.data.split_at_mut(src_start);
            // Write swap
            left[start..end].swap_with_slice(&mut right[..self.block_size]);
        }

        // Remove the last item
        let removed = self.data.drain(src_start..).collect();
        removed
    }

    fn push(&mut self, value: Self::AddData<'_>) {
        todo!()
    }

    fn len(&self) -> usize {
        self.data.len() / self.block_size
    }

    fn is_empty(&self) -> bool {
        todo!()
    }
}
