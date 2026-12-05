use std::ops::{Index, IndexMut};

pub trait Backend {
    type Data;
    type AddData<'a>;
    type Output: ?Sized;
    fn try_get<'a>(&'a self, index: usize) -> Option<&'a Self::Output>;
    fn try_get_mut<'a>(&'a mut self, index: usize) -> Option<&'a mut Self::Output>;
    fn swap_remove(&mut self, target: usize) -> Self::Data;
    fn push(&mut self, value: Self::AddData<'_>);
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool;
}
impl<T> Backend for Vec<T> {
    type Data = T;
    type AddData<'a> = T;
    type Output = T;
    fn swap_remove(&mut self, target: usize) -> T {
        Vec::swap_remove(self, target)
    }

    fn len(&self) -> usize {
        Vec::len(&self)
    }

    fn push(&mut self, value: Self::AddData<'_>) {
        Vec::push(self, value.into());
    }

    fn is_empty(&self) -> bool {
        Vec::is_empty(self)
    }

    fn try_get<'a>(&'a self, index: usize) -> Option<&'a Self::Output> {
        self.get(index)
    }

    fn try_get_mut<'a>(&'a mut self, index: usize) -> Option<&'a mut Self::Output> {
        self.get_mut(index)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DenseIndex(pub usize);
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SparseIndex(pub usize);

pub struct DenseStorage<S: Backend> {
    pub dense: S,
    dense_to_sparse: Vec<SparseIndex>,
    /// Sparse slots, each item may point to item in dense
    sparse: Vec<Option<DenseIndex>>,
    /// Free sparse slots
    free: Vec<SparseIndex>,
}
impl<S: Backend> DenseStorage<S> {
    pub fn new(backend: S) -> Self {
        Self {
            dense: backend,
            dense_to_sparse: Default::default(),
            sparse: Default::default(),
            free: Default::default(),
        }
    }
}

impl<S: Backend + Default> Default for DenseStorage<S> {
    fn default() -> Self {
        Self::new(Default::default())
    }
}

impl<S: Backend> DenseStorage<S> {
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
    fn _swap_remove_dense(&mut self, dense: DenseIndex) -> S::Data {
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
    fn _swap_remove(&mut self, sparse_index: SparseIndex) -> Option<S::Data> {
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
    pub fn remove(&mut self, sparse_index: SparseIndex) -> Option<S::Data> {
        if sparse_index.0 >= self.sparse.len() {
            return None;
        }
        self._swap_remove(sparse_index)
    }

    pub fn get(&self, sparse_index: SparseIndex) -> Option<&S::Output> {
        let dest = self.sparse[sparse_index.0]?;
        self.dense.try_get(dest.0)
    }
    pub fn get_mut(&mut self, sparse_index: SparseIndex) -> Option<&mut S::Output> {
        let dest = self.sparse[sparse_index.0]?;
        self.dense.try_get_mut(dest.0)
    }
    /// Stores an item.
    pub fn add(&mut self, item: S::AddData<'_>) -> SparseIndex {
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
#[allow(unused_variables)]
mod tests {
    use std::collections::VecDeque;

    use super::*;
    type DenseStorage<T> = super::DenseStorage<Vec<T>>;
    #[test]
    fn add() {
        let mut storage = DenseStorage::default();

        // Single add.
        let a = storage.add(10);
        storage.assert_valid();
        assert_eq!(a, SparseIndex(0));
        assert_eq!(storage.len(), 1);
        assert!(!storage.is_empty());
        let b = storage.add(20);
        let c = storage.add(30);
        storage.assert_valid();

        assert_eq!(storage.len(), 3);
        assert_eq!(storage.dense, vec![10, 20, 30]);
    }

    #[test]
    fn remove() {
        let mut storage = DenseStorage::default();
        let a = storage.add("x");
        let b = storage.add("y");
        let _c = storage.add("z");

        // Remove by index returns the value.
        let removed = storage.remove(a);
        storage.assert_valid();
        assert_eq!(removed, Some("x"));
        assert_eq!(storage.len(), 2);

        // Swap-remove: last element fills the gap.
        assert_eq!(storage.dense, vec!["z", "y"]);

        // Removing again returns None.
        assert_eq!(storage.remove(a), None);
        // Out-of-bounds index also returns None.
        assert_eq!(storage.remove(SparseIndex(999)), None);
    }

    #[test]
    fn add_and_remove() {
        let mut storage = DenseStorage::default();
        let a = storage.add(100);
        let _b = storage.add(200);
        storage.remove(a); // frees sparse slot 0

        // Re-add reuses the free sparse slot.
        let c = storage.add(300);
        storage.assert_valid();
        assert_eq!(c, SparseIndex(0));
        assert_eq!(storage.len(), 2);
        assert_eq!(storage.dense, vec![200, 300]);
    }

    #[test]
    fn remove_first_last() {
        // Empty storage is valid.
        let mut storage: DenseStorage<i32> = DenseStorage::default();
        let mut indices: VecDeque<_> = (0..10).map(|i| storage.add(i)).collect();
        storage.assert_valid();
        storage.remove(indices.pop_front().unwrap());
        storage.assert_valid();
        storage.remove(indices.pop_back().unwrap());
        storage.assert_valid();
    }
    #[test]
    fn reuse_freeslots() {
        // Empty storage is valid.
        let mut storage: DenseStorage<i32> = DenseStorage::default();
        storage.assert_valid();

        // Add and remove indices.
        let indices: Vec<_> = (0..5).map(|i| storage.add(i)).collect();
        for idx in indices {
            storage.remove(idx);
        }
        assert_eq!(storage.len(), 0);
        // Re-add: free slots are reused
        let before_readd = storage.sparse.len();
        let new_indices: Vec<_> = (0..5).map(|i| storage.add(i * 10)).collect();
        assert_eq!(new_indices.len(), 5);
        assert!(
            before_readd == storage.sparse.len(),
            "Free slots not reused!"
        );
        storage.assert_valid();
    }
}
