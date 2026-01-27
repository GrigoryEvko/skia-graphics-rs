//! Utility functions for the Skia Graphics library.
//!
//! This module provides common utilities for color parsing, matrix operations,
//! type conversions, and other helper functions used throughout the library.

#![allow(dead_code)]
use std::f32::consts::PI;
use css_color::Rgba;
use skia_safe::{Matrix, Color, RGB};

//
// Basic utilities
//

/// Check if two floats are approximately equal (within epsilon)
#[inline]
pub fn almost_equal(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.00001
}

/// Check if a float is approximately zero (within epsilon)
#[inline]
pub fn almost_zero(a: f32) -> bool {
    a.abs() < 0.00001
}

/// Convert radians to degrees
#[inline]
pub fn to_degrees(radians: f32) -> f32 {
    radians / PI * 180.0
}

/// Convert degrees to radians
#[inline]
pub fn to_radians(degrees: f32) -> f32 {
    degrees / 180.0 * PI
}



//
// Colors
//

/// Parse a CSS color string into a Skia Color.
///
/// Includes fast paths for common hex formats (#RGB, #RRGGBB, #RRGGBBAA)
/// to avoid the overhead of the full css-color parser.
#[inline]
pub fn css_to_color(css: &str) -> Option<Color> {
    let css = css.trim();
    let bytes = css.as_bytes();

    // Fast path for hex colors (most common in practice)
    if bytes.first() == Some(&b'#') {
        match bytes.len() {
            // #RGB format -> expand to #RRGGBB
            4 => {
                let r = parse_hex_digit(bytes[1])?;
                let g = parse_hex_digit(bytes[2])?;
                let b = parse_hex_digit(bytes[3])?;
                return Some(Color::from_argb(255, r * 17, g * 17, b * 17));
            }
            // #RGBA format -> expand to #RRGGBBAA
            5 => {
                let r = parse_hex_digit(bytes[1])?;
                let g = parse_hex_digit(bytes[2])?;
                let b = parse_hex_digit(bytes[3])?;
                let a = parse_hex_digit(bytes[4])?;
                return Some(Color::from_argb(a * 17, r * 17, g * 17, b * 17));
            }
            // #RRGGBB format
            7 => {
                let r = parse_hex_pair(bytes[1], bytes[2])?;
                let g = parse_hex_pair(bytes[3], bytes[4])?;
                let b = parse_hex_pair(bytes[5], bytes[6])?;
                return Some(Color::from_argb(255, r, g, b));
            }
            // #RRGGBBAA format
            9 => {
                let r = parse_hex_pair(bytes[1], bytes[2])?;
                let g = parse_hex_pair(bytes[3], bytes[4])?;
                let b = parse_hex_pair(bytes[5], bytes[6])?;
                let a = parse_hex_pair(bytes[7], bytes[8])?;
                return Some(Color::from_argb(a, r, g, b));
            }
            _ => {}
        }
    }

    // Fallback to css-color crate for complex formats (named colors, rgb(), hsl(), etc.)
    css.parse::<Rgba>().ok().map(|Rgba { red, green, blue, alpha }|
        Color::from_argb(
            (alpha * 255.0).round() as u8,
            (red * 255.0).round() as u8,
            (green * 255.0).round() as u8,
            (blue * 255.0).round() as u8,
        )
    )
}

/// Parse a single hex digit (0-9, a-f, A-F) to u8
#[inline(always)]
fn parse_hex_digit(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Parse a pair of hex digits to u8
#[inline(always)]
fn parse_hex_pair(hi: u8, lo: u8) -> Option<u8> {
    Some(parse_hex_digit(hi)? << 4 | parse_hex_digit(lo)?)
}

/// Convert a Skia Color to a CSS color string
#[inline]
pub fn color_to_css(color: &Color) -> String {
    let RGB { r, g, b } = color.to_rgb();
    match color.a() {
        255 => format!("#{:02x}{:02x}{:02x}", r, g, b),
        _ => {
            let alpha = format!("{:.3}", color.a() as f32 / 255.0);
            let alpha = alpha.trim_end_matches('0');
            format!("rgba({}, {}, {}, {})", r, g, b, if alpha == "0." { "0" } else { alpha })
        }
    }
}

//
// Matrices
//

/// Convert an array of floats to a Matrix
///
/// Accepts either 6 values (2x3 affine matrix) or 9 values (3x3 matrix)
#[inline]
pub fn to_matrix(t: &[f32]) -> Option<Matrix> {
    match t.len() {
        6 => Some(Matrix::new_all(t[0], t[1], t[2], t[3], t[4], t[5], 0.0, 0.0, 1.0)),
        9 => Some(Matrix::new_all(t[0], t[1], t[2], t[3], t[4], t[5], t[6], t[7], t[8])),
        _ => None
    }
}

//
// Image & ImageData
//

use skia_safe::{ColorType, ColorSpace};


/// Convert a color space name to a ColorSpace
#[inline]
pub fn to_color_space(mode_name: &str) -> ColorSpace {
    match mode_name {
        // TODO: add display-p3 support
        "srgb" => ColorSpace::new_srgb(),
        _ => ColorSpace::new_srgb()
    }
}

/// Convert a ColorSpace to its string representation
#[inline]
pub fn from_color_space(_mode: ColorSpace) -> &'static str {
    "srgb"
}

