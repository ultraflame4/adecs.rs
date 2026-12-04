use std::ops::{Add, AddAssign};

use ecs_aecs::static_components::StaticComponent;
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout};

#[cfg(not(feature = "benchmark-lite"))]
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
#[cfg(feature = "benchmark-lite")]
pub const ENTITIES_COUNT: [i32; 2] = [
    1000,
    100_000,
];

#[derive(bevy_ecs::prelude::Component)]
#[derive(Debug, FromBytes, IntoBytes, Immutable, KnownLayout, Clone, Copy)]
pub struct Position(pub f32, pub f32, pub f32);
impl StaticComponent for Position {}
#[derive(bevy_ecs::prelude::Component)]
#[derive(Debug, FromBytes, IntoBytes, Immutable, KnownLayout, Clone, Copy)]
pub struct Velocity(pub f32, pub f32, pub f32);
impl StaticComponent for Velocity {}


impl Add<Velocity> for Position {
    type Output = Self;

    fn add(self, vel: Velocity) -> Self::Output {
        let mut pos = self;
        pos.0 += vel.0;
        pos.1 += vel.1;
        pos.2 += vel.2;
        pos
    }
}
impl AddAssign<Velocity> for Position{
    fn add_assign(&mut self, vel: Velocity) {
        self.0 += vel.0;
        self.1 += vel.1;
        self.2 += vel.2;
    }
}
impl AddAssign<Velocity> for &mut Position{
    fn add_assign(&mut self, vel: Velocity) {
        self.0 += vel.0;
        self.1 += vel.1;
        self.2 += vel.2;
    }
}
