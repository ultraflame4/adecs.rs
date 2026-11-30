use std::{
    any::TypeId,
    hash::{DefaultHasher, Hash, Hasher},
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
        instance.id == self.id && instance.data.len() == self.size
    }
}
#[derive(Debug, Clone)]
pub enum ComponentData {
    Owned(Vec<u8>),
    Static(&'static [u8]),
}
impl ComponentData {
    pub fn len(&self) -> usize {
        match self {
            ComponentData::Owned(items) => items.len(),
            ComponentData::Static(items) => items.len(),
        }
    }
    pub fn bytes(&self) -> &[u8] {
        match self {
            ComponentData::Owned(items) => items.as_slice(),
            ComponentData::Static(items) => items,
        }
    }

    pub fn owned(&self) -> Vec<u8> {
        match self {
            ComponentData::Owned(items) => items.clone(),
            ComponentData::Static(items) => items.to_vec(),
        }
    }
}

#[derive(Debug)]
pub struct ComponentInstance {
    pub id: ComponentId,
    pub data: ComponentData,
}
impl ComponentInstance {
    pub fn new(id: ComponentId, data: Vec<u8>) -> ComponentInstance {
        Self {
            id,
            data: ComponentData::Owned(data),
        }
    }
}

pub trait HasComponentId {
    fn id(&self) -> ComponentId;
    fn _id_raw(&self) -> u64 {
        self.id().0
    }
}

impl HasComponentId for ComponentType{
    fn id(&self) -> ComponentId {
        self.id
    }
}
impl HasComponentId for ComponentInstance {
    fn id(&self) -> ComponentId {
        self.id
    }
}
impl HasComponentId for ComponentId {
    fn id(&self) -> ComponentId {
        *self
    }
}

pub struct QueryFilter(pub IdentitySet<ComponentId>);
impl QueryFilter {
    pub fn from_slice(components: &[ComponentId]) -> Self {
        Self(components.iter().cloned().collect::<IdentitySet<_>>().into())
    }
}
