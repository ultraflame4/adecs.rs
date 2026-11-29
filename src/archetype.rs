use std::{
    collections::HashSet,
    hash::{DefaultHasher, Hasher},
    ops::BitXor,
};

use crate::component::{ComponentId, HasComponentId};

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct ArchetypeId(usize);
impl ArchetypeId {
    pub fn from_components(components: &[impl HasComponentId]) -> ArchetypeId {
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

pub struct Archetype {}
