//! Typography and text layout functionality.
//!
//! This module provides the Typesetter struct for laying out and measuring text,
//! along with various utilities for font styling and text decoration.

use std::borrow::Cow;
use std::ops::Range;
use std::iter::zip;
use std::hash::{Hash, Hasher};
use std::collections::hash_map::DefaultHasher;
use std::sync::Mutex;
use std::num::NonZeroUsize;
use serde_json::{json, Value};
use skia_safe::{FontMetrics, Typeface, Paint, Point, Rect, Path as SkPath, Color};
use skia_safe::font_style::{FontStyle, Weight, Width, Slant};
use skia_safe::textlayout::{
    Decoration, FontCollection, Paragraph, ParagraphBuilder, ParagraphStyle, RectHeightStyle, RectWidthStyle,
    TextAlign, TextDecoration, TextDecorationMode, TextDecorationStyle, TextDirection, TextStyle,
};
use once_cell::sync::Lazy;
use lru::LruCache;
use crate::font_library::FontLibrary;
use crate::context::State;

//
// Text layout and metrics
//

const GALLEY:f32 = 100_000.0;

/// Maximum number of cached text metrics entries
const METRICS_CACHE_SIZE: usize = 64;

/// Global LRU cache for text metrics to avoid expensive paragraph layout on repeated calls
static METRICS_CACHE: Lazy<Mutex<LruCache<u64, Value>>> =
    Lazy::new(|| Mutex::new(LruCache::new(NonZeroUsize::new(METRICS_CACHE_SIZE).unwrap())));

/// Clear the text metrics cache.
///
/// Useful for testing or when memory pressure requires cache eviction.
/// This is a no-op if the cache lock cannot be acquired.
#[inline]
pub fn clear_metrics_cache() {
    if let Ok(mut cache) = METRICS_CACHE.lock() {
        cache.clear();
    }
}

/// Get the current size of the metrics cache (number of cached entries).
///
/// Returns 0 if the cache lock cannot be acquired.
#[inline]
pub fn metrics_cache_len() -> usize {
    METRICS_CACHE.lock().map(|c| c.len()).unwrap_or(0)
}

/// Compute a hash key for text metrics caching.
///
/// Includes all properties that affect paragraph layout and metrics calculation:
/// - text content
/// - font size, families, weight, width, slant
/// - letter spacing, word spacing, baseline shift
/// - width constraint
/// - text direction, text alignment
/// - leading (line height)
/// - text_wrap setting
/// - baseline type
#[inline]
fn metrics_cache_key(
    text: &str,
    font_size: f32,
    font_families: &str,
    font_weight: i32,
    font_width: i32,
    font_slant: Slant,
    letter_spacing: f32,
    word_spacing: f32,
    baseline_shift: f32,
    width: f32,
    text_direction: TextDirection,
    text_align: TextAlign,
    leading: f32,
    text_wrap: bool,
    baseline: &Baseline,
) -> u64 {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    font_size.to_bits().hash(&mut hasher);
    font_families.hash(&mut hasher);
    font_weight.hash(&mut hasher);
    font_width.hash(&mut hasher);
    std::mem::discriminant(&font_slant).hash(&mut hasher);
    letter_spacing.to_bits().hash(&mut hasher);
    word_spacing.to_bits().hash(&mut hasher);
    baseline_shift.to_bits().hash(&mut hasher);
    width.to_bits().hash(&mut hasher);
    std::mem::discriminant(&text_direction).hash(&mut hasher);
    std::mem::discriminant(&text_align).hash(&mut hasher);
    leading.to_bits().hash(&mut hasher);
    text_wrap.hash(&mut hasher);
    std::mem::discriminant(baseline).hash(&mut hasher);
    hasher.finish()
}

/// Text layout engine for measuring and rendering text
///
/// Typesetter handles all aspects of text layout including font selection,
/// line breaking, text alignment, and baseline positioning.
pub struct Typesetter<'a> {
  text: Cow<'a, str>,
  width: f32,
  baseline: Baseline,
  typefaces: FontCollection,
  char_style: TextStyle,
  graf_style: ParagraphStyle,
  text_decoration: DecorationStyle,
  text_wrap: bool,
}

