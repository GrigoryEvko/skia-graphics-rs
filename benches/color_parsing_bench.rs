//! Comprehensive benchmarks for CSS color parsing performance.
//!
//! This benchmark suite measures the performance of the `css_to_color` function
//! across different color formats to validate the effectiveness of fast paths
//! versus fallback to the css-color crate.
//!
//! Key areas tested:
//! - Fast path hex colors: #RGB, #RGBA, #RRGGBB, #RRGGBBAA
//! - Fallback colors: named colors, rgb(), rgba(), hsl(), hsla()
//! - Batch parsing throughput
//! - Fast path vs fallback performance comparison

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId, Throughput};
use skia_graphics_rs::utils::css_to_color;

// =============================================================================
// INDIVIDUAL FORMAT BENCHMARKS
// =============================================================================

/// Benchmark #RGB format (3-digit hex) - fast path
fn bench_hex_3_digit(c: &mut Criterion) {
    let mut group = c.benchmark_group("color_parsing/hex_3_digit");

    let test_colors = [
        "#f00",  // red
        "#0f0",  // green
        "#00f",  // blue
        "#fff",  // white
        "#000",  // black
        "#abc",  // mixed
        "#ABC",  // uppercase
        "#AbC",  // mixed case
    ];

    for color in test_colors.iter() {
        group.bench_with_input(
            BenchmarkId::from_parameter(color),
            color,
            |b, &color| {
                b.iter(|| css_to_color(black_box(color)))
            },
        );
    }

    group.finish();
}

/// Benchmark #RGBA format (4-digit hex with alpha) - fast path
fn bench_hex_4_digit(c: &mut Criterion) {
    let mut group = c.benchmark_group("color_parsing/hex_4_digit");

    let test_colors = [
        "#f00f",  // red opaque
        "#f008",  // red semi-transparent
        "#0000",  // transparent black
        "#ffff",  // opaque white
        "#abcd",  // mixed
    ];

    for color in test_colors.iter() {
        group.bench_with_input(
            BenchmarkId::from_parameter(color),
            color,
            |b, &color| {
                b.iter(|| css_to_color(black_box(color)))
            },
        );
    }

    group.finish();
}

/// Benchmark #RRGGBB format (6-digit hex) - fast path
fn bench_hex_6_digit(c: &mut Criterion) {
    let mut group = c.benchmark_group("color_parsing/hex_6_digit");

    let test_colors = [
        "#ff0000",  // red
        "#00ff00",  // green
        "#0000ff",  // blue
        "#ffffff",  // white
        "#000000",  // black
        "#aabbcc",  // mixed lowercase
        "#AABBCC",  // uppercase
        "#AaBbCc",  // mixed case
        "#123456",  // numeric
        "#fedcba",  // reverse
    ];

    for color in test_colors.iter() {
        group.bench_with_input(
            BenchmarkId::from_parameter(color),
            color,
            |b, &color| {
                b.iter(|| css_to_color(black_box(color)))
            },
        );
    }

    group.finish();
}

/// Benchmark #RRGGBBAA format (8-digit hex with alpha) - fast path
fn bench_hex_8_digit(c: &mut Criterion) {
    let mut group = c.benchmark_group("color_parsing/hex_8_digit");

    let test_colors = [
        "#ff0000ff",  // red opaque
        "#ff000080",  // red semi-transparent
        "#00000000",  // transparent
        "#ffffffff",  // opaque white
        "#aabbcc80",  // mixed with alpha
        "#12345678",  // numeric
    ];

    for color in test_colors.iter() {
        group.bench_with_input(
            BenchmarkId::from_parameter(color),
            color,
            |b, &color| {
                b.iter(|| css_to_color(black_box(color)))
            },
        );
    }

    group.finish();
}

