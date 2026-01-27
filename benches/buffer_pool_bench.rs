//! Comprehensive benchmarks for the thread-local buffer pool.
//!
//! This benchmark suite demonstrates the performance benefits of buffer pooling
//! for repeated memory allocations, comparing pooled vs non-pooled allocation
//! patterns across different buffer sizes.
//!
//! Key insights this benchmark reveals:
//! - Cold pool (first allocation) vs warm pool (reuse) performance
//! - Pool overhead compared to raw Vec allocation
//! - Acquire/release cycle efficiency
//! - Size category thresholds (small/medium/large) impact
//! - RAII pattern (PooledBuffer) vs manual acquire/release

use criterion::{
    black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput,
};
use skia_graphics_rs::buffer_pool::{acquire_buffer, release_buffer, PooledBuffer};

// =============================================================================
// Constants for buffer sizes
// =============================================================================

/// 1KB - very small allocations (tiny)
const SIZE_TINY: usize = 1024;
/// 64KB - small buffer category
const SIZE_64KB: usize = 64 * 1024;
/// 256KB - small/medium boundary
const SIZE_256KB: usize = 256 * 1024;
/// 1MB - typical small image (medium category)
const SIZE_SMALL: usize = 1024 * 1024;
/// 4MB - medium/large boundary
const SIZE_4MB: usize = 4 * 1024 * 1024;
/// 10MB - large canvas/image (large category)
const SIZE_LARGE: usize = 10 * 1024 * 1024;

// =============================================================================
// Helper functions
// =============================================================================

/// Drain the pool for a given size category to ensure cold-start conditions.
/// Acquires buffers without releasing them, effectively emptying that pool slot.
fn drain_pool_for_size(size: usize) {
    // Acquire 8 buffers (more than MAX_POOLED_PER_SIZE = 4) without releasing
    // This ensures the pool is empty for that size category
    for _ in 0..8 {
        let buf = acquire_buffer(size);
        // Intentionally drop without releasing to pool
        std::mem::drop(buf);
    }
}

/// Prime the pool with a buffer of the given size.
/// Acquires and immediately releases to ensure pool has a reusable buffer.
fn prime_pool(size: usize) {
    let buf = acquire_buffer(size);
    release_buffer(buf);
}

/// Get human-readable size label
fn size_label(size: usize) -> String {
    if size >= 1024 * 1024 {
        format!("{}MB", size / (1024 * 1024))
    } else if size >= 1024 {
        format!("{}KB", size / 1024)
    } else {
        format!("{}B", size)
    }
}

// =============================================================================
// 1. Cold Pool Benchmarks - No pooled buffers available
// =============================================================================

fn bench_acquire_cold(c: &mut Criterion) {
    let mut group = c.benchmark_group("acquire_buffer_cold");
    group.significance_level(0.05);
    group.sample_size(100);

    let sizes = [
        SIZE_TINY,
        SIZE_64KB,
        SIZE_256KB,
        SIZE_SMALL,
        SIZE_4MB,
        SIZE_LARGE,
    ];

    for size in sizes {
        group.throughput(Throughput::Bytes(size as u64));
        group.bench_with_input(
            BenchmarkId::new("size", size_label(size)),
            &size,
            |b, &sz| {
                b.iter_custom(|iters| {
                    let mut total = std::time::Duration::ZERO;
                    for _ in 0..iters {
                        // Drain pool to ensure cold start
                        drain_pool_for_size(sz);

                        let start = std::time::Instant::now();
                        let buf = acquire_buffer(black_box(sz));
                        total += start.elapsed();

                        // Don't release - keep pool cold
                        std::mem::drop(buf);
                    }
                    total
                });
            },
        );
    }

    group.finish();
}

// =============================================================================
// 2. Warm Pool Benchmarks - Reusing pooled buffer
// =============================================================================

fn bench_acquire_warm(c: &mut Criterion) {
    let mut group = c.benchmark_group("acquire_buffer_warm");
    group.significance_level(0.05);
    group.sample_size(100);

    let sizes = [
        SIZE_TINY,
        SIZE_64KB,
        SIZE_256KB,
        SIZE_SMALL,
        SIZE_4MB,
        SIZE_LARGE,
    ];

    for size in sizes {
        group.throughput(Throughput::Bytes(size as u64));
        group.bench_with_input(
            BenchmarkId::new("size", size_label(size)),
            &size,
            |b, &sz| {
                // Prime the pool once before all iterations
                prime_pool(sz);

                b.iter(|| {
                    let buf = acquire_buffer(black_box(sz));
                    black_box(&buf);
                    // Release back to pool for next iteration
                    release_buffer(buf);
                    // Re-acquire from warm pool (the actual measurement)
                    let buf2 = acquire_buffer(black_box(sz));
                    black_box(&buf2);
                    release_buffer(buf2);
                });
            },
        );
    }

    group.finish();
}

