//! DOMMatrix implementation for Canvas API compatibility
//!
//! This module provides DOMMatrix and related types that match the W3C Geometry Interfaces spec.
//! It wraps Skia's Matrix type while providing a JavaScript-compatible API.

use skia_safe::{Matrix, M44};
use serde_json::{json, Value};

/// A 2D/3D transformation matrix compatible with the DOMMatrix interface
#[derive(Debug, Clone, PartialEq)]
pub struct DOMMatrix {
    /// Internal Skia matrix (for 2D transforms)
    matrix: Matrix,
    /// Full 4x4 matrix values for 3D transforms
    values: [f64; 16],
    /// Whether this is a 2D transform
    is_2d: bool,
}

impl Default for DOMMatrix {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl DOMMatrix {
    /// Create a new identity matrix
    #[inline]
    pub fn new() -> Self {
        let mut values = [0.0; 16];
        // Set identity matrix
        values[0] = 1.0;  // m11
        values[5] = 1.0;  // m22
        values[10] = 1.0; // m33
        values[15] = 1.0; // m44
        
        Self {
            matrix: Matrix::new_identity(),
            values,
            is_2d: true,
        }
    }
    
    /// Create from 2D transform components
    ///
    /// Canvas API matrix layout:
    /// ```text
    /// [a c e]   [scaleX  skewX  transX]
    /// [b d f] = [skewY   scaleY transY]
    /// [0 0 1]   [0       0      1     ]
    /// ```
    ///
    /// Skia from_affine expects: [scaleX, skewY, skewX, scaleY, transX, transY]
    /// which maps to Canvas API as: [a, b, c, d, e, f]
    #[inline]
    pub fn from_2d(a: f32, b: f32, c: f32, d: f32, e: f32, f: f32) -> Self {
        let matrix = Matrix::from_affine(&[a, b, c, d, e, f]);
        let mut values = [0.0; 16];
        
        // Map 2D matrix to 4x4
        values[0] = a as f64;  // m11 / a
        values[1] = b as f64;  // m12 / b
        values[4] = c as f64;  // m21 / c
        values[5] = d as f64;  // m22 / d
        values[12] = e as f64; // m41 / e
        values[13] = f as f64; // m42 / f
        
        // Set other diagonal elements to 1
        values[10] = 1.0; // m33
        values[15] = 1.0; // m44
        
        Self {
            matrix,
            values,
            is_2d: true,
        }
    }
    
    /// Create from array of values
    #[inline]
    pub fn from_float32_array(values: &[f32]) -> Result<Self, String> {
        if values.len() == 6 {
            // 2D matrix [a, b, c, d, e, f]
            Ok(Self::from_2d(values[0], values[1], values[2], values[3], values[4], values[5]))
        } else if values.len() == 16 {
            // 3D matrix - all 16 values
            let mut matrix_values = [0.0; 16];
            for (i, &v) in values.iter().enumerate() {
                matrix_values[i] = v as f64;
            }
            
            // Check if it's actually 2D
            let is_2d = matrix_values[2] == 0.0 && matrix_values[3] == 0.0 &&
                        matrix_values[6] == 0.0 && matrix_values[7] == 0.0 &&
                        matrix_values[8] == 0.0 && matrix_values[9] == 0.0 &&
                        matrix_values[10] == 1.0 && matrix_values[11] == 0.0 &&
                        matrix_values[14] == 0.0 && matrix_values[15] == 1.0;
            
            let matrix = if is_2d {
                // 4x4 matrix indices: [0]=m11=a, [1]=m12=b, [4]=m21=c, [5]=m22=d, [12]=m41=e, [13]=m42=f
                // Skia from_affine expects: [scaleX, skewX, transX, skewY, scaleY, transY] = [a, c, e, b, d, f]
                Matrix::from_affine(&[
                    matrix_values[0] as f32, matrix_values[4] as f32,
                    matrix_values[12] as f32, matrix_values[1] as f32,
                    matrix_values[5] as f32, matrix_values[13] as f32,
                ])
            } else {
                // For 3D, we still use 2D matrix internally but track the full values
                Matrix::new_identity()
            };
            
            Ok(Self {
                matrix,
                values: matrix_values,
                is_2d,
            })
        } else {
            Err(format!("Expected 6 or 16 values, got {}", values.len()))
        }
    }
    
