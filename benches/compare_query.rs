//! Performance benchmarks for the ECS.
//!
//! Run with:
//! ```sh
//! cargo bench
//! ```

use std::time::Duration;

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};

use ecs_aecs::{component::QueryFilter, static_components::StaticComponent, world::World};
mod _shared;
pub use _shared::*;
// ---------------------------------------------------------------------------
// Querying
// ---------------------------------------------------------------------------

fn bench_query(c: &mut Criterion) {
    let mut group = c.benchmark_group("simple_query");

    for entity_count in ENTITIES_COUNT {
        group.throughput(Throughput::Elements(entity_count as u64));

        // Build world
        let mut world = World::default();
        for _ in 0..entity_count {
            world.spawn((
                Position(rand::random(), rand::random(), rand::random()),
                Velocity(rand::random(), rand::random(), rand::random()),
            ));
        }
        // Run Query test
        group.bench_function(
            BenchmarkId::new("pos+vel (next_array)", entity_count),
            |b| {
                b.iter(|| {
                    let filter = QueryFilter::from_slice(&[Position::ctype(), Velocity::ctype()]);
                    let query = world.query(&filter);
                    for result in query.iter() {
                        let vel = *result.parse::<Velocity>(0);
                        let mut pos = result.parse::<Position>(1);
                        pos += vel
                    }
                });
            },
        );
        group.bench_function(
            BenchmarkId::new("pos+vel (next_bundle)", entity_count),
            |b| {
                b.iter(|| {
                    let filter = QueryFilter::from_slice(&[Position::ctype(), Velocity::ctype()]);
                    let query = world.query(&filter);
                    for result in query.iter() {
                        let vel = *result.get_s::<Velocity>();
                        let mut pos = result.get_s::<Position>();
                        pos += vel
                    }
                });
            },
        );
        // ----- hecs COMPARISON -----
        {
            // Build world
            let mut world = hecs::World::new();
            for _ in 0..entity_count {
                world.spawn((
                    Position(rand::random(), rand::random(), rand::random()),
                    Velocity(rand::random(), rand::random(), rand::random()),
                ));
            }
            // Run Query test
            group.bench_function(BenchmarkId::new("hecs/pos+vel", entity_count), |b| {
                b.iter(|| {
                    for (mut pos, vel) in world.query_mut::<(&mut Position, &Velocity)>() {
                        pos += *vel;
                    }
                });
            });
        }
        // ----- bevy_ecs COMPARISON -----
        {
            // Build world
            let mut world = bevy_ecs::prelude::World::new();
            for _ in 0..entity_count {
                world.spawn((
                    Position(rand::random(), rand::random(), rand::random()),
                    Velocity(rand::random(), rand::random(), rand::random()),
                ));
            }
            fn system(mut query: bevy_ecs::prelude::Query<(&mut Position, &Velocity)>) {
                for (mut pos, vel) in &mut query {
                    *pos += *vel;
                }
            }
            let mut schedule = bevy_ecs::prelude::Schedule::default();
            schedule.add_systems(system);
            // Run Query test
            group.bench_function(BenchmarkId::new("bevy_ecs/pos+vel", entity_count), |b| {
                b.iter(|| {
                    schedule.run(&mut world);
                });
            });
        }
    }

    group.finish();
}
criterion_group! {
    name = benches;
    config = Criterion::default().measurement_time(Duration::from_secs(10));
    targets = bench_query
}
criterion_main!(benches);
