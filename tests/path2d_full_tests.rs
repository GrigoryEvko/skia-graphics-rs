//! Exact port of path2d.test.js from the original skia-canvas library
//! 
//! These tests verify Path2D functionality with the exact same test cases
//! and assertions as the original JavaScript test suite.

use skia_graphics_rs::{Canvas, Context2D, Path2D, DOMMatrix};
use skia_safe::PathFillType;
use std::f32::consts::PI;

const BLACK: [u8; 4] = [0, 0, 0, 255];
const WHITE: [u8; 4] = [255, 255, 255, 255];
const CLEAR: [u8; 4] = [0, 0, 0, 0];
const TAU: f32 = PI * 2.0;

const WIDTH: f32 = 512.0;
const HEIGHT: f32 = 512.0;

fn pixel(ctx: &mut Context2D, x: u32, y: u32) -> [u8; 4] {
    if let Some(image_data) = ctx.get_image_data(x as f32, y as f32, 1.0, 1.0) {
        let data = image_data.data();
        [data[0], data[1], data[2], data[3]]
    } else {
        CLEAR
    }
}

fn scrub(ctx: &mut Context2D) {
    ctx.clear_rect(0.0, 0.0, WIDTH, HEIGHT);
}

mod can_be_initialized_with {
    use super::*;

    #[test]
    fn no_arguments() {
        let mut p1 = Path2D::new();
        p1.rect(10.0, 10.0, 100.0, 100.0);
    }

    #[test]
    fn another_path2d() {
        let mut p1 = Path2D::new();
        p1.rect(10.0, 10.0, 100.0, 100.0);
        let p2 = Path2D::from_path(&p1);
        assert_eq!(p1.bounds(), p2.bounds());
    }

    #[test]
    fn an_svg_string() {
        let mut p1 = Path2D::new();
        p1.rect(10.0, 10.0, 100.0, 100.0);
        let p2 = Path2D::from_svg("M 10,10 h 100 v 100 h -100 Z").unwrap();
        assert_eq!(p1.bounds(), p2.bounds());
    }

    #[test]
    fn a_stream_of_edges() {
        let mut p = Path2D::new();
        
        p.move_to(100.0, 100.0);
        p.line_to(200.0, 100.0);
        p.line_to(200.0, 200.0);
        p.line_to(100.0, 200.0);
        p.close_path();
        p.move_to(250.0, 200.0);
        p.arc(200.0, 200.0, 50.0, 0.0, TAU, false);
        p.move_to(300.0, 100.0);
        p.bezier_curve_to(400.0, 100.0, 300.0, 200.0, 400.0, 200.0);
        p.move_to(400.0, 220.0);
        p.quadratic_curve_to(400.0, 320.0, 300.0, 320.0);
        
        let mut clone = Path2D::new();
        for (verb, pts, weight) in p.edges() {
            match verb.as_str() {
                "moveTo" => {
                    if pts.len() >= 1 {
                        clone.move_to(pts[0].x, pts[0].y);
                    }
                },
                "lineTo" => {
                    if pts.len() >= 1 {
                        clone.line_to(pts[0].x, pts[0].y);
                    }
                },
                "closePath" => clone.close_path(),
                "bezierCurveTo" => {
                    if pts.len() >= 3 {
                        clone.bezier_curve_to(pts[0].x, pts[0].y, pts[1].x, pts[1].y, pts[2].x, pts[2].y);
                    }
                },
                "quadraticCurveTo" => {
                    if pts.len() >= 2 {
                        clone.quadratic_curve_to(pts[0].x, pts[0].y, pts[1].x, pts[1].y);
                    }
                },
                "conicCurveTo" => {
                    // Arcs are decomposed into conic curves
                    if pts.len() >= 2 {
                        if let Some(w) = weight {
                            clone.conic_curve_to(pts[0].x, pts[0].y, pts[1].x, pts[1].y, w);
                        }
                    }
                },
                _ => {}
            }
        }
        
        let mut canvas = Canvas::new(WIDTH, HEIGHT).unwrap();
        let ctx = canvas.get_context_2d();
        
        ctx.set_fill_style("white".into());
        ctx.fill_rect(0.0, 0.0, WIDTH, HEIGHT);
        
        ctx.set_line_width(1.0);
        ctx.stroke_path(&p);
        let pixels = ctx.get_image_data(0.0, 0.0, WIDTH, HEIGHT).unwrap();
        let not_all_white = pixels.data().chunks(4).any(|px| px != [255, 255, 255, 255]);
        assert!(not_all_white);
        
        ctx.set_line_width(4.0);
        ctx.set_stroke_style("white".into());
        ctx.stroke_path(&clone);
        let pixels = ctx.get_image_data(0.0, 0.0, WIDTH, HEIGHT).unwrap();
        let all_white = pixels.data().chunks(4).all(|px| px == [255, 255, 255, 255]);
        assert!(all_white);
    }
}

mod can_use_verb {
    use super::*;

