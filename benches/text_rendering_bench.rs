//! Comprehensive benchmarks for text rendering operations
//!
//! This benchmark suite tests the performance of text rendering APIs including:
//! - fill_text() with varying string lengths
//! - stroke_text() variations
//! - measure_text() with cache hit/miss scenarios
//! - Font size impact on rendering performance
//! - Different font family performance
//! - Unicode and emoji text handling
//!
//! Run with: cargo bench --bench text_rendering_bench
//!
//! Key observations to look for:
//! - Cache effectiveness: repeated measure_text calls should be faster
//! - String length scaling: how does performance degrade with longer text?
//! - Font complexity: does font family significantly impact rendering time?
//! - Unicode overhead: is there measurable cost for non-ASCII text?

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId, Throughput};
use skia_graphics_rs::{Canvas, Context2D};
use skia_graphics_rs::typography::{clear_metrics_cache, metrics_cache_len};

// =============================================================================
// TEST STRINGS
// =============================================================================

/// Short text for baseline measurements (5 characters)
const SHORT_TEXT: &str = "Hello";

/// Medium text for typical use case (50 characters)
const MEDIUM_TEXT: &str = "The quick brown fox jumps over the lazy dog fast!";

/// Long text for stress testing (500+ characters)
const LONG_TEXT: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit. \
    Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad \
    minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea \
    commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit \
    esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat \
    non proident, sunt in culpa qui officia deserunt mollit anim id est laborum.";

/// Unicode text with various scripts
const UNICODE_TEXT: &str = "Hello \u{4e2d}\u{6587} \u{0420}\u{0443}\u{0441}\u{0441}\u{043a}\u{0438}\u{0439} \u{65e5}\u{672c}\u{8a9e}";

/// Emoji-heavy text for testing glyph substitution performance
const EMOJI_TEXT: &str = "\u{1F600}\u{1F601}\u{1F602}\u{1F603}\u{1F604}\u{1F605}\u{1F606}\u{1F607}\u{1F608}\u{1F609}";

/// Mixed content: ASCII, unicode, and emoji
const MIXED_TEXT: &str = "Hello World! \u{4e2d}\u{6587}\u{6d4b}\u{8bd5} \u{1F600}\u{1F3E0}";

// =============================================================================
// HELPER FUNCTIONS
// =============================================================================

/// Create a canvas with the specified dimensions and return its context.
///
/// Uses unsafe pointer cast to work around borrow checker limitations in
/// benchmark iterations. The Canvas must outlive the context reference.
fn setup_canvas(width: f32, height: f32) -> (Canvas, &'static mut Context2D) {
    let mut canvas = Canvas::new(width, height).expect("Failed to create canvas");
    let ctx = canvas.get_context_2d();
    let ctx_ptr = ctx as *mut Context2D;
    // SAFETY: The canvas is kept alive in the tuple, and the benchmark
    // iteration will not move the canvas while ctx is in use.
    (canvas, unsafe { &mut *ctx_ptr })
}

/// Generate unique text strings for cache miss testing
fn generate_unique_texts(count: usize) -> Vec<String> {
    (0..count)
        .map(|i| format!("Unique text string number {} for cache miss testing", i))
        .collect()
}

// =============================================================================
// FILL_TEXT BENCHMARKS
// =============================================================================

