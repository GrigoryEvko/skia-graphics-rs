//! Comprehensive benchmarks for typography operations
//!
//! This benchmark suite tests the performance of typography-specific operations:
//! - Typesetter creation and layout
//! - Text metrics computation with cache effectiveness demonstration
//! - UTF-16 range conversion for Unicode handling
//! - Font style parsing functions (to_slant, to_width, etc.)
//!
//! Run with: cargo bench --bench typography_bench
//!
//! Key observations to look for:
//! - Cache effectiveness: metrics() cache hits should be 5-10x faster than misses
//! - UTF-16 conversion: Unicode text should show overhead vs ASCII
//! - Parsing functions: eq_ignore_ascii_case should be fast

use criterion::{black_box, criterion_group, criterion_main, Criterion, Throughput};
use skia_graphics_rs::{Canvas, Context2D};
use skia_graphics_rs::typography::{
    clear_metrics_cache, metrics_cache_len, utf16_range,
    to_slant, from_slant, to_width, from_width,
    to_text_align, from_text_align, to_text_baseline, from_text_baseline,
    Typesetter, Baseline,
};
use skia_safe::Paint;

// =============================================================================
// TEST DATA
// =============================================================================

/// Short ASCII text for baseline measurements
const ASCII_SHORT: &str = "Hello";

/// Medium ASCII text (50 chars)
const ASCII_MEDIUM: &str = "The quick brown fox jumps over the lazy dog fast!";

/// Long ASCII text for stress testing
const ASCII_LONG: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit. \
    Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad \
    minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea \
    commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit \
    esse cillum dolore eu fugiat nulla pariatur.";

/// Multi-line text for layout testing
const MULTILINE_TEXT: &str = "Line one of the text.\nLine two with more content.\n\
    Line three is the longest line with extra words.\nFinal line.";

/// Unicode text with CJK characters (3 bytes per char in UTF-8, 1 unit in UTF-16)
const UNICODE_CJK: &str = "\u{4e2d}\u{6587}\u{6d4b}\u{8bd5}\u{6587}\u{672c}"; // 中文测试文本

/// Unicode text with Cyrillic
const UNICODE_CYRILLIC: &str = "\u{041f}\u{0440}\u{0438}\u{0432}\u{0435}\u{0442} \u{043c}\u{0438}\u{0440}"; // Привет мир

/// Mixed ASCII and Unicode
const MIXED_TEXT: &str = "Hello \u{4e2d}\u{6587} World \u{041f}\u{0440}\u{0438}\u{0432}\u{0435}\u{0442}";

/// Emoji text (4 bytes per char in UTF-8, 2 units in UTF-16 for supplementary plane)
const EMOJI_TEXT: &str = "\u{1F600}\u{1F601}\u{1F602}\u{1F603}\u{1F604}";

// =============================================================================
// HELPER FUNCTIONS
// =============================================================================

/// Create a canvas and return mutable context reference.
///
/// Uses pointer cast to work around borrow checker in benchmark iterations.
/// The Canvas must outlive the returned context reference.
fn setup_canvas(width: f32, height: f32) -> (Canvas, &'static mut Context2D) {
    let mut canvas = Canvas::new(width, height).expect("Failed to create canvas");
    let ctx = canvas.get_context_2d();
    let ctx_ptr = ctx as *mut Context2D;
    // SAFETY: Canvas is kept alive in tuple, benchmark does not move it.
    (canvas, unsafe { &mut *ctx_ptr })
}

/// Generate unique text strings for cache miss testing
fn generate_unique_texts(count: usize) -> Vec<String> {
    (0..count)
        .map(|i| format!("Unique measurement text #{} for cache testing", i))
        .collect()
}

// =============================================================================
// TYPESETTER CREATION BENCHMARKS
// =============================================================================

