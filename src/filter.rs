#![allow(unused_mut)]
#![allow(unused_imports)]
#![allow(unused_variables)]
#![allow(dead_code)]
use std::fmt;
use std::num::NonZeroUsize;
use std::sync::Mutex;
use lru::LruCache;
use once_cell::sync::Lazy;
use smallvec::SmallVec;
use skia_safe::{Paint, Matrix, Point, Color, MaskFilter, ImageFilter as SkImageFilter,
                BlurStyle, FilterMode, MipmapMode, SamplingOptions, TileMode, ColorSpace,
                image_filters, color_filters, table_color_filter};
use crate::utils::*;
use crate::error::{Result, SkiaGraphicsError};
use crate::simd_utils::{generate_contrast_lut_simd, generate_invert_lut_simd};

/// LRU cache for contrast LUTs. Key is the f32 amount as raw bits.
/// Cache size of 16 entries is sufficient for typical usage patterns where
/// the same contrast values are reused across multiple filter applications.
static CONTRAST_LUT_CACHE: Lazy<Mutex<LruCache<u32, [u8; 256]>>> =
    Lazy::new(|| Mutex::new(LruCache::new(NonZeroUsize::new(16).unwrap())));

/// LRU cache for invert LUTs. Key is the f32 amount as raw bits.
/// Cache size of 16 entries matches contrast cache for consistency.
static INVERT_LUT_CACHE: Lazy<Mutex<LruCache<u32, [u8; 256]>>> =
    Lazy::new(|| Mutex::new(LruCache::new(NonZeroUsize::new(16).unwrap())));

/// Retrieve a contrast LUT from cache or generate and cache it.
/// Uses f32 bit representation as key to handle floating point equality correctly.
#[inline]
fn get_contrast_lut(amt: f32) -> [u8; 256] {
    let key = amt.to_bits();
    let mut cache = CONTRAST_LUT_CACHE.lock().unwrap();

    if let Some(lut) = cache.get(&key) {
        return *lut;
    }

    let lut = generate_contrast_lut_simd(amt);
    cache.put(key, lut);
    lut
}

/// Retrieve an invert LUT from cache or generate and cache it.
/// Uses f32 bit representation as key to handle floating point equality correctly.
#[inline]
fn get_invert_lut(amt: f32) -> [u8; 256] {
    let key = amt.to_bits();
    let mut cache = INVERT_LUT_CACHE.lock().unwrap();

    if let Some(lut) = cache.get(&key) {
        return *lut;
    }

    let lut = generate_invert_lut_simd(amt);
    cache.put(key, lut);
    lut
}

/// Parse CSS filter functions with proper handling of nested parentheses.
/// Returns SmallVec of (filter_name, arguments) tuples, stack-allocated for 1-4 filters.
///
/// Standard regex with `[^)]*` fails on nested parens like
/// `drop-shadow(10px 10px rgba(0,0,0,0.5))` because it stops at the first `)`
/// inside rgba(). This parser tracks parenthesis depth for correct extraction.
///
/// Uses SmallVec<4> to avoid heap allocation for common cases (most CSS filter
/// strings contain 1-4 filter functions).
#[inline]
fn parse_filter_functions(css: &str) -> SmallVec<[(&str, &str); 4]> {
    let mut results = SmallVec::new();
    let bytes = css.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        // Skip non-alphabetic characters
        while i < bytes.len() && !bytes[i].is_ascii_alphabetic() {
            i += 1;
        }
        if i >= bytes.len() { break; }

        // Read filter name (alphanumeric and hyphens)
        let name_start = i;
        while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'-') {
            i += 1;
        }
        let name_end = i;

        // Skip whitespace before opening paren
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }

        // Check for opening paren
        if i < bytes.len() && bytes[i] == b'(' {
            i += 1; // consume '('
            let args_start = i;
            let mut depth = 1;

            // Find matching closing paren by tracking depth
            while i < bytes.len() && depth > 0 {
                match bytes[i] {
                    b'(' => depth += 1,
                    b')' => depth -= 1,
                    _ => {}
                }
                if depth > 0 { i += 1; }
            }

            let args_end = i;
            if i < bytes.len() { i += 1; } // consume final ')'

            let name = &css[name_start..name_end];
            let args = &css[args_start..args_end];
            results.push((name, args));
        }
    }

    results
}