/// Benchmark fill_text with varying string lengths
fn bench_fill_text_string_length(c: &mut Criterion) {
    let mut group = c.benchmark_group("fill_text/string_length");

    // Short text (5 chars)
    group.throughput(Throughput::Bytes(SHORT_TEXT.len() as u64));
    group.bench_function("short_5chars", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        ctx.set_fill_style_string("black");

        b.iter(|| {
            ctx.fill_text(black_box(SHORT_TEXT), black_box(50.0), black_box(100.0), None);
        });
    });

    // Medium text (50 chars)
    group.throughput(Throughput::Bytes(MEDIUM_TEXT.len() as u64));
    group.bench_function("medium_50chars", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        ctx.set_fill_style_string("black");

        b.iter(|| {
            ctx.fill_text(black_box(MEDIUM_TEXT), black_box(50.0), black_box(100.0), None);
        });
    });

    // Long text (500+ chars)
    group.throughput(Throughput::Bytes(LONG_TEXT.len() as u64));
    group.bench_function("long_500chars", |b| {
        let (_canvas, ctx) = setup_canvas(2000.0, 500.0);
        ctx.set_font_string("24px sans-serif");
        ctx.set_fill_style_string("black");

        b.iter(|| {
            ctx.fill_text(black_box(LONG_TEXT), black_box(50.0), black_box(100.0), None);
        });
    });

    group.finish();
}

/// Benchmark fill_text with max_width constraint
fn bench_fill_text_with_max_width(c: &mut Criterion) {
    let mut group = c.benchmark_group("fill_text/max_width");

    // No max width (unconstrained)
    group.bench_function("unconstrained", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("24px sans-serif");

        b.iter(|| {
            ctx.fill_text(black_box(MEDIUM_TEXT), black_box(50.0), black_box(100.0), None);
        });
    });

    // Narrow max width (forces text scaling)
    group.bench_function("narrow_200px", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("24px sans-serif");

        b.iter(|| {
            ctx.fill_text(black_box(MEDIUM_TEXT), black_box(50.0), black_box(100.0), Some(200.0));
        });
    });

    // Very narrow (extreme scaling)
    group.bench_function("very_narrow_50px", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("24px sans-serif");

        b.iter(|| {
            ctx.fill_text(black_box(MEDIUM_TEXT), black_box(50.0), black_box(100.0), Some(50.0));
        });
    });

    group.finish();
}

// =============================================================================
// STROKE_TEXT BENCHMARKS
// =============================================================================

/// Benchmark stroke_text with varying string lengths
fn bench_stroke_text_string_length(c: &mut Criterion) {
    let mut group = c.benchmark_group("stroke_text/string_length");

    // Short text
    group.throughput(Throughput::Bytes(SHORT_TEXT.len() as u64));
    group.bench_function("short_5chars", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        ctx.set_stroke_style_string("black");

        b.iter(|| {
            ctx.stroke_text(black_box(SHORT_TEXT), black_box(50.0), black_box(100.0), None);
        });
    });

    // Medium text
    group.throughput(Throughput::Bytes(MEDIUM_TEXT.len() as u64));
    group.bench_function("medium_50chars", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        ctx.set_stroke_style_string("black");

        b.iter(|| {
            ctx.stroke_text(black_box(MEDIUM_TEXT), black_box(50.0), black_box(100.0), None);
        });
    });

    // Long text
    group.throughput(Throughput::Bytes(LONG_TEXT.len() as u64));
    group.bench_function("long_500chars", |b| {
        let (_canvas, ctx) = setup_canvas(2000.0, 500.0);
        ctx.set_font_string("24px sans-serif");
        ctx.set_stroke_style_string("black");

        b.iter(|| {
            ctx.stroke_text(black_box(LONG_TEXT), black_box(50.0), black_box(100.0), None);
        });
    });

    group.finish();
}

/// Benchmark stroke_text with varying line widths
fn bench_stroke_text_line_width(c: &mut Criterion) {
    let mut group = c.benchmark_group("stroke_text/line_width");

    for line_width in [1.0, 2.0, 5.0, 10.0].iter() {
        group.bench_with_input(
            BenchmarkId::new("width", line_width),
            line_width,
            |b, &width| {
                let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
                ctx.set_font_string("48px sans-serif");
                ctx.set_stroke_style_string("black");
                ctx.set_line_width(width);

                b.iter(|| {
                    ctx.stroke_text(black_box(SHORT_TEXT), black_box(50.0), black_box(100.0), None);
                });
            },
        );
    }

    group.finish();
}

// =============================================================================
// MEASURE_TEXT BENCHMARKS
// =============================================================================

