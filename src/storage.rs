#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct DenseIndex(pub usize);
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SparseIndex(pub usize);

pub struct DenseStorage<T> {
    pub dense: Vec<T>,
    dense_to_sparse: Vec<SparseIndex>,
    /// Sparse slots, each item may point to item in dense
    sparse: Vec<Option<DenseIndex>>,
    /// Free sparse slots
    free: Vec<SparseIndex>,
}

impl<T> Default for DenseStorage<T> {
    fn default() -> Self {
        Self {
            dense: Default::default(),
            dense_to_sparse: Default::default(),
            sparse: Default::default(),
            free: Default::default(),
        }
    }
}

impl<T> DenseStorage<T> {
    /// Asserts that the storage is valid.
    pub fn assert_valid(&self) {
        let d2s = self.dense_to_sparse.len();
        let d = self.dense.len();
        assert!(
            d == d2s,
            "`dense_to_sparse` array length is outdated! Expected {d}, got {d2s}"
        )
    }

    /// Returns the last dense index, and their sparse index.
    fn _swap_target(&mut self) -> SparseIndex {
        let dense = DenseIndex(self.dense.len() - 1);
        let sparse = self.dense_to_sparse[dense.0];
        sparse
    }

    /// Swap removes the dense array at index
    fn _swap_remove_dense(&mut self, dense: DenseIndex) -> T {
        // Swap remove dense index first.
        let removed = self.dense.swap_remove(dense.0);
        // The last dense item has been swapped, remove their old dense to sparse mapping.
        self.dense_to_sparse.pop();
        removed
    }

    /// Swap remove the item at the sparse index.
    ///
    /// This will swap remove the dense item.
    ///
    /// Returns None if item is already removed.
    ///
    /// Panics if sparse index does not exists!
    fn _swap_remove(&mut self, sparse_index: SparseIndex) -> Option<T> {
        let dest = self.sparse[sparse_index.0]?;
        let swap_target = self._swap_target();
        // Swap remove dense index first.
        self.dense_to_sparse[dest.0] = swap_target;
        let removed = self._swap_remove_dense(dest);
        // Update the swap target sparse mapping.
        self.sparse[swap_target.0] = Some(dest);
        // Update the sparse_index, as its item has been removed.
        self.sparse[sparse_index.0] = None;
        self.free.push(sparse_index);

        Some(removed)
    }
    /// Removes item stored at specified sparse index. (Swap Remove).
    ///
    /// Returns None if item does not exists or has already been removed.
    pub fn remove(&mut self, sparse_index: SparseIndex) -> Option<T> {
        if sparse_index.0 >= self.sparse.len() {
            return None;
        }
        self._swap_remove(sparse_index)
    }

    /// Stores an item.
    pub fn add(&mut self, item: T) -> SparseIndex {
        // Add to dense first
        let dense_idx = DenseIndex(self.dense.len());
        self.dense.push(item);
        // Update sparse index
        let sparse = if let Some(free) = self.free.pop() {
            self.sparse[free.0] = Some(dense_idx);
            free
        } else {
            self.sparse.push(Some(dense_idx));
            SparseIndex(self.sparse.len() - 1)
        };
        // Update dense to sparse
        self.dense_to_sparse.push(sparse);
        sparse
    }

    pub fn len(&self) -> usize {
        self.dense.len()
    }
}