/// Convert a color type name to a ColorType
#[inline]
pub fn to_color_type(type_name: &str) -> ColorType {
    match type_name {
        "Alpha8" => ColorType::Alpha8,
        "RGB565" => ColorType::RGB565,
        "ARGB4444" => ColorType::ARGB4444,
        "RGBA1010102" => ColorType::RGBA1010102,
        "BGRA1010102" => ColorType::BGRA1010102,
        "RGB101010x" => ColorType::RGB101010x,
        "BGR101010x" => ColorType::BGR101010x,
        "Gray8" => ColorType::Gray8,
        "RGBAF16Norm" => ColorType::RGBAF16Norm,
        "RGBAF16" => ColorType::RGBAF16,
        "RGBAF32" => ColorType::RGBAF32,
        "R8G8UNorm" => ColorType::R8G8UNorm,
        "A16Float" => ColorType::A16Float,
        "R16G16Float" => ColorType::R16G16Float,
        "A16UNorm" => ColorType::A16UNorm,
        "R16G16UNorm" => ColorType::R16G16UNorm,
        "R16G16B16A16UNorm" => ColorType::R16G16B16A16UNorm,
        "SRGBA8888" => ColorType::SRGBA8888,
        "R8UNorm" => ColorType::R8UNorm,
        "N32" => ColorType::N32,
        "RGB888x" | "rgb" => ColorType::RGB888x,
        "BGRA8888" | "bgra" => ColorType::BGRA8888,
        "RGBA8888" | "rgba" => ColorType::RGBA8888,
        _ => ColorType::RGBA8888,
    }
}

/// Convert a ColorType to its string representation
#[inline]
pub fn from_color_type(color_type: ColorType) -> &'static str {
    match color_type {
        ColorType::Alpha8 => "Alpha8",
        ColorType::RGB565 => "RGB565",
        ColorType::ARGB4444 => "ARGB4444",
        ColorType::RGBA8888 => "RGBA8888",
        ColorType::RGB888x => "RGB888x",
        ColorType::BGRA8888 => "BGRA8888",
        ColorType::RGBA1010102 => "RGBA1010102",
        ColorType::BGRA1010102 => "BGRA1010102",
        ColorType::RGB101010x => "RGB101010x",
        ColorType::BGR101010x => "BGR101010x",
        ColorType::Gray8 => "Gray8",
        ColorType::RGBAF16Norm => "RGBAF16Norm",
        ColorType::RGBAF16 => "RGBAF16",
        ColorType::RGBAF32 => "RGBAF32",
        ColorType::R8G8UNorm => "R8G8UNorm",
        ColorType::A16Float => "A16Float",
        ColorType::R16G16Float => "R16G16Float",
        ColorType::A16UNorm => "A16UNorm",
        ColorType::R16G16UNorm => "R16G16UNorm",
        ColorType::R16G16B16A16UNorm => "R16G16B16A16UNorm",
        ColorType::SRGBA8888 => "SRGBA8888",
        ColorType::R8UNorm => "R8UNorm",
        _ => "unknown"
    }
}

//
// ExportOptions
//

use crate::context::page::ExportOptions;

/// Create ExportOptions from individual parameters
pub fn create_export_options(
    format: impl Into<std::borrow::Cow<'static, str>>,
    quality: f32,
    density: f32,
    jpeg_downsample: bool,
    matte: Option<Color>,
    msaa: Option<usize>,
    color_type: ColorType,
    text_contrast: f32,
    text_gamma: f32,
    outline: bool,
) -> ExportOptions {
    let color_space = ColorSpace::new_srgb();
    
    ExportOptions {
        format: format.into(),
        quality,
        density,
        outline,
        matte,
        msaa,
        color_type,
        color_space,
        jpeg_downsample,
        text_contrast,
        text_gamma,
    }
}


