//! Path2D implementation for 2D vector graphics operations.
//!
//! This module provides the Path2D struct which represents a collection of subpaths
//! that together form a complete path. It supports all standard path operations including
//! lines, curves, arcs, and boolean path operations.

use std::f32::consts::PI;
use std::cell::Cell;
use skia_safe::{Path, Point, PathDirection, Rect, RRect, Matrix, PathOp, StrokeRec, PathFillType};
use skia_safe::{PathEffect, trim_path_effect};
use skia_safe::path::{self, AddPathMode, Verb};

use crate::utils::*;
use crate::error::Result;

/// A Path2D object represents a collection of subpaths that together form a complete path.
///
/// Path2D provides methods for creating complex shapes through a sequence of drawing commands
/// including lines, curves, arcs, and rectangles. It also supports advanced operations like
/// boolean path combinations, path transformations, and path effects.
#[derive(Debug)]
pub struct Path2D {
    /// The underlying Skia path
    pub path: Path,
    /// Cached tight bounds to avoid O(n) recomputation
    cached_bounds: Cell<Option<Rect>>,
}

impl Clone for Path2D {
    fn clone(&self) -> Self {
        Self {
            path: self.path.clone(),
            cached_bounds: Cell::new(self.cached_bounds.get()),
        }
    }
}

impl Default for Path2D {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl Path2D {
    /// Create a new empty Path2D
    #[inline]
    pub fn new() -> Self {
        Self {
            path: Path::new(),
            cached_bounds: Cell::new(None),
        }
    }

    /// Create a Path2D from an existing Path2D (copy constructor)
    #[inline]
    pub fn from_path(other: &Path2D) -> Self {
        Self {
            path: other.path.clone(),
            cached_bounds: Cell::new(other.cached_bounds.get()),
        }
    }

    /// Create a Path2D from an SVG path string
    pub fn from_svg(svg_string: &str) -> Result<Self> {
        match Path::from_svg(svg_string) {
            Some(path) => Ok(Self {
                path,
                cached_bounds: Cell::new(None),
            }),
            None => Err("Invalid SVG path string".into()),
        }
    }

    /// Create a Path2D from a raw Skia Path (internal use)
    #[inline]
    pub(crate) fn from_skia_path(path: Path) -> Self {
        Self {
            path,
            cached_bounds: Cell::new(None),
        }
    }

    /// Invalidate the cached bounds (must be called after any mutation)
    #[inline]
    fn invalidate_cache(&self) {
        self.cached_bounds.set(None);
    }
    
    /// Helper method to move to a point if the path is empty
    /// This ensures that line drawing operations work correctly when starting from an empty path
    #[inline]
    fn scoot(&mut self, x: f32, y: f32) {
        if self.path.is_empty() {
            self.path.move_to((x, y));
        }
    }

    /// Add an elliptical arc to the path
    ///
    /// This is a helper method used by arc() and ellipse() methods to add elliptical arcs
    /// with proper angle normalization and direction handling.
    fn add_ellipse(&mut self, origin: impl Into<Point>, radii: impl Into<Point>, rotation: f32, start_angle: f32, end_angle: f32, ccw: bool) {
        self.invalidate_cache();
        let Point { x, y } = origin.into();
        let Point { x: x_radius, y: y_radius } = radii.into();

    // based off of CanonicalizeAngle in Chrome
    let tau = 2.0 * PI;
    let mut new_start_angle = start_angle % tau;
    if new_start_angle < 0.0 {
      new_start_angle += tau;
    }
    let delta = new_start_angle - start_angle;
    let start_angle = new_start_angle;
    let mut end_angle = end_angle + delta;

    // Originally based off of AdjustEndAngle in Chrome, but does not limit to 360 degree sweep.
    if !ccw && start_angle > end_angle {
      end_angle = start_angle + (tau - (start_angle - end_angle) % tau);
    }else if ccw && start_angle < end_angle {
      end_angle = start_angle - (tau - (end_angle - start_angle) % tau);
    }

    let oval = Rect::new(x - x_radius, y - y_radius, x + x_radius, y + y_radius);

    let mut rotated = Matrix::new_identity();
    rotated
      .pre_translate((x, y))
      .pre_rotate(to_degrees(rotation), None)
      .pre_translate((-x, -y));

    // Rotation matrices are always invertible (det=1), but handle the edge case gracefully
    // by skipping the entire ellipse if inversion fails to avoid partial transformations
    let inverted = match rotated.invert() {
        Some(inv) => inv,
        None => return,
    };
    self.path.transform(&inverted);
    {
      // Based off of Chrome's implementation in
      // https://cs.chromium.org/chromium/src/third_party/blink/renderer/platform/graphics/path.cc
      // of note, can't use addArc or addOval because they close the arc, which
      // the spec says not to do (unless the user explicitly calls closePath).
      // This throws off points being in/out of the arc.

      // rounding degrees to 4 decimals eliminates ambiguity from f32 imprecision dealing with radians
      let sweep_deg = (to_degrees(end_angle - start_angle) * 10000.0).round() / 10000.0;
      let start_deg = (to_degrees(start_angle) * 10000.0).round() / 10000.0;

      // draw 360° ellipses in two 180° segments; trying to draw the full ellipse at once draws nothing.
      if sweep_deg >= 360.0 - f32::EPSILON  {
        self.path.arc_to(oval, start_deg, 180.0, false);
        self.path.arc_to(oval, start_deg + 180.0, 180.0, false);
      }else if sweep_deg <= -360.0 + f32::EPSILON {
        self.path.arc_to(oval, start_deg, -180.0, false);
        self.path.arc_to(oval, start_deg - 180.0, -180.0, false);
      }else{
        // Draw incomplete (< 360°) ellipses in a single arc.
        self.path.arc_to(oval, start_deg, sweep_deg, false);
      }
    }
        self.path.transform(&rotated);
    }

