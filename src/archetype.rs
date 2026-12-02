use std::{
    collections::{HashMap, HashSet},
    hash::{DefaultHasher, Hasher},
    ops::BitXor,
};

use crate::{
    blockvec::BlockVec,
    component::{
        ComponentData, ComponentId, ComponentInstance, ComponentType, HasComponentType, QueryFilter,
    },
    identity_hash::{IdentityMap, IdentitySet},
    storage::{self, DenseStorage, SparseIndex},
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
    id: ArchetypeId,
    pub(crate) ctypes: IdentitySet<ComponentId>,
    pub(crate) storage: DenseStorage<ArchetypeStorageBackend>,
}

impl Archetype {
    pub fn new(ctypes: &[impl HasComponentType]) -> Self {
        Self {
            id: ArchetypeId::from_components(ctypes),
            storage: DenseStorage::new(ArchetypeStorageBackend::new(&ctypes)),
            ctypes: ctypes
                .iter()
                .map(HasComponentType::id)
                .collect::<IdentitySet<_>>(),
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

pub struct ComponentBundle<'a>(IdentityMap<ComponentId, &'a mut [u8]>);
impl<'a> ComponentBundle<'a> {
    /// Get the component data (bytes) for the component id from this bundle.
    pub fn data(&mut self, component: ComponentId) -> &mut [u8] {
        match self.0.get_mut(&component) {
            Some(x) => x,
            None => panic!("Component not found!"),
        }
    }
}

pub struct ComponentArrayBundle<'a>(pub Vec<&'a mut [u8]>);
impl<'a> ComponentArrayBundle<'a> {
    /// Get the component data (bytes) for the component at this index in the bundle..
    pub fn data(&mut self, index: usize) -> &mut [u8] {
        self.0[index]
    }
}

pub struct ArchetypeStorageBackend {
    components: HashMap<ComponentId, BlockVec>,
    count: usize,
}
impl ArchetypeStorageBackend {
    pub fn new(ctypes: &[impl HasComponentType]) -> Self {
        let components = {
            let mut map = HashMap::with_capacity(ctypes.len());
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

    /// Returns a bundle of components at index.
    ///
    /// **Params**
    /// - index - Index of components
    /// - filter - ids of component ids to be returned.
    pub fn get_bundle(
        &mut self,
        index: usize,
        filter: &IdentitySet<ComponentId>,
    ) -> ComponentBundle<'_> {
        let mut map = IdentityMap::default();
        for (k, v) in &mut self.components {
            if filter.contains(&k) {
                map.insert(*k, &mut v[index]);
            }
        }
        ComponentBundle(map)
    }
    /// Returns an array of components at index.
    ///
    /// **Params**
    /// - index - Index of components
    /// - filter - ids of component ids to be returned.
    #[track_caller]
    pub fn get_array<'a>(
        &'a mut self,
        index: usize,
        filter: impl ExactSizeIterator<Item = ComponentId>,
    ) -> ComponentArrayBundle<'a> {
        unsafe { self._get_array(index, filter) }
    }
    #[track_caller]
    unsafe fn _get_array<'a>(
        &'a mut self,
        index: usize,
        filter: impl ExactSizeIterator<Item = ComponentId>,
    ) -> ComponentArrayBundle<'a> {
        #[inline]
        #[allow(invalid_reference_casting)]
        pub unsafe fn unsafe_cast_ref_to_mut<T: ?Sized>(v: &T) -> &mut T {
            unsafe { &mut *(v as *const T as *mut T) }
        }

        let mut bundle = Vec::with_capacity(filter.len());
        for k in filter {
            let v = self
                .components
                .get(&k)
                .expect("ComponentId not found in this archetype!");
            let data = &v[index];
            // This is relatively safe as we have added lifetimes to tie the &mut references to the &mut self borrow.
            bundle.push(unsafe { unsafe_cast_ref_to_mut(data) });
        }
        ComponentArrayBundle(bundle)
    }
}

impl storage::Backend for ArchetypeStorageBackend {
    type Data = Vec<ComponentInstance>;
    type AddData<'a> = &'a [ComponentInstance];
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
}
