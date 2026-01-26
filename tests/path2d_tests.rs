//! Path2D tests ported from the original skia-canvas library
//! 
//! These tests verify Path2D functionality including path construction,
//! boolean operations, transformations, and the new ergonomic API methods.

#[path = "test_utils.rs"]
mod test_utils;
use skia_graphics_rs::{Path2D, Point};
use skia_safe::{PathOp, Matrix};
use skia_safe::PathFillType;
use std::f32::consts::PI;

#[test]
fn test_path2d_creation() {
    // Test basic path creation
    let path = Path2D::new();
    assert!(path.is_empty());
    
    // Test default creation
    let path_default = Path2D::default();
    assert!(path_default.is_empty());
}

#[test]
fn test_path2d_convenience_constructors() {
    // Test circle constructor
    let circle = Path2D::circle(100.0, 100.0, 50.0);
    assert!(!circle.is_empty());
    
    // Test rectangle constructor
    let rect = Path2D::rectangle(10.0, 20.0, 100.0, 80.0);
    assert!(!rect.is_empty());
    
    // Test rounded rectangle constructor
    let rounded_rect = Path2D::rounded_rectangle(10.0, 20.0, 100.0, 80.0, 10.0);
    assert!(!rounded_rect.is_empty());
    
    // Test ellipse constructor
    let ellipse = Path2D::ellipse_shape(100.0, 100.0, 60.0, 40.0);
    assert!(!ellipse.is_empty());
}

#[test]
fn test_path2d_polygon_constructor() {
    let points = vec![
        Point::new(0.0, 0.0),
        Point::new(100.0, 0.0),
        Point::new(50.0, 100.0),
    ];
    
    let triangle = Path2D::polygon(&points);
    assert!(!triangle.is_empty());
    
    // Test empty polygon
    let empty_polygon = Path2D::polygon(&[]);
    assert!(empty_polygon.is_empty());
}

#[test]
fn test_path2d_from_points() {
    let points = vec![
        Point::new(0.0, 0.0),
        Point::new(50.0, 50.0),
        Point::new(100.0, 0.0),
        Point::new(150.0, 50.0),
    ];
    
    let polyline = Path2D::from_points(&points);
    assert!(!polyline.is_empty());
    
    // Test single point
    let single_point = Path2D::from_points(&[Point::new(50.0, 50.0)]);
    assert!(!single_point.is_empty());
    
    // Test empty points
    let empty_path = Path2D::from_points(&[]);
    assert!(empty_path.is_empty());
}

#[test]
fn test_path2d_basic_operations() {
    let mut path = Path2D::new();
    
    // Test basic path building
    path.move_to(10.0, 10.0);
    path.line_to(100.0, 10.0);
    path.line_to(100.0, 100.0);
    path.line_to(10.0, 100.0);
    path.close_path();
    
    assert!(!path.is_empty());
}

#[test]
fn test_path2d_builder_pattern() {
    let mut path = Path2D::new();
    path.move_to_point(Point::new(50.0, 50.0))
        .line_to_point(Point::new(150.0, 50.0))
        .line_to_point(Point::new(100.0, 150.0))
        .close();
    
    assert!(!path.is_empty());
}

#[test]
fn test_path2d_curves() {
    let mut path = Path2D::new();
    
    // Test cubic bezier
    path.move_to(0.0, 0.0);
    path.bezier_curve_to(50.0, 0.0, 100.0, 50.0, 100.0, 100.0);
    
    // Test quadratic curve
    path.quadratic_curve_to(50.0, 150.0, 0.0, 100.0);
    
    // Test conic curve
    path.conic_curve_to(25.0, 25.0, 50.0, 0.0, 0.7);
    
    assert!(!path.is_empty());
}

#[test]
fn test_path2d_builder_curves() {
    let mut path = Path2D::new();
    path.move_to_point(Point::new(0.0, 0.0))
        .cubic_to(
            Point::new(50.0, 0.0),
            Point::new(100.0, 50.0),
            Point::new(100.0, 100.0)
        )
        .quad_to(
            Point::new(50.0, 150.0),
            Point::new(0.0, 100.0)
        )
        .close();
    
    assert!(!path.is_empty());
}

#[test]
fn test_path2d_arcs() {
    let mut path = Path2D::new();
    
    // Test arc
    path.arc(100.0, 100.0, 50.0, 0.0, PI, false);
    
    // Test ellipse
    let _result = path.ellipse(200.0, 100.0, 60.0, 40.0, 0.0, 0.0, 2.0 * PI, false);
    
    // Test arc_to
    path.move_to(50.0, 50.0);
    path.arc_to(100.0, 50.0, 100.0, 100.0, 25.0);
    
    assert!(!path.is_empty());
}

#[test]
fn test_path2d_builder_arcs() {
    let mut path = Path2D::new();
    path.move_to_point(Point::new(50.0, 100.0))
        .arc_to_angle(Point::new(100.0, 100.0), 50.0, 0.0, PI, false)
        .add_circle(200.0, 100.0, 30.0)
        .close();
    
    assert!(!path.is_empty());
}

#[test]
fn test_path2d_shapes() {
    let mut path = Path2D::new();
    
    // Test rectangle
    path.rect(10.0, 10.0, 100.0, 50.0);
    
    // Test rounded rectangle
    let radii = [(10.0, 10.0), (15.0, 15.0), (5.0, 5.0), (20.0, 20.0)];
    path.round_rect(150.0, 10.0, 100.0, 50.0, &radii);
    
    assert!(!path.is_empty());
}