// =============================================================================
// 3. Release Buffer Benchmarks
// =============================================================================

fn bench_release_buffer(c: &mut Criterion) {
    let mut group = c.benchmark_group("release_buffer");
    group.significance_level(0.05);
    group.sample_size(100);

    let sizes = [
        SIZE_TINY,
        SIZE_64KB,
        SIZE_256KB,
        SIZE_SMALL,
        SIZE_4MB,
        SIZE_LARGE,
    ];

    for size in sizes {
        group.throughput(Throughput::Bytes(size as u64));
        group.bench_with_input(
            BenchmarkId::new("size", size_label(size)),
            &size,
            |b, &sz| {
                b.iter_custom(|iters| {
                    // Pre-allocate buffers
                    let buffers: Vec<_> = (0..iters).map(|_| acquire_buffer(sz)).collect();

                    let start = std::time::Instant::now();
                    for buf in buffers {
                        release_buffer(black_box(buf));
                    }
                    start.elapsed()
                });
            },
        );
    }

    group.finish();
}

// =============================================================================
// 4. Acquire/Release Cycle - Measure pool efficiency
// =============================================================================

fn bench_acquire_release_cycle(c: &mut Criterion) {
    let mut group = c.benchmark_group("acquire_release_cycle");
    group.significance_level(0.05);
    group.sample_size(100);

    let sizes = [
        SIZE_TINY,
        SIZE_64KB,
        SIZE_256KB,
        SIZE_SMALL,
        SIZE_4MB,
        SIZE_LARGE,
    ];

    for size in sizes {
        group.throughput(Throughput::Bytes(size as u64));

        // Single cycle
        group.bench_with_input(
            BenchmarkId::new("single_cycle", size_label(size)),
            &size,
            |b, &sz| {
                // Prime pool
                prime_pool(sz);

                b.iter(|| {
                    let buf = acquire_buffer(black_box(sz));
                    black_box(&buf);
                    release_buffer(buf);
                });
            },
        );

        // Batch of 10 cycles (realistic workload pattern)
        group.bench_with_input(
            BenchmarkId::new("batch_10_cycles", size_label(size)),
            &size,
            |b, &sz| {
                prime_pool(sz);

                b.iter(|| {
                    for _ in 0..10 {
                        let buf = acquire_buffer(black_box(sz));
                        black_box(&buf);
                        release_buffer(buf);
                    }
                });
            },
        );
    }

    group.finish();
}

// =============================================================================
// 5. Comparison: vec![0u8; size] vs acquire_buffer(size)
// =============================================================================

fn bench_pooled_vs_raw_allocation(c: &mut Criterion) {
    let mut group = c.benchmark_group("pooled_vs_raw_allocation");
    group.significance_level(0.05);
    group.sample_size(100);

    let sizes = [
        SIZE_TINY,
        SIZE_64KB,
        SIZE_SMALL,
        SIZE_LARGE,
    ];

    for size in sizes {
        group.throughput(Throughput::Bytes(size as u64));

        // Raw Vec allocation (baseline)
        group.bench_with_input(
            BenchmarkId::new("raw_vec_alloc", size_label(size)),
            &size,
            |b, &sz| {
                b.iter(|| {
                    let buf = vec![0u8; black_box(sz)];
                    black_box(buf);
                    // Dropped - deallocated
                });
            },
        );

        // Pool allocation without reuse (cold)
        group.bench_with_input(
            BenchmarkId::new("pool_cold", size_label(size)),
            &size,
            |b, &sz| {
                b.iter(|| {
                    let buf = acquire_buffer(black_box(sz));
                    black_box(buf);
                    // Dropped without release - no reuse
                });
            },
        );

        // Pool allocation with reuse (warm)
        group.bench_with_input(
            BenchmarkId::new("pool_warm", size_label(size)),
            &size,
            |b, &sz| {
                prime_pool(sz);
                b.iter(|| {
                    let buf = acquire_buffer(black_box(sz));
                    black_box(&buf);
                    release_buffer(buf);
                });
            },
        );
    }

    group.finish();
}