impl<'a> Typesetter<'a> {
  /// Create a new typesetter with the given state and text
  pub fn new(state: &State, text: &'a str, width: Option<f32>) -> Self {
    let (char_style, graf_style, text_decoration, baseline, text_wrap) = state.typography();
    let typefaces = FontLibrary::with_shared(|lib|
      lib
        .set_hinting(graf_style.hinting_is_on())
        .collect_fonts(&char_style)
    );
    let width = width.unwrap_or(GALLEY);
    // Avoid allocation when text_wrap is true and no newline replacement is needed
    let text: Cow<'a, str> = if !text_wrap && text.contains('\n') {
      Cow::Owned(text.replace("\n", " "))
    } else {
      Cow::Borrowed(text)
    };

    Typesetter { text, width, baseline, typefaces, char_style, graf_style, text_decoration, text_wrap }
  }

  /// Layout the text and return the paragraph and offset
  pub fn layout(&self, paint:&Paint) -> (Paragraph, Point) {
    let mut char_style = self.char_style.clone();
    char_style.set_foreground_paint(paint);
    char_style.set_decoration(
      &self.text_decoration.for_layout(&char_style, paint.color())
    );

    // prevent SkParagraph from faking the font style if the match isn't the requested weight/slant
    let fams:Vec<String> = char_style.font_families().iter().map(ToString::to_string).collect();
    if let Some(matched) = self.typefaces.clone().find_typefaces(&fams, char_style.font_style()).first(){
      char_style.set_font_style(matched.font_style());
    }

    let mut paragraph_builder = ParagraphBuilder::new(&self.graf_style, &self.typefaces);
    paragraph_builder.push_style(&char_style);
    paragraph_builder.add_text(&self.text);

    let mut paragraph = paragraph_builder.build();
    paragraph.layout(self.width);

    let offset = Point::new(
      self.alignment_offset(),
      -paragraph.alphabetic_baseline(),
    );

    (paragraph, offset)
  }

  /// Get detailed text metrics as JSON
  ///
  /// Results are cached using an LRU cache to avoid expensive paragraph layout
  /// on repeated calls with identical text and style properties.
  pub fn metrics(&self) -> Value {
    // Build cache key from all properties that affect layout
    let families: String = self.char_style.font_families().iter()
      .map(ToString::to_string)
      .collect::<Vec<String>>()
      .join(",");
    let font_style = self.char_style.font_style();
    let key = metrics_cache_key(
      &self.text,
      self.char_style.font_size(),
      &families,
      *font_style.weight(),
      *font_style.width(),
      font_style.slant(),
      self.char_style.letter_spacing(),
      self.char_style.word_spacing(),
      self.char_style.baseline_shift(),
      self.width,
      self.graf_style.text_direction(),
      self.graf_style.text_align(),
      self.graf_style.strut_style().leading(),
      self.text_wrap,
      &self.baseline,
    );

    // Check cache first
    if let Ok(mut cache) = METRICS_CACHE.lock() {
      if let Some(cached) = cache.get(&key) {
        return cached.clone();
      }
    }

    // Compute metrics (cache miss)
    let result = self.compute_metrics();

    // Store result in cache
    if let Ok(mut cache) = METRICS_CACHE.lock() {
      cache.put(key, result.clone());
    }

    result
  }

  /// Internal method that performs the actual metrics computation.
  ///
  /// This is separated from `metrics()` to allow caching at the higher level.
  fn compute_metrics(&self) -> Value {
    let (mut paragraph, origin) = self.layout(&Paint::default());
    let mut line_rects:Vec<Rect> = vec![]; // accumulate line rects to calculate full bounds

    // calculate baseline offsets (relative to line_metrics.baseline which reflects ctx.textBaseline setting)
    let shift = self.char_style.baseline_shift();
    let hang = Baseline::Hanging.get_offset(&self.char_style) - shift;
    let norm = Baseline::Alphabetic.get_offset(&self.char_style) - shift;
    let ideo = Baseline::Ideographic.get_offset(&self.char_style) - shift;

    // calculate bounds for each single-font block of glyphs on each line (and gather font info)
    struct TextRun{ line: usize, family: String, metrics: FontMetrics, bounds: Rect }
    let mut text_runs:Vec<TextRun> = vec![];
    paragraph.extended_visit(|line, visit|{
      if let Some(info) = visit{
        text_runs.push(TextRun{
          line,
          family: info.font().typeface().family_name(),
          metrics: info.font().metrics().1,
          bounds: zip(info.positions(), info.bounds())
            .filter(|(_, rect)| !rect.is_empty())
            .map(|(pt, rect)| rect.with_offset(*pt + info.origin() + origin - Point::new(0.0, norm)))
            .reduce(Rect::join2)
            .unwrap_or(Rect::new_empty())
        });
      }
    });

    // measure each line and add its layout rect to `line_rects`
    let lines = (0..paragraph.line_number()).filter_map(|ln|{
      // find the range of byte & char indices that are on this line (includes trailing whitespace if not wrapping)
      let text_range = paragraph.get_actual_text_range(ln, !self.text_wrap);
      let char_range = utf16_range(&self.text, &text_range);

      // calculate this line's vertical offsets relative to the typesetting origin
      let line_metrics = paragraph.get_line_metrics_at(ln)?;
      let half_leading = self.graf_style.strut_style().leading().max(0.0) * self.char_style.font_size() / 2.0;
      let baseline = line_metrics.baseline as f32 + origin.y - half_leading;
      let line_ascent = baseline - line_metrics.ascent as f32;
      let line_descent = baseline + line_metrics.descent as f32;

      // combine the glyph bounds of all single-font runs on this line (potentially omitting trailing spaces)
      let font_runs = text_runs.iter().filter(|r| r.line==ln).collect::<Vec<&TextRun>>();
      let text_bounds = font_runs.iter()
        .map(|run| run.bounds)
        .reduce(Rect::join2)
        .unwrap_or(Rect::new_empty());

      // calculate horizontal line bounds that include trailing whitespace for use in `actualBoundingBox`
      // (and compensate for the extra half-letterspace added to the start & end of each line)
      line_rects.push(
        paragraph
          .get_rects_for_range(char_range.clone(), RectHeightStyle::Tight, RectWidthStyle::Tight).iter()
          .map(|tb| {
            let Rect{top, bottom, ..} = text_bounds;
            let Rect{left, right, ..} = tb.rect.with_offset(origin);
            Rect::new(left, top, right - self.char_style.letter_spacing(), bottom)
          })
          .reduce(Rect::join2)
          .unwrap_or(text_bounds)
      );

      Some(json!({
        "x": text_bounds.left,
        "y": text_bounds.top,
        "width": text_bounds.width(),
        "height": text_bounds.height(),
        "baseline": baseline, // corresponds to the ctx.textBaseline selection
        "hangingBaseline": baseline - hang,
        "alphabeticBaseline": baseline - norm,
        "ideographicBaseline": baseline - ideo,
        "ascent": line_ascent,
        "descent": line_descent,
        "startIndex": char_range.start,
        "endIndex": char_range.end,
        "runs": font_runs.iter().map(|TextRun{family, metrics, bounds, ..}| {
          json!({
            "x": bounds.left,
            "y": bounds.top,
            "width": bounds.width(),
            "height": bounds.height(),
            "family": family,
            "ascent": baseline - norm + metrics.ascent,
            "descent": baseline - norm + metrics.descent,
            "capHeight": baseline - norm - metrics.cap_height,
            "xHeight": baseline - norm - metrics.x_height,
            "underline": metrics.underline_position().map(|ul_h| baseline - norm + ul_h ),
            "strikethrough": metrics.strikeout_position().map(|st_h| baseline - norm + st_h ),
          })
        }).collect::<Vec<Value>>()
      }))
    }).collect::<Vec<Value>>();

    // combine all the individual line measurements to find the `actualBoundingBox`
    let full_bounds = line_rects.into_iter()
      .reduce(Rect::join2)
      .unwrap_or(Rect::new_empty());

    // use line metrics to find maximal ascent/descent of all fonts on first line
    let (ascent, descent) = paragraph.get_line_metrics_at(0).map(|line|
      (norm + line.ascent as f32, line.descent as f32 - norm)
    ).unwrap_or_else(||{
      // or fall back to the first-matched font's metrics if measuring empty string
      let FontMetrics{ascent, descent, ..} = self.char_style.font_metrics();
      (norm - ascent, descent - norm)
    });

    json!({
      "width": full_bounds.right - full_bounds.left,
      "actualBoundingBoxLeft": -full_bounds.left,
      "actualBoundingBoxRight": full_bounds.right,
      "actualBoundingBoxAscent": -full_bounds.top,
      "actualBoundingBoxDescent": full_bounds.bottom,
      "fontBoundingBoxAscent": ascent,
      "fontBoundingBoxDescent": descent,
      "emHeightAscent": ascent,
      "emHeightDescent": descent,
      "hangingBaseline": hang,
      "alphabeticBaseline": norm,
      "ideographicBaseline": ideo,
      "lines": lines,
    })
  }

  /// Get the text as a vector path
  pub fn path(&mut self, point:impl Into<Point>) -> SkPath {
    let (mut paragraph, mut origin) = self.layout(&Paint::default());
    let headroom = self.char_style.font_metrics().ascent + paragraph.alphabetic_baseline();
    let offset = self.baseline.get_offset(&self.char_style);
    origin += point.into();
    origin.y -= headroom - offset;

    let mut path = SkPath::new();
    for idx in 0..paragraph.line_number(){
      let (_skipped, line) = paragraph.get_path_at(idx);
      path.add_path(&line, origin, None);
    };
    path
  }

  #[inline]
  fn alignment_offset(&self) -> f32 {
    // convert start/end to left/right depending on writing system
    let gravity = match (self.graf_style.text_direction(), self.graf_style.text_align()){
      (TextDirection::LTR, TextAlign::Start) | (TextDirection::RTL, TextAlign::End) => TextAlign::Left,
      (TextDirection::LTR, TextAlign::End) | (TextDirection::RTL, TextAlign::Start) => TextAlign::Right,
      (_, alignment) => alignment,
    };

    // `alignment_factor` shifts the entire line to left/right/center align it
    // `spacing_step` compensates for the letterspacing Paragraph adds before the line's first character
    let (alignment_factor, spacing_step) = match gravity{
      TextAlign::Left | TextAlign::Justify => (0.0, -0.5),
      TextAlign::Center => (-0.5, 0.5),
      TextAlign::Right => (-1.0, 1.0),
      _ => (0.0, 0.0) // start & end have already been remapped
    };

    alignment_factor * self.width + spacing_step * self.char_style.letter_spacing()
  }
}

