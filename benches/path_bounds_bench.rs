//! Benchmarks for Path2D bounds caching mechanism
//!
//! This benchmark suite demonstrates the effectiveness of the bounds caching
//! optimization in Path2D. The cache avoids O(n) recomputation of tight bounds
//! on repeated calls, invalidating only when the path is mutated.
//!
//! Key measurements:
//! - Cache miss (first bounds() call after creation/mutation)
//! - Cache hit (subsequent bounds() calls)
//! - Cache invalidation cost (mutation + bounds cycle)
//! - Scaling behavior with path complexity

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId, Throughput};
use skia_graphics_rs::Path2D;
use std::f32::consts::PI;

/// Helper to create a path with N line segments (simple polyline)
fn create_line_path(point_count: usize) -> Path2D {
    let mut path = Path2D::new();
    path.move_to(0.0, 0.0);
    for i in 1..point_count {
        let x = (i as f32) * 10.0;
        let y = ((i as f32) * 0.1).sin() * 100.0;
        path.line_to(x, y);
    }
    path
}

/// Helper to create a complex path with mixed operations
fn create_complex_path(segments: usize) -> Path2D {
    let mut path = Path2D::new();
    path.move_to(0.0, 0.0);

    for i in 0..segments {
        let base_x = (i as f32) * 50.0;
        match i % 4 {
            0 => {
                // Line segment
                path.line_to(base_x + 50.0, ((i as f32) * 0.3).sin() * 50.0);
            }
            1 => {
                // Quadratic curve
                path.quadratic_curve_to(
                    base_x + 25.0, 100.0,
                    base_x + 50.0, 0.0,
                );
            }
            2 => {
                // Cubic bezier
                path.bezier_curve_to(
                    base_x + 15.0, 80.0,
                    base_x + 35.0, -30.0,
                    base_x + 50.0, 50.0,
                );
            }
            _ => {
                // Arc
                path.arc(base_x + 25.0, 50.0, 20.0, 0.0, PI, false);
            }
        }
    }
    path
}

/// Benchmark bounds() first call - cache miss scenario
///
/// This measures the actual cost of computing tight bounds from scratch.
/// The path is recreated each iteration to ensure cache is always empty.
fn bench_bounds_cache_miss(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_bounds/cache_miss");

    // Small path (10 points) - cache miss
    group.bench_function("small_path_10pts", |b| {
        b.iter(|| {
            let path = create_line_path(10);
            black_box(path.bounds())
        });
    });

    // Medium path (100 points) - cache miss
    group.bench_function("medium_path_100pts", |b| {
        b.iter(|| {
            let path = create_line_path(100);
            black_box(path.bounds())
        });
    });

    // Large path (1000 points) - cache miss
    group.bench_function("large_path_1000pts", |b| {
        b.iter(|| {
            let path = create_line_path(1000);
            black_box(path.bounds())
        });
    });

    // Very large path (5000 points) - cache miss
    group.bench_function("xlarge_path_5000pts", |b| {
        b.iter(|| {
            let path = create_line_path(5000);
            black_box(path.bounds())
        });
    });

    // Complex path with curves - cache miss
    group.bench_function("complex_path_100_segments", |b| {
        b.iter(|| {
            let path = create_complex_path(100);
            black_box(path.bounds())
        });
    });

    group.finish();
}

/// Benchmark bounds() subsequent calls - cache hit scenario
///
/// This demonstrates the O(1) performance of cached bounds lookups.
/// The path is created once, bounds() called to populate cache,
/// then subsequent calls measure cache hit performance.
fn bench_bounds_cache_hit(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_bounds/cache_hit");

    // Small path - single cache hit
    let small_path = create_line_path(10);
    let _ = small_path.bounds(); // Populate cache
    group.bench_function("small_path_10pts_single", |b| {
        b.iter(|| black_box(small_path.bounds()));
    });

    // Large path - single cache hit
    let large_path = create_line_path(1000);
    let _ = large_path.bounds(); // Populate cache
    group.bench_function("large_path_1000pts_single", |b| {
        b.iter(|| black_box(large_path.bounds()));
    });

    // Very large path - single cache hit (shows O(1) regardless of size)
    let xlarge_path = create_line_path(5000);
    let _ = xlarge_path.bounds(); // Populate cache
    group.bench_function("xlarge_path_5000pts_single", |b| {
        b.iter(|| black_box(xlarge_path.bounds()));
    });

    // Complex path - single cache hit
    let complex_path = create_complex_path(100);
    let _ = complex_path.bounds(); // Populate cache
    group.bench_function("complex_path_100_segments_single", |b| {
        b.iter(|| black_box(complex_path.bounds()));
    });

    group.finish();
}

