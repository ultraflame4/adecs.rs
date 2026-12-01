use ecs_aecs::static_components::StaticComponent;
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout};
pub const ENTITIES_COUNT: [i32; 10] = [
    10_000,
    20_000,
    40_000,
    50_000,
    100_000,
    200_000,
    400_000,
    800_000,
    1000_000,
    1100_000,
];

#[derive(Debug, FromBytes, IntoBytes, Immutable, KnownLayout)]
pub struct Position(f32, f32, f32);
impl StaticComponent for Position {}
#[derive(Debug, FromBytes, IntoBytes, Immutable, KnownLayout, Clone, Copy)]
pub struct Velocity(f32, f32, f32);
impl StaticComponent for Velocity {}