/// Benchmark named colors - fallback to css-color crate
fn bench_named_colors(c: &mut Criterion) {
    let mut group = c.benchmark_group("color_parsing/named_colors");

    let test_colors = [
        "red",
        "green",
        "blue",
        "white",
        "black",
        "coral",
        "crimson",
        "dodgerblue",
        "forestgreen",
        "goldenrod",
        "hotpink",
        "indianred",
        "khaki",
        "lavender",
        "lightcoral",
        "mediumaquamarine",
        "transparent",
    ];

    for color in test_colors.iter() {
        group.bench_with_input(
            BenchmarkId::from_parameter(color),
            color,
            |b, &color| {
                b.iter(|| css_to_color(black_box(color)))
            },
        );
    }

    group.finish();
}

/// Benchmark rgb() function - fallback to css-color crate
fn bench_rgb_function(c: &mut Criterion) {
    let mut group = c.benchmark_group("color_parsing/rgb_function");

    let test_colors = [
        "rgb(255, 0, 0)",
        "rgb(0, 255, 0)",
        "rgb(0, 0, 255)",
        "rgb(255, 255, 255)",
        "rgb(0, 0, 0)",
        "rgb(128, 128, 128)",
        "rgb(100, 150, 200)",
        // Modern syntax without commas
        "rgb(255 0 0)",
        "rgb(100 150 200)",
        // Percentage syntax
        "rgb(100%, 0%, 0%)",
        "rgb(50%, 50%, 50%)",
    ];

    for color in test_colors.iter() {
        group.bench_with_input(
            BenchmarkId::from_parameter(color),
            color,
            |b, &color| {
                b.iter(|| css_to_color(black_box(color)))
            },
        );
    }

    group.finish();
}

/// Benchmark rgba() function - fallback to css-color crate
fn bench_rgba_function(c: &mut Criterion) {
    let mut group = c.benchmark_group("color_parsing/rgba_function");

    let test_colors = [
        "rgba(255, 0, 0, 1)",
        "rgba(255, 0, 0, 0.5)",
        "rgba(255, 0, 0, 0)",
        "rgba(0, 0, 0, 0.5)",
        "rgba(128, 128, 128, 0.75)",
        "rgba(100, 150, 200, 0.25)",
        // Modern syntax
        "rgba(255 0 0 / 0.5)",
        "rgba(100 150 200 / 50%)",
        // Percentage alpha
        "rgba(255, 0, 0, 50%)",
    ];

    for color in test_colors.iter() {
        group.bench_with_input(
            BenchmarkId::from_parameter(color),
            color,
            |b, &color| {
                b.iter(|| css_to_color(black_box(color)))
            },
        );
    }

    group.finish();
}

/// Benchmark hsl() function - fallback to css-color crate
fn bench_hsl_function(c: &mut Criterion) {
    let mut group = c.benchmark_group("color_parsing/hsl_function");

    let test_colors = [
        "hsl(0, 100%, 50%)",      // red
        "hsl(120, 100%, 50%)",    // green
        "hsl(240, 100%, 50%)",    // blue
        "hsl(0, 0%, 100%)",       // white
        "hsl(0, 0%, 0%)",         // black
        "hsl(180, 50%, 50%)",     // teal-ish
        "hsl(270, 75%, 60%)",     // purple-ish
        // Modern syntax
        "hsl(0 100% 50%)",
        "hsl(120deg 100% 50%)",
        "hsl(0.5turn 100% 50%)",
    ];

    for color in test_colors.iter() {
        group.bench_with_input(
            BenchmarkId::from_parameter(color),
            color,
            |b, &color| {
                b.iter(|| css_to_color(black_box(color)))
            },
        );
    }

    group.finish();
}

/// Benchmark hsla() function - fallback to css-color crate
fn bench_hsla_function(c: &mut Criterion) {
    let mut group = c.benchmark_group("color_parsing/hsla_function");

    let test_colors = [
        "hsla(0, 100%, 50%, 1)",
        "hsla(0, 100%, 50%, 0.5)",
        "hsla(120, 100%, 50%, 0.75)",
        "hsla(240, 100%, 50%, 0.25)",
        // Modern syntax
        "hsla(0 100% 50% / 0.5)",
        "hsla(120deg 100% 50% / 50%)",
    ];

    for color in test_colors.iter() {
        group.bench_with_input(
            BenchmarkId::from_parameter(color),
            color,
            |b, &color| {
                b.iter(|| css_to_color(black_box(color)))
            },
        );
    }

    group.finish();
}