/// Benchmark repeated bounds() calls (10x, 100x)
///
/// This shows the cumulative benefit of caching when bounds() is called
/// multiple times in a loop (common in rendering/layout code).
fn bench_bounds_repeated_calls(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_bounds/repeated_calls");

    // 10x repeated calls - with cache
    for point_count in [10, 100, 1000].iter() {
        let path = create_line_path(*point_count);
        let _ = path.bounds(); // Populate cache

        group.throughput(Throughput::Elements(10));
        group.bench_with_input(
            BenchmarkId::new("cached_10x", point_count),
            point_count,
            |b, _| {
                b.iter(|| {
                    for _ in 0..10 {
                        black_box(path.bounds());
                    }
                });
            },
        );
    }

    // 100x repeated calls - with cache
    for point_count in [10, 100, 1000].iter() {
        let path = create_line_path(*point_count);
        let _ = path.bounds(); // Populate cache

        group.throughput(Throughput::Elements(100));
        group.bench_with_input(
            BenchmarkId::new("cached_100x", point_count),
            point_count,
            |b, _| {
                b.iter(|| {
                    for _ in 0..100 {
                        black_box(path.bounds());
                    }
                });
            },
        );
    }

    // Comparison: 10x calls without cache (recreate path each time)
    for point_count in [10, 100, 1000].iter() {
        group.throughput(Throughput::Elements(10));
        group.bench_with_input(
            BenchmarkId::new("uncached_10x", point_count),
            point_count,
            |b, &count| {
                b.iter(|| {
                    for _ in 0..10 {
                        let path = create_line_path(count);
                        black_box(path.bounds());
                    }
                });
            },
        );
    }

    group.finish();
}

/// Benchmark bounds() after mutation - cache invalidation
///
/// When a path is mutated, the cache is invalidated and the next bounds()
/// call must recompute. This measures the invalidation + recompute cycle.
fn bench_bounds_after_mutation(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_bounds/after_mutation");

    // Single mutation then bounds
    for point_count in [10, 100, 1000].iter() {
        group.bench_with_input(
            BenchmarkId::new("line_to_then_bounds", point_count),
            point_count,
            |b, &count| {
                b.iter_batched(
                    || {
                        let path = create_line_path(count);
                        let _ = path.bounds(); // Ensure cache is populated
                        path
                    },
                    |mut path| {
                        path.line_to(black_box(999.0), black_box(999.0));
                        black_box(path.bounds())
                    },
                    criterion::BatchSize::SmallInput,
                );
            },
        );
    }

    // move_to invalidation
    group.bench_function("move_to_invalidation", |b| {
        b.iter_batched(
            || {
                let path = create_line_path(100);
                let _ = path.bounds();
                path
            },
            |mut path| {
                path.move_to(black_box(0.0), black_box(0.0));
                black_box(path.bounds())
            },
            criterion::BatchSize::SmallInput,
        );
    });

    // close_path invalidation
    group.bench_function("close_path_invalidation", |b| {
        b.iter_batched(
            || {
                let path = create_line_path(100);
                let _ = path.bounds();
                path
            },
            |mut path| {
                path.close_path();
                black_box(path.bounds())
            },
            criterion::BatchSize::SmallInput,
        );
    });

    // rect invalidation
    group.bench_function("rect_invalidation", |b| {
        b.iter_batched(
            || {
                let path = create_line_path(100);
                let _ = path.bounds();
                path
            },
            |mut path| {
                path.rect(black_box(0.0), black_box(0.0), black_box(50.0), black_box(50.0));
                black_box(path.bounds())
            },
            criterion::BatchSize::SmallInput,
        );
    });

    // bezier_curve_to invalidation
    group.bench_function("bezier_curve_to_invalidation", |b| {
        b.iter_batched(
            || {
                let path = create_line_path(100);
                let _ = path.bounds();
                path
            },
            |mut path| {
                path.bezier_curve_to(
                    black_box(10.0), black_box(20.0),
                    black_box(30.0), black_box(40.0),
                    black_box(50.0), black_box(60.0),
                );
                black_box(path.bounds())
            },
            criterion::BatchSize::SmallInput,
        );
    });

    // arc invalidation
    group.bench_function("arc_invalidation", |b| {
        b.iter_batched(
            || {
                let path = create_line_path(100);
                let _ = path.bounds();
                path
            },
            |mut path| {
                path.arc(black_box(50.0), black_box(50.0), black_box(25.0), black_box(0.0), black_box(PI), black_box(false));
                black_box(path.bounds())
            },
            criterion::BatchSize::SmallInput,
        );
    });

    // clear invalidation
    group.bench_function("clear_invalidation", |b| {
        b.iter_batched(
            || {
                let path = create_line_path(100);
                let _ = path.bounds();
                path
            },
            |mut path| {
                path.clear();
                black_box(path.bounds())
            },
            criterion::BatchSize::SmallInput,
        );
    });

    group.finish();
}