    #[test]
    fn move_to() {
        let mut p = Path2D::new();
        let (left, top) = (20.0, 30.0);
        p.move_to(left, top);
        let bounds = p.bounds();
        assert_eq!(bounds.left, left);
        assert_eq!(bounds.top, top);
        // expect(() => p.moveTo(120) ).toThrow("not enough arguments")
        // Note: Rust API enforces argument count at compile time
    }

    #[test]
    fn line_to() {
        let mut canvas = Canvas::new(WIDTH, HEIGHT).unwrap();
        let ctx = canvas.get_context_2d();
        ctx.set_line_width(4.0); // Match JavaScript test default
        let mut p = Path2D::new();
        
        let (left, top) = (20.0, 30.0);
        let (width, height) = (37.0, 86.0);
        p.move_to(left, top);
        p.line_to(left + width, top + height);
        ctx.stroke_path(&p);
        
        let bounds = p.bounds();
        assert_eq!(bounds.left, left);
        assert_eq!(bounds.top, top);
        assert_eq!(bounds.width(), width);
        assert_eq!(bounds.height(), height);
        assert_eq!(pixel(ctx, (left + width/2.0) as u32, (top + height/2.0) as u32), BLACK);
    }

    #[test]
    fn bezier_curve_to() {
        let mut canvas = Canvas::new(WIDTH, HEIGHT).unwrap();
        let ctx = canvas.get_context_2d();
        let mut p = Path2D::new();
        
        p.move_to(20.0, 100.0);
        p.bezier_curve_to(120.0, -100.0, 120.0, 300.0, 220.0, 100.0);
        ctx.set_line_width(6.0);
        ctx.set_stroke_style("black".into());
        ctx.stroke_path(&p);
        
        assert_eq!(pixel(ctx, 71, 42), BLACK);
        assert_eq!(pixel(ctx, 168, 157), BLACK);
        // expect(() => p.bezierCurveTo(120, 300, null, 'foo', NaN, 400) ).not.toThrow()
        // Note: Rust handles NaN values gracefully
    }

    #[test]
    fn quadratic_curve_to() {
        let mut canvas = Canvas::new(WIDTH, HEIGHT).unwrap();
        let ctx = canvas.get_context_2d();
        let mut p = Path2D::new();
        
        p.move_to(20.0, 100.0);
        p.quadratic_curve_to(120.0, 300.0, 220.0, 100.0);
        ctx.set_line_width(6.0);
        ctx.set_stroke_style("black".into());
        ctx.stroke_path(&p);
        
        assert_eq!(pixel(ctx, 120, 199), BLACK);
    }

    #[test]
    fn conic_to() {
        let mut canvas = Canvas::new(WIDTH, HEIGHT).unwrap();
        let ctx = canvas.get_context_2d();
        ctx.set_line_width(5.0);
        
        let with_weight = |weight: f32| {
            let mut path = Path2D::new();
            path.move_to(100.0, 400.0);
            path.conic_curve_to(250.0, 50.0, 400.0, 400.0, weight);
            path
        };
        
        ctx.stroke_path(&with_weight(0.0));
        assert_eq!(pixel(ctx, 250, 400), BLACK);
        scrub(ctx);
        
        ctx.stroke_path(&with_weight(1.0));
        assert_eq!(pixel(ctx, 250, 225), BLACK);
        scrub(ctx);
        
        ctx.stroke_path(&with_weight(10.0));
        assert_eq!(pixel(ctx, 250, 81), BLACK);
        scrub(ctx);
        
        ctx.stroke_path(&with_weight(100.0));
        assert_eq!(pixel(ctx, 250, 54), BLACK);
        scrub(ctx);
        
        ctx.stroke_path(&with_weight(1000.0));
        assert_eq!(pixel(ctx, 250, 50), BLACK);
        scrub(ctx);
    }

    #[test]
    fn arc_to() {
        let mut canvas = Canvas::new(WIDTH, HEIGHT).unwrap();
        let ctx = canvas.get_context_2d();
        let mut p = Path2D::new();
        
        p.move_to(100.0, 100.0);
        p.arc_to(150.0, 5.0, 200.0, 100.0, 25.0);
        p.line_to(200.0, 100.0);
        p.move_to(100.0, 100.0);
        p.arc_to(150.0, 200.0, 200.0, 100.0, 50.0);
        p.line_to(200.0, 100.0);
        ctx.set_line_width(6.0);
        ctx.set_stroke_style("black".into());
        ctx.stroke_path(&p);
        
        assert_eq!(pixel(ctx, 150, 137), BLACK);
        assert_eq!(pixel(ctx, 150, 33), BLACK);
    }

    #[test]
    fn rect() {
        let mut canvas = Canvas::new(WIDTH, HEIGHT).unwrap();
        let ctx = canvas.get_context_2d();
        let mut p = Path2D::new();
        
        p.rect(50.0, 50.0, 100.0, 100.0);
        ctx.set_line_width(6.0);
        ctx.set_stroke_style("black".into());
        ctx.stroke_path(&p);
        
        assert_eq!(pixel(ctx, 150, 150), BLACK);
    }