/// Convert UTF-8 byte indices to UTF-16 codepoint indices.
///
/// Single-pass O(1) space algorithm that iterates only up to `byte_range.end`.
///
/// # Arguments
///
/// * `text` - The UTF-8 text string
/// * `byte_range` - A range of byte indices in the UTF-8 string
///
/// # Returns
///
/// A range of UTF-16 codepoint indices corresponding to the byte range.
///
/// # Examples
///
/// ```
/// use skia_graphics_rs::typography::utf16_range;
/// use std::ops::Range;
///
/// // ASCII text: 1 byte = 1 UTF-16 unit
/// let ascii = "Hello";
/// assert_eq!(utf16_range(ascii, &(0..5)), 0..5);
///
/// // Multi-byte UTF-8: "Hello " + 2 Chinese characters (3 bytes each)
/// let unicode = "Hello \u{4e2d}\u{6587}"; // "Hello 中文"
/// // Byte 0..6 = "Hello " -> UTF-16 0..6
/// assert_eq!(utf16_range(unicode, &(0..6)), 0..6);
/// // Byte 6..9 = first Chinese char (3 bytes) -> UTF-16 6..7 (1 unit)
/// assert_eq!(utf16_range(unicode, &(6..9)), 6..7);
/// ```
#[inline]
pub fn utf16_range(text: &str, byte_range: &Range<usize>) -> Range<usize> {
    let mut utf16_start = 0;
    let mut utf16_pos = 0;
    let mut found_start = false;

    for (byte_idx, c) in text.char_indices() {
        // Must check start BEFORE end to handle empty ranges correctly
        if byte_idx >= byte_range.start && !found_start {
            utf16_start = utf16_pos;
            found_start = true;
        }
        if byte_idx >= byte_range.end {
            return utf16_start..utf16_pos;
        }
        utf16_pos += c.len_utf16();
    }

    utf16_start..utf16_pos
}

