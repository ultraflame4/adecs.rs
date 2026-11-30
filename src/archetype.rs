use std::{
    collections::{HashMap, HashSet},
    hash::{DefaultHasher, Hasher},
    ops::BitXor,
};

use crate::{
    component::{ComponentData, QueryFilter, ComponentId, ComponentInstance, HasComponentId}, identity_hash::IdentitySet, storage::{self, DenseStorage, SparseIndex},
};

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct ArchetypeId(u64);
impl ArchetypeId {
    pub fn from_components(components: &[impl HasComponentId]) -> Self {
        let sum: u64 = components.iter().map(HasComponentId::_id_raw).sum();
        let count: usize = components.len();
        let xor: u64 = components
            .iter()
            .map(HasComponentId::_id_raw)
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
    id: ArchetypeId,
    ctypes: IdentitySet<ComponentId>,
    pub(crate) storage: DenseStorage<ArchetypeStorageBackend>,
}

impl Archetype {
    pub fn new(components: &[impl HasComponentId]) -> Self {
        let ctypes = components
            .iter()
            .map(HasComponentId::id)
            .collect::<IdentitySet<_>>();
        Self {
            id: ArchetypeId::from_components(components),
            storage: DenseStorage::new(ArchetypeStorageBackend::new(&ctypes)),
            ctypes,
        }
    }

    pub fn has(&self, component_id: &ComponentId) -> bool {
        self.ctypes.contains(component_id)
    }
    pub fn contains(&self, components: &QueryFilter) -> bool {
        self.ctypes.is_superset(&components.0)
    }

    pub fn insert(&mut self, components: &[ComponentInstance]) -> SparseIndex {
        self.storage.add(components)
    }
    pub fn remove(&mut self, index: SparseIndex) -> Option<Vec<ComponentInstance>> {
        self.storage.remove(index)
    }
}

pub struct ComponentBundle<'a>(HashMap<ComponentId, &'a mut [u8]>);

impl<'a> ComponentBundle<'a> {
    /// Get the component data (bytes for the component id from this bundle.
    pub fn data(&mut self, component: ComponentId) -> &mut [u8] {
        match self.0.get_mut(&component) {
            Some(x) => x,
            None => panic!("Component not found!"),
        }
    }
}

pub struct Blocks{
    data: Vec<u8>,
    block_size: usize
}

impl storage::Backend for Blocks{
    type Data = Vec<u8>;

    type AddData<'a> = &'a [u8];

    fn swap_remove(&mut self, index: usize) -> Self::Data {
        let start = index * self.block_size;
        let end = (index + 1) * self.block_size;

        let src_start = (self.len() - 1) * self.block_size;

        assert!(index < self.len(), "index out of bounds. index: {index} len: {}", self.len());
        if index != self.len() - 1{
            let (left,right) = self.data.split_at_mut(src_start);
            // Write swap
            left[start..end].swap_with_slice(&mut right[..self.block_size]);
        }

        // Remove the last item
        let removed = self.data.drain(src_start..).collect();
        removed
    }

    fn push(&mut self, value: Self::AddData<'_>) {
        todo!()
    }

    fn len(&self) -> usize {
        self.data.len() / self.block_size
    }

    fn is_empty(&self) -> bool {
        todo!()
    }
}

pub struct ArchetypeStorageBackend {
    // Should migrate to Vec<Blocks> instead so that we have continous array for each component storage.
    components: HashMap<ComponentId, Vec<Vec<u8>>>,
    count: usize,
}
impl ArchetypeStorageBackend {
    pub fn new(ctypes: &IdentitySet<ComponentId>) -> Self {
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

    pub fn get_dense(
        &mut self,
        index: usize,
        filter: &IdentitySet<ComponentId>,
    ) -> ComponentBundle<'_> {
        let mut map = HashMap::new();
        for (k, v) in &mut self.components {
            if filter.contains(&k) {
                map.insert(*k, v[index].as_mut_slice());
            }
        }
        ComponentBundle(map)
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