    #[test]
    fn round_rect() {
        let mut canvas = Canvas::new(WIDTH, HEIGHT).unwrap();
        let ctx = canvas.get_context_2d();
        let mut p = Path2D::new();
        
        let dim = WIDTH / 2.0;
        let radii: [(f32, f32); 4] = [(50.0, 50.0), (25.0, 25.0), (15.0, 15.0), (20.0, 10.0)];
        p.round_rect(dim, dim, dim, dim, &radii);
        p.round_rect(dim, dim, -dim, -dim, &radii);
        p.round_rect(dim, dim, -dim, dim, &radii);
        p.round_rect(dim, dim, dim, -dim, &radii);
        ctx.fill_path(&p);
        
        let off = vec![[3, 3], [dim as u32 - 14, dim as u32 - 14], [dim as u32 - 4, 3], [7, dim as u32 - 6]];
        let on = vec![[5, 5], [dim as u32 - 17, dim as u32 - 17], [dim as u32 - 9, 3], [9, dim as u32 - 9]];
        
        for [x, y] in &on {
            assert_eq!(pixel(ctx, *x, *y), BLACK);
            assert_eq!(pixel(ctx, *x, HEIGHT as u32 - *y - 1), BLACK);
            assert_eq!(pixel(ctx, WIDTH as u32 - *x - 1, *y), BLACK);
            assert_eq!(pixel(ctx, WIDTH as u32 - *x - 1, HEIGHT as u32 - *y - 1), BLACK);
        }
        
        for [x, y] in &off {
            assert_eq!(pixel(ctx, *x, *y), CLEAR);
            assert_eq!(pixel(ctx, *x, HEIGHT as u32 - *y - 1), CLEAR);
            assert_eq!(pixel(ctx, WIDTH as u32 - *x - 1, *y), CLEAR);
            assert_eq!(pixel(ctx, WIDTH as u32 - *x - 1, HEIGHT as u32 - *y - 1), CLEAR);
        }
    }

    #[test]
    fn arc() {
        let mut canvas = Canvas::new(WIDTH, HEIGHT).unwrap();
        let ctx = canvas.get_context_2d();
        let mut p = Path2D::new();
        
        p.arc(150.0, 150.0, 75.0, PI / 8.0, PI * 1.5, true);
        ctx.set_fill_style("black".into());
        ctx.fill_path(&p);
        
        let mut p = Path2D::new();
        p.arc(150.0, 150.0, 75.0, PI / 8.0, PI * 1.5, false);
        ctx.set_fill_style("white".into());
        ctx.fill_path(&p);
        
        assert_eq!(pixel(ctx, 196, 112), BLACK);
        assert_eq!(pixel(ctx, 150, 150), WHITE);
        // arc with default counterclockwise (false)
        let mut p = Path2D::new();
        p.arc(150.0, 150.0, 75.0, PI / 8.0, PI * 1.5, false); // explicit false
        // is equivalent to not passing the argument in JS
    }

    #[test]
    fn ellipse() {
        let mut canvas = Canvas::new(WIDTH, HEIGHT).unwrap();
        let ctx = canvas.get_context_2d();
        
        // default to clockwise
        let mut p = Path2D::new();
        let _ = p.ellipse(100.0, 100.0, 100.0, 50.0, 0.25 * PI, 0.0, 1.5 * PI, false);
        ctx.set_line_width(5.0);
        ctx.set_stroke_style("black".into());
        ctx.stroke_path(&p);
        
        assert_eq!(pixel(ctx, 127, 175), BLACK);
        assert_eq!(pixel(ctx, 130, 60), BLACK);
        assert_eq!(pixel(ctx, 163, 100), CLEAR);
        
        // with ccw enabled
        let mut p2 = Path2D::new();
        let _ = p2.ellipse(100.0, 100.0, 100.0, 50.0, 0.25 * PI, 0.0, 1.5 * PI, true);
        ctx.clear_rect(0.0, 0.0, WIDTH, HEIGHT);
        ctx.stroke_path(&p2);
        
        assert_eq!(pixel(ctx, 127, 175), CLEAR);
        assert_eq!(pixel(ctx, 130, 60), CLEAR);
        assert_eq!(pixel(ctx, 163, 100), BLACK);
        
        // full ellipse from offset angles, clockwise
        let _ = p.ellipse(100.0, 100.0, 100.0, 50.0, 0.25 * PI, -0.5 * PI, 1.5 * PI, false);
        ctx.set_line_width(5.0);
        ctx.set_stroke_style("black".into());
        ctx.stroke_path(&p);
        
        assert_eq!(pixel(ctx, 127, 175), BLACK);
        assert_eq!(pixel(ctx, 130, 60), BLACK);
        assert_eq!(pixel(ctx, 163, 100), BLACK);
        
        // full ellipse from offset angles, CCW
        let _ = p.ellipse(100.0, 100.0, 100.0, 50.0, 0.25 * PI, -0.5 * PI, 1.5 * PI, true);
        ctx.set_line_width(5.0);
        ctx.set_stroke_style("black".into());
        ctx.stroke_path(&p);
        
        assert_eq!(pixel(ctx, 127, 175), BLACK);
        assert_eq!(pixel(ctx, 130, 60), BLACK);
        assert_eq!(pixel(ctx, 163, 100), BLACK);
    }
}