// =============================================================================
// 6. Small Buffer (1KB) Performance - Detailed Analysis
// =============================================================================

fn bench_small_buffer_1kb(c: &mut Criterion) {
    let mut group = c.benchmark_group("small_buffer_1KB");
    group.significance_level(0.05);
    group.sample_size(200); // More samples for small allocations

    let size = SIZE_TINY;
    group.throughput(Throughput::Bytes(size as u64));

    // Raw allocation
    group.bench_function("raw_vec", |b| {
        b.iter(|| {
            let buf = vec![0u8; black_box(size)];
            black_box(buf);
        });
    });

    // Pool cold
    group.bench_function("pool_cold", |b| {
        b.iter_custom(|iters| {
            let mut total = std::time::Duration::ZERO;
            for _ in 0..iters {
                drain_pool_for_size(size);
                let start = std::time::Instant::now();
                let buf = acquire_buffer(black_box(size));
                total += start.elapsed();
                std::mem::drop(buf);
            }
            total
        });
    });

    // Pool warm
    group.bench_function("pool_warm", |b| {
        prime_pool(size);
        b.iter(|| {
            let buf = acquire_buffer(black_box(size));
            black_box(&buf);
            release_buffer(buf);
        });
    });

    // PooledBuffer RAII
    group.bench_function("pooled_buffer_raii", |b| {
        prime_pool(size);
        b.iter(|| {
            let buf = PooledBuffer::new(black_box(size));
            black_box(&*buf);
            // Automatic release on drop
        });
    });

    // Repeated allocations (10x) comparison
    group.bench_function("raw_vec_10x", |b| {
        b.iter(|| {
            for _ in 0..10 {
                let buf = vec![0u8; black_box(size)];
                black_box(&buf);
            }
        });
    });

    group.bench_function("pool_warm_10x", |b| {
        prime_pool(size);
        b.iter(|| {
            for _ in 0..10 {
                let buf = acquire_buffer(black_box(size));
                black_box(&buf);
                release_buffer(buf);
            }
        });
    });

    group.finish();
}

// =============================================================================
// 7. Medium Buffer (1MB) Performance - Detailed Analysis
// =============================================================================

fn bench_medium_buffer_1mb(c: &mut Criterion) {
    let mut group = c.benchmark_group("medium_buffer_1MB");
    group.significance_level(0.05);
    group.sample_size(100);

    let size = SIZE_SMALL;
    group.throughput(Throughput::Bytes(size as u64));

    // Raw allocation
    group.bench_function("raw_vec", |b| {
        b.iter(|| {
            let buf = vec![0u8; black_box(size)];
            black_box(buf);
        });
    });

    // Pool cold
    group.bench_function("pool_cold", |b| {
        b.iter_custom(|iters| {
            let mut total = std::time::Duration::ZERO;
            for _ in 0..iters {
                drain_pool_for_size(size);
                let start = std::time::Instant::now();
                let buf = acquire_buffer(black_box(size));
                total += start.elapsed();
                std::mem::drop(buf);
            }
            total
        });
    });

    // Pool warm
    group.bench_function("pool_warm", |b| {
        prime_pool(size);
        b.iter(|| {
            let buf = acquire_buffer(black_box(size));
            black_box(&buf);
            release_buffer(buf);
        });
    });

    // PooledBuffer RAII
    group.bench_function("pooled_buffer_raii", |b| {
        prime_pool(size);
        b.iter(|| {
            let buf = PooledBuffer::new(black_box(size));
            black_box(&*buf);
        });
    });

    // Repeated allocations (10x) - where pooling shines
    group.bench_function("raw_vec_10x", |b| {
        b.iter(|| {
            for _ in 0..10 {
                let buf = vec![0u8; black_box(size)];
                black_box(&buf);
            }
        });
    });

    group.bench_function("pool_warm_10x", |b| {
        prime_pool(size);
        b.iter(|| {
            for _ in 0..10 {
                let buf = acquire_buffer(black_box(size));
                black_box(&buf);
                release_buffer(buf);
            }
        });
    });

    group.finish();
}

// =============================================================================
// 8. Large Buffer (10MB) Performance - Detailed Analysis
// =============================================================================

