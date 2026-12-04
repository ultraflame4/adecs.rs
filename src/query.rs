use crate::{
    blockvec::BlockVec,
    component::{HasComponentId, QueryFilter},
    identity_hash::IdentityMap,
    unsafe_utils,
    world::World,
};
// Each column contains rows of archetypes dense that actually store the components
type ComponentColumn<'a> = Vec<&'a BlockVec>;

type OutputArray = Vec<*mut [u8]>;
pub struct QueryResults<'a> {
    columns: &'a [ComponentColumn<'a>],
    archetype_row: usize, // which row in each column Vec
    block_index: usize,   // which entity within that archetype's BlockVec
    filter: &'a QueryFilter,
}
impl<'a> QueryResults<'a> {
    /// Get the component data (bytes) for the component at this index in the bundle..
    #[inline(always)]
    pub fn data(&self, index: usize) -> &mut [u8] {
        let block = self.columns[index][self.archetype_row];
        let start = self.block_index * block.block_size;
        // THIS IS SAFE: unique borrow of World (via columns) gives us exclusive access
        unsafe {
            std::slice::from_raw_parts_mut(
                block.data.as_ptr().add(start) as *mut u8,
                block.block_size,
            )
        }
    }
    /// Get the component data (bytes) for the component type in the results
    #[inline(always)]
    #[track_caller]
    pub fn data_by(&self, ty: impl HasComponentId) -> &mut [u8] {
        let index = self
            .filter
            .ctypes
            .get_index_of(&ty.id())
            .expect("Could not find component in this bundle!");
        self.data(index)
    }
}

#[derive(Clone, Copy)]
struct ArchetypeMeta {
    /// Number of entities for this archetype.
    entities_count: usize,
    /// Index of this archetype in the column (row index)
    row: usize,
}

pub struct QueryMut<'a> {
    filter: &'a QueryFilter,
    columns: Vec<ComponentColumn<'a>>,
    archetypes: Vec<ArchetypeMeta>,
    entities_count: usize,
}
impl<'a> QueryMut<'a> {
    pub fn iter(&self) -> QueryIter<'_> {
        let mut archetypes = self.archetypes.clone();
        QueryIter {
            archetype: archetypes.pop(),
            archetypes,
            query: self,
            offset: 0,
            _next: 0,
        }
    }
}

pub struct QueryIter<'a> {
    query: &'a QueryMut<'a>,
    archetypes: Vec<ArchetypeMeta>,
    archetype: Option<ArchetypeMeta>,
    offset: usize,
    _next: usize,
}

impl<'a> QueryIter<'a> {
    /// Total number of entities in the results.
    pub fn total(&self) -> usize {
        self.query.entities_count
    }
    /// Steps the iterator.
    ///
    /// Returns the index to use for the current archetype.
    ///
    /// Returns None when finished.
    #[inline]
    fn _step(&mut self) -> Option<(usize, ArchetypeMeta)> {
        let progress = self._next - self.offset;

        let Some(current) = &mut self.archetype else {
            return None;
        };
        // Advance to next archetype
        if progress == current.entities_count {
            let Some(next) = self.archetypes.pop() else {
                return None;
            };
            self.offset += progress;
            (*current) = next;
        }

        // Recalculate index to use.
        let index = self._next - self.offset;
        self._next += 1;
        Some((index, *current))
    }
    // /// Returns the next result's components as ComponentBundle
    // pub fn next_bundle(&mut self) -> Option<ComponentBundle<'_>> {
    //     todo!("re implement later on")
    // }
    /// Return the next result's components as an Array of bytes.
    /// Order is retained from the QueryFilter.
    ///
    /// This should theoritically faster for accessing / modifying the components
    /// due to lesser overhead.
    pub fn next_array(&mut self) -> Option<QueryResults<'a>> {
        let Some((index, archetype)) = self._step() else {
            return None;
        };

        //         let output = unsafe { unsafe_utils::cast_ref_to_mut(self.output_array) };
        //         output.clear();
        //
        //         for c in &self.query.columns {
        //             let block = &*c[archetype.row];
        //             let data = &block[index];
        //             let bytes = unsafe { unsafe_utils::cast_ref_to_mut(data) };
        //             output.push(bytes);
        //         }

        Some(QueryResults {
            filter: self.query.filter,
            columns: &self.query.columns,
            archetype_row: archetype.row,
            block_index: index,
        })
    }
}

impl<'a> Iterator for QueryIter<'a> {
    type Item = QueryResults<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        self.next_array()
    }
}

impl World {
    pub fn query<'a>(&'a mut self, filter: &'a QueryFilter) -> QueryMut<'a> {
        let mut archetypes = Vec::with_capacity(self.archetypes.len());
        let mut components = IdentityMap::default();
        for k in &filter.ctypes {
            components.insert(*k, vec![]);
        }

        let mut entities_count = 0;
        for (_, archetype) in &mut self.archetypes {
            if archetype.contains(&filter) && archetype.storage.len() > 0 {
                entities_count += archetype.storage.len();

                for k in &filter.ctypes {
                    let blocks = components.get_mut(k).unwrap();
                    let dense = archetype.storage.dense.components.get(&k).unwrap();
                    blocks.push(dense);
                }
                archetypes.push(ArchetypeMeta {
                    entities_count: archetype.storage.len(),
                    row: archetypes.len(),
                });
            }
        }
        // Flatten components into normal array
        let mut columns = Vec::with_capacity(filter.len());
        for k in &filter.ctypes {
            columns.push(components.remove(k).unwrap());
        }
        QueryMut {
            filter,
            entities_count,
            columns,
            archetypes,
        }
    }
}
