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
        let mut query = world._query(&filter);
        while let Some(next) = query.next_bundle() {
            println!("iter!")
        }
        let filter = QueryFilter::from_slice(&[TestComponent::ctype()]);
        let mut query = world._query(&filter);
        while let Some(mut next) = query.next_bundle() {
            let c = next.get_s::<TestComponent>();
            println!("iter! {}", c.0);
        }
    }
    #[test]
    fn verify_component_integrity_query_array() {
        let mut world = World::default();

        world.static_component::<TestComponent>();
        world.static_component::<TestComponentB>();

        // Spawn entity
        {
            world
                .build_entity()
                .attach_static(TestComponent(10))
                .attach_static(TestComponent(20))
                .finish();
        }

        let filter = QueryFilter::from_slice(&[TestComponent::ctype(), TestComponentB::ctype()]);
        let mut query = world._query(&filter);
        while let Some(mut next) = query.next_array() {
            let a = *next.parse::<TestComponent>(0);
            let b = next.parse::<TestComponentB>(1);
            b.0 += a.0
        }
        let filter = QueryFilter::from_slice(&[TestComponentB::ctype()]);
        let mut query = world._query(&filter);
        while let Some(mut next) = query.next_array() {
            let b = next.parse::<TestComponentB>(0);
            assert!(b.0==30, "Component integrity violated!")
        }
    }
}
