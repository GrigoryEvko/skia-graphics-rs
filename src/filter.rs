#![allow(unused_mut)]
#![allow(unused_imports)]
#![allow(unused_variables)]
#![allow(dead_code)]
use std::fmt;
use skia_safe::{Paint, Matrix, Point, Color, MaskFilter, ImageFilter as SkImageFilter,
                BlurStyle, FilterMode, MipmapMode, SamplingOptions, TileMode, ColorSpace,
                image_filters, color_filters, table_color_filter};

use crate::utils::*;
use crate::error::{Result, SkiaGraphicsError};

/// Parse a CSS length value (e.g. "10px", "2em")
fn parse_length(s: &str) -> Option<f32> {
    let s = s.trim();
    if s.ends_with("px") {
        s.trim_end_matches("px").parse().ok()
    } else if s.ends_with("em") {
        s.trim_end_matches("em").parse::<f32>().ok().map(|v| v * 16.0)
    } else {
        s.parse().ok()
    }
}

/// Parse a CSS angle value (e.g. "90deg", "1.57rad")
fn parse_angle(s: &str) -> Option<f32> {
    let s = s.trim();
    if s.ends_with("deg") {
        s.trim_end_matches("deg").parse().ok()
    } else if s.ends_with("rad") {
        s.trim_end_matches("rad").parse::<f32>().ok().map(|v| v.to_degrees())
    } else if s.ends_with("turn") {
        s.trim_end_matches("turn").parse::<f32>().ok().map(|v| v * 360.0)
    } else {
        // Default to degrees
        s.parse().ok()
    }
}

/// Parse a CSS color value
fn parse_color(s: &str) -> Option<Color> {
    // Simple color parsing - could be expanded
    match s.trim() {
        "black" => Some(Color::BLACK),
        "white" => Some(Color::WHITE),
        "red" => Some(Color::RED),
        "green" => Some(Color::GREEN),
        "blue" => Some(Color::BLUE),
        "transparent" => Some(Color::TRANSPARENT),
        s if s.starts_with('#') => {
            // Parse hex color
            if s.len() == 7 {
                let r = u8::from_str_radix(&s[1..3], 16).ok()?;
                let g = u8::from_str_radix(&s[3..5], 16).ok()?;
                let b = u8::from_str_radix(&s[5..7], 16).ok()?;
                Some(Color::from_rgb(r, g, b))
            } else {
                None
            }
        }
        _ => None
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
    if self.matrix.scale_x() == matrix.scale_x() && self.matrix.scale_y() == matrix.scale_y(){
      Some(self.clone())
    }else{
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
    let filter_re = regex::Regex::new(r"(\w+[-\w]*)\s*\(([^)]*)\)").map_err(|e| SkiaGraphicsError::FilterError(e.to_string()))?;
    
    for cap in filter_re.captures_iter(css) {
      let name = &cap[1];
      let args = &cap[2];
      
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
          let parts: Vec<&str> = args.split_whitespace().collect();
          if parts.len() >= 3 {
            let x = parse_length(parts[0]).unwrap_or(0.0);
            let y = parse_length(parts[1]).unwrap_or(0.0);
            let blur = parse_length(parts[2]).unwrap_or(0.0);
            let color = if parts.len() > 3 {
              parse_color(&parts[3..].join(" ")).unwrap_or(Color::BLACK)
            } else {
              Color::BLACK
            };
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
  
  /// Convert the filter back to CSS string
  pub fn to_string(&self) -> String {
    self.css.clone()
  }

  /// Apply filters to a paint object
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
              let mut ramp = [0u8; 256];
              for (i, val) in ramp.iter_mut().take(256).enumerate() {
                let orig = i as f32;
                *val = (127.0 + amt * orig - (127.0 * amt )) as u8;
              }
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
              let mut ramp = [0u8; 256];
              for (i, val) in ramp.iter_mut().take(256).enumerate().map(|(i,v)| (i as f32, v)) {
                let (orig, inv) = (i, 255.0-i);
                *val = (orig * (1.0 - amt) + inv * amt) as u8;
              }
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
              let cos = to_radians(*value).cos();
              let sin = to_radians(*value).sin();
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