    /// Get the internal Skia matrix (for 2D operations)
    #[inline]
    pub fn to_skia_matrix(&self) -> Matrix {
        self.matrix
    }

    /// Check if this is a 2D transform
    #[inline]
    pub fn is_2d(&self) -> bool {
        self.is_2d
    }

    /// Check if this is an identity matrix
    #[inline]
    pub fn is_identity(&self) -> bool {
        self.is_2d && self.matrix.is_identity()
    }
    
    // 2D matrix components (aliases)
    /// Get the a component (m11) of the 2D transformation matrix
    #[inline]
    pub fn a(&self) -> f64 { self.values[0] }
    /// Get the b component (m12) of the 2D transformation matrix
    #[inline]
    pub fn b(&self) -> f64 { self.values[1] }
    /// Get the c component (m21) of the 2D transformation matrix
    #[inline]
    pub fn c(&self) -> f64 { self.values[4] }
    /// Get the d component (m22) of the 2D transformation matrix
    #[inline]
    pub fn d(&self) -> f64 { self.values[5] }
    /// Get the e component (m41) of the 2D transformation matrix
    #[inline]
    pub fn e(&self) -> f64 { self.values[12] }
    /// Get the f component (m42) of the 2D transformation matrix
    #[inline]
    pub fn f(&self) -> f64 { self.values[13] }
    
    // 4x4 matrix components
    /// Get the m11 component of the 4x4 transformation matrix
    #[inline]
    pub fn m11(&self) -> f64 { self.values[0] }
    /// Get the m12 component of the 4x4 transformation matrix
    #[inline]
    pub fn m12(&self) -> f64 { self.values[1] }
    /// Get the m13 component of the 4x4 transformation matrix
    #[inline]
    pub fn m13(&self) -> f64 { self.values[2] }
    /// Get the m14 component of the 4x4 transformation matrix
    #[inline]
    pub fn m14(&self) -> f64 { self.values[3] }

    /// Get the m21 component of the 4x4 transformation matrix
    #[inline]
    pub fn m21(&self) -> f64 { self.values[4] }
    /// Get the m22 component of the 4x4 transformation matrix
    #[inline]
    pub fn m22(&self) -> f64 { self.values[5] }
    /// Get the m23 component of the 4x4 transformation matrix
    #[inline]
    pub fn m23(&self) -> f64 { self.values[6] }
    /// Get the m24 component of the 4x4 transformation matrix
    #[inline]
    pub fn m24(&self) -> f64 { self.values[7] }

    /// Get the m31 component of the 4x4 transformation matrix
    #[inline]
    pub fn m31(&self) -> f64 { self.values[8] }
    /// Get the m32 component of the 4x4 transformation matrix
    #[inline]
    pub fn m32(&self) -> f64 { self.values[9] }
    /// Get the m33 component of the 4x4 transformation matrix
    #[inline]
    pub fn m33(&self) -> f64 { self.values[10] }
    /// Get the m34 component of the 4x4 transformation matrix
    #[inline]
    pub fn m34(&self) -> f64 { self.values[11] }

    /// Get the m41 component of the 4x4 transformation matrix
    #[inline]
    pub fn m41(&self) -> f64 { self.values[12] }
    /// Get the m42 component of the 4x4 transformation matrix
    #[inline]
    pub fn m42(&self) -> f64 { self.values[13] }
    /// Get the m43 component of the 4x4 transformation matrix
    #[inline]
    pub fn m43(&self) -> f64 { self.values[14] }
    /// Get the m44 component of the 4x4 transformation matrix
    #[inline]
    pub fn m44(&self) -> f64 { self.values[15] }
    
    /// Synchronize the values array from the internal Skia matrix.
    /// This must be called after any 2D transformation operation to ensure
    /// the public getters (a, b, c, d, e, f) return correct values that
    /// account for all cumulative transformations.
    #[inline]
    fn sync_values_from_matrix(&mut self) {
        self.values[0] = self.matrix.scale_x() as f64;   // a / m11
        self.values[1] = self.matrix.skew_y() as f64;    // b / m12
        self.values[4] = self.matrix.skew_x() as f64;    // c / m21
        self.values[5] = self.matrix.scale_y() as f64;   // d / m22
        self.values[12] = self.matrix.translate_x() as f64; // e / m41
        self.values[13] = self.matrix.translate_y() as f64; // f / m42
    }

