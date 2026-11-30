//! Performance benchmarks for the ECS.
//!
//! These tests are **opt-in** and gated behind the `perf` feature flag.
//! They are **not** executed on a plain `cargo test`.
//!
//! Run with:
//! ```sh
//! cargo test --features perf --release -- --nocapture
//! ```
//!
//! For meaningful numbers always use `--release`.

#![cfg(feature = "perf")]

use std::time::Instant;

use ecs_aecs::{
    component::{ComponentType, QueryFilter},
    world::World,
    entity::Entity,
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

/// Print a formatted timing line.
fn report(label: &str, count: usize, elapsed: std::time::Duration) {
    let ms = elapsed.as_secs_f64() * 1_000.0;
    let per_op = if count > 0 {
        elapsed.as_secs_f64() / count as f64
    } else {
        0.0
    };
    println!(
        "  {label:<30} {count:>10} entities  {ms:>10.2} ms  ({per_op:.3} µs/op)",
        label = label,
        count = count,
        ms = ms,
        per_op = per_op * 1_000_000.0,
    );
}

// ---------------------------------------------------------------------------
// Insertion
// ---------------------------------------------------------------------------

#[test]
fn perf_insertion() {
    const N: usize = 100_000;
    let mut world = World::default();

    // 4 component types → up to 15 archetypes depending on combinations.
    let ctypes = make_component_types(&mut world, 4, 8);

    let start = Instant::now();
    for i in 0..N {
        let mut builder = world.build_entity();
        // Vary which components are attached so we exercise multiple archetypes.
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
    let elapsed = start.elapsed();

    println!("\n=== Insertion ===");
    report("spawn + attach + finish", N, elapsed);
    println!("  archetypes created: {}", world.archetypes.len());
}

// ---------------------------------------------------------------------------
// Removal
// ---------------------------------------------------------------------------

#[test]
fn perf_removal() {
    const N: usize = 50_000;
    let mut world = World::default();

    let ctypes = make_component_types(&mut world, 3, 8);

    // Spawn entities first.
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

    let start = Instant::now();
    for e in entities {
        world.remove_entity(e);
    }
    let elapsed = start.elapsed();

    println!("\n=== Removal ===");
    report("remove_entity", N, elapsed);
}

// ---------------------------------------------------------------------------
// Querying
// ---------------------------------------------------------------------------

#[test]
fn perf_query() {
    const ENTITIES_PER_ARCHETYPE: usize = 10_000;
    let mut world = World::default();

    // 4 component types → 15 possible non-empty combinations.
    // We'll pick 10 archetypes.
    let ctypes = make_component_types(&mut world, 4, 8);

    // Archetype definitions: which component indices to attach.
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

    // Spawn entities across all 10 archetypes.
    for def in archetype_defs {
        for _ in 0..ENTITIES_PER_ARCHETYPE {
            let mut builder = world.build_entity();
            for &idx in *def {
                builder.attach(ctypes[idx].new_instance(vec![0u8; 8]));
            }
            builder.finish();
        }
    }

    let total_entities = ENTITIES_PER_ARCHETYPE * archetype_defs.len();
    println!("\n=== Querying ===");
    println!(
        "  {total_entities} entities across {} archetypes",
        archetype_defs.len()
    );

    // --- Query 1: single component (matches archetypes that have c0) ---
    {
        let filter = QueryFilter::from_slice(&[ctypes[0]]);
        let start = Instant::now();
        let mut query = world._query(&filter);
        let mut count = 0;
        while query.next().is_some() {
            count += 1;
        }
        let elapsed = start.elapsed();
        report("query [c0]", count, elapsed);
    }

    // --- Query 2: two components (c0 + c1) ---
    {
        let filter = QueryFilter::from_slice(&[ctypes[0], ctypes[1]]);
        let start = Instant::now();
        let mut query = world._query(&filter);
        let mut count = 0;
        while query.next().is_some() {
            count += 1;
        }
        let elapsed = start.elapsed();
        report("query [c0, c1]", count, elapsed);
    }

    // --- Query 3: three components (c0 + c1 + c2) ---
    {
        let filter = QueryFilter::from_slice(&[ctypes[0], ctypes[1], ctypes[2]]);
        let start = Instant::now();
        let mut query = world._query(&filter);
        let mut count = 0;
        while query.next().is_some() {
            count += 1;
        }
        let elapsed = start.elapsed();
        report("query [c0, c1, c2]", count, elapsed);
    }

    // --- Query 4: all four components ---
    {
        let filter = QueryFilter::from_slice(&[ctypes[0], ctypes[1], ctypes[2], ctypes[3]]);
        let start = Instant::now();
        let mut query = world._query(&filter);
        let mut count = 0;
        while query.next().is_some() {
            count += 1;
        }
        let elapsed = start.elapsed();
        report("query [c0, c1, c2, c3]", count, elapsed);
    }
}