/// Benchmark measure_text first call (cold cache)
fn bench_measure_text_cold_cache(c: &mut Criterion) {
    let mut group = c.benchmark_group("measure_text/cold_cache");

    group.bench_function("first_call", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        let mut counter = 0u64;

        b.iter(|| {
            // Clear cache before each measurement to ensure cold cache
            clear_metrics_cache();
            // Generate unique text to avoid any caching
            let unique_text = format!("Unique measurement text {}", counter);
            counter += 1;
            ctx.measure_text(black_box(&unique_text), None)
        });
    });

    group.finish();
}

/// Benchmark measure_text repeated calls (cache hit scenario)
fn bench_measure_text_cache_hit(c: &mut Criterion) {
    let mut group = c.benchmark_group("measure_text/cache_hit");

    // Warm cache with repeated same text
    group.bench_function("repeated_same_text", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        clear_metrics_cache();

        // Pre-warm the cache with one call
        let _ = ctx.measure_text(MEDIUM_TEXT, None);

        b.iter(|| {
            ctx.measure_text(black_box(MEDIUM_TEXT), None)
        });
    });

    // Verify cache is being used
    group.bench_function("verify_cache_populated", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        clear_metrics_cache();

        b.iter(|| {
            // First call (cache miss)
            let _ = ctx.measure_text(black_box(SHORT_TEXT), None);
            // Verify cache has entry
            let cache_len = metrics_cache_len();
            assert!(cache_len >= 1, "Cache should have at least one entry");
            cache_len
        });
    });

    group.finish();
}

/// Benchmark measure_text with different texts (cache miss scenario)
fn bench_measure_text_cache_miss(c: &mut Criterion) {
    let mut group = c.benchmark_group("measure_text/cache_miss");

    // Generate 100 unique texts
    let unique_texts = generate_unique_texts(100);

    group.bench_function("sequential_unique_texts", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        let mut idx = 0;

        b.iter(|| {
            clear_metrics_cache();
            let text = &unique_texts[idx % unique_texts.len()];
            idx += 1;
            ctx.measure_text(black_box(text), None)
        });
    });

    // Test cache eviction (64 entry limit)
    group.bench_function("cache_eviction_stress", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        let mut idx = 0;

        // Don't clear cache - let it fill and evict
        clear_metrics_cache();

        b.iter(|| {
            let text = &unique_texts[idx % unique_texts.len()];
            idx += 1;
            ctx.measure_text(black_box(text), None)
        });
    });

    group.finish();
}

/// Benchmark measure_text with varying string lengths
fn bench_measure_text_string_length(c: &mut Criterion) {
    let mut group = c.benchmark_group("measure_text/string_length");

    // Short text
    group.throughput(Throughput::Bytes(SHORT_TEXT.len() as u64));
    group.bench_function("short_5chars", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("24px sans-serif");

        b.iter(|| {
            clear_metrics_cache();
            ctx.measure_text(black_box(SHORT_TEXT), None)
        });
    });

    // Medium text
    group.throughput(Throughput::Bytes(MEDIUM_TEXT.len() as u64));
    group.bench_function("medium_50chars", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("24px sans-serif");

        b.iter(|| {
            clear_metrics_cache();
            ctx.measure_text(black_box(MEDIUM_TEXT), None)
        });
    });

    // Long text
    group.throughput(Throughput::Bytes(LONG_TEXT.len() as u64));
    group.bench_function("long_500chars", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("24px sans-serif");

        b.iter(|| {
            clear_metrics_cache();
            ctx.measure_text(black_box(LONG_TEXT), None)
        });
    });

    group.finish();
}

// =============================================================================
// FONT SIZE BENCHMARKS
// =============================================================================