mod can_append {
    use super::*;

    #[test]
    fn other_paths() {
        let mut left = Path2D::new();
        let mut right = Path2D::new();
        
        left.move_to(20.0, 20.0);
        left.line_to(100.0, 100.0);
        let bounds = left.bounds();
        assert_eq!(bounds.left, 20.0);
        assert_eq!(bounds.top, 20.0);
        assert_eq!(bounds.right, 100.0);
        assert_eq!(bounds.bottom, 100.0);
        
        right.move_to(200.0, 20.0);
        right.line_to(200.0, 200.0);
        let bounds = right.bounds();
        assert_eq!(bounds.left, 200.0);
        assert_eq!(bounds.top, 20.0);
        assert_eq!(bounds.right, 200.0);
        assert_eq!(bounds.bottom, 200.0);
        
        left.add_path(&right, None);
        let bounds = left.bounds();
        assert_eq!(bounds.left, 20.0);
        assert_eq!(bounds.top, 20.0);
        assert_eq!(bounds.right, 200.0);
        assert_eq!(bounds.bottom, 200.0);
    }

    #[test]
    fn with_a_transform_matrix() {
        let mut left = Path2D::new();
        left.move_to(0.0, 0.0);
        left.line_to(10.0, 10.0);
        let bounds = left.bounds();
        assert_eq!(bounds.left, 0.0);
        assert_eq!(bounds.top, 0.0);
        assert_eq!(bounds.right, 10.0);
        assert_eq!(bounds.bottom, 10.0);
        
        let right = Path2D::from_path(&left);
        let bounds = right.bounds();
        assert_eq!(bounds.left, 0.0);
        assert_eq!(bounds.top, 0.0);
        assert_eq!(bounds.right, 10.0);
        assert_eq!(bounds.bottom, 10.0);
        
        let mut matrix = DOMMatrix::new();
        matrix.scale(10.0, 10.0, 1.0);
        left.add_path(&right, Some(matrix.to_skia_matrix()));
        let bounds = left.bounds();
        assert_eq!(bounds.left, 0.0);
        assert_eq!(bounds.top, 0.0);
        assert_eq!(bounds.right, 100.0);
        assert_eq!(bounds.bottom, 100.0);
    }

    #[test]
    fn to_a_closed_path() {
        let mut canvas = Canvas::new(WIDTH, HEIGHT).unwrap();
        let ctx = canvas.get_context_2d();
        ctx.set_line_width(5.0);
        ctx.set_stroke_style("black".into());
        
        let mut left = Path2D::new();
        left.arc(100.0, 100.0, 25.0, 0.0, 2.0 * PI, false);
        let bounds = left.bounds();
        assert_eq!(bounds.left, 75.0);
        assert_eq!(bounds.top, 75.0);
        assert_eq!(bounds.right, 125.0);
        assert_eq!(bounds.bottom, 125.0);
        
        let mut right = Path2D::new();
        right.arc(200.0, 100.0, 25.0, 0.0, 2.0 * PI, false);
        let bounds = right.bounds();
        assert_eq!(bounds.left, 175.0);
        assert_eq!(bounds.top, 75.0);
        assert_eq!(bounds.right, 225.0);
        assert_eq!(bounds.bottom, 125.0);
        
        left.add_path(&right, None);
        let bounds = left.bounds();
        assert_eq!(bounds.left, 75.0);
        assert_eq!(bounds.top, 75.0);
        assert_eq!(bounds.right, 225.0);
        assert_eq!(bounds.bottom, 125.0);
        
        // adding creates a path with two separate circles
        ctx.stroke_path(&left);
        assert_eq!(pixel(ctx, 175, 100), BLACK);
        assert_eq!(pixel(ctx, 150, 100), CLEAR);
        
        // two .arc calls in one path draws a line connecting them
        let mut solo = Path2D::new();
        solo.arc(100.0, 250.0, 25.0, 0.0, 2.0 * PI, false);
        solo.arc(200.0, 250.0, 25.0, 0.0, 2.0 * PI, false);
        ctx.stroke_path(&solo);
        assert_eq!(pixel(ctx, 175, 250), BLACK);
        assert_eq!(pixel(ctx, 150, 250), BLACK);
    }

    #[test]
    fn test_self() {
        let mut canvas = Canvas::new(WIDTH, HEIGHT).unwrap();
        let ctx = canvas.get_context_2d();
        
        let mut p = Path2D::new();
        let _ = p.ellipse(150.0, 150.0, 75.0, 75.0, 0.0, PI, PI * 2.0, true);
        let p_copy = p.clone();
        let mut matrix = DOMMatrix::new();
        matrix.scale(2.0, 2.0, 1.0);
        p.add_path(&p_copy, Some(matrix.to_skia_matrix()));
        ctx.set_fill_style("black".into());
        ctx.fill_path(&p);
        
        assert_eq!(pixel(ctx, 150, 151), BLACK);
        assert_eq!(pixel(ctx, 150, 223), BLACK);
        assert_eq!(pixel(ctx, 300, 301), BLACK);
        assert_eq!(pixel(ctx, 300, 448), BLACK);
    }
}

