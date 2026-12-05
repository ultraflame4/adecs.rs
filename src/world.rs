use std::collections::HashMap;

use crate::{
    archetype::{Archetype, ArchetypeId},
    component::{ComponentId, ComponentInstance, ComponentType, HasComponentId, HasComponentType},
    entity::Entity,
    errors::WorldError,
    identity_hash::IdentitySet,
    static_components::StaticComponent,
    storage::{DenseStorage, SparseIndex},
};

pub type ComponentTypes = HashMap<ComponentId, ComponentType>;

#[derive(Default)]
pub struct Archetypes(pub(crate) HashMap<ArchetypeId, Archetype>);
impl Archetypes {
    fn get_mut(&mut self, k: &ArchetypeId) -> Option<&mut Archetype> {
        self.0.get_mut(k)
    }
    pub fn for_ctypes(&mut self, ctypes: &[impl HasComponentType]) -> &mut Archetype {
        let archetype_id = ArchetypeId::from_components(&ctypes);
        self.0
            .entry(archetype_id)
            .or_insert_with(|| Archetype::new(ctypes))
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }
}

pub trait SpawnBundle {
    fn into(self) -> Vec<ComponentInstance>;
}
impl SpawnBundle for Vec<ComponentInstance> {
    fn into(self) -> Vec<ComponentInstance> {
        self
    }
}

#[derive(Default)]
pub struct World {
    pub component_types: ComponentTypes,
    pub archetypes: Archetypes,
    pub entities: DenseStorage<Vec<EntityData>>,
}

impl World {
    /// Create a new component type
    pub fn component_type(&mut self, type_id: &str, size: usize) -> ComponentType {
        let ctype = ComponentType {
            id: ComponentId::from_str(type_id),
            size,
        };
        self.component_types.insert(ctype.id, ctype);
        ctype
    }

    /// Registers a static component.
    ///
    /// The returned ComponentType can be ignored. StaticComponent types are guaranteed
    /// to generate the same ComponentType everytime.
    pub fn static_component<T: StaticComponent>(&mut self) -> ComponentType {
        let ctype = T::ctype();
        self.component_types.insert(ctype.id, T::ctype());
        ctype
    }

    /// Dynamically build an entity to spawn.
    pub fn build_entity(&mut self) -> EntityBuilder<'_> {
        EntityBuilder {
            components: vec![],
            world: self,
            _spawned: None,
        }
    }

    /// Spawn an entity with these components
    pub fn spawn(&mut self, components: impl SpawnBundle) {
        let components = components.into();
        EntityBuilder {
            components,
            world: self,
            _spawned: None,
        }
        .finish();
    }

    /// Remove an entity from the world. Returns the removed component data, or `None` if
    /// the entity was already removed or never existed.
    pub fn remove_entity(&mut self, entity: Entity) -> Option<Vec<ComponentInstance>> {
        let entity_data = self.entities.remove(entity.0)?;
        let archetype = self.archetypes.get_mut(&entity_data.archetype)?;
        archetype.remove(entity_data.sparse)
    }

    /// Remove components from an entity
    ///
    /// **Params**
    /// - `filter` - List of components to remove
    pub fn remove_components(&mut self, entity: Entity, filter: &IdentitySet<ComponentId>) {
        let entity_data = self.entities.get_mut(entity.0).expect("Unknown entity!");
        let archetype = self
            .archetypes
            .get_mut(&entity_data.archetype)
            .expect("Invalid entity!");

        let components = archetype
            .remove(entity_data.sparse)
            .expect("Entity already removed!")
            .into_iter()
            // Filter the entities components to remove unwanted components
            .filter(|x| !filter.contains(&x.ty.id))
            .collect::<Vec<_>>();

        let new_archetype = self.archetypes.for_ctypes(&components);
        let sparse = new_archetype.insert(&components);
        entity_data.sparse = sparse;
        entity_data.archetype = new_archetype.id;
    }
    /// Add components to an entity
    ///
    /// **Params**
    /// - `filter` - List of components to remove
    pub fn add_components(&mut self, entity: Entity, add: impl Iterator<Item = ComponentInstance>) {
        let entity_data = self.entities.get_mut(entity.0).expect("Unknown entity!");
        let archetype = self
            .archetypes
            .get_mut(&entity_data.archetype)
            .expect("Invalid entity!");

        let mut components = archetype
            .remove(entity_data.sparse)
            .expect("Entity already removed!");

        // Add the components
        components.extend(add);

        let new_archetype = self.archetypes.for_ctypes(&components);
        let sparse = new_archetype.insert(&components);
        entity_data.sparse = sparse;
        entity_data.archetype = new_archetype.id;
    }
}

