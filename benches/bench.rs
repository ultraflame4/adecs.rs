//! Performance benchmarks for the ECS.
//!
//! Run with:
//! ```sh
//! cargo bench
//! ```

use std::time::Duration;

use criterion::{black_box, BatchSize, Criterion, Throughput, criterion_group, criterion_main};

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
// Insertion
// ---------------------------------------------------------------------------

fn bench_insertion(c: &mut Criterion) {
    const N: usize = 1_000;

    let mut group = c.benchmark_group("insertion");
    group.throughput(Throughput::Elements(N as u64));

    group.bench_function("spawn entities (4 components, varied)", |b| {
        b.iter(|| {
            let mut world = World::default();
            let ctypes = make_component_types(&mut world, 4, 8);
            for i in 0..N {
                let mut builder = world.build_entity();
                builder.attach(ctypes[0].new_instance(vec![0u8; 8]));
                if i % 2 == 0 {
                    builder.attach(ctypes[1].new_instance(vec![0u8; 8]));
                }
                if i % 3 == 0 {
                    builder.attach(ctypes[2].new_instance(vec![0u8; 8]));
                }
                if i % 5 == 0 {
                    builder.attach(ctypes[3].new_instance(vec![0u8; 8]));
                }
                builder.finish();
            }
            black_box(world)
        })
    });

    group.finish();
}

// ---------------------------------------------------------------------------
// Removal
// ---------------------------------------------------------------------------

fn bench_removal(c: &mut Criterion) {
    const N: usize = 1_000;

    let mut group = c.benchmark_group("removal");
    group.throughput(Throughput::Elements(N as u64));

    group.bench_function("remove_entity", |b| {
        b.iter_batched(
            || {
                // Setup: spawn N entities.
                let mut world = World::default();
                let ctypes = make_component_types(&mut world, 3, 8);
                let mut entities: Vec<Entity> = Vec::with_capacity(N);
                for i in 0..N {
                    let mut builder = world.build_entity();
                    builder.attach(ctypes[0].new_instance(vec![0u8; 8]));
                    if i % 2 == 0 {
                        builder.attach(ctypes[1].new_instance(vec![0u8; 8]));
                    }
                    if i % 3 == 0 {
                        builder.attach(ctypes[2].new_instance(vec![0u8; 8]));
                    }
                    entities.push(builder.finish());
                }
                (world, entities)
            },
            |(mut world, entities)| {
                for e in entities {
                    world.remove_entity(e);
                }
                black_box(world)
            },
            BatchSize::SmallInput,
        )
    });

    group.finish();
}

// ---------------------------------------------------------------------------
// Querying
// ---------------------------------------------------------------------------

fn bench_query(c: &mut Criterion) {
    const ENTITIES_PER_ARCHETYPE: usize = 1_000;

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

    let mut group = c.benchmark_group("query");
    group.throughput(Throughput::Elements(total_entities as u64));

    // --- Query: single component [c0] ---
    group.bench_function("query [c0]", |b| {
        b.iter_batched(
            || {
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
            },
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
    group.bench_function("query [c0, c1]", |b| {
        b.iter_batched(
            || {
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
            },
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
    group.bench_function("query [c0, c1, c2]", |b| {
        b.iter_batched(
            || {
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
            },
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
    });

    // --- Query: four components [c0, c1, c2, c3] ---
    group.bench_function("query [c0, c1, c2, c3]", |b| {
        b.iter_batched(
            || {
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
            },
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
    });

    group.finish();
}

criterion_group!{
    name = benches;
    config = Criterion::default().measurement_time(Duration::from_secs(10));
    targets = bench_insertion, bench_removal, bench_query
}
criterion_main!(benches);
