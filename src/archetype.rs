use std::{
    hash::{DefaultHasher, Hasher},
    ops::BitXor,
};

use crate::{
    blockvec::BlockVec, component::{ComponentId, ComponentInstance, ComponentType, HasComponentType, QueryFilter}, identity_hash::{IdentityMap, IdentitySet}, storage::{self, DenseStorage, SparseIndex},
};

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct ArchetypeId(u64);
impl ArchetypeId {
    pub fn from_components(components: &[impl HasComponentType]) -> Self {
        // Actual sum here doesnt matter, we are simply trying to increase randomness of hash here
        let sum: u64 = components
            .iter()
            .map(HasComponentType::id_raw)
            .fold(0u64, u64::wrapping_add);
        let count: usize = components.len();
        let xor: u64 = components
            .iter()
            .map(HasComponentType::id_raw)
            .fold(0, u64::bitxor);
        let mut hasher = DefaultHasher::new();
        hasher.write_u64(sum);
        hasher.write_usize(count);
        hasher.write_u64(xor);
        Self(hasher.finish() as u64)
    }
}

/// Storage that stores multiple components together as an archetype
pub struct Archetype {
    pub id: ArchetypeId,
    pub(crate) ctypes: IdentitySet<ComponentId>,
    pub(crate) storage: DenseStorage<ArchetypeStorageBackend>,
}

impl Archetype {
    pub fn new(ctypes: &[impl HasComponentType]) -> Self {
        Self {
            id: ArchetypeId::from_components(ctypes),
            storage: DenseStorage::new(ArchetypeStorageBackend::new(&ctypes)),
            ctypes: ctypes.iter().map(HasComponentType::id).collect(),
        }
    }

    pub fn has(&self, component_id: &ComponentId) -> bool {
        self.ctypes.contains(component_id)
    }
    pub fn contains(&self, components: &QueryFilter) -> bool {
        self.ctypes.is_superset(&components.ctypes)
    }

    pub fn insert(&mut self, components: &[ComponentInstance]) -> SparseIndex {
        self.storage.add(components)
    }
    pub fn remove(&mut self, index: SparseIndex) -> Option<Vec<ComponentInstance>> {
        self.storage.remove(index)
    }
}

pub struct ArchetypeStorageBackend {
    pub components: IdentityMap<ComponentId, BlockVec>,
    count: usize,
}
impl ArchetypeStorageBackend {
    pub fn new(ctypes: &[impl HasComponentType]) -> Self {
        let components = {
            let mut map = IdentityMap::with_capacity_and_hasher(ctypes.len(), Default::default());
            for c in ctypes {
                map.insert(c.id(), BlockVec::new(c.size()));
            }
            map
        };
        Self {
            components,
            count: 0,
        }
    }
}

impl storage::Backend for ArchetypeStorageBackend {
    type Data = Vec<ComponentInstance>;
    type AddData<'a> = &'a [ComponentInstance];
    type Output = ();

    fn swap_remove(&mut self, target: usize) -> Vec<ComponentInstance> {
        let mut removed = Vec::with_capacity(self.components.len());
        for (k, v) in &mut self.components {
            removed.push(ComponentInstance {
                ty: ComponentType {
                    id: *k,
                    size: v.block_size,
                },
                data: v.swap_remove(target),
            });
        }
        self.count -= 1;
        removed
    }
    /// Panics if component is not found in this archetype.
    fn push(&mut self, components: Self::AddData<'_>) {
        self.count += 1;
        for component in components {
            let array = self
                .components
                .get_mut(&component.id())
                .expect("ComponentId not found in archetype!");
            array.push(&component.data);
        }
    }

    fn len(&self) -> usize {
        self.count
    }

    fn is_empty(&self) -> bool {
        self.count == 0
    }


    fn try_get<'a>(&'a self, index: usize) -> Option<&'a Self::Output> {
        panic!("Indexing an archetype storage backend is not allowed! You should be doing using the dense storage from self.components instead!")
    }

    fn try_get_mut<'a>(&'a mut self, index: usize) -> Option<&'a mut Self::Output> {
        panic!("Indexing an archetype storage backend is not allowed! You should be doing using the dense storage from self.components instead!")
    }
}