fn bench_large_buffer_10mb(c: &mut Criterion) {
    let mut group = c.benchmark_group("large_buffer_10MB");
    group.significance_level(0.05);
    group.sample_size(50); // Fewer samples for large allocations (slower)

    let size = SIZE_LARGE;
    group.throughput(Throughput::Bytes(size as u64));

    // Raw allocation
    group.bench_function("raw_vec", |b| {
        b.iter(|| {
            let buf = vec![0u8; black_box(size)];
            black_box(buf);
        });
    });

    // Pool cold
    group.bench_function("pool_cold", |b| {
        b.iter_custom(|iters| {
            let mut total = std::time::Duration::ZERO;
            for _ in 0..iters {
                drain_pool_for_size(size);
                let start = std::time::Instant::now();
                let buf = acquire_buffer(black_box(size));
                total += start.elapsed();
                std::mem::drop(buf);
            }
            total
        });
    });

    // Pool warm - this should show MASSIVE improvement
    group.bench_function("pool_warm", |b| {
        prime_pool(size);
        b.iter(|| {
            let buf = acquire_buffer(black_box(size));
            black_box(&buf);
            release_buffer(buf);
        });
    });

    // PooledBuffer RAII
    group.bench_function("pooled_buffer_raii", |b| {
        prime_pool(size);
        b.iter(|| {
            let buf = PooledBuffer::new(black_box(size));
            black_box(&*buf);
        });
    });

    // Repeated allocations (5x for large buffers)
    group.bench_function("raw_vec_5x", |b| {
        b.iter(|| {
            for _ in 0..5 {
                let buf = vec![0u8; black_box(size)];
                black_box(&buf);
            }
        });
    });

    group.bench_function("pool_warm_5x", |b| {
        prime_pool(size);
        b.iter(|| {
            for _ in 0..5 {
                let buf = acquire_buffer(black_box(size));
                black_box(&buf);
                release_buffer(buf);
            }
        });
    });

    group.finish();
}

// =============================================================================
// 9. PooledBuffer RAII Pattern Benchmarks
// =============================================================================

fn bench_pooled_buffer_raii(c: &mut Criterion) {
    let mut group = c.benchmark_group("pooled_buffer_raii");
    group.significance_level(0.05);
    group.sample_size(100);

    let sizes = [
        SIZE_TINY,
        SIZE_64KB,
        SIZE_SMALL,
        SIZE_LARGE,
    ];

    for size in sizes {
        group.throughput(Throughput::Bytes(size as u64));

        // Basic RAII pattern
        group.bench_with_input(
            BenchmarkId::new("create_drop", size_label(size)),
            &size,
            |b, &sz| {
                prime_pool(sz);
                b.iter(|| {
                    let buf = PooledBuffer::new(black_box(sz));
                    black_box(&*buf);
                    // Auto-drop returns to pool
                });
            },
        );

        // RAII with take() - prevents return to pool
        group.bench_with_input(
            BenchmarkId::new("create_take", size_label(size)),
            &size,
            |b, &sz| {
                b.iter(|| {
                    let buf = PooledBuffer::new(black_box(sz));
                    let vec = buf.take();
                    black_box(vec);
                    // Vec dropped without returning to pool
                });
            },
        );

        // RAII with manual release (take + release_buffer)
        group.bench_with_input(
            BenchmarkId::new("create_take_release", size_label(size)),
            &size,
            |b, &sz| {
                prime_pool(sz);
                b.iter(|| {
                    let buf = PooledBuffer::new(black_box(sz));
                    let vec = buf.take();
                    black_box(&vec);
                    release_buffer(vec);
                });
            },
        );
    }

    // Compare RAII vs manual acquire/release
    let size = SIZE_SMALL;
    group.bench_function("manual_acquire_release_1MB", |b| {
        prime_pool(size);
        b.iter(|| {
            let buf = acquire_buffer(black_box(size));
            black_box(&buf);
            release_buffer(buf);
        });
    });

    group.bench_function("raii_pooled_buffer_1MB", |b| {
        prime_pool(size);
        b.iter(|| {
            let buf = PooledBuffer::new(black_box(size));
            black_box(&*buf);
        });
    });

    group.finish();
}

// =============================================================================
// Boundary Size Benchmarks - Test pool category transitions
// =============================================================================

