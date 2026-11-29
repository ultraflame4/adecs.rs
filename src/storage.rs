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

    pub fn is_empty(&self) -> bool {
        self.dense.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── Add ──────────────────────────────────────────────────────────

    #[test]
    fn add_single() {
        let mut storage = DenseStorage::default();
        let idx = storage.add(42i32);

        storage.assert_valid();
        assert_eq!(idx, SparseIndex(0));
        assert_eq!(storage.len(), 1);
        assert!(!storage.is_empty());
        assert_eq!(storage.dense, vec![42]);
    }

    #[test]
    fn add_multiple() {
        let mut storage = DenseStorage::default();
        let a = storage.add("a");
        let b = storage.add("b");
        let c = storage.add("c");

        storage.assert_valid();
        assert_eq!(a, SparseIndex(0));
        assert_eq!(b, SparseIndex(1));
        assert_eq!(c, SparseIndex(2));
        assert_eq!(storage.len(), 3);
        assert_eq!(storage.dense, vec!["a", "b", "c"]);
    }

    #[test]
    fn add_many() {
        let mut storage = DenseStorage::default();
        for i in 0..100 {
            let idx = storage.add(i);
            assert_eq!(idx, SparseIndex(i));
        }
        storage.assert_valid();
        assert_eq!(storage.len(), 100);
    }

    // ── Remove ───────────────────────────────────────────────────────────

    #[test]
    fn remove_single() {
        let mut storage = DenseStorage::default();
        let idx = storage.add("x");
        let removed = storage.remove(idx);

        storage.assert_valid();
        assert_eq!(removed, Some("x"));
        assert_eq!(storage.len(), 0);
        assert!(storage.dense.is_empty());
    }

    #[test]
    fn remove_middle_keeps_dense_consistent() {
        let mut storage = DenseStorage::default();
        let _a = storage.add(10);
        let b = storage.add(20);
        let c = storage.add(30);

        // Remove the middle item (sparse index 1, dense index 1).
        let removed = storage.remove(b);
        storage.assert_valid();
        assert_eq!(removed, Some(20));
        assert_eq!(storage.len(), 2);

        // Dense should now contain [10, 30] after swap-remove.
        assert_eq!(storage.dense, vec![10, 30]);
    }

    #[test]
    fn remove_last() {
        let mut storage = DenseStorage::default();
        let a = storage.add(1);
        let b = storage.add(2);
        let removed = storage.remove(b);

        storage.assert_valid();
        assert_eq!(removed, Some(2));
        assert_eq!(storage.len(), 1);
        assert_eq!(storage.dense, vec![1]);
    }

    #[test]
    fn remove_already_removed_returns_none() {
        let mut storage = DenseStorage::default();
        let idx = storage.add(99);
        storage.remove(idx);

        let second = storage.remove(idx);
        assert_eq!(second, None);
        storage.assert_valid();
    }

    #[test]
    fn remove_out_of_bounds_returns_none() {
        let mut storage: DenseStorage<i32> = DenseStorage::default();
        storage.add(7);

        let result = storage.remove(SparseIndex(999));
        assert_eq!(result, None);
    }

    // ── Add & Remove interleaved ────────────────────────────────────

    #[test]
    fn add_remove_add_reuses_free_slot() {
        let mut storage = DenseStorage::default();
        let a = storage.add(100);
        let b = storage.add(200);

        storage.remove(a); // frees sparse slot 0

        let c = storage.add(300);
        storage.assert_valid();

        // Should reuse sparse slot 0.
        assert_eq!(c, a);
        assert_eq!(storage.len(), 2);
        assert_eq!(storage.dense, vec![200, 300]);
    }

    #[test]
    fn alternating_add_remove() {
        let mut storage = DenseStorage::default();
        let ids: Vec<_> = (0..10).map(|i| storage.add(i)).collect();

        // Remove evens.
        for (i, &idx) in ids.iter().enumerate() {
            if i % 2 == 0 {
                let removed = storage.remove(idx);
                assert_eq!(removed, Some(i as i32));
            }
        }
        storage.assert_valid();
        assert_eq!(storage.len(), 5);
    }

    // ── Edge cases ──────────────────────────────────────────────────

    #[test]
    fn empty_storage() {
        let storage: DenseStorage<String> = DenseStorage::default();
        storage.assert_valid();
        assert_eq!(storage.len(), 0);
        assert!(storage.is_empty());
        assert!(storage.dense.is_empty());
    }

    #[test]
    fn remove_from_empty_returns_none() {
        let mut storage: DenseStorage<char> = DenseStorage::default();
        let result = storage.remove(SparseIndex(0));
        assert_eq!(result, None);
    }

    #[test]
    fn large_scale() {
        let mut storage = DenseStorage::default();
        let mut indices = Vec::new();

        // Phase 1: add many.
        for i in 0..10_000 {
            indices.push(storage.add(i));
        }
        storage.assert_valid();
        assert_eq!(storage.len(), 10_000);

        // Phase 2: remove half (every other).
        for i in (0..10_000).step_by(2) {
            let removed = storage.remove(indices[i]);
            assert_eq!(removed, Some(i as i32));
        }
        storage.assert_valid();
        assert_eq!(storage.len(), 5_000);

        // Phase 3: re-add.
        for i in 0..5_000 {
            storage.add(-(i as i32));
        }
        storage.assert_valid();
        assert_eq!(storage.len(), 10_000);
    }

    #[test]
    fn remove_preserves_remaining_items() {
        let mut storage = DenseStorage::default();
        let i0 = storage.add("zero");
        let i1 = storage.add("one");
        let i2 = storage.add("two");

        storage.remove(i1);

        // i0 should still point to "zero", wherever it lives in dense.
        let idx0 = storage.remove(i0).unwrap();
        let idx2 = storage.remove(i2).unwrap();

        // After removing i1, dense was ["zero", "one", "two"] -> swap-remove
        // swaps last ("two") into i1's slot, so dense becomes ["zero", "two"].
        // Then removing i0 and i2 should still give us those values.
        assert!(idx0 == "zero" || idx2 == "zero");
        assert!(idx0 == "two" || idx2 == "two");
    }
}