    /// Multiply this matrix by another (post-multiplication).
    ///
    /// Per the W3C Geometry Interfaces specification, `a.multiply(b)` returns `a * b`.
    /// When the resulting matrix is applied to a point, `b`'s transformation is applied
    /// first, then `a`'s transformation.
    ///
    /// Mathematically: `(a * b) * point = a * (b * point)`
    ///
    /// # Example
    /// ```
    /// use skia_graphics_rs::{DOMMatrix, DOMPoint};
    ///
    /// // Create a translate matrix that adds 10 to x
    /// let translate = DOMMatrix::from_2d(1.0, 0.0, 0.0, 1.0, 10.0, 0.0);
    /// // Create a scale matrix that scales by 2
    /// let scale = DOMMatrix::from_2d(2.0, 0.0, 0.0, 2.0, 0.0, 0.0);
    ///
    /// // scale.multiply(&translate) applies translate first, then scale
    /// // Point (5, 0) -> translate to (15, 0) -> scale to (30, 0)
    /// let result = scale.multiply(&translate);
    /// let point = DOMPoint::new(5.0, 0.0);
    /// let transformed = point.matrix_transform(&result);
    /// assert!((transformed.x - 30.0).abs() < 0.0001);
    ///
    /// // translate.multiply(&scale) applies scale first, then translate
    /// // Point (5, 0) -> scale to (10, 0) -> translate to (20, 0)
    /// let result2 = translate.multiply(&scale);
    /// let transformed2 = point.matrix_transform(&result2);
    /// assert!((transformed2.x - 20.0).abs() < 0.0001);
    /// ```
    #[inline]
    pub fn multiply(&self, other: &DOMMatrix) -> DOMMatrix {
        if self.is_2d && other.is_2d {
            let result = Matrix::concat(&self.matrix, &other.matrix);
            let mut dom_matrix = DOMMatrix::new();
            dom_matrix.matrix = result;
            
            // Update values from Skia matrix
            dom_matrix.values[0] = result.scale_x() as f64;
            dom_matrix.values[1] = result.skew_y() as f64;
            dom_matrix.values[4] = result.skew_x() as f64;
            dom_matrix.values[5] = result.scale_y() as f64;
            dom_matrix.values[12] = result.translate_x() as f64;
            dom_matrix.values[13] = result.translate_y() as f64;
            
            dom_matrix
        } else {
            // 3D multiplication
            let mut result = [0.0; 16];
            
            for row in 0..4 {
                for col in 0..4 {
                    let mut sum = 0.0;
                    for k in 0..4 {
                        sum += self.values[row * 4 + k] * other.values[k * 4 + col];
                    }
                    result[row * 4 + col] = sum;
                }
            }
            
            let mut dom_matrix = DOMMatrix::new();
            dom_matrix.values = result;
            dom_matrix.is_2d = false;
            dom_matrix
        }
    }
    
    /// Translate the matrix
    #[inline]
    pub fn translate(&mut self, tx: f64, ty: f64, tz: f64) -> &mut Self {
        if tz == 0.0 && self.is_2d {
            let translation = Matrix::translate((tx as f32, ty as f32));
            self.matrix = Matrix::concat(&self.matrix, &translation);
            self.sync_values_from_matrix();
        } else {
            // 3D translation - must apply full 4x4 matrix multiplication
            self.is_2d = false;
            // For 3D, translation affects only the last column (m41, m42, m43)
            // but must account for existing transformation
            self.values[12] += self.values[0] * tx + self.values[4] * ty + self.values[8] * tz;
            self.values[13] += self.values[1] * tx + self.values[5] * ty + self.values[9] * tz;
            self.values[14] += self.values[2] * tx + self.values[6] * ty + self.values[10] * tz;
        }
        self
    }
    
    /// Scale the matrix
    #[inline]
    pub fn scale(&mut self, sx: f64, sy: f64, sz: f64) -> &mut Self {
        if sz == 1.0 && self.is_2d {
            let scale_matrix = Matrix::scale((sx as f32, sy as f32));
            self.matrix = Matrix::concat(&self.matrix, &scale_matrix);
            self.sync_values_from_matrix();
        } else {
            // 3D scaling - scale affects all components in each row
            self.is_2d = false;
            for i in 0..4 {
                self.values[i] *= sx;
                self.values[4 + i] *= sy;
                self.values[8 + i] *= sz;
            }
        }
        self
    }
    
