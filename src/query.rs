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
            .get_dense(index, &self.filter.0);

        Some(data)
    }
}

impl World {
    pub fn _query<'a>(&'a mut self, filter: &'a QueryFilter) -> QueryMut<'a> {
        let mut archetypes = Vec::with_capacity(self.archetypes.len());
        let mut max = 0;
        for (_, archetype) in &mut self.archetypes {
            if archetype.contains(&filter) {
                max += archetypes.len();
                archetypes.push(archetype);
            }
        }

        QueryMut {
            _next: 0,
            offset: 0,
            filter,
            max,
            archetype: archetypes.pop(),
            archetypes,
        }
    }
}

#[cfg(test)]
mod tests {
    use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout};

use crate::{
        component::{ComponentId, ComponentInstance, ComponentType, QueryFilter}, static_components::StaticComponent, world::World,
    };


    #[derive(FromBytes,IntoBytes,KnownLayout, Immutable)]
    #[repr(C)]
    struct TestComponent(usize);
    impl StaticComponent for TestComponent{}

    #[test]
    fn basic_query_iter() {
        let mut world = World::default();

        let ctype_a = world.component_type("component.a", 0);
        let ctype_b = world.component_type("component.b", 0);
        world.static_component::<TestComponent>();

        // Spawn entity
        {
            world
                .build_entity()
                .attach(ctype_a.new_instance(vec![]))
                .attach(ctype_b.new_instance(vec![]))
                .attach_static(TestComponent(10))
                .finish();
        }

        let filter = QueryFilter::from_slice(&[ctype_a, ctype_b]);
        let mut query = world._query(&filter);
        while let Some(next) = query.next() {
            println!("iter!")
        }
        let filter = QueryFilter::from_slice(&[TestComponent::ctype()]);
        let mut query = world._query(&filter);
        while let Some(mut next) = query.next() {
            let c = next.get_s::<TestComponent>();
            println!("iter! {}", c.0);
        }
    }
}
