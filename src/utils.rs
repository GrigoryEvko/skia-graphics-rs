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
pub fn almost_equal(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.00001
}

/// Check if a float is approximately zero (within epsilon)
pub fn almost_zero(a: f32) -> bool {
    a.abs() < 0.00001
}

/// Convert radians to degrees
pub fn to_degrees(radians: f32) -> f32 {
    radians / PI * 180.0
}

/// Convert degrees to radians
pub fn to_radians(degrees: f32) -> f32 {
    degrees / 180.0 * PI
}



//
// Colors
//

/// Parse a CSS color string into a Skia Color
pub fn css_to_color(css: &str) -> Option<Color> {
    css.parse::<Rgba>().ok().map(|Rgba { red, green, blue, alpha }|
        Color::from_argb(
            (alpha * 255.0).round() as u8,
            (red * 255.0).round() as u8,
            (green * 255.0).round() as u8,
            (blue * 255.0).round() as u8,
        )
    )
}

/// Convert a Skia Color to a CSS color string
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
pub fn to_color_space(mode_name: &str) -> ColorSpace {
    match mode_name {
        // TODO: add display-p3 support
        "srgb" => ColorSpace::new_srgb(),
        _ => ColorSpace::new_srgb()
    }
}

/// Convert a ColorSpace to its string representation
pub fn from_color_space(_mode: ColorSpace) -> String {
    "srgb".to_string()
}

/// Convert a color type name to a ColorType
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
pub fn from_color_type(color_type: ColorType) -> String {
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
    }.to_string()
}

//
// ExportOptions
//

use crate::context::page::ExportOptions;

/// Create ExportOptions from individual parameters
pub fn create_export_options(
    format: String,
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
        format,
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
pub fn to_filter_quality(mode_name:&str) -> Option<FilterQuality>{
  let mode = match mode_name.to_lowercase().as_str(){
    "low" => FilterQuality::Low,
    "medium" => FilterQuality::Medium,
    "high" => FilterQuality::High,
    _ => return None
  };
  Some(mode)
}

/// Convert FilterQuality to string name
pub fn from_filter_quality(mode:FilterQuality) -> String{
  match mode{
    FilterQuality::Low => "low",
    FilterQuality::Medium => "medium",
    FilterQuality::High => "high",
    _ => "low"
  }.to_string()
}


//
// Skia Enums
//

use skia_safe::{TileMode, TileMode::{Decal, Repeat}};
/// Convert CSS repeat mode to Skia tile modes
pub fn to_repeat_mode(repeat:&str) -> Option<(TileMode, TileMode)> {
  let mode = match repeat.to_lowercase().as_str() {
    "repeat" | "" => (Repeat, Repeat),
    "repeat-x" => (Repeat, Decal),
    "repeat-y" => (Decal, Repeat),
    "no-repeat" => (Decal, Decal),
    _ => return None
  };
  Some(mode)
}

use skia_safe::{PaintCap};
/// Convert stroke cap name to Skia PaintCap
pub fn to_stroke_cap(mode_name:&str) -> Option<PaintCap>{
  let mode = match mode_name.to_lowercase().as_str(){
    "butt" => PaintCap::Butt,
    "round" => PaintCap::Round,
    "square" => PaintCap::Square,
        _ => return None
  };
  Some(mode)
}

/// Convert Skia PaintCap to string name
pub fn from_stroke_cap(mode:PaintCap) -> String{
  match mode{
    PaintCap::Butt => "butt",
    PaintCap::Round => "round",
    PaintCap::Square => "square",
  }.to_string()
}

use skia_safe::{PaintJoin};
/// Convert stroke join name to Skia PaintJoin
pub fn to_stroke_join(mode_name:&str) -> Option<PaintJoin>{
  let mode = match mode_name.to_lowercase().as_str(){
    "miter" => PaintJoin::Miter,
    "round" => PaintJoin::Round,
    "bevel" => PaintJoin::Bevel,
    _ => return None
  };
  Some(mode)
}

/// Convert Skia PaintJoin to string name
pub fn from_stroke_join(mode:PaintJoin) -> String{
  match mode{
    PaintJoin::Miter => "miter",
    PaintJoin::Round => "round",
    PaintJoin::Bevel => "bevel",
  }.to_string()
}


use skia_safe::{BlendMode};
/// Convert blend mode name to Skia BlendMode
pub fn to_blend_mode(mode_name:&str) -> Option<BlendMode>{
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
pub fn from_blend_mode(mode:BlendMode) -> String{
  match mode{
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
  }.to_string()
}

use skia_safe::{PathOp};
/// Convert path operation name to Skia PathOp
pub fn to_path_op(op_name:&str) -> Option<PathOp> {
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
pub fn to_1d_style(mode_name:&str) -> Option<path_1d_path_effect::Style>{
  let mode = match mode_name.to_lowercase().as_str(){
    "move" => path_1d_path_effect::Style::Translate,
    "turn" => path_1d_path_effect::Style::Rotate,
    "follow" => path_1d_path_effect::Style::Morph,
    _ => return None
  };
  Some(mode)
}

/// Convert Skia 1D path effect style to string name
pub fn from_1d_style(mode:path_1d_path_effect::Style) -> String{
  match mode{
    path_1d_path_effect::Style::Translate => "move",
    path_1d_path_effect::Style::Rotate => "turn",
    path_1d_path_effect::Style::Morph => "follow"
  }.to_string()
}

use skia_safe::PathFillType;

/// Convert a fill rule string to PathFillType
pub fn to_fill_rule(rule: &str) -> Option<PathFillType> {
    match rule {
        "nonzero" => Some(PathFillType::Winding),
        "evenodd" => Some(PathFillType::EvenOdd),
        _ => None
    }
}

/// Get a fill rule from a string, with a default value
pub fn fill_rule_or_default(rule: Option<&str>, default: &str) -> PathFillType {
    rule.or(Some(default))
        .and_then(to_fill_rule)
        .unwrap_or(PathFillType::Winding)
}

use crate::gpu::RenderingEngine;
/// Convert engine name to RenderingEngine enum
pub fn to_engine(engine_name:&str) -> Option<RenderingEngine>{
  let mode = match engine_name.to_lowercase().as_str(){
    "gpu" => RenderingEngine::GPU,
    "cpu" => RenderingEngine::CPU,
    _ => return None
  };
  Some(mode)
}

/// Convert RenderingEngine to string name
pub fn from_engine(engine:RenderingEngine) -> String{
  match engine{
    RenderingEngine::GPU => "gpu",
    RenderingEngine::CPU => "cpu",
  }.to_string()
}