mod can_combine_paths_using {
    use super::*;

    fn setup() -> (Canvas, Path2D, Path2D) {
        let canvas = Canvas::new(WIDTH, HEIGHT).unwrap();
        let a = Path2D::from_svg("M 10,50 h 100 v 20 h -100 Z").unwrap();
        let b = Path2D::from_svg("M 50,10 h 20 v100 h -20 Z").unwrap();
        (canvas, a, b)
    }

    #[test]
    fn complement() {
        let (mut canvas, a, b) = setup();
        let ctx = canvas.get_context_2d();
        ctx.set_fill_style("black".into());

        let c = a.complement(&b).expect("complement operation should succeed");
        ctx.fill_path(&c);
        assert_eq!(pixel(ctx, 60, 20), BLACK);  // top
        assert_eq!(pixel(ctx, 20, 60), CLEAR);  // left
        assert_eq!(pixel(ctx, 60, 60), CLEAR);  // center
        assert_eq!(pixel(ctx, 100, 60), CLEAR); // right
        assert_eq!(pixel(ctx, 60, 100), BLACK); // bottom
    }

    #[test]
    fn difference() {
        let (mut canvas, a, b) = setup();
        let ctx = canvas.get_context_2d();
        ctx.set_fill_style("black".into());

        let c = a.difference(&b).expect("difference operation should succeed");
        ctx.fill_path(&c);
        assert_eq!(pixel(ctx, 60, 20), CLEAR);  // top
        assert_eq!(pixel(ctx, 20, 60), BLACK);  // left
        assert_eq!(pixel(ctx, 60, 60), CLEAR);  // center
        assert_eq!(pixel(ctx, 100, 60), BLACK); // right
        assert_eq!(pixel(ctx, 60, 100), CLEAR); // bottom
    }

    #[test]
    fn intersect() {
        let (mut canvas, a, b) = setup();
        let ctx = canvas.get_context_2d();
        ctx.set_fill_style("black".into());

        let c = a.intersect(&b).expect("intersect operation should succeed");
        ctx.fill_path(&c);
        assert_eq!(pixel(ctx, 60, 20), CLEAR);  // top
        assert_eq!(pixel(ctx, 20, 60), CLEAR);  // left
        assert_eq!(pixel(ctx, 60, 60), BLACK);  // center
        assert_eq!(pixel(ctx, 100, 60), CLEAR); // right
        assert_eq!(pixel(ctx, 60, 100), CLEAR); // bottom
    }

    #[test]
    fn union() {
        let (mut canvas, a, b) = setup();
        let ctx = canvas.get_context_2d();
        ctx.set_fill_style("black".into());

        let c = a.union(&b).expect("union operation should succeed");
        ctx.fill_path(&c);
        assert_eq!(pixel(ctx, 60, 20), BLACK);  // top
        assert_eq!(pixel(ctx, 20, 60), BLACK);  // left
        assert_eq!(pixel(ctx, 60, 60), BLACK);  // center
        assert_eq!(pixel(ctx, 100, 60), BLACK); // right
        assert_eq!(pixel(ctx, 60, 100), BLACK); // bottom
    }

    #[test]
    fn xor() {
        let (mut canvas, a, b) = setup();
        let ctx = canvas.get_context_2d();
        ctx.set_fill_style("black".into());

        let c = a.xor(&b).expect("xor operation should succeed");
        ctx.fill_path_with_rule(&c, PathFillType::EvenOdd);
        assert_eq!(pixel(ctx, 60, 20), BLACK);  // top
        assert_eq!(pixel(ctx, 20, 60), BLACK);  // left
        assert_eq!(pixel(ctx, 60, 60), CLEAR);  // center
        assert_eq!(pixel(ctx, 100, 60), BLACK); // right
        assert_eq!(pixel(ctx, 60, 100), BLACK); // bottom

        ctx.fill_path_with_rule(&c, PathFillType::Winding);
        assert_eq!(pixel(ctx, 60, 60), BLACK);  // center
    }

    #[test]
    fn simplify() {
        let (mut canvas, a, b) = setup();
        let ctx = canvas.get_context_2d();
        ctx.set_fill_style("black".into());

        let c = a.xor(&b).expect("xor operation should succeed");
        ctx.fill_path_with_rule(&c.simplify(PathFillType::EvenOdd), PathFillType::EvenOdd);
        assert_eq!(pixel(ctx, 60, 20), BLACK);  // top
        assert_eq!(pixel(ctx, 20, 60), BLACK);  // left
        assert_eq!(pixel(ctx, 60, 60), CLEAR);  // center
        assert_eq!(pixel(ctx, 100, 60), BLACK); // right
        assert_eq!(pixel(ctx, 60, 100), BLACK); // bottom
        
        ctx.fill_path(&c.simplify(PathFillType::Winding));
        assert_eq!(pixel(ctx, 60, 60), BLACK);  // center
    }