/// Specification for a font including family, size, and style attributes
#[derive(Debug, Clone)]
pub struct FontSpec {
  /// Font families in order of preference
  pub families: Vec<String>,
  /// Font size in points
  pub size: f32,
  /// Line height multiplier
  pub line_height: Option<f32>,
  /// Font weight (100-900)
  pub weight: Weight,
  /// Font width (condensed, normal, expanded)
  pub width: Width,
  /// Font slant (upright, italic, oblique)
  pub slant: Slant,
  /// OpenType features and their values
  pub features: Vec<(String, i32)>,
  /// Font variant string
  pub variant: String,
  /// Canonical font description string
  pub canonical: String
}

impl FontSpec {
  /// Create a new FontSpec with a different width
  #[inline]
  pub fn with_width(&self, width: Width) -> Self {
    Self { width, ..self.clone() }
  }

  /// Get the Skia FontStyle for this specification
  #[inline]
  pub fn style(&self) -> FontStyle {
    FontStyle::new(self.weight, self.width, self.slant)
  }
}


/// Get the weight range supported by a variable font.
///
/// Extracts the weight (wght) axis range from a variable font's design parameters
/// and returns a list of supported weight values at 100-unit intervals.
///
/// # Returns
///
/// A vector of weight values (e.g., [100, 200, 300, ..., 900]) supported by the font.
/// Returns an empty vector for non-variable fonts or fonts without a weight axis.
///
/// # Note
///
/// Per OpenType spec, axis tags must be exactly 4 ASCII bytes. Malformed fonts
/// with invalid axis tags will have those axes skipped with a debug warning.
pub fn typeface_wght_range(font:&Typeface) -> Vec<i32>{
  let mut wghts = vec![];
  if let Some(params) = font.variation_design_parameters(){
    for param in params {
      let bytes = [param.tag.a(), param.tag.b(), param.tag.c(), param.tag.d()];

      // OpenType axis tags must be exactly 4 printable ASCII characters (0x20-0x7E)
      // Non-ASCII bytes indicate a malformed font - skip this axis
      if !bytes.iter().all(|&b| b.is_ascii() && (0x20..=0x7E).contains(&b)) {
        #[cfg(debug_assertions)]
        eprintln!(
          "Warning: Font '{}' has invalid variation axis tag bytes: {:?}",
          font.family_name(),
          bytes
        );
        continue;
      }

      // Safe: we verified all bytes are ASCII above
      let tag = String::from_utf8(bytes.to_vec()).unwrap();

      let (min, max) = (param.min as i32, param.max as i32);
      if tag == "wght"{
        let mut val = min;
        while val <= max {
          wghts.push(val);
          val = val + 100 - (val % 100);
        }
        if !wghts.contains(&max){
          wghts.push(max);
        }
      }
    }
  }
  wghts
}

