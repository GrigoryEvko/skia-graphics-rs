//! Gradient support for 2D graphics operations.
//!
//! This module provides gradient functionality including linear, radial, and conic gradients
//! that can be used as fill and stroke styles in canvas operations.

use skia_safe::{Shader, Color, Point, TileMode, Matrix};
use skia_safe::{gradient_shader, gradient_shader::GradientShaderColors::Colors};

use crate::utils::*;
use crate::error::Result;

/// Internal gradient representation supporting different gradient types
#[derive(Debug, Clone)]
enum Gradient {
    /// Linear gradient between two points
    Linear {
        start: Point,
        end: Point,
        stops: Vec<f32>,
        colors: Vec<Color>,
    },
    /// Radial gradient between two circles
    Radial {
        start_point: Point,
        start_radius: f32,
        end_point: Point,
        end_radius: f32,
        stops: Vec<f32>,
        colors: Vec<Color>,
    },
    /// Conic (angular) gradient around a center point
    Conic {
        center: Point,
        angle: f32,
        stops: Vec<f32>,
        colors: Vec<Color>,
    }
}

impl Gradient {
    /// Get reference to the colors
    #[inline]
    fn get_colors(&self) -> &Vec<Color> {
        match self {
            Gradient::Linear { colors, .. } => colors,
            Gradient::Radial { colors, .. } => colors,
            Gradient::Conic { colors, .. } => colors,
        }
    }

    /// Add a color stop at the specified offset
    ///
    /// Appends the color stop without maintaining sorted order.
    /// Sorting is deferred to shader creation time for O(n log n) total complexity
    /// instead of O(n^2) from repeated sorted insertions.
    #[inline]
    fn add_stop(&mut self, offset: f32, color: Color) {
        match self {
            Gradient::Linear { colors, stops, .. } |
            Gradient::Radial { colors, stops, .. } |
            Gradient::Conic { colors, stops, .. } => {
                stops.push(offset);
                colors.push(color);
            }
        }
    }

    /// Returns sorted copies of stops and colors for shader creation.
    ///
    /// Sorts by stop offset value. NaN values are treated as equal to any other value
    /// to prevent panics, with debug assertions to catch issues during development.
    #[inline]
    fn sorted_stops_and_colors(&self) -> (Vec<f32>, Vec<Color>) {
        let (stops, colors) = match self {
            Gradient::Linear { stops, colors, .. } |
            Gradient::Radial { stops, colors, .. } |
            Gradient::Conic { stops, colors, .. } => (stops, colors),
        };

        if stops.is_empty() {
            return (vec![], vec![]);
        }

        // Create index permutation sorted by stop values
        let mut indices: Vec<usize> = (0..stops.len()).collect();
        indices.sort_by(|&a, &b| {
            stops[a].partial_cmp(&stops[b]).unwrap_or_else(|| {
                debug_assert!(
                    false,
                    "NaN value in gradient color stop offset: stops[{}]={}, stops[{}]={}",
                    a, stops[a], b, stops[b]
                );
                std::cmp::Ordering::Equal
            })
        });

        // Apply permutation to both vectors
        let sorted_stops: Vec<f32> = indices.iter().map(|&i| stops[i]).collect();
        let sorted_colors: Vec<Color> = indices.iter().map(|&i| colors[i]).collect();

        (sorted_stops, sorted_colors)
    }
}

/// A canvas gradient that can be used as a fill or stroke style.
///
/// `CanvasGradient` represents a gradient pattern that can be applied to drawing operations.
/// It supports linear, radial, and conic gradients with customizable color stops.
///
/// # Memory Model
///
/// Unlike the JavaScript Canvas API where gradients use shared mutable state (`Rc<RefCell<>>`),
/// this pure Rust implementation uses direct ownership. This is an intentional design choice
/// that aligns with Rust's ownership principles and avoids shared mutable state.
///
/// ## Implications
///
/// - Gradients are **cloned** when assigned to fill/stroke styles, not shared
/// - Modifying a gradient after assignment does **not** affect previously assigned styles
/// - This provides thread-safety and eliminates runtime borrow checking overhead
///
/// ## Usage Patterns
///
/// ```rust
/// use skia_graphics_rs::{CanvasGradient, Color};
///
/// // Create and configure a gradient
/// let mut gradient = CanvasGradient::linear(0.0, 0.0, 100.0, 100.0);
/// gradient.add_color_stop(0.0, Color::RED)?;
/// gradient.add_color_stop(1.0, Color::BLUE)?;
///
/// // Clone for reuse - modifications to original won't affect the clone
/// let gradient2 = gradient.clone();
///
/// // If you need shared mutable state (rare), wrap in Arc<RwLock<>>:
/// // let shared = Arc::new(RwLock::new(gradient));
/// # Ok::<(), skia_graphics_rs::error::SkiaGraphicsError>(())
/// ```
#[derive(Debug, Clone)]
pub struct CanvasGradient {
    gradient: Gradient,
}