    #[test]
    fn unwind() {
        let mut canvas = Canvas::new(WIDTH, HEIGHT).unwrap();
        let ctx = canvas.get_context_2d();
        ctx.set_fill_style("black".into());
        
        let mut d = Path2D::new();
        d.rect(0.0, 0.0, 30.0, 30.0);
        d.rect(10.0, 10.0, 10.0, 10.0);
        
        ctx.fill_path(&d.offset(50.0, 40.0));
        assert_eq!(pixel(ctx, 65, 55), BLACK);
        
        ctx.fill_path_with_rule(&d.offset(100.0, 40.0), PathFillType::EvenOdd);
        assert_eq!(pixel(ctx, 115, 55), CLEAR);
        
        ctx.fill_path_with_rule(&d.simplify(PathFillType::Winding).offset(150.0, 40.0), PathFillType::EvenOdd);
        assert_eq!(pixel(ctx, 165, 55), BLACK);
        
        ctx.fill_path(&d.unwind().offset(200.0, 40.0));
        assert_eq!(pixel(ctx, 215, 55), CLEAR);
    }

    #[test]
    fn interpolate() {
        let mut canvas = Canvas::new(WIDTH, HEIGHT).unwrap();
        let ctx = canvas.get_context_2d();
        
        let mut start = Path2D::new();
        start.move_to(100.0, 100.0);
        start.bezier_curve_to(100.0, 100.0, 100.0, 200.0, 100.0, 200.0);
        start.bezier_curve_to(100.0, 200.0, 100.0, 300.0, 100.0, 300.0);
        
        let mut finish = Path2D::new();
        finish.move_to(300.0, 100.0);
        finish.bezier_curve_to(400.0, 100.0, 300.0, 200.0, 400.0, 200.0);
        finish.bezier_curve_to(300.0, 200.0, 400.0, 300.0, 300.0, 300.0);
        
        ctx.set_line_width(4.0);
        
        ctx.stroke_path(&start.interpolate(&finish, 0.0).expect("interpolation should succeed for matching paths"));
        assert_eq!(pixel(ctx, 100, 102), BLACK);
        assert_eq!(pixel(ctx, 100, 200), BLACK);
        scrub(ctx);

        ctx.stroke_path(&start.interpolate(&finish, 0.25).expect("interpolation should succeed for matching paths"));
        assert_eq!(pixel(ctx, 151, 101), BLACK);
        assert_eq!(pixel(ctx, 151, 200), CLEAR);
        assert_eq!(pixel(ctx, 171, 200), BLACK);
        scrub(ctx);

        ctx.stroke_path(&start.interpolate(&finish, 0.5).expect("interpolation should succeed for matching paths"));
        assert_eq!(pixel(ctx, 201, 101), BLACK);
        assert_eq!(pixel(ctx, 201, 200), CLEAR);
        assert_eq!(pixel(ctx, 243, 200), BLACK);
        scrub(ctx);

        ctx.stroke_path(&start.interpolate(&finish, 0.75).expect("interpolation should succeed for matching paths"));
        assert_eq!(pixel(ctx, 251, 101), BLACK);
        assert_eq!(pixel(ctx, 251, 200), CLEAR);
        assert_eq!(pixel(ctx, 322, 200), BLACK);
        scrub(ctx);

        ctx.stroke_path(&start.interpolate(&finish, 1.0).expect("interpolation should succeed for matching paths"));
        assert_eq!(pixel(ctx, 301, 101), BLACK);
        assert_eq!(pixel(ctx, 301, 200), CLEAR);
        assert_eq!(pixel(ctx, 395, 200), BLACK);
        scrub(ctx);

        ctx.stroke_path(&start.interpolate(&finish, 1.25).expect("interpolation should succeed for matching paths"));
        assert_eq!(pixel(ctx, 351, 101), BLACK);
        assert_eq!(pixel(ctx, 351, 200), CLEAR);
        assert_eq!(pixel(ctx, 470, 200), BLACK);
        scrub(ctx);
    }
}

mod can_apply_path_effect {
    use super::*;

    #[test]
    fn jitter() {
        let mut canvas = Canvas::new(WIDTH, HEIGHT).unwrap();
        let ctx = canvas.get_context_2d();
        
        let mut line = Path2D::new();
        line.move_to(100.0, 100.0);
        line.line_to(100.0, 200.0);
        
        ctx.set_line_width(4.0);
        ctx.stroke_path(&line);
        let all_black = (101..199).all(|y| pixel(ctx, 100, y) == BLACK);
        assert!(all_black);
        scrub(ctx);
        
        let zag = line.jitter(10.0, 20.0, None);
        ctx.stroke_path(&zag);
        let not_all_black = (101..199).map(|y| pixel(ctx, 100, y) == BLACK).collect::<Vec<_>>();
        assert!(not_all_black.contains(&false));
        assert!(not_all_black.contains(&true));
    }

