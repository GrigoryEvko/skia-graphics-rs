//! Benchmarks for SIMD-accelerated filter operations and LUT generation.
//!
//! This benchmark suite compares:
//! - SIMD vs scalar LUT generation performance
//! - Filter parsing overhead
//! - Cache hit/miss behavior for LUT operations
//! - Full filter application to context

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId, Throughput};
use skia_graphics_rs::simd_utils::{
    generate_contrast_lut_simd,
    generate_contrast_lut_scalar,
    generate_invert_lut_simd,
    generate_invert_lut_scalar,
    generate_brightness_lut_simd,
    generate_grayscale_lut_simd,
    generate_grayscale_lut_scalar,
    generate_saturate_matrix_simd,
    generate_saturate_matrix_scalar,
    generate_sepia_matrix,
    generate_gamma_lut,
};
use skia_graphics_rs::{Canvas, Filter};

// =============================================================================
// SIMD vs Scalar LUT Generation Benchmarks
// =============================================================================

/// Benchmark contrast LUT generation: SIMD vs scalar implementation.
/// The SIMD version processes 8 values per iteration using f32x8.
fn bench_contrast_lut_generation(c: &mut Criterion) {
    let mut group = c.benchmark_group("contrast_lut");
    group.throughput(Throughput::Elements(256)); // 256 LUT entries

    // Test various contrast amounts (common use cases)
    let amounts = [0.0_f32, 0.5, 1.0, 1.5, 2.0, 3.0];

    for &amt in &amounts {
        group.bench_with_input(
            BenchmarkId::new("simd", format!("{:.1}", amt)),
            &amt,
            |b, &amt| {
                b.iter(|| generate_contrast_lut_simd(black_box(amt)));
            },
        );

        group.bench_with_input(
            BenchmarkId::new("scalar", format!("{:.1}", amt)),
            &amt,
            |b, &amt| {
                b.iter(|| generate_contrast_lut_scalar(black_box(amt)));
            },
        );
    }

    group.finish();
}

/// Benchmark invert LUT generation: SIMD vs scalar implementation.
/// Tests algebraic simplification optimization in SIMD version.
fn bench_invert_lut_generation(c: &mut Criterion) {
    let mut group = c.benchmark_group("invert_lut");
    group.throughput(Throughput::Elements(256));

    let amounts = [0.0_f32, 0.25, 0.5, 0.75, 1.0];

    for &amt in &amounts {
        group.bench_with_input(
            BenchmarkId::new("simd", format!("{:.2}", amt)),
            &amt,
            |b, &amt| {
                b.iter(|| generate_invert_lut_simd(black_box(amt)));
            },
        );

        group.bench_with_input(
            BenchmarkId::new("scalar", format!("{:.2}", amt)),
            &amt,
            |b, &amt| {
                b.iter(|| generate_invert_lut_scalar(black_box(amt)));
            },
        );
    }

    group.finish();
}

/// Benchmark brightness LUT generation (SIMD only - simple multiplication).
fn bench_brightness_lut_generation(c: &mut Criterion) {
    let mut group = c.benchmark_group("brightness_lut");
    group.throughput(Throughput::Elements(256));

    let amounts = [0.0_f32, 0.5, 1.0, 1.5, 2.0];

    for &amt in &amounts {
        group.bench_with_input(
            BenchmarkId::new("simd", format!("{:.1}", amt)),
            &amt,
            |b, &amt| {
                b.iter(|| generate_brightness_lut_simd(black_box(amt)));
            },
        );
    }

    group.finish();
}