//
// Filters
//

use crate::filter::FilterQuality;

/// Convert filter quality name to FilterQuality enum
#[inline]
pub fn to_filter_quality(mode_name: &str) -> Option<FilterQuality> {
  let mode = match mode_name.to_lowercase().as_str(){
    "low" => FilterQuality::Low,
    "medium" => FilterQuality::Medium,
    "high" => FilterQuality::High,
    _ => return None
  };
  Some(mode)
}

/// Convert FilterQuality to string name
#[inline]
pub fn from_filter_quality(mode: FilterQuality) -> &'static str {
    match mode {
        FilterQuality::Low => "low",
        FilterQuality::Medium => "medium",
        FilterQuality::High => "high",
        _ => "low"
    }
}


//
// Skia Enums
//

use skia_safe::{TileMode, TileMode::{Decal, Repeat}};
/// Convert CSS repeat mode to Skia tile modes
#[inline]
pub fn to_repeat_mode(repeat: &str) -> Option<(TileMode, TileMode)> {
  let mode = match repeat.to_lowercase().as_str() {
    "repeat" | "" => (Repeat, Repeat),
    "repeat-x" => (Repeat, Decal),
    "repeat-y" => (Decal, Repeat),
    "no-repeat" => (Decal, Decal),
    _ => return None
  };
  Some(mode)
}

use skia_safe::PaintCap;
/// Convert stroke cap name to Skia PaintCap
#[inline]
pub fn to_stroke_cap(mode_name: &str) -> Option<PaintCap> {
  let mode = match mode_name.to_lowercase().as_str(){
    "butt" => PaintCap::Butt,
    "round" => PaintCap::Round,
    "square" => PaintCap::Square,
        _ => return None
  };
  Some(mode)
}

/// Convert Skia PaintCap to string name
#[inline]
pub fn from_stroke_cap(mode: PaintCap) -> &'static str {
    match mode {
        PaintCap::Butt => "butt",
        PaintCap::Round => "round",
        PaintCap::Square => "square",
    }
}

use skia_safe::PaintJoin;
/// Convert stroke join name to Skia PaintJoin
#[inline]
pub fn to_stroke_join(mode_name: &str) -> Option<PaintJoin> {
  let mode = match mode_name.to_lowercase().as_str(){
    "miter" => PaintJoin::Miter,
    "round" => PaintJoin::Round,
    "bevel" => PaintJoin::Bevel,
    _ => return None
  };
  Some(mode)
}

/// Convert Skia PaintJoin to string name
#[inline]
pub fn from_stroke_join(mode: PaintJoin) -> &'static str {
    match mode {
        PaintJoin::Miter => "miter",
        PaintJoin::Round => "round",
        PaintJoin::Bevel => "bevel",
    }
}


use skia_safe::BlendMode;
/// Convert blend mode name to Skia BlendMode
#[inline]
pub fn to_blend_mode(mode_name: &str) -> Option<BlendMode> {
  let mode = match mode_name.to_lowercase().as_str(){
    "source-over" => BlendMode::SrcOver,
    "destination-over" => BlendMode::DstOver,
    "copy" => BlendMode::Src,
    "destination" => BlendMode::Dst,
    "clear" => BlendMode::Clear,
    "source-in" => BlendMode::SrcIn,
    "destination-in" => BlendMode::DstIn,
    "source-out" => BlendMode::SrcOut,
    "destination-out" => BlendMode::DstOut,
    "source-atop" => BlendMode::SrcATop,
    "destination-atop" => BlendMode::DstATop,
    "xor" => BlendMode::Xor,
    "lighter" => BlendMode::Plus,
    "multiply" => BlendMode::Multiply,
    "screen" => BlendMode::Screen,
    "overlay" => BlendMode::Overlay,
    "darken" => BlendMode::Darken,
    "lighten" => BlendMode::Lighten,
    "color-dodge" => BlendMode::ColorDodge,
    "color-burn" => BlendMode::ColorBurn,
    "hard-light" => BlendMode::HardLight,
    "soft-light" => BlendMode::SoftLight,
    "difference" => BlendMode::Difference,
    "exclusion" => BlendMode::Exclusion,
    "hue" => BlendMode::Hue,
    "saturation" => BlendMode::Saturation,
    "color" => BlendMode::Color,
    "luminosity" => BlendMode::Luminosity,
    _ => return None
  };
  Some(mode)
}

