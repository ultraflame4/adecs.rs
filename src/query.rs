use std::collections::{HashSet, VecDeque};

use crate::{
    archetype::{Archetype, ComponentBundle},
    component::{ComponentData, ComponentId},
    world::World,
};

pub struct QueryMut<'a> {
    filter: &'a HashSet<ComponentId>,
    archetypes: Vec<&'a mut Archetype>,
    archetype: Option<&'a mut Archetype>,
    offset: usize,
    _next: usize,
    max: usize,
}

impl<'a> Iterator for QueryMut<'a> {
    type Item = ComponentBundle<'a>;
    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = self.max - self._next;
        (left, Some(left))
    }
    fn next(&mut self) -> Option<Self::Item> {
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
            .get_dense(index, self.filter);

        Some(data)
    }
}
impl<'a> ExactSizeIterator for QueryMut<'a> {}

impl World {
    pub fn _query<'a>(&'a mut self, components: &'a HashSet<ComponentId>) -> QueryMut<'a> {
        let mut archetypes = Vec::with_capacity(self.archetypes.len());
        let mut max = 0;
        for (_, archetype) in &mut self.archetypes {
            if archetype.contains(components) {
                max += archetypes.len();
                archetypes.push(archetype);
            }
        }

        QueryMut {
            _next: 0,
            offset: 0,
            filter: components,
            max,
            archetype: archetypes.pop(),
            archetypes,
        }
    }
}