/// Benchmark text rendering with different font sizes
fn bench_font_size_impact(c: &mut Criterion) {
    let mut group = c.benchmark_group("font_size/fill_text");

    for size in [10.0, 16.0, 24.0, 48.0, 72.0, 144.0].iter() {
        group.bench_with_input(
            BenchmarkId::new("size_px", size),
            size,
            |b, &font_size| {
                let (_canvas, ctx) = setup_canvas(2000.0, 500.0);
                ctx.set_font_string(&format!("{}px sans-serif", font_size));
                ctx.set_fill_style_string("black");

                b.iter(|| {
                    ctx.fill_text(black_box(MEDIUM_TEXT), black_box(50.0), black_box(200.0), None);
                });
            },
        );
    }

    group.finish();
}

/// Benchmark measure_text with different font sizes
fn bench_font_size_measure(c: &mut Criterion) {
    let mut group = c.benchmark_group("font_size/measure_text");

    for size in [10.0, 24.0, 48.0, 144.0].iter() {
        group.bench_with_input(
            BenchmarkId::new("size_px", size),
            size,
            |b, &font_size| {
                let (_canvas, ctx) = setup_canvas(2000.0, 500.0);
                ctx.set_font_string(&format!("{}px sans-serif", font_size));

                b.iter(|| {
                    clear_metrics_cache();
                    ctx.measure_text(black_box(MEDIUM_TEXT), None)
                });
            },
        );
    }

    group.finish();
}

// =============================================================================
// FONT FAMILY BENCHMARKS
// =============================================================================

/// Benchmark text rendering with different font families
fn bench_font_family_fill_text(c: &mut Criterion) {
    let mut group = c.benchmark_group("font_family/fill_text");

    // Common system fonts
    let font_families = [
        "24px sans-serif",
        "24px serif",
        "24px monospace",
        "24px 'Arial'",
        "24px 'Times New Roman'",
        "24px 'Courier New'",
    ];

    for font in font_families.iter() {
        let family_name = font.split_whitespace().last().unwrap_or("unknown");
        group.bench_function(family_name, |b| {
            let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
            ctx.set_font_string(font);
            ctx.set_fill_style_string("black");

            b.iter(|| {
                ctx.fill_text(black_box(MEDIUM_TEXT), black_box(50.0), black_box(100.0), None);
            });
        });
    }

    group.finish();
}

/// Benchmark font family switching overhead
fn bench_font_family_switching(c: &mut Criterion) {
    let mut group = c.benchmark_group("font_family/switching");

    let fonts = [
        "24px sans-serif",
        "24px serif",
        "24px monospace",
    ];

    group.bench_function("rapid_switch", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        let mut idx = 0;

        b.iter(|| {
            ctx.set_font_string(fonts[idx % fonts.len()]);
            ctx.fill_text(black_box(SHORT_TEXT), black_box(50.0), black_box(100.0), None);
            idx += 1;
        });
    });

    group.bench_function("same_font_repeated", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("24px sans-serif");

        b.iter(|| {
            ctx.fill_text(black_box(SHORT_TEXT), black_box(50.0), black_box(100.0), None);
        });
    });

    group.finish();
}

// =============================================================================
// UNICODE AND EMOJI BENCHMARKS
// =============================================================================

/// Benchmark text rendering with unicode characters
fn bench_unicode_text(c: &mut Criterion) {
    let mut group = c.benchmark_group("unicode/fill_text");

    // ASCII only (baseline)
    group.bench_function("ascii_only", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        ctx.set_fill_style_string("black");

        b.iter(|| {
            ctx.fill_text(black_box(SHORT_TEXT), black_box(50.0), black_box(100.0), None);
        });
    });

    // Unicode multi-script text
    group.bench_function("multi_script", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        ctx.set_fill_style_string("black");

        b.iter(|| {
            ctx.fill_text(black_box(UNICODE_TEXT), black_box(50.0), black_box(100.0), None);
        });
    });

    // Emoji text
    group.bench_function("emoji", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        ctx.set_fill_style_string("black");

        b.iter(|| {
            ctx.fill_text(black_box(EMOJI_TEXT), black_box(50.0), black_box(100.0), None);
        });
    });

    // Mixed ASCII, unicode, and emoji
    group.bench_function("mixed_content", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        ctx.set_fill_style_string("black");

        b.iter(|| {
            ctx.fill_text(black_box(MIXED_TEXT), black_box(50.0), black_box(100.0), None);
        });
    });

    group.finish();
}