    /// Add a path to the current path
    ///
    /// Appends another path to this path, optionally transformed by a matrix
    #[inline]
    pub fn add_path(&mut self, other: &Path2D, matrix: Option<Matrix>) {
        self.invalidate_cache();
        let transform = matrix.unwrap_or_else(Matrix::new_identity);
        self.path.add_path_matrix(&other.path, &transform, AddPathMode::Append);
    }

    /// Close the current sub-path by drawing a straight line back to the starting point
    #[inline]
    pub fn close_path(&mut self) {
        self.invalidate_cache();
        self.path.close();
    }

    /// Move the starting point of a new sub-path to the (x, y) coordinates
    #[inline]
    pub fn move_to(&mut self, x: f32, y: f32) {
        self.invalidate_cache();
        self.path.move_to((x, y));
    }

    /// Connect the last point in the subpath to the (x, y) coordinates with a straight line
    #[inline]
    pub fn line_to(&mut self, x: f32, y: f32) {
        self.invalidate_cache();
        self.scoot(x, y);
        self.path.line_to((x, y));
    }

    /// Add a cubic Bezier curve to the path
    ///
    /// Requires three points: two control points and one end point.
    /// The starting point is the last point in the current path.
    #[inline]
    pub fn bezier_curve_to(&mut self, cp1x: f32, cp1y: f32, cp2x: f32, cp2y: f32, x: f32, y: f32) {
        self.invalidate_cache();
        self.scoot(cp1x, cp1y);
        self.path.cubic_to((cp1x, cp1y), (cp2x, cp2y), (x, y));
    }

    /// Add a quadratic Bezier curve to the current path
    #[inline]
    pub fn quadratic_curve_to(&mut self, cpx: f32, cpy: f32, x: f32, y: f32) {
        self.invalidate_cache();
        self.scoot(cpx, cpy);
        self.path.quad_to((cpx, cpy), (x, y));
    }

    /// Add a conic-section curve to the current path
    #[inline]
    pub fn conic_curve_to(&mut self, cpx: f32, cpy: f32, x: f32, y: f32, weight: f32) {
        self.invalidate_cache();
        self.scoot(cpx, cpy);
        self.path.conic_to((cpx, cpy), (x, y), weight);
    }

    /// Add an arc to the path centered at (x, y) with given radius and angles
    ///
    /// The arc starts at `start_angle` and ends at `end_angle`, going in the direction
    /// specified by `anticlockwise` (defaulting to clockwise).
    #[inline]
    pub fn arc(&mut self, x: f32, y: f32, radius: f32, start_angle: f32, end_angle: f32, anticlockwise: bool) {
        self.add_ellipse((x, y), (radius, radius), 0.0, start_angle, end_angle, anticlockwise);
    }

    /// Add a circular arc to the path with given control points and radius
    ///
    /// Connects to the previous point with a straight line.
    #[inline]
    pub fn arc_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, radius: f32) {
        self.invalidate_cache();
        self.scoot(x1, y1);
        self.path.arc_to_tangent((x1, y1), (x2, y2), radius);
    }