#[test]
fn test_path2d_builder_shapes() {
    let mut path = Path2D::new();
    path.add_rect(10.0, 10.0, 100.0, 50.0)
        .add_circle(200.0, 100.0, 25.0);
    
    assert!(!path.is_empty());
}

#[test]
fn test_path2d_boolean_operations() {
    let rect1 = Path2D::rectangle(0.0, 0.0, 100.0, 100.0);
    let rect2 = Path2D::rectangle(50.0, 50.0, 100.0, 100.0);
    
    // Test union
    let union_result = rect1.op(&rect2, PathOp::Union);
    assert!(union_result.is_ok());
    
    // Test intersection
    let intersection_result = rect1.op(&rect2, PathOp::Intersect);
    assert!(intersection_result.is_ok());
    
    // Test difference
    let difference_result = rect1.op(&rect2, PathOp::Difference);
    assert!(difference_result.is_ok());
    
    // Test XOR
    let xor_result = rect1.op(&rect2, PathOp::XOR);
    assert!(xor_result.is_ok());
}

#[test]
fn test_path2d_transformations() {
    let original = Path2D::rectangle(0.0, 0.0, 100.0, 100.0);
    
    // Test offset
    let offset_path = original.offset(50.0, 25.0);
    assert!(!offset_path.is_empty());
    
    // Test transform
    let transform_matrix = Matrix::scale((2.0, 1.5));
    let transformed_path = original.transform(&transform_matrix);
    assert!(!transformed_path.is_empty());
    
    // Test simplify
    let simplified = original.simplify(PathFillType::Winding);
    assert!(!simplified.is_empty());
}

#[test]
fn test_path2d_utility_methods() {
    let mut path = Path2D::new();
    
    // Test empty path
    assert!(path.is_empty());
    assert_eq!(path.count_points(), 0);
    
    // Add some points
    path.move_to(10.0, 10.0);
    path.line_to(50.0, 10.0);
    path.line_to(50.0, 50.0);
    path.close_path();
    
    assert!(!path.is_empty());
    assert!(path.count_points() > 0);
    
    // Test bounds
    let bounds = path.bounds();
    assert!(bounds.width() > 0.0);
    assert!(bounds.height() > 0.0);
    
    // Test contains
    assert!(path.contains(30.0, 30.0)); // Inside the path
    
    // Test clear
    path.clear();
    assert!(path.is_empty());
}

#[test]
fn test_path2d_fill_type() {
    let mut path = Path2D::new();
    
    // Test default fill type
    let initial_fill_type = path.fill_type();
    assert_eq!(initial_fill_type, PathFillType::Winding, "Default fill type should be Winding");
    
    // Test setting fill type with chaining
    path.set_fill_type(PathFillType::EvenOdd);
    assert_eq!(path.fill_type(), PathFillType::EvenOdd);
    
    // Test chaining
    path.set_fill_type(PathFillType::Winding)
        .add_circle(50.0, 50.0, 25.0);
    assert_eq!(path.fill_type(), PathFillType::Winding);
}

#[test]
fn test_path2d_to_points() {
    let triangle = Path2D::polygon(&[
        Point::new(0.0, 0.0),
        Point::new(100.0, 0.0),
        Point::new(50.0, 100.0),
    ]);
    
    let points = triangle.to_points();
    assert!(!points.is_empty());
    
    // Test empty path
    let empty_path = Path2D::new();
    let empty_points = empty_path.to_points();
    assert!(empty_points.is_empty());
}

#[test]
fn test_path2d_svg_operations() {
    // Test SVG path creation
    let svg_result = Path2D::from_svg("M 10 10 L 100 10 L 100 100 Z");
    assert!(svg_result.is_ok(), "SVG path parsing should succeed for valid path");
    
    // Test setting SVG (also might not be fully implemented)
    let mut path = Path2D::new();
    let _svg_set_result = path.set_svg("M 10 10 L 50 50");
    
    // Test SVG export
    let rect = Path2D::rectangle(10.0, 10.0, 100.0, 50.0);
    let svg_string = rect.to_svg();
    assert!(!svg_string.is_empty());
}

#[test]
fn test_path2d_interpolation() {
    let rect = Path2D::rectangle(0.0, 0.0, 100.0, 100.0);
    let circle = Path2D::circle(50.0, 50.0, 50.0);

    // Test interpolation between paths
    // Note: interpolation may fail if paths have different structures
    let interpolated_result = rect.interpolate(&circle, 0.5);
    // Interpolation returns Result - should fail for incompatible paths
    // Just test that it doesn't panic and returns an appropriate error
    assert!(interpolated_result.is_err(), "Interpolation between incompatible paths should return Err");
}

#[test]
fn test_path2d_effects() {
    let path = Path2D::rectangle(0.0, 0.0, 100.0, 100.0);
    
    // Test rounding
    let rounded = path.round(10.0);
    assert!(!rounded.is_empty());
    
    // Test trimming
    let trimmed = path.trim(0.25, 0.75, false);
    assert!(!trimmed.is_empty());
    
    // Test jittering (might be implementation-dependent)
    let jittered = path.jitter(5.0, 2.0, Some(42));
    assert!(!jittered.is_empty());
    
    // Test unwind
    let unwound = path.unwind();
    assert!(!unwound.is_empty());
}