/// Benchmark grayscale LUT generation: SIMD vs scalar.
/// Generates three LUTs (R, G, B) with luminance weights.
fn bench_grayscale_lut_generation(c: &mut Criterion) {
    let mut group = c.benchmark_group("grayscale_lut");
    // 3 LUTs x 256 entries = 768 total values
    group.throughput(Throughput::Elements(768));

    let amounts = [0.0_f32, 0.5, 1.0];

    for &amt in &amounts {
        group.bench_with_input(
            BenchmarkId::new("simd", format!("{:.1}", amt)),
            &amt,
            |b, &amt| {
                b.iter(|| generate_grayscale_lut_simd(black_box(amt)));
            },
        );

        group.bench_with_input(
            BenchmarkId::new("scalar", format!("{:.1}", amt)),
            &amt,
            |b, &amt| {
                b.iter(|| generate_grayscale_lut_scalar(black_box(amt)));
            },
        );
    }

    group.finish();
}

/// Benchmark gamma LUT generation (scalar only - uses powf which has no SIMD).
fn bench_gamma_lut_generation(c: &mut Criterion) {
    let mut group = c.benchmark_group("gamma_lut");
    group.throughput(Throughput::Elements(256));

    let gammas = [0.5_f32, 1.0, 1.5, 2.2, 2.4];

    for &gamma in &gammas {
        group.bench_with_input(
            BenchmarkId::new("scalar", format!("{:.1}", gamma)),
            &gamma,
            |b, &gamma| {
                b.iter(|| generate_gamma_lut(black_box(gamma)));
            },
        );
    }

    group.finish();
}

// =============================================================================
// Color Matrix Generation Benchmarks
// =============================================================================

/// Benchmark saturation matrix generation: SIMD (f32x4) vs scalar.
fn bench_saturate_matrix_generation(c: &mut Criterion) {
    let mut group = c.benchmark_group("saturate_matrix");
    // 20-element color matrix
    group.throughput(Throughput::Elements(20));

    let amounts = [0.0_f32, 0.5, 1.0, 1.5, 2.0];

    for &amt in &amounts {
        group.bench_with_input(
            BenchmarkId::new("simd", format!("{:.1}", amt)),
            &amt,
            |b, &amt| {
                b.iter(|| generate_saturate_matrix_simd(black_box(amt)));
            },
        );

        group.bench_with_input(
            BenchmarkId::new("scalar", format!("{:.1}", amt)),
            &amt,
            |b, &amt| {
                b.iter(|| generate_saturate_matrix_scalar(black_box(amt)));
            },
        );
    }

    group.finish();
}

/// Benchmark sepia matrix generation (scalar - pure computation).
fn bench_sepia_matrix_generation(c: &mut Criterion) {
    let mut group = c.benchmark_group("sepia_matrix");
    group.throughput(Throughput::Elements(20));

    let amounts = [0.0_f32, 0.5, 1.0];

    for &amt in &amounts {
        group.bench_with_input(
            BenchmarkId::new("scalar", format!("{:.1}", amt)),
            &amt,
            |b, &amt| {
                b.iter(|| generate_sepia_matrix(black_box(amt)));
            },
        );
    }

    group.finish();
}

// =============================================================================
// CSS Filter Parsing Benchmarks
// =============================================================================