/// Convert Skia BlendMode to string name
#[inline]
pub fn from_blend_mode(mode: BlendMode) -> &'static str {
    match mode {
        BlendMode::SrcOver => "source-over",
        BlendMode::DstOver => "destination-over",
        BlendMode::Src => "copy",
        BlendMode::Dst => "destination",
        BlendMode::Clear => "clear",
        BlendMode::SrcIn => "source-in",
        BlendMode::DstIn => "destination-in",
        BlendMode::SrcOut => "source-out",
        BlendMode::DstOut => "destination-out",
        BlendMode::SrcATop => "source-atop",
        BlendMode::DstATop => "destination-atop",
        BlendMode::Xor => "xor",
        BlendMode::Plus => "lighter",
        BlendMode::Multiply => "multiply",
        BlendMode::Screen => "screen",
        BlendMode::Overlay => "overlay",
        BlendMode::Darken => "darken",
        BlendMode::Lighten => "lighten",
        BlendMode::ColorDodge => "color-dodge",
        BlendMode::ColorBurn => "color-burn",
        BlendMode::HardLight => "hard-light",
        BlendMode::SoftLight => "soft-light",
        BlendMode::Difference => "difference",
        BlendMode::Exclusion => "exclusion",
        BlendMode::Hue => "hue",
        BlendMode::Saturation => "saturation",
        BlendMode::Color => "color",
        BlendMode::Luminosity => "luminosity",
        _ => "source-over"
    }
}

use skia_safe::PathOp;
/// Convert path operation name to Skia PathOp
#[inline]
pub fn to_path_op(op_name: &str) -> Option<PathOp> {
  let op = match op_name.to_lowercase().as_str() {
    "difference" => PathOp::Difference,
    "intersect" => PathOp::Intersect,
    "union" => PathOp::Union,
    "xor" => PathOp::XOR,
    "reversedifference" | "complement" => PathOp::ReverseDifference,
    _ => return None
  };
  Some(op)
}

use skia_safe::path_1d_path_effect;
/// Convert 1D path effect style name to Skia enum
#[inline]
pub fn to_1d_style(mode_name: &str) -> Option<path_1d_path_effect::Style> {
  let mode = match mode_name.to_lowercase().as_str(){
    "move" => path_1d_path_effect::Style::Translate,
    "turn" => path_1d_path_effect::Style::Rotate,
    "follow" => path_1d_path_effect::Style::Morph,
    _ => return None
  };
  Some(mode)
}

/// Convert Skia 1D path effect style to string name
#[inline]
pub fn from_1d_style(mode: path_1d_path_effect::Style) -> &'static str {
    match mode {
        path_1d_path_effect::Style::Translate => "move",
        path_1d_path_effect::Style::Rotate => "turn",
        path_1d_path_effect::Style::Morph => "follow"
    }
}

use skia_safe::PathFillType;

/// Convert a fill rule string to PathFillType
#[inline]
pub fn to_fill_rule(rule: &str) -> Option<PathFillType> {
    match rule {
        "nonzero" => Some(PathFillType::Winding),
        "evenodd" => Some(PathFillType::EvenOdd),
        _ => None
    }
}

/// Get a fill rule from a string, with a default value
#[inline]
pub fn fill_rule_or_default(rule: Option<&str>, default: &str) -> PathFillType {
    rule.or(Some(default))
        .and_then(to_fill_rule)
        .unwrap_or(PathFillType::Winding)
}

use crate::gpu::RenderingEngine;
/// Convert engine name to RenderingEngine enum
#[inline]
pub fn to_engine(engine_name: &str) -> Option<RenderingEngine> {
  let mode = match engine_name.to_lowercase().as_str(){
    "gpu" => RenderingEngine::GPU,
    "cpu" => RenderingEngine::CPU,
    _ => return None
  };
  Some(mode)
}

