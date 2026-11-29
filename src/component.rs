#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct ComponentId(pub usize);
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
#[derive(Debug)]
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
}

#[derive(Debug)]
pub struct ComponentInstance {
    pub id: ComponentId,
    pub data: ComponentData,
}

pub struct ComponentStorage {}
