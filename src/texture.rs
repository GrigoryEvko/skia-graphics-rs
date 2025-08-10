//! Canvas texture patterns for advanced drawing effects.
//!
//! This module provides the CanvasTexture struct which can apply texture patterns
//! to drawing operations, including line patterns and custom path-based patterns.

use std::cell::RefCell;
use std::rc::Rc;
use std::f32::consts::PI;
use skia_safe::{Path, Color, Color4f, Matrix, Paint, PaintStyle, PaintCap, Point};
use skia_safe::{line_2d_path_effect, path_2d_path_effect};

#[derive(Clone)]
struct Texture {
    path: Option<Path>,
    color: Color,
    line: f32,
    cap: PaintCap,
    angle: f32,
    scale: (f32, f32),
    shift: (f32, f32),
}

impl Default for Texture {
  fn default() -> Self {
    Texture{path:None, color:Color::BLACK, line:1.0, cap:PaintCap::Butt, angle:0.0, scale:(1.0, 1.0), shift:(0.0, 0.0)}
  }
}

/// A texture pattern that can be applied to drawing operations
/// 
/// CanvasTexture supports two types of patterns:
/// - Line patterns: Regular line hatching at a specified angle and spacing
/// - Path patterns: Custom shapes repeated as a pattern
#[derive(Clone)]
pub struct CanvasTexture {
    texture: Rc<RefCell<Texture>>,
    /// Whether to draw the texture outline instead of filling
    pub outline: bool,
}

impl CanvasTexture {
    /// Create a new line-based texture pattern
    /// 
    /// # Arguments
    /// * `line` - Line width for the pattern
    /// * `angle` - Rotation angle in radians
    /// * `spacing` - Pattern spacing as (horizontal, vertical)
    /// * `offset` - Pattern offset as (x, y)
    /// * `color` - Line color
    /// * `cap` - Line cap style
    /// * `outline` - Whether to draw outline instead of fill
    pub fn new_line(
        line: f32,
        angle: f32,
        spacing: (f32, f32),
        offset: (f32, f32),
        color: Color,
        cap: PaintCap,
        outline: bool,
    ) -> Self {
        let texture = Texture {
            path: None,
            color,
            line,
            cap,
            angle,
            scale: spacing,
            shift: offset,
        };
        CanvasTexture {
            texture: Rc::new(RefCell::new(texture)),
            outline,
        }
    }

    /// Create a new path-based texture pattern
    /// 
    /// # Arguments
    /// * `path` - The path to use as a pattern
    /// * `line` - Line width (0 for filled patterns)
    /// * `angle` - Rotation angle in radians
    /// * `spacing` - Pattern spacing as (horizontal, vertical)
    /// * `offset` - Pattern offset as (x, y)
    /// * `color` - Pattern color
    /// * `cap` - Line cap style (only used if line > 0)
    /// * `outline` - Whether to draw outline instead of fill
    pub fn new_path(
        path: Path,
        line: f32,
        angle: f32,
        spacing: (f32, f32),
        offset: (f32, f32),
        color: Color,
        cap: PaintCap,
        outline: bool,
    ) -> Self {
        let texture = Texture {
            path: Some(path),
            color,
            line,
            cap,
            angle,
            scale: spacing,
            shift: offset,
        };
        CanvasTexture {
            texture: Rc::new(RefCell::new(texture)),
            outline,
        }
    }

    /// Check if this texture is path-based (true) or line-based (false)
    pub fn is_path_texture(&self) -> bool {
        self.texture.borrow().path.is_some()
    }
    /// Apply this texture to a paint object
    /// 
    /// Modifies the paint to use this texture's pattern with the specified alpha.
    pub fn mix_into(&self, paint: &mut Paint, alpha: f32) {
    let tile = self.texture.borrow();

    let mut matrix = Matrix::new_identity();
    matrix
      .pre_translate(tile.shift)
      .pre_rotate(180.0 * tile.angle / PI, None);

    match &tile.path {
      Some(path) => {
        let path = path.with_transform(&Matrix::rotate_rad(tile.angle));
        matrix.pre_scale(tile.scale, None);
        paint.set_path_effect(path_2d_path_effect::new(&matrix, &path));
      }
      None => {
        let scale = tile.scale.0.max(tile.scale.1);
        matrix.pre_scale((scale, scale), None);
        paint.set_path_effect(line_2d_path_effect::new(tile.line, &matrix));
      }
    };

    if tile.line > 0.0{
      paint.set_stroke_width(tile.line);
      paint.set_stroke_cap(tile.cap);
      paint.set_style(PaintStyle::Stroke);
    }else{
      paint.set_style(PaintStyle::Fill);
    }

    let mut color:Color4f = tile.color.into();
    color.a *= alpha;
    paint.set_color(color.to_color());
  }

    /// Whether this texture should use clipping when drawing
    pub fn use_clip(&self) -> bool {
    !self.outline
  }

    /// Get the pattern spacing
    pub fn spacing(&self) -> Point {
    let tile = self.texture.borrow();
    tile.scale.into()
  }

    /// Get the texture color with applied alpha
    pub fn to_color(&self, alpha: f32) -> Color {
    let tile = self.texture.borrow();
    let mut color:Color4f = tile.color.into();
    color.a *= alpha;
    color.to_color()
  }

}