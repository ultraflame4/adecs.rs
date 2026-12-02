use std::{
    any::TypeId,
    collections::{self, HashSet},
    hash::{self, DefaultHasher, Hash, Hasher},
};

use crate::identity_hash::IdentitySet;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct ComponentId(pub(crate) u64);

impl ComponentId {
    /// Mainly for dynamic components, generate their id from their name.
    pub fn from_str(s: &str) -> Self {
        let mut hasher = DefaultHasher::new();
        hasher.write(s.as_bytes());
        Self(hasher.finish())
    }
    /// For static components, use typeid instead.
    pub fn from_type(ty: &TypeId) -> Self {
        let mut hasher = DefaultHasher::new();
        ty.hash(&mut hasher);
        Self(hasher.finish())
    }
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct ComponentType {
    /// Unique Id for this component
    pub id: ComponentId,
    /// Expected size of this component
    pub size: usize,
}
impl ComponentType {
    /// Check if component instance is valid.
    /// Returns false when:
    /// - Component id does not match
    /// - Expected size is different.
    pub fn verify_instance(&self, instance: &ComponentInstance) -> bool {
        instance.ty.id == self.id && instance.data.len() == self.size
    }

    pub fn new_instance(&self, data: Vec<u8>) -> ComponentInstance {
        ComponentInstance { ty: *self, data }
    }
}

/// Alias for legacy reasons
pub type ComponentData = Vec<u8>;

#[derive(Debug)]
pub struct ComponentInstance {
    pub ty: ComponentType,
    // TODO change to Box<[u8]> in the future
    pub data: ComponentData,
}
impl ComponentInstance {
    pub fn new(ty: ComponentType, data: Vec<u8>) -> ComponentInstance {
        Self { ty, data }
    }
}

pub trait HasComponentType {
    fn id(&self) -> ComponentId;
    fn size(&self) -> usize;
    fn id_raw(&self) -> u64 {
        self.id().0
    }
}

impl HasComponentType for ComponentType {
    fn id(&self) -> ComponentId {
        self.id
    }

    fn size(&self) -> usize {
        self.size
    }
}
impl HasComponentType for ComponentInstance {
    fn id(&self) -> ComponentId {
        self.ty.id
    }
    fn size(&self) -> usize {
        self.ty.size
    }
}

pub trait HasComponentId {
    fn id(&self) -> ComponentId;
    fn id_raw(&self) -> u64;
}

impl<C: HasComponentType> HasComponentId for C {
    fn id(&self) -> ComponentId {
        HasComponentType::id(self)
    }
    fn id_raw(&self) -> u64 {
        HasComponentType::id_raw(self)
    }
}
impl HasComponentId for ComponentId {
    fn id(&self) -> ComponentId {
        *self
    }

    fn id_raw(&self) -> u64 {
        self.0
    }
}

pub struct QueryFilter {
    pub(crate) ctypes: IdentitySet<ComponentId>,
    pub(crate) ctypes_array: Vec<ComponentId>,
}
impl QueryFilter {
    pub fn from_slice(components: &[impl HasComponentId]) -> Self {
        Self {
            ctypes: components.iter().map(HasComponentId::id).collect(),
            ctypes_array: components.iter().map(HasComponentId::id).collect(),
        }
    }
}