    /// Add an elliptical arc to the path
    ///
    /// The ellipse is centered at (x, y) with radii `radius_x` and `radius_y`,
    /// rotated by `rotation` radians, from `start_angle` to `end_angle`.
    #[inline]
    pub fn ellipse(&mut self, x: f32, y: f32, radius_x: f32, radius_y: f32, rotation: f32, start_angle: f32, end_angle: f32, anticlockwise: bool) -> Result<()> {
        if radius_x < 0.0 || radius_y < 0.0 {
            return Err("Radius values must be positive".into());
        }
        self.add_ellipse((x, y), (radius_x, radius_y), rotation, start_angle, end_angle, anticlockwise);
        Ok(())
    }

    /// Create a path for a rectangle at position (x, y) with given width and height
    #[inline]
    pub fn rect(&mut self, x: f32, y: f32, width: f32, height: f32) {
        self.invalidate_cache();
        let rect = Rect::from_xywh(x, y, width, height);
        let direction = if width.signum() == height.signum() { PathDirection::CW } else { PathDirection::CCW };
        self.path.add_rect(rect, Some((direction, 0)));
    }

    /// Create a path for a rounded rectangle with corner radii
    ///
    /// The radii are specified as (x, y) pairs for each corner:
    /// top_left, top_right, bottom_right, bottom_left
    pub fn round_rect(&mut self, x: f32, y: f32, width: f32, height: f32, radii: &[(f32, f32); 4]) {
        self.invalidate_cache();
        // Swap radii when dimensions are negative, matching JavaScript behavior
        let mut adjusted_radii = *radii;
        
        // When width is negative, swap left and right radii
        if width < 0.0 {
            adjusted_radii = [adjusted_radii[1], adjusted_radii[0], adjusted_radii[3], adjusted_radii[2]];
        }
        
        // When height is negative, swap top and bottom radii
        if height < 0.0 {
            adjusted_radii = [adjusted_radii[3], adjusted_radii[2], adjusted_radii[1], adjusted_radii[0]];
        }
        
        // Normalize the rect to positive dimensions while maintaining the original position
        let rect = if width < 0.0 || height < 0.0 {
            let left = if width < 0.0 { x + width } else { x };
            let top = if height < 0.0 { y + height } else { y };
            let right = if width < 0.0 { x } else { x + width };
            let bottom = if height < 0.0 { y } else { y + height };
            Rect::new(left, top, right, bottom)
        } else {
            Rect::from_xywh(x, y, width, height)
        };
        
        let corner_radii: [Point; 4] = [
            Point::new(adjusted_radii[0].0, adjusted_radii[0].1),
            Point::new(adjusted_radii[1].0, adjusted_radii[1].1),
            Point::new(adjusted_radii[2].0, adjusted_radii[2].1),
            Point::new(adjusted_radii[3].0, adjusted_radii[3].1),
        ];

        let rrect = RRect::new_rect_radii(rect, &corner_radii);
        let direction = if width.signum() == height.signum() { PathDirection::CW } else { PathDirection::CCW };
        self.path.add_rrect(rrect, Some((direction, 0)));
    }

    /// Apply a boolean operator to this and another path, returning a new Path2D
    #[inline]
    pub fn op(&self, other: &Path2D, path_op: PathOp) -> Result<Path2D> {
        match self.path.op(&other.path, path_op) {
            Some(path) => Ok(Path2D {
                path,
                cached_bounds: Cell::new(None),
            }),
            None => Err("Path operation failed".into()),
        }
    }

    /// Create the union of this path with another
    ///
    /// Returns the combined area of both paths. The operation may fail if paths
    /// have degenerate geometry (e.g., zero-area paths, self-intersecting contours).
    ///
    /// # Errors
    /// Returns an error if the Skia path operation fails.
    #[inline]
    pub fn union(&self, other: &Path2D) -> Result<Path2D> {
        self.op(other, PathOp::Union)
    }

    /// Create the intersection of this path with another
    ///
    /// Returns the overlapping area of both paths. The operation may fail if paths
    /// have degenerate geometry or no actual intersection exists.
    ///
    /// # Errors
    /// Returns an error if the Skia path operation fails.
    #[inline]
    pub fn intersect(&self, other: &Path2D) -> Result<Path2D> {
        self.op(other, PathOp::Intersect)
    }

    /// Create the difference of this path with another
    ///
    /// Returns this path with the other path's area removed. The operation may fail
    /// if paths have degenerate geometry.
    ///
    /// # Errors
    /// Returns an error if the Skia path operation fails.
    #[inline]
    pub fn difference(&self, other: &Path2D) -> Result<Path2D> {
        self.op(other, PathOp::Difference)
    }

