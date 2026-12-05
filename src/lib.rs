mod archetype;
mod blockvec;
pub mod component;
pub mod entity;
mod errors;
mod identity_hash;
mod query;
pub mod static_components;
mod storage;
mod unsafe_utils;
pub mod world;

#[cfg(test)]
mod tests {
    use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout};

    use crate::{component::QueryFilter, static_components::StaticComponent, world::World};

    #[derive(FromBytes, IntoBytes, KnownLayout, Immutable, Clone, Copy)]
    #[repr(C)]
    struct TestComponent(usize);
    impl StaticComponent for TestComponent {}
    #[derive(FromBytes, IntoBytes, KnownLayout, Immutable, Clone, Copy)]
    #[repr(C)]
    struct TestComponentB(usize);
    impl StaticComponent for TestComponentB {}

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
        let query = world.query(&filter);
        for _next in query.iter() {}
        let filter = QueryFilter::from_slice(&[TestComponent::ctype()]);
        let query = world.query(&filter);

        for next in query.iter() {
            let _c = next.parse::<TestComponent>(0);
        }
    }
    #[test]
    fn verify_component_integrity_query_array() {
        let mut world = World::default();

        world.static_component::<TestComponent>();
        world.static_component::<TestComponentB>();

        // Spawn entity
        let entities_count = 2000;
        {
            for _ in 0..entities_count {
                let rand_a = rand::random::<f32>() * 100.0;
                let rand_b = rand::random::<f32>() * 100.0;
                world.spawn((
                    TestComponent(rand_a as usize),
                    TestComponent(rand_b as usize),
                ));
            }
        }

        let filter = QueryFilter::from_slice(&[TestComponent::ctype(), TestComponentB::ctype()]);
        let query = world.query(&filter);

        assert!(
            query.entities_count == entities_count,
            "query entitues_count mismatch. Expected {entities_count} entities. Got {}.",
            query.entities_count
        );

        for next in query.iter() {
            let a = *next.parse::<TestComponent>(0);
            let b = next.parse::<TestComponentB>(1);
            b.0 += a.0
        }
        let filter = QueryFilter::from_slice(&[TestComponentB::ctype()]);
        let query = world.query(&filter);
        let mut count = 0;
        for next in query.iter() {
            let b = next.parse::<TestComponentB>(0);
            count += 1;
            assert!(b.0 == 30, "Component integrity violated!")
        }
        assert!(
            count == entities_count,
            "query results mismatch. Expected {entities_count} entities. Got {count}."
        )
    }
}
