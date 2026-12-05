mod archetype;
mod blockvec;
pub mod component;
pub mod entity;
mod errors;
mod identity_hash;
mod query;
pub mod spawn;
pub mod static_components;
mod storage;
mod unsafe_utils;
pub mod world;

#[cfg(feature = "macros")]
pub use adecs_macros::{StaticComponent, static_component};

use crate::component::{ComponentId, ComponentInstance, ComponentType, QueryFilter};
use crate::entity::Entity;
use crate::identity_hash::IdentitySet;
use crate::static_components::StaticComponent;
use crate::world::{EntityBuilder, SpawnBundle};

/// Public facing api for adecs
pub struct World(world::World);
impl World {
    /// Register a new dynamic component type.
    pub fn register_component(&mut self, type_id: &str, size: usize) -> ComponentType {
        self.0.component_type(type_id, size)
    }

    /// Register a static component type.
    pub fn register_static<T: StaticComponent>(&mut self) -> ComponentType {
        self.0.static_component::<T>()
    }

    /// Create an entity builder for constructing an entity step by step.
    pub fn build_entity(&mut self) -> EntityBuilder<'_> {
        self.0.build_entity()
    }

    /// Spawn an entity with the given components.
    pub fn spawn(&mut self, components: impl SpawnBundle) {
        self.0.spawn(components)
    }

    /// Despawn an entity, returning its component data.
    pub fn despawn(&mut self, entity: Entity) -> Option<Vec<ComponentInstance>> {
        self.0.remove_entity(entity)
    }

    /// Remove specific components from an entity.
    pub fn detach(&mut self, entity: Entity, filter: &IdentitySet<ComponentId>) {
        self.0.remove_components(entity, filter)
    }

    /// Add new components to an entity.
    pub fn attach(&mut self, entity: Entity, add: impl Iterator<Item = ComponentInstance>) {
        self.0.add_components(entity, add)
    }

    /// Query the world for entities matching the given filter.
    pub fn query<'a>(&'a mut self, query: &'a QueryFilter) -> query::QueryMut<'a> {
        self.0.query(query)
    }

    /// Number of entities in this world.
    pub fn len(&self) -> usize {
        self.0.entities.len()
    }
}