/// Parse drop-shadow arguments with proper handling of functional colors.
/// CSS syntax: drop-shadow(offset-x offset-y [blur-radius] [color])
///
/// Color can be: #hex, rgb(), rgba(), hsl(), hsla(), or named color.
/// Blur defaults to 0 when omitted per CSS spec.
/// Color defaults to black when omitted (CSS uses currentColor, we use black).
#[inline]
fn parse_drop_shadow(args: &str) -> Option<(f32, f32, f32, Color)> {
    let args = args.trim();
    if args.is_empty() {
        return None;
    }

    // Find where color function starts (rgb, hsl, or hex notation)
    let color_func_start = args.find("rgb")
        .or_else(|| args.find("hsl"))
        .or_else(|| args.find('#'));

    let (lengths_part, color_part) = match color_func_start {
        Some(idx) => (args[..idx].trim(), Some(&args[idx..])),
        None => {
            // No function/hex color found - check for named color at the end
            // Named colors appear as the last whitespace-separated token
            let parts: Vec<&str> = args.split_whitespace().collect();
            if parts.len() >= 2 {
                let last = *parts.last().unwrap();
                // A named color: not starting with digit/sign/dot, not parseable as length
                let starts_numeric = last.chars().next()
                    .map(|c| c.is_ascii_digit() || c == '-' || c == '+' || c == '.')
                    .unwrap_or(false);

                if !starts_numeric && parse_length(last).is_none() && css_to_color(last).is_some() {
                    // Last part is a named color
                    let color_start = args.rfind(last).unwrap();
                    (args[..color_start].trim(), Some(last))
                } else {
                    (args, None)
                }
            } else {
                (args, None)
            }
        }
    };

    // Parse length values (x, y, optional blur)
    let lengths: Vec<f32> = lengths_part
        .split_whitespace()
        .filter_map(parse_length)
        .collect();

    // Need at least x and y offsets
    if lengths.len() < 2 {
        return None;
    }

    let x = lengths[0];
    let y = lengths[1];
    let blur = lengths.get(2).copied().unwrap_or(0.0);

    let color = color_part
        .and_then(css_to_color)
        .unwrap_or(Color::BLACK);

    Some((x, y, blur, color))
}

/// Default base font size in pixels for em/rem conversion.
/// This matches the CSS default and browser standard.
const DEFAULT_EM_SIZE: f32 = 16.0;

/// Parse a CSS length value with full unit support.
///
/// Supported units: px, pt, pc, in, cm, mm, em, rem
///
/// Conversion factors based on CSS specification (96 DPI reference):
/// - 1in = 96px
/// - 1cm = 96/2.54px (~37.795px)
/// - 1mm = 96/25.4px (~3.78px)
/// - 1pt = 96/72px (~1.333px)
/// - 1pc = 96/6px (16px)
/// - 1em = current font size (defaults to 16px)
/// - 1rem = root font size (always 16px)
///
/// **Limitation**: `em` units are converted assuming 16px base font size.
/// For accurate `em` conversion with a known font size, use [`parse_length_with_em_size`].
#[inline]
fn parse_length(s: &str) -> Option<f32> {
    parse_length_with_em_size(s, DEFAULT_EM_SIZE)
}

/// Parse a CSS length value with configurable em size.
///
/// Identical to [`parse_length`] but allows specifying the base font size
/// for `em` unit conversion. This enables accurate conversion when the
/// current font size is known.
///
/// # Arguments
/// * `s` - The CSS length string to parse (e.g., "10px", "1.5em", "2rem")
/// * `em_size` - The current font size in pixels for `em` conversion
///
/// # Returns
/// The length converted to pixels, or `None` if parsing fails.
///
/// # Example
/// ```ignore
/// // With 20px font size, 2em = 40px
/// assert_eq!(parse_length_with_em_size("2em", 20.0), Some(40.0));
/// // rem always uses root (16px), regardless of em_size
/// assert_eq!(parse_length_with_em_size("2rem", 20.0), Some(32.0));
/// ```
#[inline]
fn parse_length_with_em_size(s: &str, em_size: f32) -> Option<f32> {
    let s = s.trim();
    if s.ends_with("px") {
        s.trim_end_matches("px").parse().ok()
    } else if s.ends_with("pt") {
        // 1pt = 96/72 px = 1.333... px
        s.trim_end_matches("pt").parse::<f32>().ok().map(|v| v * 96.0 / 72.0)
    } else if s.ends_with("pc") {
        // 1pc = 96/6 px = 16px
        s.trim_end_matches("pc").parse::<f32>().ok().map(|v| v * 16.0)
    } else if s.ends_with("in") {
        s.trim_end_matches("in").parse::<f32>().ok().map(|v| v * 96.0)
    } else if s.ends_with("cm") {
        s.trim_end_matches("cm").parse::<f32>().ok().map(|v| v * 96.0 / 2.54)
    } else if s.ends_with("mm") {
        s.trim_end_matches("mm").parse::<f32>().ok().map(|v| v * 96.0 / 25.4)
    } else if s.ends_with("rem") {
        // rem is relative to root element font size, conventionally 16px
        s.trim_end_matches("rem").parse::<f32>().ok()
            .map(|v| v * DEFAULT_EM_SIZE)
    } else if s.ends_with("em") {
        // em is relative to current element's font size
        s.trim_end_matches("em").parse::<f32>().ok()
            .map(|v| v * em_size)
    } else {
        // Unitless value, treat as pixels
        s.parse().ok()
    }
}