fn bench_boundary_sizes(c: &mut Criterion) {
    let mut group = c.benchmark_group("boundary_sizes");
    group.significance_level(0.05);
    group.sample_size(100);

    // Test sizes around the small/medium boundary (256KB)
    let small_medium_boundary = [
        (SIZE_256KB - 1024, "255KB_small"),
        (SIZE_256KB, "256KB_boundary"),
        (SIZE_256KB + 1024, "257KB_medium"),
    ];

    for (size, label) in small_medium_boundary {
        group.throughput(Throughput::Bytes(size as u64));
        group.bench_with_input(BenchmarkId::new("warm_cycle", label), &size, |b, &sz| {
            prime_pool(sz);
            b.iter(|| {
                let buf = acquire_buffer(black_box(sz));
                black_box(&buf);
                release_buffer(buf);
            });
        });
    }

    // Test sizes around the medium/large boundary (4MB)
    let medium_large_boundary = [
        (SIZE_4MB - 1024, "4095KB_medium"),
        (SIZE_4MB, "4MB_boundary"),
        (SIZE_4MB + 1024, "4097KB_large"),
    ];

    for (size, label) in medium_large_boundary {
        group.throughput(Throughput::Bytes(size as u64));
        group.bench_with_input(BenchmarkId::new("warm_cycle", label), &size, |b, &sz| {
            prime_pool(sz);
            b.iter(|| {
                let buf = acquire_buffer(black_box(sz));
                black_box(&buf);
                release_buffer(buf);
            });
        });
    }

    group.finish();
}

// =============================================================================
// Realistic Workload Simulation
// =============================================================================

fn bench_realistic_workload(c: &mut Criterion) {
    let mut group = c.benchmark_group("realistic_workload");
    group.significance_level(0.05);
    group.sample_size(50);

    // Simulate image processing pipeline: acquire, process, release
    let image_sizes = [
        (100 * 100 * 4, "100x100_RGBA"),      // 40KB
        (500 * 500 * 4, "500x500_RGBA"),      // 1MB
        (1920 * 1080 * 4, "1920x1080_RGBA"),  // ~8MB
        (4096 * 4096 * 4, "4096x4096_RGBA"),  // 64MB
    ];

    for (size, label) in image_sizes {
        group.throughput(Throughput::Bytes(size as u64));

        // Without pooling
        group.bench_with_input(
            BenchmarkId::new("no_pooling", label),
            &size,
            |b, &sz| {
                b.iter(|| {
                    // Simulate: allocate, fill, process, drop
                    let mut buf = vec![0u8; black_box(sz)];
                    for i in 0..std::cmp::min(sz, 1024) {
                        buf[i] = (i % 256) as u8;
                    }
                    black_box(&buf);
                });
            },
        );

        // With pooling
        group.bench_with_input(
            BenchmarkId::new("with_pooling", label),
            &size,
            |b, &sz| {
                prime_pool(sz);
                b.iter(|| {
                    let mut buf = acquire_buffer(black_box(sz));
                    for i in 0..std::cmp::min(sz, 1024) {
                        buf[i] = (i % 256) as u8;
                    }
                    black_box(&buf);
                    release_buffer(buf);
                });
            },
        );

        // With PooledBuffer RAII
        group.bench_with_input(
            BenchmarkId::new("with_pooled_buffer", label),
            &size,
            |b, &sz| {
                prime_pool(sz);
                b.iter(|| {
                    let mut buf = PooledBuffer::new(black_box(sz));
                    for i in 0..std::cmp::min(sz, 1024) {
                        buf[i] = (i % 256) as u8;
                    }
                    black_box(&*buf);
                });
            },
        );
    }

    group.finish();
}

// =============================================================================
// Pool Capacity Stress Test
// =============================================================================

fn bench_pool_capacity_stress(c: &mut Criterion) {
    let mut group = c.benchmark_group("pool_capacity_stress");
    group.significance_level(0.05);
    group.sample_size(50);

    let size = SIZE_SMALL; // 1MB

    // Exceed pool capacity (MAX_POOLED_PER_SIZE = 4)
    group.bench_function("exceed_capacity_acquire", |b| {
        b.iter(|| {
            // Acquire more buffers than pool can hold
            let bufs: Vec<_> = (0..8).map(|_| acquire_buffer(black_box(size))).collect();
            for buf in bufs {
                black_box(&buf);
            }
            // All dropped without release
        });
    });

    group.bench_function("exceed_capacity_release", |b| {
        b.iter(|| {
            // Acquire and release more than pool capacity
            for _ in 0..8 {
                let buf = acquire_buffer(black_box(size));
                black_box(&buf);
                release_buffer(buf);
            }
        });
    });

    // Parallel buffers held simultaneously
    group.bench_function("parallel_buffers_4", |b| {
        b.iter(|| {
            let b1 = acquire_buffer(black_box(size));
            let b2 = acquire_buffer(black_box(size));
            let b3 = acquire_buffer(black_box(size));
            let b4 = acquire_buffer(black_box(size));
            black_box((&b1, &b2, &b3, &b4));
            release_buffer(b1);
            release_buffer(b2);
            release_buffer(b3);
            release_buffer(b4);
        });
    });

    group.finish();
}

