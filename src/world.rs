use std::{collections::HashMap, hash::BuildHasher};

use crate::{
    archetype::{ArchetypeStorage, ArchetypeId},
    component::{ComponentId, ComponentInstance, ComponentType},
    entity::Entity,
    errors::WorldError,
};

pub type ComponentTypes = HashMap<ComponentId, ComponentType>;
pub type Archetypes = HashMap<ArchetypeId, ArchetypeStorage>;

pub struct World {
    component_types: ComponentTypes,
    archetypes: Archetypes,
}

impl World {
    pub fn dynamic_component(&mut self, ctype: ComponentType) -> Option<ComponentType> {
        self.component_types.insert(ctype.id, ctype)
    }

    pub fn reserve_entity(&mut self) -> Entity {
        todo!()
    }

    pub fn new_entity(&mut self) -> SpawnEntity {
        SpawnEntity {
            components: vec![],
            entity: self.reserve_entity(),
            world: self,
        }
    }
}

/// Entity Builder. Executes on `finish()` or `Drop`
pub struct SpawnEntity<'a> {
    pub entity: Entity,
    pub world: &'a mut World,
    pub components: Vec<ComponentInstance>,
}
impl<'a> SpawnEntity<'a> {
    pub fn attach(&mut self, component: ComponentInstance) -> Result<(), WorldError> {
        let ty = self
            .world
            .component_types
            .get(&component.id)
            .ok_or(WorldError::UnknownComponent(component.id))?;
        if !ty.verify_instance(&component) {
            return Err(WorldError::InvalidComponent(*ty, component));
        };
        self.components.push(component);
        Ok(())
    }

    pub fn archetype_id(&self) -> ArchetypeId {
        ArchetypeId::from_components(&self.components)
    }

    pub fn finish(&mut self) {
        let archetype_id = self.archetype_id();
        let archetype = self
            .world
            .archetypes
            .entry(archetype_id)
            .or_insert_with(|| ArchetypeStorage::new(&self.components));

        let dense_id = archetype.insert(&self.components);
    }
}

impl<'a> Drop for SpawnEntity<'a> {
    fn drop(&mut self) {
        self.finish();
    }
}