    /// Rotate the matrix (angle in degrees)
    #[inline]
    pub fn rotate(&mut self, angle: f64) -> &mut Self {
        if self.is_2d {
            let rotation = Matrix::rotate_deg(angle as f32);
            self.matrix = Matrix::concat(&self.matrix, &rotation);
            self.sync_values_from_matrix();
        }
        self
    }
    
    /// Get the inverse of this matrix
    #[inline]
    pub fn inverse(&self) -> Option<DOMMatrix> {
        if self.is_2d {
            self.matrix.invert().map(|inv| {
                let mut dom_matrix = DOMMatrix::new();
                dom_matrix.matrix = inv;
                
                // Update values from inverted matrix
                dom_matrix.values[0] = inv.scale_x() as f64;
                dom_matrix.values[1] = inv.skew_y() as f64;
                dom_matrix.values[4] = inv.skew_x() as f64;
                dom_matrix.values[5] = inv.scale_y() as f64;
                dom_matrix.values[12] = inv.translate_x() as f64;
                dom_matrix.values[13] = inv.translate_y() as f64;
                
                dom_matrix
            })
        } else {
            // 3D matrix inversion using Skia's M44
            // Convert f64 values to f32 for M44 (column-major format matches)
            let col_major: [f32; 16] = [
                self.values[0] as f32, self.values[1] as f32, self.values[2] as f32, self.values[3] as f32,
                self.values[4] as f32, self.values[5] as f32, self.values[6] as f32, self.values[7] as f32,
                self.values[8] as f32, self.values[9] as f32, self.values[10] as f32, self.values[11] as f32,
                self.values[12] as f32, self.values[13] as f32, self.values[14] as f32, self.values[15] as f32,
            ];

            let m44 = M44::col_major(&col_major);
            m44.invert().map(|inv| {
                // Extract inverted matrix values back to f64
                let mut inv_col_major = [0.0f32; 16];
                inv.get_col_major(&mut inv_col_major);

                let mut dom_matrix = DOMMatrix::new();
                dom_matrix.is_2d = false;
                for (i, &val) in inv_col_major.iter().enumerate() {
                    dom_matrix.values[i] = val as f64;
                }
                dom_matrix
            })
        }
    }
    
    /// Convert to Float32Array format
    #[inline]
    pub fn to_float32_array(&self) -> Vec<f32> {
        if self.is_2d {
            vec![
                self.values[0] as f32, self.values[1] as f32,
                self.values[4] as f32, self.values[5] as f32,
                self.values[12] as f32, self.values[13] as f32,
            ]
        } else {
            self.values.iter().map(|&v| v as f32).collect()
        }
    }
    
    /// Convert to Float64Array format
    #[inline]
    pub fn to_float64_array(&self) -> Vec<f64> {
        self.values.to_vec()
    }

