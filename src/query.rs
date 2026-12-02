use std::{
    collections::{HashSet, VecDeque},
    sync::Arc,
};

use crate::{
    archetype::{Archetype, ComponentBundle},
    component::{ComponentData, ComponentId, QueryFilter},
    identity_hash::IdentitySet,
    world::World,
};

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
    pub fn next(&mut self) -> Option<ComponentBundle<'_>> {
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

        let data = current_archetype
            .storage
            .dense
            .get_bundle(index, &self.filter.0.iter());

        Some(data)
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