/// Benchmark bounds + mutation + bounds cycle
///
/// This simulates real-world usage where bounds is queried, path is modified,
/// and bounds is queried again. Common in interactive editing scenarios.
fn bench_bounds_mutation_cycle(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_bounds/mutation_cycle");

    // Single cycle: bounds -> mutate -> bounds
    for point_count in [10, 100, 1000].iter() {
        group.bench_with_input(
            BenchmarkId::new("single_cycle", point_count),
            point_count,
            |b, &count| {
                b.iter_batched(
                    || create_line_path(count),
                    |mut path| {
                        let b1 = path.bounds();
                        path.line_to(black_box(500.0), black_box(500.0));
                        let b2 = path.bounds();
                        black_box((b1, b2))
                    },
                    criterion::BatchSize::SmallInput,
                );
            },
        );
    }

    // Multiple cycles: (bounds -> mutate) x N -> bounds
    for point_count in [10, 100, 1000].iter() {
        group.bench_with_input(
            BenchmarkId::new("5_mutation_cycles", point_count),
            point_count,
            |b, &count| {
                b.iter_batched(
                    || create_line_path(count),
                    |mut path| {
                        for i in 0..5 {
                            let _ = path.bounds();
                            path.line_to(black_box((i as f32) * 100.0), black_box((i as f32) * 50.0));
                        }
                        black_box(path.bounds())
                    },
                    criterion::BatchSize::SmallInput,
                );
            },
        );
    }

    // Heavy mutation cycle (many mutations between bounds checks)
    group.bench_function("heavy_mutation_cycle", |b| {
        b.iter_batched(
            || create_line_path(100),
            |mut path| {
                let _ = path.bounds();

                // Many mutations
                for i in 0..20 {
                    path.line_to(black_box((i as f32) * 10.0), black_box((i as f32) * 5.0));
                }

                black_box(path.bounds())
            },
            criterion::BatchSize::SmallInput,
        );
    });

    group.finish();
}

/// Benchmark path complexity scaling for bounds computation
///
/// This shows how bounds computation time scales with path complexity.
/// The cache hit time should remain constant regardless of complexity.
fn bench_bounds_scaling(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_bounds/scaling");

    // Scaling with point count (cache miss)
    for point_count in [10, 50, 100, 250, 500, 1000, 2500, 5000].iter() {
        group.throughput(Throughput::Elements(*point_count as u64));
        group.bench_with_input(
            BenchmarkId::new("cache_miss_scaling", point_count),
            point_count,
            |b, &count| {
                b.iter(|| {
                    let path = create_line_path(count);
                    black_box(path.bounds())
                });
            },
        );
    }

    // Scaling with point count (cache hit - should be constant)
    for point_count in [10, 50, 100, 250, 500, 1000, 2500, 5000].iter() {
        let path = create_line_path(*point_count);
        let _ = path.bounds(); // Populate cache

        group.bench_with_input(
            BenchmarkId::new("cache_hit_scaling", point_count),
            point_count,
            |b, _| {
                b.iter(|| black_box(path.bounds()));
            },
        );
    }

    group.finish();
}

/// Benchmark contains() point-in-path tests
///
/// The contains() method does not use bounds caching directly but benefits
/// from having cached bounds for quick rejection tests.
fn bench_contains_point(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_bounds/contains");

    // Simple rectangle - point inside
    let rect_path = Path2D::rectangle(0.0, 0.0, 100.0, 100.0);
    group.bench_function("rect_point_inside", |b| {
        b.iter(|| rect_path.contains(black_box(50.0), black_box(50.0)));
    });

    // Simple rectangle - point outside
    group.bench_function("rect_point_outside", |b| {
        b.iter(|| rect_path.contains(black_box(200.0), black_box(200.0)));
    });

    // Simple rectangle - point on edge
    group.bench_function("rect_point_edge", |b| {
        b.iter(|| rect_path.contains(black_box(0.0), black_box(50.0)));
    });

    // Circle - point inside
    let circle_path = Path2D::circle(100.0, 100.0, 50.0);
    group.bench_function("circle_point_inside", |b| {
        b.iter(|| circle_path.contains(black_box(100.0), black_box(100.0)));
    });

    // Circle - point outside
    group.bench_function("circle_point_outside", |b| {
        b.iter(|| circle_path.contains(black_box(200.0), black_box(200.0)));
    });

    // Complex path - point inside
    let complex_path = create_complex_path(50);
    group.bench_function("complex_point_inside", |b| {
        b.iter(|| complex_path.contains(black_box(100.0), black_box(50.0)));
    });

    // Complex path - point outside
    group.bench_function("complex_point_outside", |b| {
        b.iter(|| complex_path.contains(black_box(-100.0), black_box(-100.0)));
    });

    // Large path - point tests
    let large_path = create_line_path(1000);
    group.bench_function("large_path_point_test", |b| {
        b.iter(|| large_path.contains(black_box(5000.0), black_box(50.0)));
    });

    // Multiple point tests (batch)
    group.bench_function("rect_100_point_tests", |b| {
        b.iter(|| {
            for i in 0..100 {
                let x = (i as f32) * 2.0 - 50.0;
                let y = (i as f32) * 2.0 - 50.0;
                black_box(rect_path.contains(x, y));
            }
        });
    });

    group.finish();
}