/// Benchmark measure_text with unicode characters
fn bench_unicode_measure(c: &mut Criterion) {
    let mut group = c.benchmark_group("unicode/measure_text");

    // ASCII only (baseline)
    group.bench_function("ascii_only", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("24px sans-serif");

        b.iter(|| {
            clear_metrics_cache();
            ctx.measure_text(black_box(SHORT_TEXT), None)
        });
    });

    // Unicode multi-script text
    group.bench_function("multi_script", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("24px sans-serif");

        b.iter(|| {
            clear_metrics_cache();
            ctx.measure_text(black_box(UNICODE_TEXT), None)
        });
    });

    // Emoji text
    group.bench_function("emoji", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("24px sans-serif");

        b.iter(|| {
            clear_metrics_cache();
            ctx.measure_text(black_box(EMOJI_TEXT), None)
        });
    });

    group.finish();
}

// =============================================================================
// TEXT STYLE BENCHMARKS
// =============================================================================

/// Benchmark text with different style combinations
fn bench_text_styles(c: &mut Criterion) {
    let mut group = c.benchmark_group("text_styles");

    // Normal weight
    group.bench_function("normal", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("24px sans-serif");

        b.iter(|| {
            ctx.fill_text(black_box(MEDIUM_TEXT), black_box(50.0), black_box(100.0), None);
        });
    });

    // Bold weight
    group.bench_function("bold", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("bold 24px sans-serif");

        b.iter(|| {
            ctx.fill_text(black_box(MEDIUM_TEXT), black_box(50.0), black_box(100.0), None);
        });
    });

    // Italic style
    group.bench_function("italic", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("italic 24px sans-serif");

        b.iter(|| {
            ctx.fill_text(black_box(MEDIUM_TEXT), black_box(50.0), black_box(100.0), None);
        });
    });

    // Bold italic
    group.bench_function("bold_italic", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("bold italic 24px sans-serif");

        b.iter(|| {
            ctx.fill_text(black_box(MEDIUM_TEXT), black_box(50.0), black_box(100.0), None);
        });
    });

    group.finish();
}

// =============================================================================
// TEXT ALIGNMENT AND BASELINE BENCHMARKS
// =============================================================================

/// Benchmark text with different alignment settings
fn bench_text_alignment(c: &mut Criterion) {
    let mut group = c.benchmark_group("text_alignment");

    let alignments = ["left", "center", "right", "start", "end"];

    for align in alignments.iter() {
        group.bench_function(*align, |b| {
            let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
            ctx.set_font_string("24px sans-serif");
            ctx.set_text_align_string(*align);

            b.iter(|| {
                ctx.fill_text(black_box(MEDIUM_TEXT), black_box(500.0), black_box(100.0), None);
            });
        });
    }

    group.finish();
}

/// Benchmark text with different baseline settings
fn bench_text_baseline(c: &mut Criterion) {
    let mut group = c.benchmark_group("text_baseline");

    let baselines = ["top", "hanging", "middle", "alphabetic", "ideographic", "bottom"];

    for baseline in baselines.iter() {
        group.bench_function(*baseline, |b| {
            let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
            ctx.set_font_string("24px sans-serif");
            ctx.set_text_baseline_string(*baseline);

            b.iter(|| {
                ctx.fill_text(black_box(MEDIUM_TEXT), black_box(50.0), black_box(100.0), None);
            });
        });
    }

    group.finish();
}

// =============================================================================
// BATCH TEXT OPERATIONS
// =============================================================================

