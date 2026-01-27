//! Pattern support for 2D graphics operations.
//!
//! This module provides pattern functionality that allows images, image data, and canvas
//! content to be used as repeating fill and stroke styles in drawing operations.

use skia_safe::{Shader, TileMode, Size, Matrix, FilterMode, Rect};

use crate::image::{Content, Image, ImageData};
use crate::context::Context2D;
use crate::filter::ImageFilter;

/// Internal representation of a pattern stamp
#[derive(Debug, Clone)]
struct Stamp {
    content: Content,
    dims: Size,
    repeat: (TileMode, TileMode),
    matrix: Matrix,
}

/// A canvas pattern that can be used as a fill or stroke style.
///
/// CanvasPattern represents a repeating pattern based on image content that can be
/// applied to drawing operations. It supports different repetition modes and transformations.
///
/// # Memory Model
///
/// Unlike the JavaScript API (which uses `Rc<RefCell<Stamp>>` for shared mutable access),
/// this Rust implementation uses direct ownership of the pattern data. This provides:
/// - Better memory locality and cache performance
/// - Simpler reasoning about ownership and lifetimes
/// - Elimination of runtime borrow checking overhead
///
/// If you need to use the same pattern in multiple places, clone it explicitly.
/// The `Clone` implementation performs a deep copy of the pattern data.
#[derive(Debug, Clone)]
pub struct CanvasPattern {
    stamp: Stamp,
}

impl CanvasPattern {
    /// Create a pattern from an image
    #[inline]
    pub fn from_image(image: &Image, canvas_width: f32, canvas_height: f32, repeat: (TileMode, TileMode)) -> Self {
        let content = image.content.clone();
        let dims = image.content.size();
        let mut matrix = Matrix::new_identity();

        if image.autosized && !dims.is_empty() {
            // For SVG images with no intrinsic size, scale to canvas' smallest dimension
            // This preserves compatibility with Chromium browsers behavior
            let min_size = f32::min(canvas_width, canvas_height);
            let factor = (min_size / dims.width, min_size / dims.height);
            matrix.set_scale(factor, None);
        }

        let stamp = Stamp { content, dims, repeat, matrix };
        Self { stamp }
    }

    /// Create a pattern from image data
    #[inline]
    pub fn from_image_data(image_data: &ImageData, repeat: (TileMode, TileMode)) -> Self {
        let content = Content::from_image_data(image_data);
        let dims = content.size();
        let matrix = Matrix::new_identity();

        let stamp = Stamp { content, dims, repeat, matrix };
        Self { stamp }
    }

    /// Create a pattern from a canvas context
    #[inline]
    pub fn from_canvas(context: &mut Context2D, repeat: (TileMode, TileMode)) -> Self {
        let dims = context.bounds.size();
        let content = context.get_picture()
            .map(|picture| Content::Vector(picture, dims))
            .unwrap_or_default();
        let matrix = Matrix::new_identity();

        let stamp = Stamp { content, dims, repeat, matrix };
        Self { stamp }
    }

    /// Get the Skia shader for this pattern
    #[inline]
    pub fn shader(&self, image_filter: ImageFilter) -> Option<Shader> {
        match &self.stamp.content {
            Content::Bitmap(image) => {
                image.to_shader(self.stamp.repeat, image_filter.sampling(), None).map(|shader|
                    shader.with_local_matrix(&self.stamp.matrix)
                )
            },
            Content::Vector(pict, _) => {
                let tile_rect = Rect::from_size(self.stamp.dims);
                let shader = pict.to_shader(
                    self.stamp.repeat,
                    FilterMode::Linear,
                    None,
                    Some(&tile_rect)
                );
                Some(shader.with_local_matrix(&self.stamp.matrix))
            },
            _ => None
        }
    }

    /// Check if the pattern is fully opaque
    ///
    /// Returns true if the pattern content has no transparency.
    #[inline]
    pub fn is_opaque(&self) -> bool {
        match &self.stamp.content {
            Content::Bitmap(image) => image.is_opaque(),
            _ => false
        }
    }

    /// Set the transformation matrix for the pattern
    #[inline]
    pub fn set_transform(&mut self, matrix: Matrix) {
        self.stamp.matrix = matrix;
    }
    
    /// Set the transformation matrix for the pattern from a DOMMatrix
    #[inline]
    pub fn set_transform_from_dom_matrix(&mut self, dom_matrix: &crate::dom_matrix::DOMMatrix) {
        self.stamp.matrix = dom_matrix.to_skia_matrix();
    }

    /// Set the transformation matrix for the pattern using affine transformation parameters
    ///
    /// Parameters follow the Canvas API convention:
    /// - a: scaleX (horizontal scaling)
    /// - b: skewY (vertical skewing)
    /// - c: skewX (horizontal skewing)
    /// - d: scaleY (vertical scaling)
    /// - e: transX (horizontal translation)
    /// - f: transY (vertical translation)
    ///
    /// Canvas API matrix layout:
    /// ```text
    /// [a c e]   [scaleX  skewX  transX]
    /// [b d f] = [skewY   scaleY transY]
    /// [0 0 1]   [0       0      1     ]
    /// ```
    ///
    /// Skia from_affine expects: [scaleX, skewX, transX, skewY, scaleY, transY]
    #[inline]
    pub fn set_transform_affine(&mut self, a: f32, b: f32, c: f32, d: f32, e: f32, f: f32) {
        self.stamp.matrix = Matrix::from_affine(&[a, c, e, b, d, f]);
    }

    /// Get the pattern type and dimensions as a string
    #[inline]
    pub fn description(&self) -> String {
        let style = match &self.stamp.content {
            Content::Bitmap(..) => "Bitmap",
            _ => "Canvas"
        };
        format!("{} {}×{}", style, self.stamp.dims.width, self.stamp.dims.height)
    }

    /// Get the pattern dimensions
    #[inline]
    pub fn dimensions(&self) -> Size {
        self.stamp.dims
    }

    /// Get the repeat mode
    #[inline]
    pub fn repeat_mode(&self) -> (TileMode, TileMode) {
        self.stamp.repeat
    }
}