/// Convert a slant name to Skia Slant enum
#[inline]
pub fn to_slant(slant_name: &str) -> Slant {
  if slant_name.eq_ignore_ascii_case("italic") {
    Slant::Italic
  } else if slant_name.eq_ignore_ascii_case("oblique") {
    Slant::Oblique
  } else {
    Slant::Upright
  }
}

/// Convert a Skia Slant to a string name
#[inline]
pub fn from_slant(slant: Slant) -> String {
  match slant {
    Slant::Upright => "normal",
    Slant::Italic => "italic",
    Slant::Oblique => "oblique",
  }.to_string()
}

/// Convert a width name to Skia Width enum
#[inline]
pub fn to_width(width_name: &str) -> Width {
  if width_name.eq_ignore_ascii_case("ultra-condensed") {
    Width::ULTRA_CONDENSED
  } else if width_name.eq_ignore_ascii_case("extra-condensed") {
    Width::EXTRA_CONDENSED
  } else if width_name.eq_ignore_ascii_case("condensed") {
    Width::CONDENSED
  } else if width_name.eq_ignore_ascii_case("semi-condensed") {
    Width::SEMI_CONDENSED
  } else if width_name.eq_ignore_ascii_case("semi-expanded") {
    Width::SEMI_EXPANDED
  } else if width_name.eq_ignore_ascii_case("expanded") {
    Width::EXPANDED
  } else if width_name.eq_ignore_ascii_case("extra-expanded") {
    Width::EXTRA_EXPANDED
  } else if width_name.eq_ignore_ascii_case("ultra-expanded") {
    Width::ULTRA_EXPANDED
  } else {
    Width::NORMAL
  }
}

/// Convert a Skia Width to a string name
#[inline]
pub fn from_width(width: Width) -> String {
  match width {
    w if w == Width::ULTRA_CONDENSED => "ultra-condensed",
    w if w == Width::EXTRA_CONDENSED => "extra-condensed",
    w if w == Width::CONDENSED => "condensed",
    w if w == Width::SEMI_CONDENSED => "semi-condensed",
    w if w == Width::SEMI_EXPANDED => "semi-expanded",
    w if w == Width::EXPANDED => "expanded",
    w if w == Width::EXTRA_EXPANDED => "extra-expanded",
    w if w == Width::ULTRA_EXPANDED => "ultra-expanded",
    _ => "normal"
  }.to_string()
}