/// Parse a CSS angle value (e.g. "90deg", "1.57rad", "100grad", "0.25turn")
/// Supported units:
/// - deg: degrees (360 per full circle)
/// - rad: radians (2*PI per full circle)
/// - grad: gradians (400 per full circle)
/// - turn: turns (1 per full circle)
#[inline]
fn parse_angle(s: &str) -> Option<f32> {
    let s = s.trim();
    if s.ends_with("deg") {
        s.trim_end_matches("deg").parse().ok()
    } else if s.ends_with("rad") {
        s.trim_end_matches("rad").parse::<f32>().ok().map(f32::to_degrees)
    } else if s.ends_with("grad") {
        // 400 gradians = 360 degrees
        s.trim_end_matches("grad").parse::<f32>().ok()
            .map(|v| 360.0 * v / 400.0)
    } else if s.ends_with("turn") {
        s.trim_end_matches("turn").parse::<f32>().ok().map(|v| v * 360.0)
    } else {
        // Default to degrees
        s.parse().ok()
    }
}

#[derive(Clone, Debug)]
/// CSS3 filter specification
pub enum FilterSpec{
  /// Simple filter with name and value
  Plain{/// Filter name
    name:String, /// Filter value
    value:f32},
  /// Drop shadow filter
  Shadow{/// Shadow offset
    offset:Point, /// Blur radius
    blur:f32, /// Shadow color
    color:Color},
}

#[derive(Clone, Debug)]
/// Collection of CSS3 filter effects
pub struct Filter {
  /// CSS filter string
  pub css: String,
  specs: Vec<FilterSpec>,
  _raster: Option<LastFilter>,
  _vector: Option<LastFilter>
}

#[derive(Clone, Debug)]
/// Cached filter state for performance
pub struct LastFilter {
  matrix: Matrix,
  mask: Option<MaskFilter>,
  image: Option<SkImageFilter>
}

impl LastFilter {
  fn match_scale(&self, matrix:Matrix) -> Option<Self> {
    const EPSILON: f32 = 0.00001;
    if (self.matrix.scale_x() - matrix.scale_x()).abs() < EPSILON &&
       (self.matrix.scale_y() - matrix.scale_y()).abs() < EPSILON {
      Some(self.clone())
    } else {
      None
    }
  }
}

impl Default for Filter{
  fn default() -> Self {
    Filter{ css:"none".to_string(), specs:vec![], _raster:None, _vector:None }
  }
}

impl fmt::Display for Filter {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
      write!(f, "{}", self.css)
  }
}

impl Filter {
  /// Create a new filter from CSS string and specifications
  pub fn new(css:&str, specs:&[FilterSpec]) -> Self {
    let css = css.to_string();
    let specs = specs.to_vec();
    Filter{ css, specs, _raster:None, _vector:None }
  }

