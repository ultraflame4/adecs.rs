use std::{collections::HashMap, hash::BuildHasher};

use crate::{
    archetype::{Archetype, ArchetypeId},
    component::{ComponentId, ComponentInstance, ComponentType},
    entity::Entity,
    errors::WorldError,
};

pub type ComponentTypes = HashMap<ComponentId, ComponentType>;
pub type Archetypes = HashMap<ComponentId, Archetype>;

pub struct World {
    component_types: ComponentTypes,
    archetypes: Archetypes,
}

impl World {
    pub fn dynamic_component(&mut self, ctype: ComponentType) -> Option<ComponentType> {
        self.component_types.insert(ctype.id, ctype)
    }

    pub fn new_entity(&self) -> SpawnEntity {
        SpawnEntity {
            components: vec![],
            types: &self.component_types,
            entity: todo!(),
        }
    }
}

/// Entity Builder. Executes on `finish()` or `Drop`
pub struct SpawnEntity<'a> {
    pub entity: Entity,
    pub types: &'a ComponentTypes,
    pub components: Vec<ComponentInstance>,
}
impl<'a> SpawnEntity<'a> {
    pub fn attach(&mut self, component: ComponentInstance) -> Result<(), WorldError> {
        let ty = self
            .types
            .get(&component.id)
            .ok_or(WorldError::UnknownComponent(component.id))?;
        if !ty.verify_instance(&component) {
            return Err(WorldError::InvalidComponent(*ty, component));
        };
        self.components.push(component);
        Ok(())
    }

    pub fn archetype(&self) -> ArchetypeId {
        ArchetypeId::from_components(&self.components)
    }

    pub fn finish(&mut self) {}
}

impl<'a> Drop for SpawnEntity<'a> {
    fn drop(&mut self) {
        self.finish();
    }
}