// =============================================================================
// Size Mismatch Impact - Requesting smaller size than pooled capacity
// =============================================================================

fn bench_size_mismatch(c: &mut Criterion) {
    let mut group = c.benchmark_group("size_mismatch");
    group.significance_level(0.05);
    group.sample_size(100);

    // Prime with large buffer
    let large_size = SIZE_SMALL; // 1MB
    let small_size = SIZE_64KB;  // 64KB

    group.bench_function("prime_1MB_request_64KB", |b| {
        // Prime with 1MB buffer
        prime_pool(large_size);

        b.iter(|| {
            // Request 64KB - should get the 1MB buffer from pool
            let buf = acquire_buffer(black_box(small_size));
            black_box(&buf);
            release_buffer(buf);
        });
    });

    group.bench_function("exact_size_64KB", |b| {
        // Prime with exact size
        prime_pool(small_size);

        b.iter(|| {
            let buf = acquire_buffer(black_box(small_size));
            black_box(&buf);
            release_buffer(buf);
        });
    });

    // Very large to small mismatch
    let very_large = SIZE_LARGE;  // 10MB
    let tiny = SIZE_TINY;         // 1KB

    group.bench_function("prime_10MB_request_1KB", |b| {
        prime_pool(very_large);

        b.iter(|| {
            // 1KB is in "small" category, 10MB is in "large" category
            // These are different pools, so no match expected
            let buf = acquire_buffer(black_box(tiny));
            black_box(&buf);
            release_buffer(buf);
        });
    });

    group.finish();
}

// =============================================================================
// Memory Access Pattern Impact
// =============================================================================

fn bench_memory_access_patterns(c: &mut Criterion) {
    let mut group = c.benchmark_group("memory_access_patterns");
    group.significance_level(0.05);
    group.sample_size(50);

    let size = SIZE_SMALL; // 1MB

    // Just acquire - no memory access
    group.bench_function("acquire_only", |b| {
        prime_pool(size);
        b.iter(|| {
            let buf = acquire_buffer(black_box(size));
            release_buffer(buf);
        });
    });

    // Acquire with first byte access (page fault for new allocation)
    group.bench_function("acquire_touch_first_byte", |b| {
        prime_pool(size);
        b.iter(|| {
            let buf = acquire_buffer(black_box(size));
            black_box(buf[0]);
            release_buffer(buf);
        });
    });

    // Acquire with full sequential access
    group.bench_function("acquire_sequential_access", |b| {
        prime_pool(size);
        b.iter(|| {
            let buf = acquire_buffer(black_box(size));
            let sum: u64 = buf.iter().map(|&x| x as u64).sum();
            black_box(sum);
            release_buffer(buf);
        });
    });

    // Acquire with partial access (first 4KB)
    group.bench_function("acquire_partial_4KB_access", |b| {
        prime_pool(size);
        b.iter(|| {
            let buf = acquire_buffer(black_box(size));
            let sum: u64 = buf[..4096].iter().map(|&x| x as u64).sum();
            black_box(sum);
            release_buffer(buf);
        });
    });

    group.finish();
}

// =============================================================================
// Criterion Groups
// =============================================================================

criterion_group!(
    cold_benchmarks,
    bench_acquire_cold,
);

criterion_group!(
    warm_benchmarks,
    bench_acquire_warm,
    bench_release_buffer,
);

criterion_group!(
    cycle_benchmarks,
    bench_acquire_release_cycle,
    bench_pooled_vs_raw_allocation,
);

criterion_group!(
    size_specific_benchmarks,
    bench_small_buffer_1kb,
    bench_medium_buffer_1mb,
    bench_large_buffer_10mb,
);

criterion_group!(
    raii_benchmarks,
    bench_pooled_buffer_raii,
);

criterion_group!(
    advanced_benchmarks,
    bench_boundary_sizes,
    bench_realistic_workload,
    bench_pool_capacity_stress,
    bench_size_mismatch,
    bench_memory_access_patterns,
);

criterion_main!(
    cold_benchmarks,
    warm_benchmarks,
    cycle_benchmarks,
    size_specific_benchmarks,
    raii_benchmarks,
    advanced_benchmarks,
);