    /// Create the XOR of this path with another
    ///
    /// Returns the non-overlapping areas of both paths. The operation may fail
    /// if paths have degenerate geometry.
    ///
    /// # Errors
    /// Returns an error if the Skia path operation fails.
    #[inline]
    pub fn xor(&self, other: &Path2D) -> Result<Path2D> {
        self.op(other, PathOp::XOR)
    }

    /// Create the complement of this path relative to another (reverse difference)
    ///
    /// Returns the other path with this path's area removed. Equivalent to
    /// `other.difference(self)`. The operation may fail if paths have degenerate geometry.
    ///
    /// # Errors
    /// Returns an error if the Skia path operation fails.
    #[inline]
    pub fn complement(&self, other: &Path2D) -> Result<Path2D> {
        other.op(self, PathOp::Difference)
    }

    /// Interpolate between this path and another path
    ///
    /// The weight parameter controls the interpolation (0.0 = this path, 1.0 = other path).
    /// Both paths must have the same verb structure (identical sequence of path commands).
    ///
    /// # Errors
    /// Returns an error if paths are incompatible for interpolation (different structure).
    pub fn interpolate(&self, other: &Path2D, weight: f32) -> Result<Path2D> {
        // Reverse path order since 0..1 = this..other is a more intuitive mapping
        other.path.interpolate(&self.path, weight)
            .map(|path| Path2D {
                path,
                cached_bounds: Cell::new(None),
            })
            .ok_or_else(|| "Path interpolation failed: paths must have identical verb structure".into())
    }

    /// Return a path with only non-overlapping contours that describe the same area
    ///
    /// The fill rule determines how overlapping regions are treated during simplification.
    /// If simplification fails (e.g., degenerate geometry), returns the original path unchanged.
    #[inline]
    pub fn simplify(&self, fill_rule: PathFillType) -> Path2D {
        let mut path = self.path.clone();
        path.set_fill_type(fill_rule);
        Path2D::from_skia_path(path.simplify().unwrap_or(path))
    }

    /// Return a path that can be drawn with nonzero fill but looks like the original with evenodd
    ///
    /// Converts even-odd fill rule paths to winding number fill rule while preserving appearance.
    /// If conversion fails, returns the original path unchanged.
    #[inline]
    pub fn unwind(&self) -> Path2D {
        let mut path = self.path.clone();
        path.set_fill_type(PathFillType::EvenOdd);
        Path2D::from_skia_path(path.as_winding().unwrap_or(path))
    }

    /// Return a copy whose points have been shifted by (dx, dy)
    #[inline]
    pub fn offset(&self, dx: f32, dy: f32) -> Path2D {
        Path2D {
            path: self.path.with_offset((dx, dy)),
            cached_bounds: Cell::new(None),
        }
    }

    /// Return a copy whose points have been transformed by the given matrix
    #[inline]
    pub fn transform(&self, matrix: &Matrix) -> Path2D {
        Path2D {
            path: self.path.with_transform(matrix),
            cached_bounds: Cell::new(None),
        }
    }

    /// Return a copy where every sharp junction is converted to an arcTo-style rounded corner
    pub fn round(&self, radius: f32) -> Path2D {
        let bounds = self.path.bounds();
        let stroke_rec = StrokeRec::new_hairline();

        if let Some(rounder) = PathEffect::corner_path(radius) {
            if let Some((path, _)) = rounder.filter_path(&self.path, &stroke_rec, bounds) {
                return Path2D {
                    path: path.into(),
                    cached_bounds: Cell::new(None),
                };
            }
        }

        Path2D {
            path: self.path.clone(),
            cached_bounds: Cell::new(None),
        }
    }

    /// Clip a proportional segment out of the middle of the path
    ///
    /// If `invert` is true, clips the edges instead of the middle.
    /// The `begin` and `end` parameters are normalized (0.0 to 1.0).
    pub fn trim(&self, begin: f32, end: f32, invert: bool) -> Path2D {
        let bounds = self.path.bounds();
        let stroke_rec = StrokeRec::new_hairline();
        let mode = if invert { trim_path_effect::Mode::Inverted } else { trim_path_effect::Mode::Normal };

        if let Some(trimmer) = PathEffect::trim(begin, end, mode) {
            if let Some((path, _)) = trimmer.filter_path(&self.path, &stroke_rec, bounds) {
                return Path2D {
                    path: path.into(),
                    cached_bounds: Cell::new(None),
                };
            }
        }

        Path2D {
            path: self.path.clone(),
            cached_bounds: Cell::new(None),
        }
    }