    /// Convert to JSON representation (W3C spec compatible)
    #[inline]
    pub fn to_json(&self) -> Value {
        json!({
            "a": self.a(),
            "b": self.b(),
            "c": self.c(),
            "d": self.d(),
            "e": self.e(),
            "f": self.f(),
            "m11": self.m11(),
            "m12": self.m12(),
            "m13": self.m13(),
            "m14": self.m14(),
            "m21": self.m21(),
            "m22": self.m22(),
            "m23": self.m23(),
            "m24": self.m24(),
            "m31": self.m31(),
            "m32": self.m32(),
            "m33": self.m33(),
            "m34": self.m34(),
            "m41": self.m41(),
            "m42": self.m42(),
            "m43": self.m43(),
            "m44": self.m44(),
            "is2D": self.is_2d(),
            "isIdentity": self.is_identity()
        })
    }
}

/// A 2D point that can be transformed by a matrix
#[derive(Debug, Clone, PartialEq)]
pub struct DOMPoint {
    /// X coordinate
    pub x: f64,
    /// Y coordinate
    pub y: f64,
    /// Z coordinate (for 3D transformations)
    pub z: f64,
    /// W coordinate (perspective component)
    pub w: f64,
}

impl DOMPoint {
    /// Create a new 2D point
    #[inline]
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y, z: 0.0, w: 1.0 }
    }

    /// Create a new 3D point
    #[inline]
    pub fn new_3d(x: f64, y: f64, z: f64, w: f64) -> Self {
        Self { x, y, z, w }
    }

    /// Transform this point by a matrix
    #[inline]
    pub fn matrix_transform(&self, matrix: &DOMMatrix) -> DOMPoint {
        if matrix.is_2d && self.z == 0.0 && self.w == 1.0 {
            // 2D transformation
            let x = self.x * matrix.a() + self.y * matrix.c() + matrix.e();
            let y = self.x * matrix.b() + self.y * matrix.d() + matrix.f();
            DOMPoint::new(x, y)
        } else {
            // 3D transformation
            let x = self.x * matrix.m11() + self.y * matrix.m21() + self.z * matrix.m31() + self.w * matrix.m41();
            let y = self.x * matrix.m12() + self.y * matrix.m22() + self.z * matrix.m32() + self.w * matrix.m42();
            let z = self.x * matrix.m13() + self.y * matrix.m23() + self.z * matrix.m33() + self.w * matrix.m43();
            let w = self.x * matrix.m14() + self.y * matrix.m24() + self.z * matrix.m34() + self.w * matrix.m44();
            DOMPoint::new_3d(x, y, z, w)
        }
    }

    /// Convert to JSON representation (W3C spec compatible)
    #[inline]
    pub fn to_json(&self) -> Value {
        json!({
            "x": self.x,
            "y": self.y,
            "z": self.z,
            "w": self.w
        })
    }
}

/// A rectangle that can be transformed
#[derive(Debug, Clone, PartialEq)]
pub struct DOMRect {
    /// X coordinate of the rectangle's origin
    pub x: f64,
    /// Y coordinate of the rectangle's origin
    pub y: f64,
    /// Width of the rectangle
    pub width: f64,
    /// Height of the rectangle
    pub height: f64,
}

