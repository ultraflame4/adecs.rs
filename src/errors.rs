use thiserror::Error;

use crate::component::{ComponentId, ComponentInstance, ComponentType};


#[derive(Debug, Error)]
pub enum WorldError{
    #[error("Component type {0:?} has not been registered to this world!")]
    UnknownComponent(ComponentId),
    #[error("Component instance {1:?} does not match registered type {0:?}")]
    InvalidComponent(ComponentType, ComponentInstance)
}