/// Benchmark Typesetter::new() creation with default state
fn bench_typesetter_new(c: &mut Criterion) {
    let mut group = c.benchmark_group("typesetter/new");

    // Short text
    group.bench_function("short_text", |b| {
        let (_canvas, ctx) = setup_canvas(800.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        let state = ctx.get_state();

        b.iter(|| {
            Typesetter::new(black_box(state), black_box(ASCII_SHORT), None)
        });
    });

    // Medium text
    group.bench_function("medium_text", |b| {
        let (_canvas, ctx) = setup_canvas(800.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        let state = ctx.get_state();

        b.iter(|| {
            Typesetter::new(black_box(state), black_box(ASCII_MEDIUM), None)
        });
    });

    // Text with newlines (triggers Cow::Owned allocation when text_wrap is false)
    group.bench_function("multiline_no_wrap", |b| {
        let (_canvas, ctx) = setup_canvas(800.0, 400.0);
        ctx.set_font_string("24px sans-serif");
        ctx.set_text_wrap(false);
        let state = ctx.get_state();

        b.iter(|| {
            Typesetter::new(black_box(state), black_box(MULTILINE_TEXT), None)
        });
    });

    // Text with newlines (no allocation when text_wrap is true)
    group.bench_function("multiline_with_wrap", |b| {
        let (_canvas, ctx) = setup_canvas(800.0, 400.0);
        ctx.set_font_string("24px sans-serif");
        ctx.set_text_wrap(true);
        let state = ctx.get_state();

        b.iter(|| {
            Typesetter::new(black_box(state), black_box(MULTILINE_TEXT), None)
        });
    });

    // With width constraint
    group.bench_function("with_width_constraint", |b| {
        let (_canvas, ctx) = setup_canvas(800.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        let state = ctx.get_state();

        b.iter(|| {
            Typesetter::new(black_box(state), black_box(ASCII_MEDIUM), Some(400.0))
        });
    });

    group.finish();
}

// =============================================================================
// LAYOUT BENCHMARKS
// =============================================================================

/// Benchmark Typesetter::layout() for simple text
fn bench_typesetter_layout_simple(c: &mut Criterion) {
    let mut group = c.benchmark_group("typesetter/layout_simple");

    // Short text
    group.bench_function("short_5chars", |b| {
        let (_canvas, ctx) = setup_canvas(800.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        let state = ctx.get_state();
        let typesetter = Typesetter::new(state, ASCII_SHORT, None);
        let paint = Paint::default();

        b.iter(|| {
            typesetter.layout(black_box(&paint))
        });
    });

    // Medium text
    group.bench_function("medium_50chars", |b| {
        let (_canvas, ctx) = setup_canvas(800.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        let state = ctx.get_state();
        let typesetter = Typesetter::new(state, ASCII_MEDIUM, None);
        let paint = Paint::default();

        b.iter(|| {
            typesetter.layout(black_box(&paint))
        });
    });

    // Long text
    group.bench_function("long_400chars", |b| {
        let (_canvas, ctx) = setup_canvas(2000.0, 400.0);
        ctx.set_font_string("24px sans-serif");
        let state = ctx.get_state();
        let typesetter = Typesetter::new(state, ASCII_LONG, None);
        let paint = Paint::default();

        b.iter(|| {
            typesetter.layout(black_box(&paint))
        });
    });

    group.finish();
}

/// Benchmark Typesetter::layout() for complex text (multiline, unicode)
fn bench_typesetter_layout_complex(c: &mut Criterion) {
    let mut group = c.benchmark_group("typesetter/layout_complex");

    // Multi-line text with wrapping
    group.bench_function("multiline_wrapped", |b| {
        let (_canvas, ctx) = setup_canvas(300.0, 400.0);
        ctx.set_font_string("24px sans-serif");
        ctx.set_text_wrap(true);
        let state = ctx.get_state();
        let typesetter = Typesetter::new(state, MULTILINE_TEXT, Some(250.0));
        let paint = Paint::default();

        b.iter(|| {
            typesetter.layout(black_box(&paint))
        });
    });

    // Unicode CJK text
    group.bench_function("unicode_cjk", |b| {
        let (_canvas, ctx) = setup_canvas(800.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        let state = ctx.get_state();
        let typesetter = Typesetter::new(state, UNICODE_CJK, None);
        let paint = Paint::default();

        b.iter(|| {
            typesetter.layout(black_box(&paint))
        });
    });

    // Unicode Cyrillic text
    group.bench_function("unicode_cyrillic", |b| {
        let (_canvas, ctx) = setup_canvas(800.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        let state = ctx.get_state();
        let typesetter = Typesetter::new(state, UNICODE_CYRILLIC, None);
        let paint = Paint::default();

        b.iter(|| {
            typesetter.layout(black_box(&paint))
        });
    });

    // Mixed ASCII and Unicode
    group.bench_function("mixed_scripts", |b| {
        let (_canvas, ctx) = setup_canvas(800.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        let state = ctx.get_state();
        let typesetter = Typesetter::new(state, MIXED_TEXT, None);
        let paint = Paint::default();

        b.iter(|| {
            typesetter.layout(black_box(&paint))
        });
    });

    // Emoji text (supplementary plane characters)
    group.bench_function("emoji", |b| {
        let (_canvas, ctx) = setup_canvas(800.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        let state = ctx.get_state();
        let typesetter = Typesetter::new(state, EMOJI_TEXT, None);
        let paint = Paint::default();

        b.iter(|| {
            typesetter.layout(black_box(&paint))
        });
    });

    group.finish();
}

// =============================================================================
// METRICS CACHING BENCHMARKS - DEMONSTRATE CACHE EFFECTIVENESS
// =============================================================================

/// Benchmark metrics() first call (cache miss) - establishes baseline
fn bench_metrics_cache_miss(c: &mut Criterion) {
    let mut group = c.benchmark_group("metrics/cache_miss");

    group.bench_function("first_call_unique_text", |b| {
        let (_canvas, ctx) = setup_canvas(800.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        let state = ctx.get_state();
        let mut counter = 0u64;

        b.iter(|| {
            // Clear cache and use unique text to ensure cache miss
            clear_metrics_cache();
            let unique_text = format!("Cache miss test text #{}", counter);
            counter += 1;
            let typesetter = Typesetter::new(state, &unique_text, None);
            typesetter.metrics()
        });
    });

    // Short text cache miss
    group.bench_function("short_text", |b| {
        let (_canvas, ctx) = setup_canvas(800.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        let state = ctx.get_state();
        let typesetter = Typesetter::new(state, ASCII_SHORT, None);

        b.iter(|| {
            clear_metrics_cache();
            typesetter.metrics()
        });
    });

    // Medium text cache miss
    group.bench_function("medium_text", |b| {
        let (_canvas, ctx) = setup_canvas(800.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        let state = ctx.get_state();
        let typesetter = Typesetter::new(state, ASCII_MEDIUM, None);

        b.iter(|| {
            clear_metrics_cache();
            typesetter.metrics()
        });
    });

    // Long text cache miss
    group.bench_function("long_text", |b| {
        let (_canvas, ctx) = setup_canvas(2000.0, 400.0);
        ctx.set_font_string("24px sans-serif");
        let state = ctx.get_state();
        let typesetter = Typesetter::new(state, ASCII_LONG, None);

        b.iter(|| {
            clear_metrics_cache();
            typesetter.metrics()
        });
    });

    group.finish();
}

/// Benchmark metrics() repeated calls (cache hit) - should be 5-10x faster!
fn bench_metrics_cache_hit(c: &mut Criterion) {
    let mut group = c.benchmark_group("metrics/cache_hit");

    // Cache hit for short text
    group.bench_function("short_text_repeated", |b| {
        let (_canvas, ctx) = setup_canvas(800.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        let state = ctx.get_state();
        let typesetter = Typesetter::new(state, ASCII_SHORT, None);

        // Pre-warm cache
        clear_metrics_cache();
        let _ = typesetter.metrics();
        assert!(metrics_cache_len() >= 1, "Cache should have entry after first call");

        b.iter(|| {
            // Repeated call should hit cache
            typesetter.metrics()
        });
    });

    // Cache hit for medium text
    group.bench_function("medium_text_repeated", |b| {
        let (_canvas, ctx) = setup_canvas(800.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        let state = ctx.get_state();
        let typesetter = Typesetter::new(state, ASCII_MEDIUM, None);

        // Pre-warm cache
        clear_metrics_cache();
        let _ = typesetter.metrics();

        b.iter(|| {
            typesetter.metrics()
        });
    });

    // Cache hit for long text
    group.bench_function("long_text_repeated", |b| {
        let (_canvas, ctx) = setup_canvas(2000.0, 400.0);
        ctx.set_font_string("24px sans-serif");
        let state = ctx.get_state();
        let typesetter = Typesetter::new(state, ASCII_LONG, None);

        // Pre-warm cache
        clear_metrics_cache();
        let _ = typesetter.metrics();

        b.iter(|| {
            typesetter.metrics()
        });
    });

    // Verify cache effectiveness with counter
    group.bench_function("verify_cache_populated", |b| {
        let (_canvas, ctx) = setup_canvas(800.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        let state = ctx.get_state();
        let typesetter = Typesetter::new(state, ASCII_SHORT, None);

        clear_metrics_cache();

        b.iter(|| {
            let _ = typesetter.metrics();
            let cache_len = metrics_cache_len();
            assert!(cache_len >= 1, "Cache should have at least one entry");
            cache_len
        });
    });

    group.finish();
}

/// Compare cache hit vs miss directly to demonstrate speedup
fn bench_metrics_cache_comparison(c: &mut Criterion) {
    let mut group = c.benchmark_group("metrics/cache_comparison");

    // 10 repeated calls to same text (should be fast - all cache hits after first)
    group.bench_function("10x_same_text_with_cache", |b| {
        let (_canvas, ctx) = setup_canvas(800.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        let state = ctx.get_state();
        let typesetter = Typesetter::new(state, ASCII_MEDIUM, None);

        clear_metrics_cache();

        b.iter(|| {
            for _ in 0..10 {
                let _ = typesetter.metrics();
            }
        });
    });

    // 10 repeated calls clearing cache each time (slow - all cache misses)
    group.bench_function("10x_same_text_no_cache", |b| {
        let (_canvas, ctx) = setup_canvas(800.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        let state = ctx.get_state();
        let typesetter = Typesetter::new(state, ASCII_MEDIUM, None);

        b.iter(|| {
            for _ in 0..10 {
                clear_metrics_cache();
                let _ = typesetter.metrics();
            }
        });
    });

    group.finish();
}

/// Benchmark metrics() with different texts (cache misses, then hits on revisit)
fn bench_metrics_different_texts(c: &mut Criterion) {
    let mut group = c.benchmark_group("metrics/different_texts");

    let unique_texts = generate_unique_texts(64); // Fill cache exactly

    // Sequential unique texts (all cache misses initially)
    group.bench_function("sequential_unique_64", |b| {
        let (_canvas, ctx) = setup_canvas(800.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        let state = ctx.get_state();

        b.iter(|| {
            clear_metrics_cache();
            for text in &unique_texts {
                let typesetter = Typesetter::new(state, text, None);
                let _ = typesetter.metrics();
            }
        });
    });

    // Cache eviction stress test (more texts than cache size of 64)
    let many_texts = generate_unique_texts(128);

    group.bench_function("cache_eviction_stress_128", |b| {
        let (_canvas, ctx) = setup_canvas(800.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        let state = ctx.get_state();

        clear_metrics_cache();
        let mut idx = 0;

        b.iter(|| {
            let text = &many_texts[idx % many_texts.len()];
            idx += 1;
            let typesetter = Typesetter::new(state, text, None);
            typesetter.metrics()
        });
    });

    // Round-robin through small set (should eventually hit cache)
    let small_set = generate_unique_texts(10);

    group.bench_function("round_robin_10_texts", |b| {
        let (_canvas, ctx) = setup_canvas(800.0, 200.0);
        ctx.set_font_string("24px sans-serif");
        let state = ctx.get_state();

        // Pre-warm cache with all texts
        clear_metrics_cache();
        for text in &small_set {
            let typesetter = Typesetter::new(state, text, None);
            let _ = typesetter.metrics();
        }

        let mut idx = 0;

        b.iter(|| {
            let text = &small_set[idx % small_set.len()];
            idx += 1;
            let typesetter = Typesetter::new(state, text, None);
            typesetter.metrics()
        });
    });

    group.finish();
}

// =============================================================================
// UTF-16 RANGE CONVERSION BENCHMARKS
// =============================================================================

/// Benchmark utf16_range() for ASCII text (1 byte = 1 UTF-16 unit)
fn bench_utf16_range_ascii(c: &mut Criterion) {
    let mut group = c.benchmark_group("utf16_range/ascii");

    // Short ASCII
    group.throughput(Throughput::Bytes(ASCII_SHORT.len() as u64));
    group.bench_function("short_5chars", |b| {
        let range = 0..ASCII_SHORT.len();
        b.iter(|| {
            utf16_range(black_box(ASCII_SHORT), black_box(&range))
        });
    });

    // Medium ASCII
    group.throughput(Throughput::Bytes(ASCII_MEDIUM.len() as u64));
    group.bench_function("medium_50chars", |b| {
        let range = 0..ASCII_MEDIUM.len();
        b.iter(|| {
            utf16_range(black_box(ASCII_MEDIUM), black_box(&range))
        });
    });

    // Long ASCII
    group.throughput(Throughput::Bytes(ASCII_LONG.len() as u64));
    group.bench_function("long_400chars", |b| {
        let range = 0..ASCII_LONG.len();
        b.iter(|| {
            utf16_range(black_box(ASCII_LONG), black_box(&range))
        });
    });

    // Partial range (middle of text)
    group.bench_function("partial_range_middle", |b| {
        let range = 10..40;
        b.iter(|| {
            utf16_range(black_box(ASCII_MEDIUM), black_box(&range))
        });
    });

    // Empty range
    group.bench_function("empty_range", |b| {
        let range = 5..5;
        b.iter(|| {
            utf16_range(black_box(ASCII_MEDIUM), black_box(&range))
        });
    });

    group.finish();
}

/// Benchmark utf16_range() for Unicode text (multi-byte chars)
fn bench_utf16_range_unicode(c: &mut Criterion) {
    let mut group = c.benchmark_group("utf16_range/unicode");

    // CJK text (3 bytes per char in UTF-8, 1 unit in UTF-16)
    group.throughput(Throughput::Bytes(UNICODE_CJK.len() as u64));
    group.bench_function("cjk_full_range", |b| {
        let range = 0..UNICODE_CJK.len();
        b.iter(|| {
            utf16_range(black_box(UNICODE_CJK), black_box(&range))
        });
    });

    // Cyrillic text (2 bytes per char in UTF-8, 1 unit in UTF-16)
    group.throughput(Throughput::Bytes(UNICODE_CYRILLIC.len() as u64));
    group.bench_function("cyrillic_full_range", |b| {
        let range = 0..UNICODE_CYRILLIC.len();
        b.iter(|| {
            utf16_range(black_box(UNICODE_CYRILLIC), black_box(&range))
        });
    });

    // Mixed text
    group.throughput(Throughput::Bytes(MIXED_TEXT.len() as u64));
    group.bench_function("mixed_scripts_full_range", |b| {
        let range = 0..MIXED_TEXT.len();
        b.iter(|| {
            utf16_range(black_box(MIXED_TEXT), black_box(&range))
        });
    });

    // Emoji text (4 bytes per char in UTF-8, 2 units in UTF-16 for supplementary plane)
    group.throughput(Throughput::Bytes(EMOJI_TEXT.len() as u64));
    group.bench_function("emoji_full_range", |b| {
        let range = 0..EMOJI_TEXT.len();
        b.iter(|| {
            utf16_range(black_box(EMOJI_TEXT), black_box(&range))
        });
    });

    // Partial range in mixed text (interesting byte boundaries)
    group.bench_function("mixed_partial_range", |b| {
        // "Hello " is 6 bytes, then CJK chars start
        let range = 0..6; // Just the ASCII part
        b.iter(|| {
            utf16_range(black_box(MIXED_TEXT), black_box(&range))
        });
    });

    group.finish();
}

// =============================================================================
// FONT STYLE PARSING BENCHMARKS
// =============================================================================

/// Benchmark to_slant() and to_width() parsing (eq_ignore_ascii_case)
fn bench_slant_width_parsing(c: &mut Criterion) {
    let mut group = c.benchmark_group("parsing/slant_width");

    // to_slant() benchmarks
    group.bench_function("to_slant_italic", |b| {
        b.iter(|| to_slant(black_box("italic")))
    });

    group.bench_function("to_slant_ITALIC", |b| {
        b.iter(|| to_slant(black_box("ITALIC")))
    });

    group.bench_function("to_slant_oblique", |b| {
        b.iter(|| to_slant(black_box("oblique")))
    });

    group.bench_function("to_slant_normal", |b| {
        b.iter(|| to_slant(black_box("normal")))
    });

    group.bench_function("to_slant_unknown", |b| {
        b.iter(|| to_slant(black_box("something-else")))
    });

    // from_slant() benchmarks
    group.bench_function("from_slant_italic", |b| {
        b.iter(|| from_slant(black_box(skia_safe::font_style::Slant::Italic)))
    });

    // to_width() benchmarks
    group.bench_function("to_width_condensed", |b| {
        b.iter(|| to_width(black_box("condensed")))
    });

    group.bench_function("to_width_CONDENSED", |b| {
        b.iter(|| to_width(black_box("CONDENSED")))
    });

    group.bench_function("to_width_ultra-condensed", |b| {
        b.iter(|| to_width(black_box("ultra-condensed")))
    });

    group.bench_function("to_width_normal", |b| {
        b.iter(|| to_width(black_box("normal")))
    });

    group.bench_function("to_width_expanded", |b| {
        b.iter(|| to_width(black_box("expanded")))
    });

    group.bench_function("to_width_ultra-expanded", |b| {
        b.iter(|| to_width(black_box("ultra-expanded")))
    });

    // from_width() benchmarks
    group.bench_function("from_width_condensed", |b| {
        b.iter(|| from_width(black_box(skia_safe::font_style::Width::CONDENSED)))
    });

    group.finish();
}

/// Benchmark text alignment and baseline parsing
fn bench_text_align_baseline_parsing(c: &mut Criterion) {
    let mut group = c.benchmark_group("parsing/align_baseline");

    // to_text_align() benchmarks
    let alignments = ["left", "right", "center", "justify", "start", "end"];
    for align in &alignments {
        group.bench_function(format!("to_text_align_{}", align), |b| {
            b.iter(|| to_text_align(black_box(*align)))
        });
    }

    // Mixed case
    group.bench_function("to_text_align_CENTER", |b| {
        b.iter(|| to_text_align(black_box("CENTER")))
    });

    // Invalid
    group.bench_function("to_text_align_invalid", |b| {
        b.iter(|| to_text_align(black_box("invalid")))
    });

    // from_text_align() benchmarks
    group.bench_function("from_text_align_left", |b| {
        b.iter(|| from_text_align(black_box(skia_safe::textlayout::TextAlign::Left)))
    });

    // to_text_baseline() benchmarks
    let baselines = ["top", "hanging", "middle", "alphabetic", "ideographic", "bottom"];
    for baseline in &baselines {
        group.bench_function(format!("to_text_baseline_{}", baseline), |b| {
            b.iter(|| to_text_baseline(black_box(*baseline)))
        });
    }

    // Mixed case
    group.bench_function("to_text_baseline_ALPHABETIC", |b| {
        b.iter(|| to_text_baseline(black_box("ALPHABETIC")))
    });

    // from_text_baseline() benchmarks
    group.bench_function("from_text_baseline_alphabetic", |b| {
        b.iter(|| from_text_baseline(black_box(Baseline::Alphabetic)))
    });

    group.finish();
}

/// Benchmark all parsing functions in sequence (realistic usage pattern)
fn bench_font_style_parsing_combined(c: &mut Criterion) {
    let mut group = c.benchmark_group("parsing/combined");

    // Typical font style parsing sequence
    group.bench_function("typical_font_parse", |b| {
        b.iter(|| {
            let _slant = to_slant(black_box("italic"));
            let _width = to_width(black_box("normal"));
            let _align = to_text_align(black_box("center"));
            let _baseline = to_text_baseline(black_box("alphabetic"));
        });
    });

    // All variations in sequence
    group.bench_function("all_variations", |b| {
        b.iter(|| {
            // Slants
            let _ = to_slant(black_box("normal"));
            let _ = to_slant(black_box("italic"));
            let _ = to_slant(black_box("oblique"));

            // Widths
            let _ = to_width(black_box("ultra-condensed"));
            let _ = to_width(black_box("condensed"));
            let _ = to_width(black_box("normal"));
            let _ = to_width(black_box("expanded"));
            let _ = to_width(black_box("ultra-expanded"));

            // Alignments
            let _ = to_text_align(black_box("left"));
            let _ = to_text_align(black_box("center"));
            let _ = to_text_align(black_box("right"));

            // Baselines
            let _ = to_text_baseline(black_box("top"));
            let _ = to_text_baseline(black_box("alphabetic"));
            let _ = to_text_baseline(black_box("bottom"));
        });
    });

    group.finish();
}

// =============================================================================
// BASELINE OFFSET BENCHMARKS
// =============================================================================

/// Benchmark Baseline::get_offset() for different baseline values
fn bench_baseline_get_offset(c: &mut Criterion) {
    let mut group = c.benchmark_group("baseline/get_offset");

    let (_canvas, ctx) = setup_canvas(800.0, 200.0);
    ctx.set_font_string("24px sans-serif");
    let state = ctx.get_state();
    let (char_style, _, _, _, _) = state.typography();

    let baselines = [
        ("top", Baseline::Top),
        ("hanging", Baseline::Hanging),
        ("middle", Baseline::Middle),
        ("alphabetic", Baseline::Alphabetic),
        ("ideographic", Baseline::Ideographic),
        ("bottom", Baseline::Bottom),
    ];

    for (name, baseline) in &baselines {
        group.bench_function(*name, |b| {
            b.iter(|| baseline.get_offset(black_box(&char_style)))
        });
    }

    group.finish();
}

// =============================================================================
// CRITERION CONFIGURATION
// =============================================================================

criterion_group!(
    typesetter_benches,
    bench_typesetter_new,
    bench_typesetter_layout_simple,
    bench_typesetter_layout_complex,
);

criterion_group!(
    metrics_benches,
    bench_metrics_cache_miss,
    bench_metrics_cache_hit,
    bench_metrics_cache_comparison,
    bench_metrics_different_texts,
);

criterion_group!(
    utf16_benches,
    bench_utf16_range_ascii,
    bench_utf16_range_unicode,
);

criterion_group!(
    parsing_benches,
    bench_slant_width_parsing,
    bench_text_align_baseline_parsing,
    bench_font_style_parsing_combined,
    bench_baseline_get_offset,
);

criterion_main!(
    typesetter_benches,
    metrics_benches,
    utf16_benches,
    parsing_benches,
);
