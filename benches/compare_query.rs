//! Performance benchmarks for the ECS.
//!
//! Run with:
//! ```sh
//! cargo bench
//! ```

use std::time::Duration;

use criterion::{
    BatchSize, BenchmarkId, Criterion, Throughput, black_box, criterion_group, criterion_main,
};

use ecs_aecs::{
    component::{ComponentType, QueryFilter},
    entity::{self, Entity},
    static_components::StaticComponent,
    world::World,
};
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
            world
                .build_entity()
                .attach_static(Position(rand::random(), rand::random(), rand::random()))
                .attach_static(Velocity(rand::random(), rand::random(), rand::random()))
                .finish();
        }
        // Run Query test
        group.bench_function(BenchmarkId::new("pos+vel", entity_count), |b| {
            b.iter(|| {
                let filter = QueryFilter::from_slice(&[Position::ctype(), Velocity::ctype()]);
                let mut query = world._query(&filter);
                while let Some(mut result) = query.next() {
                    let vel = *result.get_s::<Velocity>();
                    let pos = result.get_s::<Position>();
                    pos.0 += vel.0;
                    pos.1 += vel.1;
                    pos.2 += vel.2;
                }
            });
        });
    }

    group.finish();
}
fn bench_query(c: &mut Criterion) {
    let mut group = c.benchmark_group("simple_query");

    for entity_count in ENTITIES_COUNT {
        group.throughput(Throughput::Elements(entity_count as u64));

        // Build world
        let mut world = World::default();
        for _ in 0..entity_count {
            world
                .build_entity()
                .attach_static(Position(rand::random(), rand::random(), rand::random()))
                .attach_static(Velocity(rand::random(), rand::random(), rand::random()))
                .finish();
        }
        // Run Query test
        group.bench_function(BenchmarkId::new("pos+vel", entity_count), |b| {
            b.iter(|| {
                let filter = QueryFilter::from_slice(&[Position::ctype(), Velocity::ctype()]);
                let mut query = world._query(&filter);
                while let Some(mut result) = query.next() {
                    let vel = *result.get_s::<Velocity>();
                    let pos = result.get_s::<Position>();
                    pos.0 += vel.0;
                    pos.1 += vel.1;
                    pos.2 += vel.2;
                }
            });
        });
    }

    group.finish();
}

criterion_group! {
    name = benches;
    config = Criterion::default().measurement_time(Duration::from_secs(10));
    targets = bench_query
}
criterion_main!(benches);