  /// Parse a CSS filter string into a Filter
  pub fn parse(css: &str) -> Result<Self> {
    if css.trim() == "none" || css.trim().is_empty() {
      return Ok(Filter::default());
    }

    let mut specs = Vec::new();

    for (name, args) in parse_filter_functions(css) {
      match name {
        "blur" => {
          let value = parse_length(args.trim()).unwrap_or(0.0);
          specs.push(FilterSpec::Plain {
            name: name.to_string(),
            value
          });
        }
        "brightness" | "contrast" | "grayscale" | "invert" | "opacity" | "saturate" | "sepia" => {
          let value = if args.contains('%') {
            args.trim().trim_end_matches('%').parse::<f32>().unwrap_or(100.0) / 100.0
          } else {
            args.trim().parse::<f32>().unwrap_or(1.0)
          };
          specs.push(FilterSpec::Plain {
            name: name.to_string(),
            value
          });
        }
        "hue-rotate" => {
          let value = parse_angle(args.trim()).unwrap_or(0.0);
          specs.push(FilterSpec::Plain {
            name: name.to_string(),
            value
          });
        }
        "drop-shadow" => {
          if let Some((x, y, blur, color)) = parse_drop_shadow(args) {
            specs.push(FilterSpec::Shadow {
              offset: Point::new(x, y),
              blur,
              color
            });
          }
        }
        _ => {
          // Unknown filter, skip
        }
      }
    }

    Ok(Filter::new(css, &specs))
  }
  
