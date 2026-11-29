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
        let removed = self._swap_remove_dense(dest);
        // Update the swap target sparse mapping.
        self.sparse[swap_target.0] = Some(dest);
        // Update dense to swap
        self.dense_to_sparse[dest.0] = swap_target;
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

#[cfg(test)]
mod tests {
    use super::*;

    fn make_storage() -> DenseStorage<i32> {
        DenseStorage {
            dense: Vec::new(),
            dense_to_sparse: Vec::new(),
            sparse: Vec::new(),
            free: Vec::new(),
        }
    }

    #[test]
    fn add_multiple_items() {
        let mut storage = make_storage();

        let a = storage.add(10);
        let b = storage.add(20);
        let c = storage.add(30);

        storage.assert_valid();
        assert_eq!(storage.len(), 3);
        assert_eq!(storage.dense, vec![10, 20, 30]);
    }

    #[test]
    fn add_after_removal_reuses_free_slot() {
        let mut storage = make_storage();

        let a = storage.add(1);
        let b = storage.add(2);
        let c = storage.add(3);

        // Remove the middle item.
        storage.remove(b);
        storage.assert_valid();
        assert_eq!(storage.len(), 2);

        // b's sparse slot should now be free and reused.
        let d = storage.add(4);
        assert_eq!(d, b);
        storage.assert_valid();
        assert_eq!(storage.len(), 3);
    }

    #[test]
    fn remove_multiple_items() {
        let mut storage = make_storage();

        let a = storage.add(100);
        let b = storage.add(200);
        let c = storage.add(300);
        let d = storage.add(400);

        storage.assert_valid();
        assert_eq!(storage.len(), 4);

        // Remove first and last (by insertion order).
        let removed_a = storage.remove(a);
        assert_eq!(removed_a, Some(100));
        storage.assert_valid();
        assert_eq!(storage.len(), 3);

        let removed_d = storage.remove(d);
        assert_eq!(removed_d, Some(400));
        storage.assert_valid();
        assert_eq!(storage.len(), 2);
    }

    #[test]
    fn remove_already_removed_returns_none() {
        let mut storage = make_storage();

        let a = storage.add(1);
        let b = storage.add(2);

        assert_eq!(storage.remove(a), Some(1));
        storage.assert_valid();
        assert_eq!(storage.len(), 1);

        // Removing again should return None.
        assert_eq!(storage.remove(a), None);
        storage.assert_valid();
        assert_eq!(storage.len(), 1);
    }

    #[test]
    fn remove_out_of_bounds_sparse_index_returns_none() {
        let mut storage = make_storage();
        storage.add(1);

        // SparseIndex 999 doesn't exist.
        assert_eq!(storage.remove(SparseIndex(999)), None);
    }

    #[test]
    fn intermixed_add_and_remove() {
        let mut storage = make_storage();

        let s0 = storage.add(10);
        let s1 = storage.add(20);
        let s2 = storage.add(30);
        let s3 = storage.add(40);
        storage.assert_valid();
        assert_eq!(storage.len(), 4);

        // Remove s0 and s2.
        storage.remove(s0);
        storage.remove(s2);
        storage.assert_valid();
        assert_eq!(storage.len(), 2);

        // Add new items; free slots should be reused.
        let s4 = storage.add(50);
        let s5 = storage.add(60);
        storage.assert_valid();
        assert_eq!(storage.len(), 4);

        // The free slots (s0, s2) should have been reused in LIFO order.
        assert_eq!(s5, s2);
        assert_eq!(s4, s0);

        // Dense should contain all four living items.
        assert_eq!(storage.dense.len(), 4);
        // Every living value should be present.
        let mut values: Vec<i32> = storage.dense.clone();
        values.sort();
        assert_eq!(values, vec![20, 40, 50, 60]);
    }
}