impl CanvasGradient {
    /// Create a linear gradient between two points
    #[inline]
    pub fn linear(x1: f32, y1: f32, x2: f32, y2: f32) -> Self {
        let start = Point::new(x1, y1);
        let end = Point::new(x2, y2);
        let gradient = Gradient::Linear { 
            start, 
            end, 
            stops: vec![], 
            colors: vec![] 
        };
        Self { gradient }
    }

    /// Create a radial gradient between two circles
    #[inline]
    pub fn radial(x1: f32, y1: f32, r1: f32, x2: f32, y2: f32, r2: f32) -> Self {
        let start_point = Point::new(x1, y1);
        let end_point = Point::new(x2, y2);
        let gradient = Gradient::Radial { 
            start_point, 
            start_radius: r1, 
            end_point, 
            end_radius: r2, 
            stops: vec![], 
            colors: vec![] 
        };
        Self { gradient }
    }

    /// Create a conic (angular) gradient around a center point
    /// Parameters match Canvas API: (x, y, startAngle)
    #[inline]
    pub fn conic(x: f32, y: f32, start_angle: f32) -> Self {
        let center = Point::new(x, y);
        let angle_degrees = to_degrees(start_angle);
        let gradient = Gradient::Conic { 
            center, 
            angle: angle_degrees, 
            stops: vec![], 
            colors: vec![] 
        };
        Self { gradient }
    }

    /// Get the Skia shader for this gradient
    ///
    /// Color stops are sorted by offset before shader creation to ensure
    /// correct gradient rendering regardless of insertion order.
    #[inline]
    pub fn shader(&self) -> Option<Shader> {
        let (sorted_stops, sorted_colors) = self.gradient.sorted_stops_and_colors();

        match &self.gradient {
            Gradient::Linear { start, end, .. } => {
                gradient_shader::linear(
                    (*start, *end),
                    Colors(&sorted_colors),
                    Some(sorted_stops.as_slice()),
                    TileMode::Clamp,
                    None,
                    None
                )
            },
            Gradient::Radial { start_point, start_radius, end_point, end_radius, .. } => {
                gradient_shader::two_point_conical(
                    *start_point, *start_radius,
                    *end_point, *end_radius,
                    Colors(&sorted_colors),
                    Some(sorted_stops.as_slice()),
                    TileMode::Clamp,
                    None,
                    None
                )
            },
            Gradient::Conic { center, angle, .. } => {
                let Point { x, y } = *center;
                let mut rotated = Matrix::new_identity();
                rotated
                    .pre_translate((x, y))
                    .pre_rotate(*angle, None)
                    .pre_translate((-x, -y));

                gradient_shader::sweep(
                    *center,
                    Colors(&sorted_colors),
                    Some(sorted_stops.as_slice()),
                    TileMode::Clamp,
                    None,
                    None,
                    Some(&rotated),
                )
            }
        }
    }

    /// Add a color stop to the gradient
    ///
    /// The offset should be between 0.0 and 1.0, where 0.0 is the start of the gradient
    /// and 1.0 is the end.
    #[inline]
    pub fn add_color_stop(&mut self, offset: f32, color: Color) -> Result<()> {
        if !(0.0..=1.0).contains(&offset) {
            return Err("Color stop offsets must be between 0.0 and 1.0".into());
        }
        self.gradient.add_stop(offset, color);
        Ok(())
    }
    
    /// Add a color stop to the gradient using a string color
    ///
    /// The offset should be between 0.0 and 1.0. The color can be any CSS color string.
    #[inline]
    pub fn add_color_stop_str(&mut self, offset: f32, color: &str) -> Result<()> {
        if !(0.0..=1.0).contains(&offset) {
            return Err("Color stop offsets must be between 0.0 and 1.0".into());
        }
        let color = crate::utils::css_to_color(color)
            .ok_or_else(|| crate::error::SkiaGraphicsError::color_error(format!("Invalid color: {}", color)))?;
        self.gradient.add_stop(offset, color);
        Ok(())
    }

    /// Check if the gradient is fully opaque
    ///
    /// Returns true if all colors in the gradient have 100% alpha.
    #[inline]
    pub fn is_opaque(&self) -> bool {
        !self.gradient.get_colors().iter().any(|c| c.a() < 255)
    }

    /// Get the gradient type as a string
    #[inline]
    pub fn gradient_type(&self) -> &'static str {
        match &self.gradient {
            Gradient::Linear { .. } => "Linear",
            Gradient::Radial { .. } => "Radial",
            Gradient::Conic { .. } => "Conic",
        }
    }
}