// =============================================================================
// BATCH PARSING BENCHMARKS
// =============================================================================

/// Generate 100 hex colors for batch testing
fn generate_hex_colors() -> Vec<String> {
    let mut colors = Vec::with_capacity(100);
    for i in 0u8..100 {
        let r = i.wrapping_mul(7);
        let g = i.wrapping_mul(11);
        let b = i.wrapping_mul(13);
        colors.push(format!("#{:02x}{:02x}{:02x}", r, g, b));
    }
    colors
}

/// Generate 100 named colors (cycling through available names)
fn generate_named_colors() -> Vec<&'static str> {
    let named = [
        "red", "green", "blue", "white", "black", "coral", "crimson",
        "cyan", "gold", "gray", "grey", "indigo", "ivory", "khaki",
        "lime", "linen", "maroon", "navy", "olive", "orange", "orchid",
        "peru", "pink", "plum", "purple", "salmon", "sienna", "silver",
        "tan", "teal", "thistle", "tomato", "turquoise", "violet", "wheat",
    ];
    let mut colors = Vec::with_capacity(100);
    for i in 0..100 {
        colors.push(named[i % named.len()]);
    }
    colors
}

/// Generate 100 rgb() colors
fn generate_rgb_colors() -> Vec<String> {
    let mut colors = Vec::with_capacity(100);
    for i in 0u8..100 {
        let r = i.wrapping_mul(7);
        let g = i.wrapping_mul(11);
        let b = i.wrapping_mul(13);
        colors.push(format!("rgb({}, {}, {})", r, g, b));
    }
    colors
}

/// Generate 100 mixed colors (hex + named + rgb)
fn generate_mixed_colors() -> Vec<String> {
    let mut colors = Vec::with_capacity(100);
    let named = ["red", "green", "blue", "coral", "crimson", "cyan", "gold"];

    for i in 0u8..100 {
        let color = match i % 3 {
            0 => {
                // Hex format
                let r = i.wrapping_mul(7);
                let g = i.wrapping_mul(11);
                let b = i.wrapping_mul(13);
                format!("#{:02x}{:02x}{:02x}", r, g, b)
            }
            1 => {
                // Named color
                named[(i as usize) % named.len()].to_string()
            }
            _ => {
                // RGB function
                let r = i.wrapping_mul(7);
                let g = i.wrapping_mul(11);
                let b = i.wrapping_mul(13);
                format!("rgb({}, {}, {})", r, g, b)
            }
        };
        colors.push(color);
    }
    colors
}

/// Benchmark parsing 100 hex colors (fast path dominated)
fn bench_batch_hex_100(c: &mut Criterion) {
    let colors = generate_hex_colors();

    let mut group = c.benchmark_group("color_parsing/batch");
    group.throughput(Throughput::Elements(100));

    group.bench_function("100_hex_colors", |b| {
        b.iter(|| {
            for color in colors.iter() {
                black_box(css_to_color(black_box(color)));
            }
        })
    });

    group.finish();
}

/// Benchmark parsing 100 named colors (fallback dominated)
fn bench_batch_named_100(c: &mut Criterion) {
    let colors = generate_named_colors();

    let mut group = c.benchmark_group("color_parsing/batch");
    group.throughput(Throughput::Elements(100));

    group.bench_function("100_named_colors", |b| {
        b.iter(|| {
            for color in colors.iter() {
                black_box(css_to_color(black_box(*color)));
            }
        })
    });

    group.finish();
}

/// Benchmark parsing 100 rgb() colors (fallback dominated)
fn bench_batch_rgb_100(c: &mut Criterion) {
    let colors = generate_rgb_colors();

    let mut group = c.benchmark_group("color_parsing/batch");
    group.throughput(Throughput::Elements(100));

    group.bench_function("100_rgb_colors", |b| {
        b.iter(|| {
            for color in colors.iter() {
                black_box(css_to_color(black_box(color)));
            }
        })
    });

    group.finish();
}

