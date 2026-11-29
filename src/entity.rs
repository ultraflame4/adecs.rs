use crate::{component::ComponentInstance, storage::SparseIndex};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Entity(pub(crate) SparseIndex);
