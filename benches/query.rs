//! Performance benchmarks for the ECS.
//!
//! Run with:
//! ```sh
//! cargo bench
//! ```

use std::time::Duration;

use criterion::{
    BatchSize, BenchmarkGroup, BenchmarkId, Criterion, Throughput, black_box, criterion_group,
    criterion_main,
    measurement::{Measurement, WallTime},
};

use ecs_aecs::{
    component::{ComponentType, QueryFilter},
    entity::Entity,
    world::World,
};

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

fn bench_query_sizes(c: &mut Criterion) {
    let mut group = c.benchmark_group("query_sizes");
    bench_query::<1000>(&mut group);
    bench_query::<2000>(&mut group);
    bench_query::<3000>(&mut group);
    bench_query::<4000>(&mut group);
    bench_query::<5000>(&mut group);
    group.finish();
}
fn bench_query<const ENTITIES_PER_ARCHETYPE: usize>(group: &mut BenchmarkGroup<'_, WallTime>) {
    // 10 archetype definitions: which component indices to attach.
    let archetype_defs: &[&[usize]] = &[
        &[0],
        &[1],
        &[2],
        &[3],
        &[0, 1],
        &[0, 2],
        &[1, 2],
        &[0, 1, 2],
        &[0, 1, 3],
        &[0, 1, 2, 3],
    ];

    let total_entities = ENTITIES_PER_ARCHETYPE * archetype_defs.len();

    group.throughput(Throughput::Elements(total_entities as u64));

    let make_data = || {
        let mut world = World::default();
        let ctypes = make_component_types(&mut world, 4, 8);
        for def in archetype_defs {
            for _ in 0..ENTITIES_PER_ARCHETYPE {
                let mut builder = world.build_entity();
                for &idx in *def {
                    builder.attach(ctypes[idx].new_instance(vec![0u8; 8]));
                }
                builder.finish();
            }
        }
        (world, ctypes)
    };

    // --- Query: single component [c0] ---
    group.bench_function(BenchmarkId::new("query [c0]", total_entities), |b| {
        b.iter_batched(
            make_data,
            |(mut world, ctypes)| {
                let filter = QueryFilter::from_slice(&[ctypes[0]]);
                let mut query = world._query(&filter);
                let mut count = 0;
                while query.next().is_some() {
                    count += 1;
                }
                black_box(count)
            },
            BatchSize::SmallInput,
        )
    });

    // --- Query: two components [c0, c1] ---
    group.bench_function(BenchmarkId::new("query [c0, c1]", total_entities), |b| {
        b.iter_batched(
            make_data,
            |(mut world, ctypes)| {
                let filter = QueryFilter::from_slice(&[ctypes[0], ctypes[1]]);
                let mut query = world._query(&filter);
                let mut count = 0;
                while query.next().is_some() {
                    count += 1;
                }
                black_box(count)
            },
            BatchSize::SmallInput,
        )
    });

    // --- Query: three components [c0, c1, c2] ---
    group.bench_function(
        BenchmarkId::new("query [c0, c1, c2]", total_entities),
        |b| {
            b.iter_batched(
                make_data,
                |(mut world, ctypes)| {
                    let filter = QueryFilter::from_slice(&[ctypes[0], ctypes[1], ctypes[2]]);
                    let mut query = world._query(&filter);
                    let mut count = 0;
                    while query.next().is_some() {
                        count += 1;
                    }
                    black_box(count)
                },
                BatchSize::SmallInput,
            )
        },
    );

    // --- Query: four components [c0, c1, c2, c3] ---
    group.bench_function(
        BenchmarkId::new("query [c0, c1, c2, c3]", total_entities),
        |b| {
            b.iter_batched(
                make_data,
                |(mut world, ctypes)| {
                    let filter =
                        QueryFilter::from_slice(&[ctypes[0], ctypes[1], ctypes[2], ctypes[3]]);
                    let mut query = world._query(&filter);
                    let mut count = 0;
                    while query.next().is_some() {
                        count += 1;
                    }
                    black_box(count)
                },
                BatchSize::SmallInput,
            )
        },
    );
}

criterion_group! {
    name = query_sizes;
    config = Criterion::default().measurement_time(Duration::from_secs(20));
    targets = bench_query_sizes
}
criterion_main!(query_sizes);
