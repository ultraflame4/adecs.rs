use std::{
    collections::{HashSet, VecDeque},
    sync::Arc,
};

use crate::{
    archetype::{Archetype, ComponentBundle},
    component::QueryFilter,
    unsafe_utils,
    world::World,
};

pub struct ResultsArray<'a,'v>(pub &'v mut Vec<&'a mut [u8]>);
impl<'a, 'b> ResultsArray<'a, 'b> {
    /// Get the component data (bytes) for the component at this index in the bundle..
    pub fn data(&mut self, index: usize) -> &mut [u8] {
        self.0[index]
    }
}

pub struct QueryMut<'a> {
    filter: &'a QueryFilter,
    pub archetypes: Vec<&'a mut Archetype>,
    archetype: Option<&'a mut Archetype>,
    offset: usize,
    _next: usize,
    entities_count: usize,
}

impl<'a> QueryMut<'a> {
    /// Total number of entities in the results.
    pub fn total(&self) -> usize {
        self.entities_count
    }
    #[inline]
    fn _next(&mut self) -> Option<(&mut Archetype, usize, &'a QueryFilter)> {
        let progress = self._next - self.offset;

        let current_archetype = {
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
            }
            current
        };

        // Recalculate index to use.
        let index = self._next - self.offset;
        self._next += 1;
        Some((current_archetype, index, self.filter))
    }
    /// Returns the next result's components as ComponentBundle
    pub fn next_bundle(&mut self) -> Option<ComponentBundle<'_>> {
        let Some((archetype, index, filter)) = self._next() else {
            return None;
        };

        let data = archetype.storage.dense.get_bundle(index, &filter.ctypes);

        Some(data)
    }
    /// Writes the next result's components as an Array of bytes.
    /// Order is retained from the QueryFilter.
    ///
    /// This should theoritically faster for accessing / modifying the components
    /// due to lesser overhead.
    pub fn write_array<'v>(&'a self, output: &'v mut Vec<&'a mut [u8]>) -> Option<ResultsArray<'a, 'v>> {
        unsafe { unsafe_utils::cast_ref_to_mut(self)._write_array(output) }
    }
    pub fn _write_array<'v>(&'a mut self, output: &'v mut Vec<&'a mut [u8]>) -> Option<ResultsArray<'a, 'v>> {
        let Some((archetype, index, filter)) = self._next() else {
            return None;
        };
        output.reserve_exact(filter.ctypes_array.len());
        output.clear();
        // Reuse this via thread local to reduce allocation

        archetype
            .storage
            .dense
            .get_array(index, &filter.ctypes_array, output);
        Some(ResultsArray(output))
    }
}

impl World {
    pub fn _query<'a>(&'a mut self, filter: &'a QueryFilter) -> QueryMut<'a> {
        let mut archetypes = Vec::with_capacity(self.archetypes.len());
        let mut entities_count = 0;
        for (_, archetype) in &mut self.archetypes {
            if archetype.contains(&filter) {
                entities_count += archetype.storage.len();
                archetypes.push(archetype);
            }
        }

        QueryMut {
            _next: 0,
            offset: 0,
            filter,
            entities_count,
            archetype: archetypes.pop(),
            archetypes,
        }
    }
}
