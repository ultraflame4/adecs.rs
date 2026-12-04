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

use crate::{
    component::{ComponentId, ComponentInstance, ComponentType, HasComponentType},
    query::QueryResults,
};

pub trait StaticComponent: Any + FromBytes + IntoBytes + KnownLayout + Immutable {
    fn id() -> crate::component::ComponentId {
        ComponentId::from_type(&TypeId::of::<Self>())
    }
    fn size() -> usize
    where
        Self: Sized,
    {
        size_of::<Self>()
    }
    fn ctype() -> ComponentType
    where
        Self: Sized,
    {
        ComponentType {
            id: Self::id(),
            size: Self::size(),
        }
    }
}
impl<T: StaticComponent> HasComponentType for T {
    fn id(&self) -> crate::component::ComponentId {
        T::id()
    }

    fn size(&self) -> usize {
        T::size()
    }
}

impl<T: StaticComponent> From<T> for ComponentInstance {
    fn from(value: T) -> Self {
        ComponentInstance {
            ty: T::ctype(),
            data: value.as_bytes().to_vec(),
        }
    }
}

impl<'a> QueryResults<'a> {
    /// Parses as the static component for the component data at this index in the bundle.
    #[inline]
    pub fn parse<T: StaticComponent>(&self, index: usize) -> &mut T {
        T::mut_from_bytes(self.data(index))
            .expect("Failed to transmute static component from bytes!")
    }
    /// Parses as the static component for the component data in the bundle.
    ///
    /// This is usually slower than `parse` as additional time is taken to lookup the index
    #[inline]
    pub fn get_s<T: StaticComponent>(&self) -> &mut T {
        T::mut_from_bytes(self.data_by(T::id()))
            .expect("Failed to transmute static component from bytes!")
    }
}

macro_rules! impl_spawn_bundle {
    () => {};
    ($first:ident, $($seq: ident),* $(,)?) => {
        impl_spawn_bundle!( $($seq,)*);
        impl<$first : StaticComponent, $($seq : StaticComponent),*> crate::world::SpawnBundle for ($first, $($seq),*) {
            fn into(self) -> Vec<ComponentInstance> {
                #[allow(non_snake_case)]
                let ($first, $( $seq ,)*) = self;
                vec![
                    $first.into(),  $($seq.into() ),*
                ]
            }
        }

    };
}

impl_spawn_bundle!(T0, T1, T2, T3, T4, T5, T6, T7, T8, T9);