  /// Apply filters to a paint object
  #[inline]
  pub fn mix_into<'a>(&mut self, paint:&'a mut Paint, matrix:Matrix, raster:bool) -> &'a mut Paint {
    let filters = self.filters_for(matrix, raster);
    paint.set_image_filter(filters.image)
         .set_mask_filter(filters.mask)
  }

  fn filters_for(&mut self, matrix:Matrix, raster:bool) -> LastFilter {
    let cached = match (raster, &self._raster, &self._vector) {
      (true, Some(cached), _) | (false, _, Some(cached)) => cached.match_scale(matrix),
      _ => None
    };

    cached.or_else(|| {
      let mut mask_filter = None;
      let image_filter = self.specs.iter().fold(None, |chain, next_filter|
        match next_filter {
          FilterSpec::Shadow{ offset, blur, color } => {
            let scale = Point{x:matrix.scale_x(), y:matrix.scale_y()};
            let point = (offset.x / scale.x, offset.y / scale.y);
            let sigma = (    blur / scale.x,     blur / scale.y);
            image_filters::drop_shadow(point, sigma, *color, ColorSpace::new_srgb(), chain, None)
          },
          FilterSpec::Plain{ name, value } => match name.as_ref() {
            "blur" => {
              if raster {
                let sigma_x = value / (2.0 * matrix.scale_x());
                let sigma_y = value / (2.0 * matrix.scale_y());
                image_filters::blur((sigma_x, sigma_y), TileMode::Decal, chain, None)
              } else {
                mask_filter = MaskFilter::blur(BlurStyle::Normal, *value, false);
                chain
              }
            },

            //
            // matrices and formulæ taken from: https://www.w3.org/TR/filter-effects-1/
            //
            "brightness" => {
              let amt = value.max(0.0);
              let color_matrix = color_filters::matrix_row_major(&[
                amt,  0.0,  0.0,  0.0, 0.0,
                0.0,  amt,  0.0,  0.0, 0.0,
                0.0,  0.0,  amt,  0.0, 0.0,
                0.0,  0.0,  0.0,  1.0, 0.0
              ], None);
              image_filters::color_filter(color_matrix, chain, None)
            },
            "contrast" => {
              let amt = value.max(0.0);
              let ramp = get_contrast_lut(amt);
              let table = Some(&ramp);
              if let Some(color_table) = color_filters::table_argb(None, table, table, table){
                image_filters::color_filter(color_table, chain, None)
              }else{
                chain
              }
            },
            "grayscale" => {
              let amt = 1.0 - value.clamp(0.0, 1.0);
              let color_matrix = color_filters::matrix_row_major(&[
                (0.2126 + 0.7874 * amt), (0.7152 - 0.7152  * amt), (0.0722 - 0.0722 * amt), 0.0, 0.0,
                (0.2126 - 0.2126 * amt), (0.7152 + 0.2848  * amt), (0.0722 - 0.0722 * amt), 0.0, 0.0,
                (0.2126 - 0.2126 * amt), (0.7152 - 0.7152  * amt), (0.0722 + 0.9278 * amt), 0.0, 0.0,
                 0.0,                     0.0,                      0.0,                    1.0, 0.0
              ], None);
              image_filters::color_filter(color_matrix, chain, None)
            },
            "invert" => {
              let amt = value.clamp(0.0, 1.0);
              let ramp = get_invert_lut(amt);
              let table = Some(&ramp);
              if let Some(color_table) = color_filters::table_argb(None, table, table, table){
                image_filters::color_filter(color_table, chain, None)
              }else{
                chain
              }
            },
            "opacity" => {
              let amt = value.clamp(0.0, 1.0);
              let color_matrix = color_filters::matrix_row_major(&[
                1.0,  0.0,  0.0,  0.0,  0.0,
                0.0,  1.0,  0.0,  0.0,  0.0,
                0.0,  0.0,  1.0,  0.0,  0.0,
                0.0,  0.0,  0.0,  amt,  0.0
              ], None);
              image_filters::color_filter(color_matrix, chain, None)
            },
            "saturate" => {
              let amt = value.max(0.0);
              let color_matrix = color_filters::matrix_row_major(&[
                (0.2126 + 0.7874 * amt), (0.7152 - 0.7152 * amt), (0.0722 - 0.0722 * amt), 0.0, 0.0,
                (0.2126 - 0.2126 * amt), (0.7152 + 0.2848 * amt), (0.0722 - 0.0722 * amt), 0.0, 0.0,
                (0.2126 - 0.2126 * amt), (0.7152 - 0.7152 * amt), (0.0722 + 0.9278 * amt), 0.0, 0.0,
                 0.0,                     0.0,                     0.0,                    1.0, 0.0
              ], None);
              image_filters::color_filter(color_matrix, chain, None)
            },
            "sepia" => {
              let amt = 1.0 - value.clamp(0.0, 1.0);
              let color_matrix = color_filters::matrix_row_major(&[
                (0.393 + 0.607 * amt), (0.769 - 0.769 * amt), (0.189 - 0.189 * amt), 0.0, 0.0,
                (0.349 - 0.349 * amt), (0.686 + 0.314 * amt), (0.168 - 0.168 * amt), 0.0, 0.0,
                (0.272 - 0.272 * amt), (0.534 - 0.534 * amt), (0.131 + 0.869 * amt), 0.0, 0.0,
                 0.0,                   0.0,                   0.0,                  1.0, 0.0
              ], None);
              image_filters::color_filter(color_matrix, chain, None)
            },
            "hue-rotate" => {
              let (sin, cos) = to_radians(*value).sin_cos();
              let color_matrix = color_filters::matrix_row_major(&[
                (0.213 + cos*0.787 - sin*0.213), (0.715 - cos*0.715 - sin*0.715), (0.072 - cos*0.072 + sin*0.928), 0.0, 0.0,
                (0.213 - cos*0.213 + sin*0.143), (0.715 + cos*0.285 + sin*0.140), (0.072 - cos*0.072 - sin*0.283), 0.0, 0.0,
                (0.213 - cos*0.213 - sin*0.787), (0.715 - cos*0.715 + sin*0.715), (0.072 + cos*0.928 + sin*0.072), 0.0, 0.0,
                 0.0,                             0.0,                             0.0,                            1.0, 0.0
              ], None);
              image_filters::color_filter(color_matrix, chain, None)
            },
            _ => chain
          }
        }
      );

      let filters = Some(LastFilter{matrix, mask:mask_filter, image:image_filter});
      if raster{ self._raster = filters.clone(); }
      else{ self._vector = filters.clone(); }
      filters
    }).unwrap_or_else(|| {
      // Fallback: return a simple filter if creation fails
      LastFilter {
        matrix,
        mask: None,
        image: None
      }
    })
  }
}

#[derive(Copy, Clone)]
/// Image filtering quality levels
pub enum FilterQuality{
  /// No filtering
  None,
  /// Low quality filtering
  Low,
  /// Medium quality filtering
  Medium,
  /// High quality filtering
  High
}

#[derive(Copy, Clone)]
/// Image sampling configuration
pub struct ImageFilter {
  /// Enable image smoothing
  pub smoothing: bool,
  /// Filtering quality level
  pub quality: FilterQuality
}

impl ImageFilter {
  /// Get Skia sampling options from filter settings
  pub fn sampling(&self) -> SamplingOptions {
    let quality = if self.smoothing { self.quality } else { FilterQuality::None };
    match quality {
      FilterQuality::None   => SamplingOptions::new(FilterMode::Nearest, MipmapMode::None),
      FilterQuality::Low    => SamplingOptions::new(FilterMode::Linear,  MipmapMode::Nearest),
      FilterQuality::Medium => SamplingOptions::new(FilterMode::Linear,  MipmapMode::Linear),
      FilterQuality::High   => SamplingOptions::new(FilterMode::Linear,  MipmapMode::Linear)
    }
  }

}
