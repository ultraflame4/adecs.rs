//! Support for "static components"
//!
//! Static components supported for rust structs, or any eligible 'static type.
//!
//! Note that restrictions for components still apply because of byte trasumutation:
//! - Needs to be zerocopy compatible
//! - Data only
//! - Pointers, references are not allowed

use std::any::{Any, TypeId};

use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout};

use crate::{archetype::{ComponentArrayBundle, ComponentBundle}, component::{ComponentId, ComponentType, HasComponentType}};


pub trait StaticComponent: Any + FromBytes + IntoBytes + KnownLayout + Immutable{
    fn id() -> crate::component::ComponentId {
        ComponentId::from_type(&TypeId::of::<Self>())
    }
    fn size() -> usize where Self: Sized{
        size_of::<Self>()
    }
    fn ctype() -> ComponentType where Self: Sized{
        ComponentType { id: Self::id(), size: Self::size() }
    }
}
impl<T: StaticComponent> HasComponentType for T{
    fn id(&self) -> crate::component::ComponentId {
        T::id()
    }

    fn size(&self) -> usize {
        T::size()
    }
}

impl<'a> ComponentBundle<'a>{
    /// Get the static component this bundle.
    #[track_caller]
    pub fn get_s<T: StaticComponent>(&mut self) -> &mut T {
        let bytes = self.data(T::id());
        T::mut_from_bytes(bytes).expect("Failed to transmute static component from bytes!")
    }
}


impl<'a> ComponentArrayBundle<'a> {
    /// Parses as the static component for the component data at this index in the bundle.
    #[inline]
    pub fn parse<T: StaticComponent>(&mut self, index: usize) -> &mut T {
        T::mut_from_bytes(self.0[index]).expect("Failed to transmute static component from bytes!")
    }
}
