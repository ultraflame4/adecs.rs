use std::{collections::HashMap, hash::BuildHasher};

use crate::{
    archetype::{Archetype, ArchetypeId},
    component::{ComponentId, ComponentInstance, ComponentType},
    entity::Entity,
    errors::WorldError,
    storage::{DenseStorage, SparseIndex},
};

pub type ComponentTypes = HashMap<ComponentId, ComponentType>;
pub type Archetypes = HashMap<ArchetypeId, Archetype>;

pub struct World {
    component_types: ComponentTypes,
    archetypes: Archetypes,
    pub entities: DenseStorage<Vec<EntityData>>,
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
            world: self,
        }
    }
}

pub struct EntityData {
    archetype: ArchetypeId,
    sparse: SparseIndex,
}

/// Entity Builder. Executes on `finish()` or `Drop`
pub struct SpawnEntity<'a> {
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

    pub fn finish(&mut self) -> Entity {
        let archetype_id = self.archetype_id();
        let archetype = self
            .world
            .archetypes
            .entry(archetype_id)
            .or_insert_with(|| Archetype::new(&self.components));

        let sparse = archetype.insert(&self.components);
        let entity = self.world.entities.add(EntityData {
            archetype: archetype_id,
            sparse,
        });
        Entity(entity)
    }
}

impl<'a> Drop for SpawnEntity<'a> {
    fn drop(&mut self) {
        self.finish();
    }
}