/// Benchmark CSS filter string parsing with various complexity levels.
fn bench_filter_parsing(c: &mut Criterion) {
    let mut group = c.benchmark_group("filter_parsing");

    // Simple single-filter strings
    let simple_filters = [
        ("blur_simple", "blur(5px)"),
        ("brightness", "brightness(150%)"),
        ("contrast", "contrast(200%)"),
        ("grayscale", "grayscale(100%)"),
        ("invert", "invert(100%)"),
        ("saturate", "saturate(200%)"),
        ("sepia", "sepia(100%)"),
        ("hue_rotate", "hue-rotate(90deg)"),
        ("opacity", "opacity(50%)"),
    ];

    for (name, css) in simple_filters {
        group.bench_with_input(
            BenchmarkId::new("simple", name),
            &css,
            |b, css| {
                b.iter(|| Filter::parse(black_box(css)));
            },
        );
    }

    // Complex multi-filter strings
    let complex_filters = [
        ("two_filters", "blur(5px) brightness(110%)"),
        ("three_filters", "contrast(150%) grayscale(50%) blur(2px)"),
        ("four_filters", "brightness(120%) contrast(110%) saturate(130%) hue-rotate(30deg)"),
        ("five_filters", "blur(3px) brightness(105%) contrast(102%) grayscale(10%) sepia(5%)"),
    ];

    for (name, css) in complex_filters {
        group.bench_with_input(
            BenchmarkId::new("complex", name),
            &css,
            |b, css| {
                b.iter(|| Filter::parse(black_box(css)));
            },
        );
    }

    // Drop shadow filter (complex nested color parsing)
    let shadow_filters = [
        ("shadow_simple", "drop-shadow(5px 5px 10px black)"),
        ("shadow_rgb", "drop-shadow(10px 10px 5px rgb(255, 0, 0))"),
        ("shadow_rgba", "drop-shadow(10px 10px 5px rgba(0, 0, 0, 0.5))"),
        ("shadow_hex", "drop-shadow(5px 5px 10px #ff0000)"),
    ];

    for (name, css) in shadow_filters {
        group.bench_with_input(
            BenchmarkId::new("shadow", name),
            &css,
            |b, css| {
                b.iter(|| Filter::parse(black_box(css)));
            },
        );
    }

    // Edge cases
    let edge_cases = [
        ("none", "none"),
        ("empty", ""),
        ("whitespace", "   blur(5px)   brightness(110%)   "),
        ("mixed_units", "blur(0.5em) drop-shadow(10px 10px 1rem black)"),
    ];

    for (name, css) in edge_cases {
        group.bench_with_input(
            BenchmarkId::new("edge_case", name),
            &css,
            |b, css| {
                b.iter(|| Filter::parse(black_box(css)));
            },
        );
    }

    group.finish();
}

// =============================================================================
// Filter Application Benchmarks (Full Pipeline)
// =============================================================================

/// Benchmark full filter application to a canvas context.
/// This tests the entire pipeline: parsing, LUT generation, cache lookup, and Skia filter creation.
fn bench_filter_application(c: &mut Criterion) {
    let mut group = c.benchmark_group("filter_application");

    // Create a test canvas
    let mut canvas = Canvas::new(500.0, 500.0).expect("Failed to create canvas");
    let ctx = canvas.get_context_2d();

    // Test setting filter and drawing
    let filters = [
        ("blur", "blur(5px)"),
        ("brightness", "brightness(150%)"),
        ("contrast", "contrast(200%)"),
        ("grayscale", "grayscale(100%)"),
        ("invert", "invert(100%)"),
        ("sepia", "sepia(100%)"),
        ("saturate", "saturate(200%)"),
        ("hue_rotate", "hue-rotate(90deg)"),
        ("combined", "blur(2px) brightness(110%) contrast(105%)"),
        ("shadow", "drop-shadow(5px 5px 10px rgba(0,0,0,0.5))"),
    ];

    for (name, css) in filters {
        group.bench_with_input(
            BenchmarkId::new("set_filter", name),
            &css,
            |b, css| {
                b.iter(|| {
                    ctx.set_filter(black_box(css));
                });
            },
        );
    }

    // Benchmark filter + draw operation
    for (name, css) in [("blur_draw", "blur(3px)"), ("contrast_draw", "contrast(150%)")] {
        group.bench_with_input(
            BenchmarkId::new("filter_and_draw", name),
            &css,
            |b, css| {
                b.iter(|| {
                    ctx.set_filter(black_box(css));
                    ctx.fill_rect(10.0, 10.0, 100.0, 100.0);
                });
            },
        );
    }

    group.finish();
}