/// Convert text alignment name to Skia TextAlign enum
#[inline]
pub fn to_text_align(mode_name: &str) -> Option<TextAlign> {
  if mode_name.eq_ignore_ascii_case("left") {
    Some(TextAlign::Left)
  } else if mode_name.eq_ignore_ascii_case("right") {
    Some(TextAlign::Right)
  } else if mode_name.eq_ignore_ascii_case("center") {
    Some(TextAlign::Center)
  } else if mode_name.eq_ignore_ascii_case("justify") {
    Some(TextAlign::Justify)
  } else if mode_name.eq_ignore_ascii_case("start") {
    Some(TextAlign::Start)
  } else if mode_name.eq_ignore_ascii_case("end") {
    Some(TextAlign::End)
  } else {
    None
  }
}

/// Convert Skia TextAlign to a string name
#[inline]
pub fn from_text_align(mode: TextAlign) -> String {
  match mode {
    TextAlign::Left => "left",
    TextAlign::Right => "right",
    TextAlign::Center => "center",
    TextAlign::Justify => "justify",
    TextAlign::Start => "start",
    TextAlign::End => "end",
  }.to_string()
}

/// Text baseline alignment options
#[derive(Copy, Clone, Debug)]
pub enum Baseline {
    /// Align to the top of the em box
    Top,
    /// Align to the hanging baseline
    Hanging,
    /// Align to the middle of the em box
    Middle,
    /// Align to the alphabetic baseline (default)
    Alphabetic,
    /// Align to the ideographic baseline
    Ideographic,
    /// Align to the bottom of the em box
    Bottom,
}

/// Convert baseline name to Baseline enum
#[inline]
pub fn to_text_baseline(mode_name: &str) -> Option<Baseline> {
  if mode_name.eq_ignore_ascii_case("top") {
    Some(Baseline::Top)
  } else if mode_name.eq_ignore_ascii_case("hanging") {
    Some(Baseline::Hanging)
  } else if mode_name.eq_ignore_ascii_case("middle") {
    Some(Baseline::Middle)
  } else if mode_name.eq_ignore_ascii_case("alphabetic") {
    Some(Baseline::Alphabetic)
  } else if mode_name.eq_ignore_ascii_case("ideographic") {
    Some(Baseline::Ideographic)
  } else if mode_name.eq_ignore_ascii_case("bottom") {
    Some(Baseline::Bottom)
  } else {
    None
  }
}

/// Convert Baseline to a string name
#[inline]
pub fn from_text_baseline(mode: Baseline) -> String {
  match mode {
    Baseline::Top => "top",
    Baseline::Hanging => "hanging",
    Baseline::Middle => "middle",
    Baseline::Alphabetic => "alphabetic",
    Baseline::Ideographic => "ideographic",
    Baseline::Bottom => "bottom",
  }.to_string()
}

impl Baseline {
  /// Get the baseline offset for text rendering.
  ///
  /// Returns the vertical offset from the alphabetic baseline to the requested baseline.
  /// Positive values move the baseline down, negative values move it up.
  ///
  /// # Implementation Notes
  ///
  /// Per the Canvas 2D specification:
  /// - `bottom`: The bottom of the em square (typographic descent)
  /// - `ideographic`: The ideographic-under baseline from the font's OpenType BASE table
  ///
  /// **Known Limitation**: Skia's FontMetrics does not expose ideographic baseline
  /// information from OpenType tables. Currently, `Ideographic` falls back to using
  /// descent (same as `Bottom`), which matches Chromium's fallback behavior when
  /// the font doesn't provide explicit ideographic baseline data. For proper CJK
  /// baseline handling, OpenType BASE table access would be required.
  ///
  /// Reference: Chromium's TextMetrics::GetFontBaseline implementation
  /// <https://github.com/chromium/chromium/blob/main/third_party/blink/renderer/core/html/canvas/text_metrics.cc>
  #[inline]
  pub fn get_offset(&self, style: &TextStyle) -> f32 {
    let FontMetrics{mut ascent, mut descent, ..} = style.font_metrics();
    ascent -= style.baseline_shift();  // offsets are defined relative to the alphabetic baseline, so
    descent -= style.baseline_shift(); // compensate for any other textBaseline setting

    match self {
      Baseline::Top => -ascent,
      Baseline::Hanging => -ascent * 0.8,
      Baseline::Middle => -(ascent + descent) / 2.0,
      Baseline::Alphabetic => 0.0,
      Baseline::Bottom => -descent,
      // TODO: Use font's ideographic baseline from OpenType BASE table when available.
      // Skia's FontMetrics doesn't expose this, so we fall back to descent.
      // This matches Chromium's fallback when IdeographicBaseline() is not available.
      Baseline::Ideographic => -descent,
    }
  }
}