/// Benchmark clone with bounds cache preservation
///
/// When cloning a Path2D, the cached bounds should be preserved,
/// avoiding recomputation on the cloned path.
fn bench_clone_with_cache(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_bounds/clone");

    // Clone with cache populated
    let path = create_line_path(1000);
    let _ = path.bounds(); // Populate cache

    group.bench_function("clone_with_cache", |b| {
        b.iter(|| {
            let cloned = path.clone();
            black_box(cloned.bounds()) // Should be instant (cached)
        });
    });

    // Clone without cache
    let path_no_cache = create_line_path(1000);
    group.bench_function("clone_without_cache", |b| {
        b.iter(|| {
            let cloned = path_no_cache.clone();
            black_box(cloned.bounds()) // Must compute
        });
    });

    // from_path with cache
    group.bench_function("from_path_with_cache", |b| {
        b.iter(|| {
            let copied = Path2D::from_path(&path);
            black_box(copied.bounds()) // Should be instant (cached)
        });
    });

    group.finish();
}

/// Benchmark bounds interaction with transform operations
///
/// Transform operations create new paths - the new path has no cached bounds.
fn bench_bounds_with_transforms(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_bounds/transforms");

    let path = create_line_path(500);
    let _ = path.bounds(); // Populate cache

    // Offset then bounds
    group.bench_function("offset_then_bounds", |b| {
        b.iter(|| {
            let transformed = path.offset(black_box(100.0), black_box(100.0));
            black_box(transformed.bounds())
        });
    });

    // Transform (scale) then bounds
    group.bench_function("transform_scale_then_bounds", |b| {
        use skia_graphics_rs::Matrix;
        let matrix = Matrix::scale((2.0, 2.0));
        b.iter(|| {
            let transformed = path.transform(&matrix);
            black_box(transformed.bounds())
        });
    });

    // Transform (rotate) then bounds
    group.bench_function("transform_rotate_then_bounds", |b| {
        use skia_graphics_rs::Matrix;
        let mut matrix = Matrix::new_identity();
        matrix.set_rotate(45.0, None);
        b.iter(|| {
            let transformed = path.transform(&matrix);
            black_box(transformed.bounds())
        });
    });

    group.finish();
}

/// Comprehensive comparison: cached vs uncached scenarios
///
/// Direct comparison to demonstrate cache effectiveness.
fn bench_cache_effectiveness(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_bounds/cache_effectiveness");

    // Scenario: Query bounds 50 times on same path (typical animation loop)
    let path = create_line_path(500);
    let _ = path.bounds(); // Populate cache

    group.bench_function("animation_loop_cached_50_frames", |b| {
        b.iter(|| {
            for _ in 0..50 {
                black_box(path.bounds());
            }
        });
    });

    // Same scenario without cache (recreate path each frame - worst case)
    group.bench_function("animation_loop_uncached_50_frames", |b| {
        b.iter(|| {
            for _ in 0..50 {
                let new_path = create_line_path(500);
                black_box(new_path.bounds());
            }
        });
    });

    // Scenario: Hit test with bounds check first (typical interactive use)
    let hit_test_path = Path2D::rectangle(100.0, 100.0, 200.0, 200.0);
    let _ = hit_test_path.bounds(); // Populate cache

    group.bench_function("hit_test_100_points_cached", |b| {
        b.iter(|| {
            for i in 0..100 {
                let bounds = hit_test_path.bounds();
                let x = (i as f32) * 5.0;
                let y = (i as f32) * 5.0;
                // Quick bounds rejection then precise test
                if x >= bounds.left && x <= bounds.right && y >= bounds.top && y <= bounds.bottom {
                    black_box(hit_test_path.contains(x, y));
                }
            }
        });
    });

    group.finish();
}

criterion_group!(
    benches,
    bench_bounds_cache_miss,
    bench_bounds_cache_hit,
    bench_bounds_repeated_calls,
    bench_bounds_after_mutation,
    bench_bounds_mutation_cycle,
    bench_bounds_scaling,
    bench_contains_point,
    bench_clone_with_cache,
    bench_bounds_with_transforms,
    bench_cache_effectiveness,
);

criterion_main!(benches);