/// Benchmark LUT cache behavior through repeated filter parsing.
/// Tests cache hit performance vs cache miss (cold start).
fn bench_filter_cache_behavior(c: &mut Criterion) {
    let mut group = c.benchmark_group("filter_cache");

    // Same value repeatedly (should hit cache after first)
    group.bench_function("cache_hit_contrast", |b| {
        let mut canvas = Canvas::new(100.0, 100.0).expect("Failed to create canvas");
        let ctx = canvas.get_context_2d();
        // Warm up cache
        ctx.set_filter("contrast(150%)");

        b.iter(|| {
            ctx.set_filter(black_box("contrast(150%)"));
        });
    });

    // Different values each time (cache miss pattern)
    group.bench_function("cache_miss_contrast", |b| {
        let mut canvas = Canvas::new(100.0, 100.0).expect("Failed to create canvas");
        let ctx = canvas.get_context_2d();
        let values = [100, 110, 120, 130, 140, 150, 160, 170, 180, 190, 200, 210, 220, 230, 240, 250];
        let mut idx = 0;

        b.iter(|| {
            let css = format!("contrast({}%)", values[idx % values.len()]);
            ctx.set_filter(black_box(&css));
            idx += 1;
        });
    });

    // Invert cache behavior
    group.bench_function("cache_hit_invert", |b| {
        let mut canvas = Canvas::new(100.0, 100.0).expect("Failed to create canvas");
        let ctx = canvas.get_context_2d();
        ctx.set_filter("invert(50%)");

        b.iter(|| {
            ctx.set_filter(black_box("invert(50%)"));
        });
    });

    group.bench_function("cache_miss_invert", |b| {
        let mut canvas = Canvas::new(100.0, 100.0).expect("Failed to create canvas");
        let ctx = canvas.get_context_2d();
        let values = [0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100];
        let mut idx = 0;

        b.iter(|| {
            let css = format!("invert({}%)", values[idx % values.len()]);
            ctx.set_filter(black_box(&css));
            idx += 1;
        });
    });

    group.finish();
}

// =============================================================================
// Comparative Benchmarks (All LUT Types Side-by-Side)
// =============================================================================

/// Compare all SIMD LUT generation functions at typical values.
fn bench_lut_comparison(c: &mut Criterion) {
    let mut group = c.benchmark_group("lut_comparison");
    group.throughput(Throughput::Elements(256));

    // All at typical "moderate effect" value
    group.bench_function("contrast_simd_1.5", |b| {
        b.iter(|| generate_contrast_lut_simd(black_box(1.5)));
    });

    group.bench_function("invert_simd_0.5", |b| {
        b.iter(|| generate_invert_lut_simd(black_box(0.5)));
    });

    group.bench_function("brightness_simd_1.2", |b| {
        b.iter(|| generate_brightness_lut_simd(black_box(1.2)));
    });

    group.bench_function("gamma_scalar_2.2", |b| {
        b.iter(|| generate_gamma_lut(black_box(2.2)));
    });

    // Grayscale generates 3 LUTs, so normalize comparison
    group.bench_function("grayscale_simd_1.0", |b| {
        b.iter(|| generate_grayscale_lut_simd(black_box(1.0)));
    });

    group.finish();
}

/// Compare matrix generation functions.
fn bench_matrix_comparison(c: &mut Criterion) {
    let mut group = c.benchmark_group("matrix_comparison");
    group.throughput(Throughput::Elements(20));

    group.bench_function("saturate_simd_1.5", |b| {
        b.iter(|| generate_saturate_matrix_simd(black_box(1.5)));
    });

    group.bench_function("saturate_scalar_1.5", |b| {
        b.iter(|| generate_saturate_matrix_scalar(black_box(1.5)));
    });

    group.bench_function("sepia_1.0", |b| {
        b.iter(|| generate_sepia_matrix(black_box(1.0)));
    });

    group.finish();
}

// =============================================================================
// Throughput Benchmarks (Batch Processing)
// =============================================================================