/// Convert RenderingEngine to string name
#[inline]
pub fn from_engine(engine: RenderingEngine) -> &'static str {
    match engine {
        RenderingEngine::GPU => "gpu",
        RenderingEngine::CPU => "cpu",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_css_to_color_rgb_short() {
        // #RGB format (shorthand)
        let color = css_to_color("#f00").unwrap();
        assert_eq!(color.r(), 255);
        assert_eq!(color.g(), 0);
        assert_eq!(color.b(), 0);
        assert_eq!(color.a(), 255);

        let color = css_to_color("#0f0").unwrap();
        assert_eq!(color.r(), 0);
        assert_eq!(color.g(), 255);
        assert_eq!(color.b(), 0);

        let color = css_to_color("#00f").unwrap();
        assert_eq!(color.r(), 0);
        assert_eq!(color.g(), 0);
        assert_eq!(color.b(), 255);

        // Mixed case
        let color = css_to_color("#AbC").unwrap();
        assert_eq!(color.r(), 0xAA);
        assert_eq!(color.g(), 0xBB);
        assert_eq!(color.b(), 0xCC);
    }

    #[test]
    fn test_css_to_color_rgba_short() {
        // #RGBA format (shorthand with alpha)
        let color = css_to_color("#f008").unwrap();
        assert_eq!(color.r(), 255);
        assert_eq!(color.g(), 0);
        assert_eq!(color.b(), 0);
        assert_eq!(color.a(), 0x88);

        let color = css_to_color("#0000").unwrap();
        assert_eq!(color.r(), 0);
        assert_eq!(color.g(), 0);
        assert_eq!(color.b(), 0);
        assert_eq!(color.a(), 0);
    }

    #[test]
    fn test_css_to_color_rrggbb() {
        // #RRGGBB format
        let color = css_to_color("#ff0000").unwrap();
        assert_eq!(color.r(), 255);
        assert_eq!(color.g(), 0);
        assert_eq!(color.b(), 0);
        assert_eq!(color.a(), 255);

        let color = css_to_color("#00ff00").unwrap();
        assert_eq!(color.r(), 0);
        assert_eq!(color.g(), 255);
        assert_eq!(color.b(), 0);

        let color = css_to_color("#0000ff").unwrap();
        assert_eq!(color.r(), 0);
        assert_eq!(color.g(), 0);
        assert_eq!(color.b(), 255);

        let color = css_to_color("#AABBCC").unwrap();
        assert_eq!(color.r(), 0xAA);
        assert_eq!(color.g(), 0xBB);
        assert_eq!(color.b(), 0xCC);
    }

    #[test]
    fn test_css_to_color_rrggbbaa() {
        // #RRGGBBAA format
        let color = css_to_color("#ff000080").unwrap();
        assert_eq!(color.r(), 255);
        assert_eq!(color.g(), 0);
        assert_eq!(color.b(), 0);
        assert_eq!(color.a(), 0x80);

        let color = css_to_color("#00000000").unwrap();
        assert_eq!(color.a(), 0);

        let color = css_to_color("#ffffffff").unwrap();
        assert_eq!(color.r(), 255);
        assert_eq!(color.g(), 255);
        assert_eq!(color.b(), 255);
        assert_eq!(color.a(), 255);
    }

    #[test]
    fn test_css_to_color_with_whitespace() {
        // Should trim whitespace
        let color = css_to_color("  #ff0000  ").unwrap();
        assert_eq!(color.r(), 255);
        assert_eq!(color.g(), 0);
        assert_eq!(color.b(), 0);
    }

    #[test]
    fn test_css_to_color_named_colors() {
        // Named colors go through css-color crate fallback
        let color = css_to_color("red").unwrap();
        assert_eq!(color.r(), 255);
        assert_eq!(color.g(), 0);
        assert_eq!(color.b(), 0);

        let color = css_to_color("blue").unwrap();
        assert_eq!(color.r(), 0);
        assert_eq!(color.g(), 0);
        assert_eq!(color.b(), 255);
    }

    #[test]
    fn test_css_to_color_rgb_function() {
        // rgb() function goes through css-color crate fallback
        let color = css_to_color("rgb(255, 0, 0)").unwrap();
        assert_eq!(color.r(), 255);
        assert_eq!(color.g(), 0);
        assert_eq!(color.b(), 0);
    }

    #[test]
    fn test_css_to_color_invalid() {
        // Invalid colors should return None
        assert!(css_to_color("#gg0000").is_none());
        assert!(css_to_color("notacolor").is_none());
        assert!(css_to_color("#").is_none());
        assert!(css_to_color("#12").is_none());
    }

    #[test]
    fn test_color_roundtrip() {
        // Test that colors can roundtrip through css_to_color and color_to_css
        let original = "#aabbcc";
        let color = css_to_color(original).unwrap();
        let css = color_to_css(&color);
        assert_eq!(css, original);
    }
}