pub struct EntityData {
    archetype: ArchetypeId,
    /// Sparse index of entity in the archetype.
    sparse: SparseIndex,
}

/// Entity Builder. Executes on `finish()` or `Drop`
pub struct EntityBuilder<'a> {
    pub world: &'a mut World,
    pub components: Vec<ComponentInstance>,
    _spawned: Option<Entity>,
}
impl<'a> EntityBuilder<'a> {
    pub fn try_attach(&mut self, component: ComponentInstance) -> Result<&mut Self, WorldError> {
        let ty = self
            .world
            .component_types
            .get(&component.ty.id)
            .ok_or(WorldError::UnknownComponent(component.ty.id))?;
        if !ty.verify_instance(&component) {
            return Err(WorldError::InvalidComponent(*ty, component));
        };
        self.components.push(component);
        Ok(self)
    }

    pub fn attach(&mut self, component: ComponentInstance) -> &mut Self {
        self.try_attach(component)
            .expect("Failed to attach component")
    }

    /// Attaches the static component.
    ///
    /// If not registered to the world, Static components are auto added/registered.
    pub fn attach_static<T: StaticComponent>(&mut self, component: T) -> &mut Self {
        if !self.world.component_types.contains_key(&T::id()) {
            self.world.static_component::<T>();
        }

        self.try_attach(ComponentInstance {
            ty: T::ctype(),
            data: component.as_bytes().into(),
        })
        .expect("Failed to attach component")
    }

    fn _finish(&mut self) -> Entity {
        if let Some(spawned) = self._spawned {
            return spawned;
        }

        let archetype = self.world.archetypes.for_ctypes(&self.components);

        let sparse = archetype.insert(&self.components);
        let entity: SparseIndex = self.world.entities.add(EntityData {
            archetype: archetype.id,
            sparse,
        });
        let spawned = Entity(entity);
        self._spawned = Some(spawned);
        spawned
    }
    /// Finish and spawn the entity. If entity has already been spawned, this does nothing.
    pub fn finish(&mut self) -> Entity {
        self._finish()
    }
}

impl<'a> Drop for EntityBuilder<'a> {
    fn drop(&mut self) {
        self._finish();
    }
}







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
            world.spawn((
                ctype_a.new_instance(vec![]),
                ctype_b.new_instance(vec![]),
                TestComponent(10),
            ));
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
    fn verify_component_integrity() {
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
                    TestComponentB(rand_b as usize),
                ));
            }
        }

        let filter = QueryFilter::from_slice(&[TestComponent::ctype(), TestComponentB::ctype()]);
        let query = world.query(&filter);

        assert!(
            query.entities_count == entities_count,
            "query entities_count mismatch. Expected {entities_count} entities. Got {}.",
            query.entities_count
        );

        for next in query.iter() {
            let a = *next.parse::<TestComponent>(0);
            let b = next.parse::<TestComponentB>(1);
            b.0 = a.0
        }
        let mut count = 0;
        for next in query.iter() {
            let a = next.parse::<TestComponent>(0);
            let b = next.parse::<TestComponentB>(1);
            count += 1;
            assert!(b.0 == a.0, "Component integrity violated!")
        }
        assert!(
            count == entities_count,
            "query results mismatch. Expected {entities_count} entities. Got {count}."
        )
    }
}
