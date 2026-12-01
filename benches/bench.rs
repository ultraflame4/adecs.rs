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
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout};

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Create `count` component types named `c0`..`c{count-1}`, each `size` bytes.
fn make_component_types(world: &mut World, count: usize, size: usize) -> Vec<ComponentType> {
    (0..count)
        .map(|i| world.component_type(&format!("c{i}"), size))
        .collect()
}

// ---------------------------------------------------------------------------
// Querying
// ---------------------------------------------------------------------------

fn bench_query(c: &mut Criterion) {
    let mut group = c.benchmark_group("simple_query");

    let entities_count = [10000, 50000, 100000];

    #[derive(Debug, FromBytes, IntoBytes, Immutable, KnownLayout)]
    struct Position(f32, f32, f32);
    impl StaticComponent for Position {}
    #[derive(Debug, FromBytes, IntoBytes, Immutable, KnownLayout, Clone, Copy)]
    struct Velocity(f32, f32, f32);
    impl StaticComponent for Velocity {}

    for entity_count in entities_count {
        group.throughput(Throughput::Elements(entity_count as u64));

        // Build world
        let mut world = World::default();
        world.static_component::<Position>();
        world.static_component::<Velocity>();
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
                println!("Query Found {} entities from {} archetypes", query.total(), query.archetypes.len());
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