/// Text decoration style (underline, overline, line-through)
#[derive(Clone, Debug)]
pub struct DecorationStyle {
  /// CSS text-decoration string
  pub css: String,
  /// Skia decoration settings
  pub decoration: Decoration,
  /// Line thickness specification
  pub size: Option<Spacing>,
  /// Decoration color (defaults to text color)
  pub color: Option<Color>,
}


impl Default for DecorationStyle {
  fn default() -> Self {
    Self{decoration:Decoration::default(), size:None, color:None, css:"none".to_string()}
  }
}

impl DecorationStyle {
  /// Convert to Skia Decoration for text layout
  #[inline]
  pub fn for_layout(&self, style: &TextStyle, text_color: Color) -> Decoration {
    // convert `size` into a multiple of the current font's default thickness
    let em_size = style.font_size();
    let thickness = style.font_metrics()
      .underline_thickness()
      .unwrap_or(1.0);
    let thickness_multiplier = self.size.clone()
      .map(|size| size.in_px(em_size) / thickness)
      .unwrap_or(1.0);
    let color = self.color.unwrap_or(text_color);
    Decoration{thickness_multiplier, color, ..self.decoration}
  }

  /// Create a DecorationStyle from individual parameters
  ///
  /// Returns None if the setting is invalid (empty CSS or failed color parsing).
  /// This matches the original behavior where invalid settings are silently ignored.
  pub fn new(
        line: &str,
        style: &str,
        color: Option<Color>,
        size: Option<Spacing>,
        css: String,
    ) -> Option<Self> {
        // if the setting is invalid, it should just be ignored
        if css.is_empty() || color.is_none() {
            return None;
        }

        let ty = match line {
            "underline" => TextDecoration::UNDERLINE,
            "overline" => TextDecoration::OVERLINE,
            "line-through" => TextDecoration::LINE_THROUGH,
            "none" => return Some(DecorationStyle::default()),
            _ => return Some(DecorationStyle::default()),
        };

        let style = match style {
            "wavy" => TextDecorationStyle::Wavy,
            "dotted" => TextDecorationStyle::Dotted,
            "dashed" => TextDecorationStyle::Dashed,
            "double" => TextDecorationStyle::Double,
            "solid" => TextDecorationStyle::Solid,
            _ => TextDecorationStyle::Solid,
        };

        // As of skia_safe 0.78.2, `Gaps` mode is too buggy
        let mode = TextDecorationMode::Through;

        let decoration = Decoration { ty, style, mode, ..Decoration::default() };
        Some(DecorationStyle { decoration, size, color, css })
    }
}

/// Em-relative lengths for text spacing and decoration thickness
#[derive(Clone, Debug)]
pub struct Spacing {
  /// The raw numeric value
  pub raw_size: f32,
  /// The unit of measurement (px, em, rem, etc.)
  pub unit: String,
  /// The computed pixel size
  pub px_size: f32,
}

impl Default for Spacing {
  fn default() -> Self {
    Self{raw_size:0.0, unit:"px".to_string(), px_size:0.0}
  }
}

impl Spacing {
    /// Create a Spacing from raw values
    pub fn new(raw_size: f32, unit: String, px_size: f32) -> Option<Self> {
        Self::parse(raw_size, unit, px_size)
    }

  /// Parse spacing from raw values
  #[inline]
  pub fn parse(raw_size: f32, unit: String, px_size: f32) -> Option<Self> {
    let main_size = match unit.as_str() {
      "em" | "rem" => raw_size,
      _ => px_size
    };

    match main_size.is_nan() {
      false => Some(Self { raw_size, unit, px_size }),
      true => None
    }
  }

  /// Convert to pixels using the given em size
  #[inline]
  pub fn in_px(&self, em_size: f32) -> f32 {
    match self.unit.as_str() {
      "em" | "rem" => self.raw_size * em_size,
      _ => self.px_size
    }
  }
}

impl std::fmt::Display for Spacing {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(f, "{}{}", self.raw_size, self.unit)
  }
}