    /// Discretize the path at a fixed segment length then randomly offset the points
    ///
    /// This creates a hand-drawn effect by adding controlled randomness to the path.
    pub fn jitter(&self, segment_length: f32, variance: f32, seed: Option<u32>) -> Path2D {
        let bounds = self.path.bounds();
        let stroke_rec = StrokeRec::new_hairline();

        if let Some(jitterer) = PathEffect::discrete(segment_length, variance, seed) {
            if let Some((path, _)) = jitterer.filter_path(&self.path, &stroke_rec, bounds) {
                return Path2D {
                    path: path.into(),
                    cached_bounds: Cell::new(None),
                };
            }
        }

        Path2D {
            path: self.path.clone(),
            cached_bounds: Cell::new(None),
        }
    }

    /// Return the computed tight bounds that contain all points, control points, and connecting contours
    ///
    /// This method uses caching to avoid O(n) recomputation on repeated calls.
    #[inline]
    pub fn bounds(&self) -> Rect {
        if let Some(bounds) = self.cached_bounds.get() {
            return bounds;
        }
        let bounds = self.path.compute_tight_bounds();
        self.cached_bounds.set(Some(bounds));
        bounds
    }

    /// Check if the path contains the given point
    #[inline]
    pub fn contains(&self, x: f32, y: f32) -> bool {
        self.path.contains((x, y))
    }

    /// Get the path edges as a vector of path commands
    ///
    /// Returns a vector where each element is a tuple of (command_name, points, optional_weight).
    /// The command names are: "moveTo", "lineTo", "quadraticCurveTo", "bezierCurveTo", "conicCurveTo", "closePath".
    pub fn edges(&self) -> Vec<(&'static str, Vec<Point>, Option<f32>)> {
        let mut weights = path::Iter::new(&self.path, false);
        let iter = path::Iter::new(&self.path, false);
        let mut edges = vec![];

        for (verb, points) in iter {
            weights.next();

            let cmd: &'static str = match verb {
                Verb::Move => "moveTo",
                Verb::Line => "lineTo",
                Verb::Quad => "quadraticCurveTo",
                Verb::Cubic => "bezierCurveTo",
                Verb::Conic => "conicCurveTo",
                Verb::Close => "closePath",
                _ => continue,
            };

            let weight = if verb == Verb::Conic {
                weights.conic_weight()
            } else {
                None
            };

            // Skip the first point for commands with multiple points (it's the current position)
            let start_idx = if points.len() > 1 { 1 } else { 0 };
            let path_points = points.iter().skip(start_idx).cloned().collect();

            edges.push((cmd, path_points, weight));
        }