/// Benchmark parsing 100 mixed colors (realistic workload)
fn bench_batch_mixed_100(c: &mut Criterion) {
    let colors = generate_mixed_colors();

    let mut group = c.benchmark_group("color_parsing/batch");
    group.throughput(Throughput::Elements(100));

    group.bench_function("100_mixed_colors", |b| {
        b.iter(|| {
            for color in colors.iter() {
                black_box(css_to_color(black_box(color)));
            }
        })
    });

    group.finish();
}

// =============================================================================
// FAST PATH VS FALLBACK COMPARISON
// =============================================================================

/// Compare fast path vs fallback for equivalent colors
/// This directly measures the performance benefit of the fast path implementation
fn bench_fast_path_vs_fallback(c: &mut Criterion) {
    let mut group = c.benchmark_group("color_parsing/fast_vs_fallback");

    // Red: multiple representations
    group.bench_function("red_hex_short", |b| {
        b.iter(|| css_to_color(black_box("#f00")))
    });

    group.bench_function("red_hex_long", |b| {
        b.iter(|| css_to_color(black_box("#ff0000")))
    });

    group.bench_function("red_named", |b| {
        b.iter(|| css_to_color(black_box("red")))
    });

    group.bench_function("red_rgb", |b| {
        b.iter(|| css_to_color(black_box("rgb(255, 0, 0)")))
    });

    group.bench_function("red_hsl", |b| {
        b.iter(|| css_to_color(black_box("hsl(0, 100%, 50%)")))
    });

    // Semi-transparent colors
    group.bench_function("semitrans_hex_short", |b| {
        b.iter(|| css_to_color(black_box("#f008")))
    });

    group.bench_function("semitrans_hex_long", |b| {
        b.iter(|| css_to_color(black_box("#ff000080")))
    });

    group.bench_function("semitrans_rgba", |b| {
        b.iter(|| css_to_color(black_box("rgba(255, 0, 0, 0.5)")))
    });

    group.bench_function("semitrans_hsla", |b| {
        b.iter(|| css_to_color(black_box("hsla(0, 100%, 50%, 0.5)")))
    });

    group.finish();
}

// =============================================================================
// EDGE CASE BENCHMARKS
// =============================================================================

/// Benchmark colors with leading/trailing whitespace
fn bench_whitespace_handling(c: &mut Criterion) {
    let mut group = c.benchmark_group("color_parsing/whitespace");

    group.bench_function("no_whitespace", |b| {
        b.iter(|| css_to_color(black_box("#ff0000")))
    });

    group.bench_function("leading_space", |b| {
        b.iter(|| css_to_color(black_box("  #ff0000")))
    });

    group.bench_function("trailing_space", |b| {
        b.iter(|| css_to_color(black_box("#ff0000  ")))
    });

    group.bench_function("both_spaces", |b| {
        b.iter(|| css_to_color(black_box("  #ff0000  ")))
    });

    group.bench_function("tabs_and_newlines", |b| {
        b.iter(|| css_to_color(black_box("\t #ff0000 \n")))
    });

    group.finish();
}

/// Benchmark invalid color handling (failure path)
fn bench_invalid_colors(c: &mut Criterion) {
    let mut group = c.benchmark_group("color_parsing/invalid");

    // These should all return None
    group.bench_function("invalid_hex_chars", |b| {
        b.iter(|| css_to_color(black_box("#gg0000")))
    });

    group.bench_function("invalid_name", |b| {
        b.iter(|| css_to_color(black_box("notacolor")))
    });

    group.bench_function("invalid_length", |b| {
        b.iter(|| css_to_color(black_box("#12")))
    });

    group.bench_function("hash_only", |b| {
        b.iter(|| css_to_color(black_box("#")))
    });

    group.bench_function("empty_string", |b| {
        b.iter(|| css_to_color(black_box("")))
    });

    group.bench_function("malformed_rgb", |b| {
        b.iter(|| css_to_color(black_box("rgb(256, 0, 0)")))
    });

    group.finish();
}