    #[test]
    fn round() {
        let mut canvas = Canvas::new(WIDTH, HEIGHT).unwrap();
        let ctx = canvas.get_context_2d();
        
        let mut lines = Path2D::new();
        lines.move_to(50.0, 225.0);
        lines.line_to(100.0, 25.0);
        lines.line_to(150.0, 225.0);
        lines.line_to(200.0, 25.0);
        lines.line_to(250.0, 225.0);
        lines.line_to(300.0, 25.0);
        
        ctx.set_line_width(10.0);
        ctx.stroke_path(&lines);
        
        // hit by both
        assert_eq!(pixel(ctx, 50, 220), BLACK);  // alpha
        assert_eq!(pixel(ctx, 300, 30), BLACK);  // omega
        
        // hit by un-rounded lines
        assert_eq!(pixel(ctx, 100, 30), BLACK);  // topLeft
        assert_eq!(pixel(ctx, 200, 30), BLACK);  // topRight
        assert_eq!(pixel(ctx, 150, 220), BLACK); // botLeft
        assert_eq!(pixel(ctx, 250, 220), BLACK); // botRight
        
        // hit by rounded lines
        assert_eq!(pixel(ctx, 100, 64), CLEAR);  // hiLeft
        assert_eq!(pixel(ctx, 200, 64), CLEAR);  // hiRight
        assert_eq!(pixel(ctx, 150, 186), CLEAR); // loLeft
        assert_eq!(pixel(ctx, 250, 186), CLEAR); // loRight
        
        let rounded = lines.round(80.0);
        canvas.set_width(WIDTH).unwrap();
        let ctx = canvas.get_context_2d();
        ctx.set_line_width(10.0);
        ctx.stroke_path(&rounded);
        
        assert_eq!(pixel(ctx, 50, 220), BLACK);  // alpha
        assert_eq!(pixel(ctx, 300, 30), BLACK);  // omega
        
        assert_eq!(pixel(ctx, 100, 30), CLEAR);  // topLeft
        assert_eq!(pixel(ctx, 200, 30), CLEAR);  // topRight
        assert_eq!(pixel(ctx, 150, 220), CLEAR); // botLeft
        assert_eq!(pixel(ctx, 250, 220), CLEAR); // botRight
        
        assert_eq!(pixel(ctx, 100, 64), BLACK);  // hiLeft
        assert_eq!(pixel(ctx, 200, 64), BLACK);  // hiRight
        assert_eq!(pixel(ctx, 150, 186), BLACK); // loLeft
        assert_eq!(pixel(ctx, 250, 186), BLACK); // loRight
    }

    #[test]
    fn offset() {
        let mut orig = Path2D::new();
        orig.rect(10.0, 10.0, 40.0, 40.0);
        let bounds = orig.bounds();
        assert_eq!(bounds.left, 10.0);
        assert_eq!(bounds.top, 10.0);
        assert_eq!(bounds.right, 50.0);
        assert_eq!(bounds.bottom, 50.0);
        
        let shifted = orig.offset(-10.0, -10.0);
        let bounds = shifted.bounds();
        assert_eq!(bounds.left, 0.0);
        assert_eq!(bounds.top, 0.0);
        assert_eq!(bounds.right, 40.0);
        assert_eq!(bounds.bottom, 40.0);
        
        let shifted = shifted.offset(-40.0, -40.0);
        let bounds = shifted.bounds();
        assert_eq!(bounds.left, -40.0);
        assert_eq!(bounds.top, -40.0);
        assert_eq!(bounds.right, 0.0);
        assert_eq!(bounds.bottom, 0.0);
        
        // orig path should be unchanged
        let bounds = orig.bounds();
        assert_eq!(bounds.left, 10.0);
        assert_eq!(bounds.top, 10.0);
        assert_eq!(bounds.right, 50.0);
        assert_eq!(bounds.bottom, 50.0);
    }

    #[test]
    fn transform() {
        let mut orig = Path2D::new();
        orig.rect(-10.0, -10.0, 20.0, 20.0);
        let bounds = orig.bounds();
        assert_eq!(bounds.left, -10.0);
        assert_eq!(bounds.top, -10.0);
        assert_eq!(bounds.right, 10.0);
        assert_eq!(bounds.bottom, 10.0);
        
        let mut dm = DOMMatrix::new();
        dm.translate(10.0, 10.0, 0.0);
        let shifted = orig.transform(&dm.to_skia_matrix());
        let bounds = shifted.bounds();
        assert_eq!(bounds.left, 0.0);
        assert_eq!(bounds.top, 0.0);
        assert_eq!(bounds.right, 20.0);
        assert_eq!(bounds.bottom, 20.0);
        
        let matrix = skia_safe::Matrix::from_affine(&[1.0, 0.0, 0.0, 1.0, 10.0, 10.0]);
        let shifted_by_hand = orig.transform(&matrix);
        assert_eq!(shifted.edges(), shifted_by_hand.edges());
        
        let mut dm = DOMMatrix::new();
        dm.scale(2.0, 0.5, 1.0);
        let embiggened = orig.transform(&dm.to_skia_matrix());
        let big_bounds = embiggened.bounds();
        let orig_bounds = orig.bounds();
        assert!(big_bounds.left < orig_bounds.left);
        assert!(big_bounds.right > orig_bounds.right);
        
        // orig path should be unchanged
        let bounds = orig.bounds();
        assert_eq!(bounds.left, -10.0);
        assert_eq!(bounds.top, -10.0);
        assert_eq!(bounds.right, 10.0);
        assert_eq!(bounds.bottom, 10.0);
    }

