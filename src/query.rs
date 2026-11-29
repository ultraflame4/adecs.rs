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

impl<'a> QueryMut<'a> {
    pub fn total(&self) -> usize {
        self.max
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
            .get_dense(index, self.filter);

        Some(data)
    }
}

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
    pub fn create_query_filter(components: &[ComponentId]) -> HashSet<ComponentId> {
        components.iter().cloned().collect::<HashSet<_>>()
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        component::{ComponentId, ComponentInstance, ComponentType},
        world::World,
    };

    #[test]
    fn basic_query_iter() {
        let mut world = World::default();
        let ctype_a = ComponentId::from_str("component.a");
        world.register_component(ComponentType {
            id: ctype_a,
            size: 0,
        });
        let ctype_b = ComponentId::from_str("component.b");
        world.register_component(ComponentType {
            id: ctype_b,
            size: 0,
        });

        // Spawn entity
        {
            let mut ebuilder = world.new_entity();
            ebuilder
                .attach(ComponentInstance::new(ctype_a, vec![0u8]))
                .unwrap();
            ebuilder
                .attach(ComponentInstance::new(ctype_b, vec![0u8]))
                .unwrap();
            ebuilder.finish();
        }

        let filter = World::create_query_filter(&[ctype_a, ctype_b]);
        let mut query = world._query(&filter);
        while let Some(next) = query.next() {
            print!("iter!")
        }
    }
}