        edges
    }

    /// Get the SVG path data string representation
    #[inline]
    pub fn to_svg(&self) -> String {
        self.path.to_svg()
    }

    /// Set the path from an SVG path data string
    pub fn set_svg(&mut self, svg_string: &str) -> Result<()> {
        match Path::from_svg(svg_string) {
            Some(path) => {
                self.invalidate_cache();
                self.path.rewind();
                self.path.add_path(&path, (0, 0), None);
                Ok(())
            }
            None => Err("Expected a valid SVG path string".into()),
        }
    }
    
    // Ergonomic API additions for better usability
    
    /// Create a circular path (convenience constructor)
    pub fn circle(x: f32, y: f32, radius: f32) -> Self {
        let mut path = Self::new();
        path.arc(x, y, radius, 0.0, 2.0 * PI, false);
        path.close_path();
        path
    }
    
    /// Create a rectangular path (convenience constructor)
    pub fn rectangle(x: f32, y: f32, width: f32, height: f32) -> Self {
        let mut path = Self::new();
        path.rect(x, y, width, height);
        path
    }
    
    /// Create a rounded rectangle path (convenience constructor)
    pub fn rounded_rectangle(x: f32, y: f32, width: f32, height: f32, radius: f32) -> Self {
        let mut path = Self::new();
        let radii = [(radius, radius); 4];
        path.round_rect(x, y, width, height, &radii);
        path
    }
    
    /// Create an elliptical path (convenience constructor)
    pub fn ellipse_shape(x: f32, y: f32, radius_x: f32, radius_y: f32) -> Self {
        let mut path = Self::new();
        let _ = path.ellipse(x, y, radius_x, radius_y, 0.0, 0.0, 2.0 * PI, false);
        path.close_path();
        path
    }
    
    /// Create a polygon path from a list of points (convenience constructor)
    pub fn polygon(points: &[Point]) -> Self {
        let mut path = Self::new();
        if let Some(first) = points.first() {
            path.move_to(first.x, first.y);
            for point in points.iter().skip(1) {
                path.line_to(point.x, point.y);
            }
            path.close_path();
        }
        path
    }
    
    /// Create a path from a series of points connected by lines
    pub fn from_points(points: &[Point]) -> Self {
        let mut path = Self::new();
        if let Some(first) = points.first() {
            path.move_to(first.x, first.y);
            for point in points.iter().skip(1) {
                path.line_to(point.x, point.y);
            }
        }
        path
    }
    
    // Builder pattern methods for method chaining
    
    /// Move to a point (returns self for chaining)
    #[inline]
    pub fn move_to_point(&mut self, point: Point) -> &mut Self {
        self.move_to(point.x, point.y);
        self
    }
    
    /// Draw a line to a point (returns self for chaining)
    #[inline]
    pub fn line_to_point(&mut self, point: Point) -> &mut Self {
        self.line_to(point.x, point.y);
        self
    }
    
    /// Add a cubic bezier curve (returns self for chaining)
    #[inline]
    pub fn cubic_to(&mut self, cp1: Point, cp2: Point, end: Point) -> &mut Self {
        self.bezier_curve_to(cp1.x, cp1.y, cp2.x, cp2.y, end.x, end.y);
        self
    }
    
    /// Add a quadratic curve (returns self for chaining)
    #[inline]
    pub fn quad_to(&mut self, cp: Point, end: Point) -> &mut Self {
        self.quadratic_curve_to(cp.x, cp.y, end.x, end.y);
        self
    }
    
    /// Add an arc (returns self for chaining)
    #[inline]
    pub fn arc_to_angle(&mut self, center: Point, radius: f32, start_angle: f32, end_angle: f32, anticlockwise: bool) -> &mut Self {
        self.arc(center.x, center.y, radius, start_angle, end_angle, anticlockwise);
        self
    }
    
    /// Add a rectangle (returns self for chaining)
    #[inline]
    pub fn add_rect(&mut self, x: f32, y: f32, width: f32, height: f32) -> &mut Self {
        self.rect(x, y, width, height);
        self
    }
    
    /// Add a circle (returns self for chaining)
    #[inline]
    pub fn add_circle(&mut self, x: f32, y: f32, radius: f32) -> &mut Self {
        self.arc(x, y, radius, 0.0, 2.0 * PI, false);
        self
    }
    
    /// Close the current path (returns self for chaining)
    #[inline]
    pub fn close(&mut self) -> &mut Self {
        self.close_path();
        self
    }
    
    // Conversion and utility methods
    
    /// Get all points in the path as a vector
    pub fn to_points(&self) -> Vec<Point> {
        let mut points = Vec::with_capacity(self.path.count_points());
        let iter = path::Iter::new(&self.path, false);
        
        for (verb, pts) in iter {
            match verb {
                Verb::Move | Verb::Line => {
                    if !pts.is_empty() {
                        points.push(pts[0]);
                    }
                }
                Verb::Quad => {
                    if pts.len() >= 2 {
                        points.extend_from_slice(&pts[..2]);
                    }
                }
                Verb::Conic => {
                    if pts.len() >= 2 {
                        points.extend_from_slice(&pts[..2]);
                    }
                }
                Verb::Cubic => {
                    if pts.len() >= 3 {
                        points.extend_from_slice(&pts[..3]);
                    }
                }
                Verb::Close => {} // No points for close
                _ => continue,
            }
        }
        
        points
    }
    
    /// Check if path is empty
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.path.is_empty()
    }
    
    /// Get the number of path segments
    #[inline]
    pub fn count_points(&self) -> usize {
        self.path.count_points()
    }
    
    /// Reset the path to empty
    #[inline]
    pub fn clear(&mut self) -> &mut Self {
        self.invalidate_cache();
        self.path.rewind();
        self
    }
    
    /// Get the fill type of the path
    #[inline]
    pub fn fill_type(&self) -> PathFillType {
        self.path.fill_type()
    }

    /// Set the fill type of the path (returns self for chaining)
    #[inline]
    pub fn set_fill_type(&mut self, fill_type: PathFillType) -> &mut Self {
        self.path.set_fill_type(fill_type);
        self
    }
}
