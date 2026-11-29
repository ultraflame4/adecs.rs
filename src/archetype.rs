use std::{
    collections::{HashMap, HashSet}, hash::{DefaultHasher, Hasher}, ops::BitXor,
};

use crate::component::{ComponentId, ComponentInstance, HasComponentId};

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct ArchetypeId(usize);
impl ArchetypeId {
    pub fn from_components(components: &[impl HasComponentId]) -> Self {
        let sum: usize = components.iter().map(HasComponentId::_id_raw).sum();
        let count: usize = components.len();
        let xor: usize = components
            .iter()
            .map(HasComponentId::_id_raw)
            .fold(0, usize::bitxor);
        let mut hasher = DefaultHasher::new();
        hasher.write_usize(sum);
        hasher.write_usize(count);
        hasher.write_usize(xor);
        Self(hasher.finish() as usize)
    }
}

pub struct Archetype {
    id: ArchetypeId,
    ctypes: HashSet<ComponentId>,
}

impl Archetype {
    pub fn new(components: &[impl HasComponentId]) -> Self {
        Self {
            id: ArchetypeId::from_components(components),
            ctypes: components
                .iter()
                .map(HasComponentId::id)
                .collect::<HashSet<_>>(),
        }
    }

    pub fn insert(&mut self, components: &[ComponentInstance]) -> usize {
        todo!("Add components to this archetype")
    }
    pub fn free(&mut self, dense_id: usize) -> usize {
        todo!("remove components to this archetype")
    }
}