/// Benchmark case variations
fn bench_case_variations(c: &mut Criterion) {
    let mut group = c.benchmark_group("color_parsing/case");

    group.bench_function("lowercase", |b| {
        b.iter(|| css_to_color(black_box("#aabbcc")))
    });

    group.bench_function("uppercase", |b| {
        b.iter(|| css_to_color(black_box("#AABBCC")))
    });

    group.bench_function("mixed_case", |b| {
        b.iter(|| css_to_color(black_box("#AaBbCc")))
    });

    group.finish();
}

// =============================================================================
// THROUGHPUT BENCHMARKS
// =============================================================================

/// Measure raw throughput of fast path parsing
fn bench_throughput_fast_path(c: &mut Criterion) {
    let mut group = c.benchmark_group("color_parsing/throughput");

    // Measure colors parsed per second
    group.throughput(Throughput::Elements(1000));

    group.bench_function("1000_hex_6_digit", |b| {
        let colors: Vec<_> = (0..1000)
            .map(|i| format!("#{:02x}{:02x}{:02x}", i % 256, (i * 7) % 256, (i * 13) % 256))
            .collect();

        b.iter(|| {
            for color in colors.iter() {
                black_box(css_to_color(black_box(color)));
            }
        })
    });

    group.bench_function("1000_hex_3_digit", |b| {
        let colors: Vec<_> = (0..1000)
            .map(|i| format!("#{:x}{:x}{:x}", i % 16, (i * 7) % 16, (i * 13) % 16))
            .collect();

        b.iter(|| {
            for color in colors.iter() {
                black_box(css_to_color(black_box(color)));
            }
        })
    });

    group.finish();
}

/// Measure raw throughput of fallback parsing
fn bench_throughput_fallback(c: &mut Criterion) {
    let mut group = c.benchmark_group("color_parsing/throughput");

    group.throughput(Throughput::Elements(1000));

    group.bench_function("1000_rgb_function", |b| {
        let colors: Vec<_> = (0..1000)
            .map(|i| format!("rgb({}, {}, {})", i % 256, (i * 7) % 256, (i * 13) % 256))
            .collect();

        b.iter(|| {
            for color in colors.iter() {
                black_box(css_to_color(black_box(color)));
            }
        })
    });

    group.bench_function("1000_named_colors", |b| {
        let names = [
            "red", "green", "blue", "coral", "crimson", "cyan", "gold",
            "gray", "lime", "navy", "olive", "orange", "pink", "plum",
            "purple", "salmon", "tan", "teal", "violet", "wheat",
        ];
        let colors: Vec<_> = (0..1000)
            .map(|i| names[i % names.len()])
            .collect();

        b.iter(|| {
            for color in colors.iter() {
                black_box(css_to_color(black_box(*color)));
            }
        })
    });

    group.finish();
}

// =============================================================================
// BENCHMARK GROUPS
// =============================================================================

criterion_group!(
    individual_formats,
    bench_hex_3_digit,
    bench_hex_4_digit,
    bench_hex_6_digit,
    bench_hex_8_digit,
    bench_named_colors,
    bench_rgb_function,
    bench_rgba_function,
    bench_hsl_function,
    bench_hsla_function,
);

criterion_group!(
    batch_parsing,
    bench_batch_hex_100,
    bench_batch_named_100,
    bench_batch_rgb_100,
    bench_batch_mixed_100,
);

criterion_group!(
    comparison,
    bench_fast_path_vs_fallback,
);

criterion_group!(
    edge_cases,
    bench_whitespace_handling,
    bench_invalid_colors,
    bench_case_variations,
);

criterion_group!(
    throughput,
    bench_throughput_fast_path,
    bench_throughput_fallback,
);

criterion_main!(
    individual_formats,
    batch_parsing,
    comparison,
    edge_cases,
    throughput,
);
