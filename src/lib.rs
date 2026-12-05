mod archetype;
mod blockvec;
pub mod component;
pub mod entity;
mod errors;
mod identity_hash;
mod query;
pub mod spawn;
pub mod static_components;
mod storage;
mod unsafe_utils;
pub mod world;

#[cfg(feature = "macros")]
pub use adecs_macros::{StaticComponent, static_component};

use crate::component::QueryFilter;

/// Public facing api for adecs
pub struct World(world::World);
impl World {
    pub fn query<'a>(&'a mut self, query: &'a QueryFilter) -> query::QueryMut<'a> {
        self.0.query(query)
    }
}
