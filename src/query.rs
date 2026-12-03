use std::{
    collections::{HashSet, VecDeque},
    sync::Arc,
};

use crate::{
    archetype::{Archetype, ComponentBundle},
    blockvec::BlockVec,
    component::{ComponentId, QueryFilter},
    identity_hash::IdentityMap,
    unsafe_utils,
    world::World,
};

pub struct ResultsArray<'a>(pub &'a mut Vec<*mut [u8]>);
impl<'a> ResultsArray<'a> {
    /// Get the component data (bytes) for the component at this index in the bundle..
    #[inline(always)]
    pub fn data(&mut self, index: usize) -> &mut [u8] {
        unsafe { &mut *(self.0[index]) }
    }
}

pub struct QueryMut<'a> {
    filter: &'a QueryFilter,
    columns: Vec<Vec<*const BlockVec>>,
    pub archetypes: Vec<&'a mut Archetype>,
    archetype: Option<&'a mut Archetype>,
    current_block: usize,
    offset: usize,
    _next: usize,
    entities_count: usize,
    output_array: Vec<*mut [u8]>,
}

impl<'a> QueryMut<'a> {
    /// Total number of entities in the results.
    pub fn total(&self) -> usize {
        self.entities_count
    }
    /// Steps the iterator.
    ///
    /// Returns the index to use for the current archetype.
    ///
    /// Returns None when finished.
    #[inline]
    fn _step(&mut self) -> Option<usize> {
        let progress = self._next - self.offset;

        let Some(current) = &mut self.archetype else {
            return None;
        };
        // Advance to next archetype
        if progress == current.storage.len() {
            let Some(next) = self.archetypes.pop() else {
                return None;
            };
            self.offset += progress;
            (*current) = next;
            self.current_block += 1;
        }

        // Recalculate index to use.
        let index = self._next - self.offset;
        self._next += 1;
        Some(index)
    }
    /// Returns the next result's components as ComponentBundle
    pub fn next_bundle(&mut self) -> Option<ComponentBundle<'_>> {
        let Some(index) = self._step() else {
            return None;
        };

        let archetype = self.archetype.as_mut().unwrap();
        let data = archetype
            .storage
            .dense
            .get_bundle(index, &self.filter.ctypes);

        Some(data)
    }
    /// Return the next result's components as an Array of bytes.
    /// Order is retained from the QueryFilter.
    ///
    /// This should theoritically faster for accessing / modifying the components
    /// due to lesser overhead.
    pub fn next_array(&mut self) -> Option<ResultsArray<'_>> {
        let output_ref = &self.output_array as *const Vec<*mut [u8]>;
        let Some(index) = self._step() else {
            return None;
        };
        let archetype = self.archetype.as_mut().unwrap();
        unsafe {
            #[allow(invalid_reference_casting)]
            let output = &mut *(output_ref as *mut Vec<*mut [u8]>);
            output.reserve_exact(self.filter.ctypes_array.len());
            output.clear();

            for c in &self.columns {
                let block = &*c[self.current_block];
                let data = &block[index];
                let bytes = unsafe_utils::cast_ref_to_mut(data);
                output.push(bytes);
            }

            // archetype
            //     .storage
            //     .dense
            //     .get_array(index, &self.filter.ctypes_array, output);
        };
        Some(ResultsArray(&mut self.output_array))
    }
}

impl World {
    pub fn _query<'a>(&'a mut self, filter: &'a QueryFilter) -> QueryMut<'a> {
        let mut archetypes = Vec::with_capacity(self.archetypes.len());
        let mut components_map = IdentityMap::default();
        for k in &filter.ctypes_array {
            components_map.insert(*k, vec![]);
        }

        let mut entities_count = 0;
        for (_, archetype) in &mut self.archetypes {
            if archetype.contains(&filter) {
                entities_count += archetype.storage.len();

                for k in &filter.ctypes_array {
                    let blocks = components_map.get_mut(k).unwrap();
                    let dense = archetype.storage.dense.components.get_mut(&k).unwrap() as *const _;
                    blocks.push(dense);
                }
                archetypes.push(archetype);
            }
        }
        // Flatten components into normal array
        let mut components = Vec::with_capacity(filter.ctypes_array.len());
        for k in &filter.ctypes_array {
            components.push(components_map.remove(k).unwrap());
        }
        QueryMut {
            _next: 0,
            offset: 0,
            filter,
            entities_count,
            archetype: archetypes.pop(),
            columns: components,
            archetypes,
            current_block: 0,
            output_array: vec![],
        }
    }
}