impl DOMRect {
    /// Create a new rectangle
    #[inline]
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self { x, y, width, height }
    }

    /// Get the top edge
    #[inline]
    pub fn top(&self) -> f64 {
        self.y.min(self.y + self.height)
    }

    /// Get the right edge
    #[inline]
    pub fn right(&self) -> f64 {
        self.x.max(self.x + self.width)
    }

    /// Get the bottom edge
    #[inline]
    pub fn bottom(&self) -> f64 {
        self.y.max(self.y + self.height)
    }

    /// Get the left edge
    #[inline]
    pub fn left(&self) -> f64 {
        self.x.min(self.x + self.width)
    }

    /// Convert to JSON representation (W3C spec compatible)
    #[inline]
    pub fn to_json(&self) -> Value {
        json!({
            "x": self.x,
            "y": self.y,
            "width": self.width,
            "height": self.height,
            "top": self.top(),
            "left": self.left(),
            "right": self.right(),
            "bottom": self.bottom()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Standard epsilon for most floating point comparisons
    const EPSILON: f64 = 1e-10;

    /// Relaxed epsilon for operations that accumulate more floating point error
    /// (e.g., matrix multiplication with inverse, rotation matrices)
    const EPSILON_RELAXED: f64 = 1e-6;

    fn approx_eq(a: f64, b: f64) -> bool {
        (a - b).abs() < EPSILON
    }

    fn approx_eq_relaxed(a: f64, b: f64) -> bool {
        (a - b).abs() < EPSILON_RELAXED
    }

    #[test]
    fn test_identity_matrix() {
        let m = DOMMatrix::new();
        assert!(m.is_identity());
        assert!(m.is_2d());
        assert!(approx_eq(m.a(), 1.0));
        assert!(approx_eq(m.b(), 0.0));
        assert!(approx_eq(m.c(), 0.0));
        assert!(approx_eq(m.d(), 1.0));
        assert!(approx_eq(m.e(), 0.0));
        assert!(approx_eq(m.f(), 0.0));
    }

    #[test]
    fn test_from_2d() {
        let m = DOMMatrix::from_2d(2.0, 0.0, 0.0, 3.0, 10.0, 20.0);
        assert!(m.is_2d());
        assert!(approx_eq(m.a(), 2.0));
        assert!(approx_eq(m.b(), 0.0));
        assert!(approx_eq(m.c(), 0.0));
        assert!(approx_eq(m.d(), 3.0));
        assert!(approx_eq(m.e(), 10.0));
        assert!(approx_eq(m.f(), 20.0));
    }

    /// Test that multiply() follows W3C DOMMatrix spec.
    ///
    /// Per spec: a.multiply(b) = a * b (post-multiplication)
    /// When applied to a point: (a * b) * p = a * (b * p)
    /// This means b is applied first, then a.
    #[test]
    fn test_multiply_order_spec_compliance() {
        // Create a translate matrix that adds 10 to x
        let translate = DOMMatrix::from_2d(1.0, 0.0, 0.0, 1.0, 10.0, 0.0);
        // Create a scale matrix that scales x and y by 2
        let scale = DOMMatrix::from_2d(2.0, 0.0, 0.0, 2.0, 0.0, 0.0);

        // Test case 1: scale.multiply(&translate)
        // According to spec: result = scale * translate
        // When applied to point: translate is applied first, then scale
        // Point (5, 0) -> translate (+10) -> (15, 0) -> scale (x2) -> (30, 0)
        let result = scale.multiply(&translate);
        let point = DOMPoint::new(5.0, 0.0);
        let transformed = point.matrix_transform(&result);
        assert!(
            approx_eq(transformed.x, 30.0),
            "scale.multiply(translate): expected x=30.0, got x={}",
            transformed.x
        );
        assert!(
            approx_eq(transformed.y, 0.0),
            "scale.multiply(translate): expected y=0.0, got y={}",
            transformed.y
        );

        // Test case 2: translate.multiply(&scale)
        // According to spec: result = translate * scale
        // When applied to point: scale is applied first, then translate
        // Point (5, 0) -> scale (x2) -> (10, 0) -> translate (+10) -> (20, 0)
        let result2 = translate.multiply(&scale);
        let transformed2 = point.matrix_transform(&result2);
        assert!(
            approx_eq(transformed2.x, 20.0),
            "translate.multiply(scale): expected x=20.0, got x={}",
            transformed2.x
        );
        assert!(
            approx_eq(transformed2.y, 0.0),
            "translate.multiply(scale): expected y=0.0, got y={}",
            transformed2.y
        );
    }

    /// Test multiply with inverse produces identity (per W3C test suite).
    /// Uses relaxed epsilon due to accumulated floating point error in matrix inversion.
    #[test]
    fn test_multiply_with_inverse_is_identity() {
        let m = DOMMatrix::from_2d(2.0, 0.5, -0.3, 1.5, 100.0, 50.0);
        let inv = m.inverse().expect("Matrix should be invertible");
        let result = m.multiply(&inv);

        // Result should be identity (within floating point tolerance)
        // Using relaxed epsilon because matrix inversion + multiplication accumulates error
        assert!(
            approx_eq_relaxed(result.a(), 1.0),
            "a should be 1.0, got {}",
            result.a()
        );
        assert!(
            approx_eq_relaxed(result.b(), 0.0),
            "b should be 0.0, got {}",
            result.b()
        );
        assert!(
            approx_eq_relaxed(result.c(), 0.0),
            "c should be 0.0, got {}",
            result.c()
        );
        assert!(
            approx_eq_relaxed(result.d(), 1.0),
            "d should be 1.0, got {}",
            result.d()
        );
        assert!(
            approx_eq_relaxed(result.e(), 0.0),
            "e should be 0.0, got {}",
            result.e()
        );
        assert!(
            approx_eq_relaxed(result.f(), 0.0),
            "f should be 0.0, got {}",
            result.f()
        );
    }

    /// Test rotate then translate vs translate then rotate.
    #[test]
    fn test_multiply_rotation_order() {
        use std::f64::consts::PI;

        // Rotate 90 degrees
        let angle = PI / 2.0;
        let cos_a = angle.cos() as f32;
        let sin_a = angle.sin() as f32;
        let rotate = DOMMatrix::from_2d(cos_a, sin_a, -sin_a, cos_a, 0.0, 0.0);

        // Translate by (10, 0)
        let translate = DOMMatrix::from_2d(1.0, 0.0, 0.0, 1.0, 10.0, 0.0);

        // rotate.multiply(translate): translate first, then rotate
        // Point (0, 0) -> translate -> (10, 0) -> rotate 90 -> (0, 10)
        let result1 = rotate.multiply(&translate);
        let origin = DOMPoint::new(0.0, 0.0);
        let t1 = origin.matrix_transform(&result1);
        assert!(
            approx_eq(t1.x, 0.0),
            "rotate*translate at origin: expected x=0, got {}",
            t1.x
        );
        assert!(
            approx_eq(t1.y, 10.0),
            "rotate*translate at origin: expected y=10, got {}",
            t1.y
        );

        // translate.multiply(rotate): rotate first, then translate
        // Point (0, 0) -> rotate -> (0, 0) -> translate -> (10, 0)
        let result2 = translate.multiply(&rotate);
        let t2 = origin.matrix_transform(&result2);
        assert!(
            approx_eq(t2.x, 10.0),
            "translate*rotate at origin: expected x=10, got {}",
            t2.x
        );
        assert!(
            approx_eq(t2.y, 0.0),
            "translate*rotate at origin: expected y=0, got {}",
            t2.y
        );
    }

    #[test]
    fn test_multiply_identity() {
        let m = DOMMatrix::from_2d(2.0, 0.5, -0.3, 1.5, 100.0, 50.0);
        let identity = DOMMatrix::new();

        // Multiplying by identity should return the same matrix
        let result1 = m.multiply(&identity);
        assert!(approx_eq(result1.a(), m.a()));
        assert!(approx_eq(result1.b(), m.b()));
        assert!(approx_eq(result1.c(), m.c()));
        assert!(approx_eq(result1.d(), m.d()));
        assert!(approx_eq(result1.e(), m.e()));
        assert!(approx_eq(result1.f(), m.f()));

        let result2 = identity.multiply(&m);
        assert!(approx_eq(result2.a(), m.a()));
        assert!(approx_eq(result2.b(), m.b()));
        assert!(approx_eq(result2.c(), m.c()));
        assert!(approx_eq(result2.d(), m.d()));
        assert!(approx_eq(result2.e(), m.e()));
        assert!(approx_eq(result2.f(), m.f()));
    }

    #[test]
    fn test_point_transform() {
        // Scale by 2 and translate by (10, 20)
        let m = DOMMatrix::from_2d(2.0, 0.0, 0.0, 2.0, 10.0, 20.0);
        let point = DOMPoint::new(5.0, 3.0);
        let transformed = point.matrix_transform(&m);

        // x' = 2*5 + 0*3 + 10 = 20
        // y' = 0*5 + 2*3 + 20 = 26
        assert!(approx_eq(transformed.x, 20.0));
        assert!(approx_eq(transformed.y, 26.0));
    }

    #[test]
    fn test_translate_method() {
        let mut m = DOMMatrix::new();
        m.translate(10.0, 20.0, 0.0);

        assert!(approx_eq(m.e(), 10.0));
        assert!(approx_eq(m.f(), 20.0));

        let point = DOMPoint::new(5.0, 3.0);
        let transformed = point.matrix_transform(&m);
        assert!(approx_eq(transformed.x, 15.0));
        assert!(approx_eq(transformed.y, 23.0));
    }

    #[test]
    fn test_scale_method() {
        let mut m = DOMMatrix::new();
        m.scale(2.0, 3.0, 1.0);

        assert!(approx_eq(m.a(), 2.0));
        assert!(approx_eq(m.d(), 3.0));

        let point = DOMPoint::new(5.0, 4.0);
        let transformed = point.matrix_transform(&m);
        assert!(approx_eq(transformed.x, 10.0));
        assert!(approx_eq(transformed.y, 12.0));
    }

    #[test]
    fn test_rotate_method() {
        let mut m = DOMMatrix::new();
        m.rotate(90.0); // 90 degrees

        let point = DOMPoint::new(10.0, 0.0);
        let transformed = point.matrix_transform(&m);

        // Rotating (10, 0) by 90 degrees should give approximately (0, 10)
        assert!(
            transformed.x.abs() < 1e-5,
            "expected x near 0, got {}",
            transformed.x
        );
        assert!(
            (transformed.y - 10.0).abs() < 1e-5,
            "expected y near 10, got {}",
            transformed.y
        );
    }
}