/// Benchmark rendering multiple text items
fn bench_batch_text_rendering(c: &mut Criterion) {
    let mut group = c.benchmark_group("batch_rendering");

    // Single text item (baseline)
    group.throughput(Throughput::Elements(1));
    group.bench_function("single_item", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
        ctx.set_font_string("16px sans-serif");
        ctx.set_fill_style_string("black");

        b.iter(|| {
            ctx.fill_text(black_box(SHORT_TEXT), black_box(50.0), black_box(50.0), None);
        });
    });

    // 10 text items
    group.throughput(Throughput::Elements(10));
    group.bench_function("10_items", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
        ctx.set_font_string("16px sans-serif");
        ctx.set_fill_style_string("black");

        b.iter(|| {
            for i in 0..10 {
                let y = 50.0 + (i as f32) * 30.0;
                ctx.fill_text(black_box(SHORT_TEXT), black_box(50.0), black_box(y), None);
            }
        });
    });

    // 100 text items
    group.throughput(Throughput::Elements(100));
    group.bench_function("100_items", |b| {
        let (_canvas, ctx) = setup_canvas(2000.0, 4000.0);
        ctx.set_font_string("16px sans-serif");
        ctx.set_fill_style_string("black");

        b.iter(|| {
            for i in 0..100 {
                let y = 20.0 + (i as f32) * 35.0;
                ctx.fill_text(black_box(SHORT_TEXT), black_box(50.0), black_box(y), None);
            }
        });
    });

    group.finish();
}

// =============================================================================
// FILL VS STROKE COMPARISON
// =============================================================================

/// Compare fill_text vs stroke_text performance
fn bench_fill_vs_stroke(c: &mut Criterion) {
    let mut group = c.benchmark_group("fill_vs_stroke");

    // Fill text
    group.bench_function("fill_text", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("48px sans-serif");
        ctx.set_fill_style_string("black");

        b.iter(|| {
            ctx.fill_text(black_box(MEDIUM_TEXT), black_box(50.0), black_box(100.0), None);
        });
    });

    // Stroke text
    group.bench_function("stroke_text", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("48px sans-serif");
        ctx.set_stroke_style_string("black");
        ctx.set_line_width(2.0);

        b.iter(|| {
            ctx.stroke_text(black_box(MEDIUM_TEXT), black_box(50.0), black_box(100.0), None);
        });
    });

    // Both fill and stroke on same text
    group.bench_function("fill_and_stroke", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 200.0);
        ctx.set_font_string("48px sans-serif");
        ctx.set_fill_style_string("black");
        ctx.set_stroke_style_string("red");
        ctx.set_line_width(1.0);

        b.iter(|| {
            ctx.fill_text(black_box(MEDIUM_TEXT), black_box(50.0), black_box(100.0), None);
            ctx.stroke_text(black_box(MEDIUM_TEXT), black_box(50.0), black_box(100.0), None);
        });
    });

    group.finish();
}

// =============================================================================
// CRITERION CONFIGURATION
// =============================================================================

criterion_group!(
    text_length_benches,
    bench_fill_text_string_length,
    bench_fill_text_with_max_width,
    bench_stroke_text_string_length,
    bench_stroke_text_line_width,
);

criterion_group!(
    measure_text_benches,
    bench_measure_text_cold_cache,
    bench_measure_text_cache_hit,
    bench_measure_text_cache_miss,
    bench_measure_text_string_length,
);

criterion_group!(
    font_benches,
    bench_font_size_impact,
    bench_font_size_measure,
    bench_font_family_fill_text,
    bench_font_family_switching,
);

criterion_group!(
    unicode_benches,
    bench_unicode_text,
    bench_unicode_measure,
);

criterion_group!(
    style_benches,
    bench_text_styles,
    bench_text_alignment,
    bench_text_baseline,
);

criterion_group!(
    comparative_benches,
    bench_batch_text_rendering,
    bench_fill_vs_stroke,
);

criterion_main!(
    text_length_benches,
    measure_text_benches,
    font_benches,
    unicode_benches,
    style_benches,
    comparative_benches,
);