/// Benchmark batch LUT generation to simulate real-world usage patterns
/// where multiple different parameter values are processed.
fn bench_batch_lut_generation(c: &mut Criterion) {
    let mut group = c.benchmark_group("batch_lut");

    // Batch of 100 different contrast values
    group.bench_function("contrast_batch_100", |b| {
        let values: Vec<f32> = (0..100).map(|i| i as f32 * 0.03).collect();
        b.iter(|| {
            for &amt in &values {
                black_box(generate_contrast_lut_simd(amt));
            }
        });
    });

    // Batch of 100 different invert values
    group.bench_function("invert_batch_100", |b| {
        let values: Vec<f32> = (0..100).map(|i| i as f32 * 0.01).collect();
        b.iter(|| {
            for &amt in &values {
                black_box(generate_invert_lut_simd(amt));
            }
        });
    });

    // Batch of 100 different saturate matrices
    group.bench_function("saturate_matrix_batch_100", |b| {
        let values: Vec<f32> = (0..100).map(|i| i as f32 * 0.03).collect();
        b.iter(|| {
            for &amt in &values {
                black_box(generate_saturate_matrix_simd(amt));
            }
        });
    });

    group.finish();
}

// =============================================================================
// Memory Access Pattern Benchmarks
// =============================================================================

/// Benchmark to measure the overhead of LUT array initialization.
fn bench_lut_initialization_overhead(c: &mut Criterion) {
    let mut group = c.benchmark_group("lut_overhead");

    // Measure just the array allocation and fill pattern
    group.bench_function("array_init_256", |b| {
        b.iter(|| {
            let mut lut = [0u8; 256];
            for i in 0..256 {
                lut[i] = i as u8;
            }
            black_box(lut)
        });
    });

    // Compare with SIMD contrast which does more computation
    group.bench_function("contrast_simd_identity", |b| {
        b.iter(|| generate_contrast_lut_simd(black_box(1.0)));
    });

    group.finish();
}

// =============================================================================
// Edge Case Benchmarks
// =============================================================================

/// Benchmark extreme and edge case values for robustness testing.
fn bench_edge_cases(c: &mut Criterion) {
    let mut group = c.benchmark_group("edge_cases");

    // Extreme contrast values
    group.bench_function("contrast_zero", |b| {
        b.iter(|| generate_contrast_lut_simd(black_box(0.0)));
    });

    group.bench_function("contrast_extreme", |b| {
        b.iter(|| generate_contrast_lut_simd(black_box(10.0)));
    });

    // Invert at transition point (0.5 causes special case)
    group.bench_function("invert_midpoint", |b| {
        b.iter(|| generate_invert_lut_simd(black_box(0.5)));
    });

    // Saturate at 0 (full grayscale)
    group.bench_function("saturate_zero", |b| {
        b.iter(|| generate_saturate_matrix_simd(black_box(0.0)));
    });

    // Saturate > 1 (oversaturation)
    group.bench_function("saturate_over", |b| {
        b.iter(|| generate_saturate_matrix_simd(black_box(3.0)));
    });

    group.finish();
}

// =============================================================================
// Criterion Groups
// =============================================================================

criterion_group!(
    simd_vs_scalar,
    bench_contrast_lut_generation,
    bench_invert_lut_generation,
    bench_grayscale_lut_generation,
    bench_saturate_matrix_generation,
);

criterion_group!(
    lut_generation,
    bench_brightness_lut_generation,
    bench_gamma_lut_generation,
    bench_sepia_matrix_generation,
);

criterion_group!(
    filter_parsing,
    bench_filter_parsing,
);

criterion_group!(
    filter_application,
    bench_filter_application,
    bench_filter_cache_behavior,
);

criterion_group!(
    comparisons,
    bench_lut_comparison,
    bench_matrix_comparison,
);

criterion_group!(
    batch_and_overhead,
    bench_batch_lut_generation,
    bench_lut_initialization_overhead,
);

criterion_group!(
    edge_cases,
    bench_edge_cases,
);

criterion_main!(
    simd_vs_scalar,
    lut_generation,
    filter_parsing,
    filter_application,
    comparisons,
    batch_and_overhead,
    edge_cases,
);
