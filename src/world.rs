use std::{collections::HashMap, hash::BuildHasher};

use crate::{
    component::{ComponentId, ComponentInstance, ComponentType},
    entity::{Entity, EntityBuilder},
    errors::WorldError,
};

pub type ComponentTypes = HashMap<ComponentId, ComponentType>;

pub struct World {
    types: ComponentTypes,
}

impl World {
    pub fn register_type(&mut self, ctype: ComponentType) -> Option<ComponentType> {
        self.types.insert(ctype.id, ctype)
    }

    pub fn spawn(&self) -> EntityBuilder {
        EntityBuilder {
            components: vec![],
            types: &self.types,
            entity: todo!(),
        }
    }
}

pub struct EntityBuilder<'a> {
    pub entity: Entity,
    pub types: &'a ComponentTypes,
    pub components: Vec<ComponentInstance>,
}
impl<'a> EntityBuilder<'a> {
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
}