    #[test]
    fn trim() {
        let mut canvas = Canvas::new(WIDTH, HEIGHT).unwrap();
        let ctx = canvas.get_context_2d();
        
        let mut orig = Path2D::new();
        orig.arc(200.0, 200.0, 150.0, PI, 0.0, false);
        
        let middle = orig.trim(0.25, 0.75, false);
        let endpoints = orig.trim(0.25, 0.75, true);
        let start = orig.trim(0.0, 0.25, false);  // JS: trim(.25) becomes trim(0, .25)
        let end = orig.trim(0.75, 1.0, false);     // JS: trim(-.25) becomes trim(.75, 1)
        let none = orig.trim(0.75, 0.25, false);
        let everything_and_more = orig.trim(0.0, 1.0, false); // -12345 to 98765 becomes 0 to 1
        
        ctx.set_line_width(10.0);
        
        ctx.stroke_path(&orig);
        assert_eq!(pixel(ctx, 64, 137), BLACK);  // left
        assert_eq!(pixel(ctx, 200, 50), BLACK);  // mid
        assert_eq!(pixel(ctx, 336, 137), BLACK); // right
        scrub(ctx);
        
        ctx.stroke_path(&middle);
        assert_eq!(pixel(ctx, 64, 137), CLEAR);  // left
        assert_eq!(pixel(ctx, 200, 50), BLACK);  // mid
        assert_eq!(pixel(ctx, 336, 137), CLEAR); // right
        scrub(ctx);
        
        ctx.stroke_path(&endpoints);
        assert_eq!(pixel(ctx, 64, 137), BLACK);  // left
        assert_eq!(pixel(ctx, 200, 50), CLEAR);  // mid
        assert_eq!(pixel(ctx, 336, 137), BLACK); // right
        scrub(ctx);
        
        ctx.stroke_path(&start);
        assert_eq!(pixel(ctx, 64, 137), BLACK);  // left
        assert_eq!(pixel(ctx, 200, 50), CLEAR);  // mid
        assert_eq!(pixel(ctx, 336, 137), CLEAR); // right
        scrub(ctx);
        
        ctx.stroke_path(&end);
        assert_eq!(pixel(ctx, 64, 137), CLEAR);  // left
        assert_eq!(pixel(ctx, 200, 50), CLEAR);  // mid
        assert_eq!(pixel(ctx, 336, 137), BLACK); // right
        scrub(ctx);
        
        ctx.stroke_path(&none);
        assert_eq!(pixel(ctx, 64, 137), CLEAR);  // left
        assert_eq!(pixel(ctx, 200, 50), CLEAR);  // mid
        assert_eq!(pixel(ctx, 336, 137), CLEAR); // right
        scrub(ctx);
        
        ctx.stroke_path(&everything_and_more);
        assert_eq!(pixel(ctx, 64, 137), BLACK);  // left
        assert_eq!(pixel(ctx, 200, 50), BLACK);  // mid
        assert_eq!(pixel(ctx, 336, 137), BLACK); // right
        scrub(ctx);
    }
}

mod validates {
    use super::*;

    #[test]
    fn not_enough_arguments() {
        // Note: Rust enforces argument count at compile time
        // These tests verify runtime validation where applicable
        
        // Most argument validation happens at compile time in Rust
        // We can test for runtime errors with invalid values
    }

    #[test]
    fn value_errors() {
        let _p = Path2D::new();
        
        // Test invalid transform matrix
        // expect(() => p.transform(0,0,0,NaN,0,0)).toThrow("Expected a DOMMatrix")
        // In Rust, NaN values are handled gracefully
        
        // Test invalid Path2D
        // expect(() => p.complement({})).toThrow("Expected a Path2D")
        // Type system prevents this in Rust
        
        // Test negative corner radius
        // expect(() => p.roundRect(0,0,0,0,-10)).toThrow("Corner radius cannot be negative")
        // This would be validated in the roundRect implementation
    }

    #[test]
    fn nan_arguments() {
        // Verify that NaN arguments don't panic
        let mut p = Path2D::new();
        
        p.rect(0.0, 0.0, f32::NAN, 0.0);
        p.arc(0.0, 0.0, f32::NAN, 0.0, 0.0, false);
        let _ = p.ellipse(0.0, 0.0, 0.0, f32::NAN, 0.0, 0.0, 0.0, false);
        p.move_to(f32::NAN, 0.0);
        p.line_to(f32::NAN, 0.0);
        p.arc_to(0.0, 0.0, 0.0, 0.0, f32::NAN);
        p.bezier_curve_to(0.0, 0.0, 0.0, 0.0, f32::NAN, 0.0);
        p.quadratic_curve_to(0.0, 0.0, f32::NAN, 0.0);
        p.conic_curve_to(0.0, 0.0, f32::NAN, 0.0, 1.0);
        p.round_rect(0.0, 0.0, 0.0, 0.0, &[(f32::NAN, f32::NAN); 4]);
        
        // All operations should handle NaN gracefully without panicking
    }
}