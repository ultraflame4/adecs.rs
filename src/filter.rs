use crate::{component::ComponentId, identity_hash::IdentitySet};

pub struct QueryFilter(pub(crate) IdentitySet<ComponentId>);
impl QueryFilter {
    pub fn from_slice(components: &[ComponentId]) -> QueryFilter {
        QueryFilter(components.iter().cloned().collect::<IdentitySet<_>>().into())
    }
}
