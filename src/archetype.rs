use std::{
    collections::{HashMap, HashSet},
    hash::{DefaultHasher, Hasher},
    ops::BitXor,
};

use crate::{
    component::{ComponentData, ComponentId, ComponentInstance, HasComponentId}, storage::{self, DenseStorage, SparseIndex},
};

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

/// Storage that stores multiple components together as an archetype
pub struct ArchetypeStorage {
    id: ArchetypeId,
    ctypes: HashSet<ComponentId>,
    storage: DenseStorage<ArchetypeStorageBackend>,
}

impl ArchetypeStorage {
    pub fn new(components: &[impl HasComponentId]) -> Self {
        let ctypes = components
            .iter()
            .map(HasComponentId::id)
            .collect::<HashSet<_>>();
        Self {
            id: ArchetypeId::from_components(components),
            storage: DenseStorage::new(ArchetypeStorageBackend::new(&ctypes)),
            ctypes,
        }
    }

    pub fn has(&self, component_id: &ComponentId) -> bool {
        self.ctypes.contains(component_id)
    }

    pub fn insert(&mut self, components: &[ComponentInstance]) -> SparseIndex {
        self.storage.add(components)
    }
    pub fn remove(&mut self, index: SparseIndex) -> Option<Vec<ComponentInstance>>  {
        self.storage.remove(index)
    }
}

pub struct ArchetypeStorageBackend {
    components: HashMap<ComponentId, Vec<Vec<u8>>>,
    count: usize,
}
impl ArchetypeStorageBackend {
    pub fn new(ctypes: &HashSet<ComponentId>) -> Self {
        let components = {
            let mut map = HashMap::with_capacity(ctypes.len());
            for cid in ctypes {
                map.insert(*cid, vec![]);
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
    fn swap_remove(&mut self, target: usize) -> Vec<ComponentInstance> {
        let mut removed = Vec::with_capacity(self.components.len());
        for (k, v) in &mut self.components {
            removed.push(ComponentInstance {
                id: *k,
                data: ComponentData::Owned(v.swap_remove(target)),
            });
        }
        self.count -= 1;
        removed
    }
    fn push(&mut self, components: Self::AddData<'_>) {
        self.count += 1;
        for component in components {
            let array = self.components.get_mut(&component.id).unwrap();
            array.push(component.data.owned());
        }
    }

    fn len(&self) -> usize {
        self.count
    }

    fn is_empty(&self) -> bool {
        self.count == 0
    }
}
