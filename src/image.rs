//! Image handling for 2D graphics operations.
//!
//! This module provides the Image struct for loading, manipulating, and rendering images
//! in various formats including bitmap images (PNG, JPEG, etc.) and vector graphics (SVG).
//! It also provides ImageData for handling raw pixel data.

use crate::buffer_pool::acquire_buffer;
use crate::context::Context2D;
use crate::font_library::FontLibrary;
use crate::utils::*;
use skia_safe::{
    image::images,
    svg::{self, Length, LengthUnit},
    AlphaType, ColorSpace, ColorType, Data, Image as SkImage, ImageInfo, Picture, PictureRecorder,
    Rect, Size,
};

/// An image that can be drawn to a canvas
///
/// Images can contain bitmap data (PNG, JPEG, WebP, etc.) or vector graphics (SVG).
/// The image may be in various states: loading, loaded and ready to draw, or broken.
#[derive(Debug, Clone)]
pub struct Image {
    /// Source path or identifier for the image
    src: String,
    /// Whether the image was auto-sized (SVGs without intrinsic dimensions)
    pub autosized: bool,
    /// The actual image content
    pub content: Content,
}

impl Default for Image {
    fn default() -> Self {
        Self::new()
    }
}

impl Image {
    /// Create a new empty image in loading state
    #[inline]
    pub fn new() -> Self {
        Image {
            content: Content::Loading,
            autosized: false,
            src: String::new(),
        }
    }

    /// Get the source path/identifier for this image
    #[inline]
    pub fn src(&self) -> &str {
        &self.src
    }

    /// Set the source path/identifier for this image
    #[inline]
    pub fn set_src(&mut self, src: String) {
        self.src = src;
    }

    /// Get the width of the image content
    #[inline]
    pub fn width(&self) -> f32 {
        self.content.size().width
    }

    /// Get the height of the image content
    #[inline]
    pub fn height(&self) -> f32 {
        self.content.size().height
    }

    /// Check if the image is completely loaded
    #[inline]
    pub fn complete(&self) -> bool {
        self.content.is_complete()
    }

    /// Check if the image can be drawn
    #[inline]
    pub fn drawable(&self) -> bool {
        self.content.is_drawable()
    }

    /// Load image data from a buffer
    ///
    /// Attempts to decode the buffer as an image in various formats:
    /// 1. If `image_info` is provided, treats the buffer as raw RGBA data
    /// 2. Otherwise tries to decode as an encoded bitmap (PNG, JPEG, etc.)
    /// 3. Finally tries to parse as SVG vector graphics
    ///
    /// Returns true if the image was successfully loaded and is drawable.
    pub fn set_data(&mut self, buffer: &[u8], image_info: Option<ImageInfo>) -> bool {
        let data = Data::new_copy(buffer);

        if let Some(raw_info) = image_info {
            // Interpret buffer as raw RGBA pixel data
            self.content = match images::raster_from_data(&raw_info, data, raw_info.min_row_bytes())
            {
                Some(image) => Content::Bitmap(image),
                None => Content::Broken,
            };
        } else if let Some(image) = images::deferred_from_encoded_data(&data, None) {
            // Try decoding as an encoded bitmap (PNG, JPEG, etc.)
            self.content = Content::Bitmap(image);
        } else if let Ok(mut dom) =
            svg::Dom::from_bytes(&data, FontLibrary::with_shared(FontLibrary::font_mgr))
        {
            // Try parsing as SVG
            let root = dom.root();
            let mut size = root.intrinsic_size();

            if size.is_empty() {
                // SVG lacks intrinsic size - flag for auto-sizing
                self.autosized = true;

                // Handle width/height attributes and viewBox for sizing
                let Length {
                    value: width,
                    unit: w_unit,
                } = root.width();
                let Length {
                    value: height,
                    unit: h_unit,
                } = root.height();
                size = match ((width, w_unit), (height, h_unit)) {
                    // Handle percentage and numeric units
                    ((100.0, LengthUnit::Percentage), (height, LengthUnit::Number)) => {
                        (*height, *height).into()
                    }
                    ((width, LengthUnit::Number), (100.0, LengthUnit::Percentage)) => {
                        (*width, *width).into()
                    }
                    _ => {
                        // Use viewBox aspect ratio or default 1:1
                        let aspect = root
                            .view_box()
                            .map(|vb| vb.width() / vb.height())
                            .unwrap_or(1.0);
                        (150.0 * aspect, 150.0).into()
                    }
                };
            }

            // Render SVG to a Picture
            let bounds = Rect::from_size(size);
            let mut compositor = PictureRecorder::new();
            dom.set_container_size(bounds.size());
            dom.render(compositor.begin_recording(bounds, true));

            if let Some(picture) = compositor.finish_recording_as_picture(Some(&bounds)) {
                self.content = Content::Vector(picture, size);
            } else {
                self.content = Content::Broken;
            }
        } else {
            self.content = Content::Broken;
        }

        self.content.is_drawable()
    }

    /// Extract pixel data from the image
    ///
    /// Returns raw pixel data in the specified color format and color space.
    /// Only works for bitmap images (not vector/SVG images).
    #[inline]
    pub fn pixels(&self, color_type: ColorType, color_space: ColorSpace) -> Option<Vec<u8>> {
        match &self.content {
            Content::Bitmap(image) => {
                let info = ImageInfo::new(
                    self.content.size().to_floor(),
                    color_type,
                    AlphaType::Unpremul,
                    color_space,
                );

                // Use checked arithmetic to prevent integer overflow
                let pixel_count = (info.width() as usize).checked_mul(info.height() as usize)?;
                let buffer_size = pixel_count.checked_mul(info.bytes_per_pixel())?;

                // Use pooled buffer to avoid allocation overhead on repeated calls.
                // Callers can use release_buffer() when done for maximum benefit.
                let mut pixels = acquire_buffer(buffer_size);

                match image.read_pixels(
                    &info,
                    &mut pixels,
                    info.min_row_bytes(),
                    (0, 0),
                    skia_safe::image::CachingHint::Allow,
                ) {
                    true => Some(pixels),
                    false => None,
                }
            }
            _ => None,
        }
    }
}

/// The content of an image - bitmap data, vector graphics, or loading/error states
#[derive(Debug, Clone)]
#[derive(Default)]
pub enum Content {
    /// A raster/bitmap image (PNG, JPEG, etc.)
    Bitmap(SkImage),
    /// A vector image (SVG rendered to a Picture) with its explicit display size
    Vector(Picture, Size),
    /// Image is still loading
    #[default]
    Loading,
    /// Image failed to load or is corrupted
    Broken,
}


impl Content {
    /// Create content from a 2D context
    ///
    /// If `use_vector` is true, captures the context as a vector Picture,
    /// otherwise captures as a raster bitmap image.
    pub fn from_context(ctx: &mut Context2D, use_vector: bool) -> Self {
        match use_vector {
            true => {
                let size = ctx.bounds.size();
                ctx.get_picture().map(|p| Content::Vector(p, size))
            }
            false => ctx.get_image().map(Content::Bitmap),
        }
        .unwrap_or_default()
    }

    /// Create content from raw image data
    pub fn from_image_data(image_data: &ImageData) -> Self {
        let info = image_data.image_info();
        images::raster_from_data(&info, &image_data.buffer, info.min_row_bytes())
            .map(Content::Bitmap)
            .unwrap_or_default()
    }

    /// Get the size of the image content
    #[inline]
    pub fn size(&self) -> Size {
        match self {
            Content::Bitmap(img) => img.dimensions().into(),
            Content::Vector(_, size) => *size,
            _ => Size::new_empty(),
        }
    }

    /// Check if the content is fully loaded (not in Loading state)
    #[inline]
    pub fn is_complete(&self) -> bool {
        !matches!(self, Content::Loading)
    }

    /// Check if the content can be drawn (not Loading or Broken)
    #[inline]
    pub fn is_drawable(&self) -> bool {
        matches!(self, Content::Bitmap(_) | Content::Vector(_, _))
    }

    /// Snap source and destination rects to image bounds
    ///
    /// Handles 'overdraw' scenarios where crop coordinates are outside image bounds.
    /// Adjusts both source and destination rects to maintain proper scaling.
    pub fn snap_rects_to_bounds(&self, mut src: Rect, mut dst: Rect) -> (Rect, Rect) {
        let scale_x = dst.width() / src.width();
        let scale_y = dst.height() / src.height();
        let size = self.size();

        if src.left < 0.0 {
            dst.left += -src.left * scale_x;
            src.left = 0.0;
        }

        if src.top < 0.0 {
            dst.top += -src.top * scale_y;
            src.top = 0.0;
        }

        if src.right > size.width {
            dst.right -= (src.right - size.width) * scale_x;
            src.right = size.width;
        }

        if src.bottom > size.height {
            dst.bottom -= (src.bottom - size.height) * scale_y;
            src.bottom = size.height;
        }

        (src, dst)
    }
}

/// Raw image data representing pixels in memory
///
/// ImageData contains the raw pixel buffer along with metadata about
/// the image format, color space, and dimensions.
#[derive(Debug, Clone)]
pub struct ImageData {
    /// Image width in pixels
    pub width: f32,
    /// Image height in pixels
    pub height: f32,
    /// Raw pixel data buffer
    pub buffer: Data,
    /// Color format of the pixel data
    color_type: ColorType,
    /// Color space of the pixel data
    color_space: ColorSpace,
}

impl ImageData {
    /// Create new ImageData from raw components
    #[inline]
    pub fn new(
        buffer: Data,
        width: f32,
        height: f32,
        color_type: ColorType,
        color_space: ColorSpace,
    ) -> Self {
        Self {
            buffer,
            width,
            height,
            color_type,
            color_space,
        }
    }

    /// Create new ImageData with string-based color type and space (for compatibility)
    #[inline]
    pub fn from_strings(
        buffer: Data,
        width: f32,
        height: f32,
        color_type: &str,
        color_space: &str,
    ) -> Self {
        let color_type = to_color_type(color_type);
        let color_space = to_color_space(color_space);
        Self {
            buffer,
            width,
            height,
            color_type,
            color_space,
        }
    }

    /// Create empty ImageData with specified dimensions (Canvas API compatible)
    pub fn create(
        width: u32,
        height: u32,
        color_type: ColorType,
        color_space: ColorSpace,
    ) -> Result<Self, String> {
        // Validate dimensions
        if width == 0 || height == 0 {
            return Err("Dimensions must be non-zero".to_string());
        }

        let bytes_per_pixel = pixel_size(color_type)?;

        // Use checked arithmetic to prevent integer overflow
        let pixel_count = (width as usize)
            .checked_mul(height as usize)
            .ok_or("Image dimensions too large: pixel count overflow")?;
        let buffer_size = pixel_count
            .checked_mul(bytes_per_pixel)
            .ok_or("Image buffer size overflow")?;

        // Use pooled buffer to avoid allocation overhead, then release back to pool
        let temp_buffer = acquire_buffer(buffer_size);
        let buffer = Data::new_copy(&temp_buffer);
        crate::buffer_pool::release_buffer(temp_buffer);

        Ok(Self {
            buffer,
            width: width as f32,
            height: height as f32,
            color_type,
            color_space,
        })
    }

    /// Create ImageData from buffer with optional height calculation
    pub fn from_buffer(
        data: &[u8],
        width: u32,
        height: Option<u32>,
        color_type: ColorType,
        color_space: ColorSpace,
    ) -> Result<Self, String> {
        // Validate width
        if width == 0 {
            return Err("Width must be non-zero".to_string());
        }

        let bytes_per_pixel = pixel_size(color_type)?;

        // Calculate row stride with checked arithmetic to prevent overflow
        let row_stride = (width as usize)
            .checked_mul(bytes_per_pixel)
            .ok_or("Row stride overflow: width too large for color type")?;

        // Calculate height if not provided
        let height = match height {
            Some(h) => {
                if h == 0 {
                    return Err("Height must be non-zero".to_string());
                }
                h
            }
            None => {
                let calculated = data.len() / row_stride;
                if calculated == 0 {
                    return Err("Buffer too small for given width and color type".to_string());
                }
                if calculated > u32::MAX as usize {
                    return Err("Calculated height exceeds maximum u32 value".to_string());
                }
                calculated as u32
            }
        };

        // Validate buffer size with checked arithmetic to prevent overflow
        let expected_size = row_stride
            .checked_mul(height as usize)
            .ok_or("Buffer size overflow: image dimensions too large")?;
        if data.len() != expected_size {
            return Err(format!(
                "ImageData dimensions must match buffer length. Expected {} bytes, got {}",
                expected_size,
                data.len()
            ));
        }

        Ok(Self {
            buffer: Data::new_copy(data),
            width: width as f32,
            height: height as f32,
            color_type,
            color_space,
        })
    }

    /// Create ImageData from another ImageData (copy constructor)
    #[inline]
    pub fn from_image_data(other: &ImageData) -> Self {
        Self {
            buffer: other.buffer.clone(),
            width: other.width,
            height: other.height,
            color_type: other.color_type,
            color_space: other.color_space.clone(),
        }
    }

    /// Create ImageData from an Image
    pub fn from_image(
        image: &Image,
        color_type: ColorType,
        color_space: ColorSpace,
    ) -> Result<Self, String> {
        match image.pixels(color_type, color_space.clone()) {
            Some(pixels) => {
                let width = image.width() as u32;
                let height = image.height() as u32;
                Self::from_buffer(&pixels, width, Some(height), color_type, color_space)
            }
            None => Err("Failed to extract pixels from image".to_string()),
        }
    }

    /// Get the ImageInfo describing this image data
    #[inline]
    pub fn image_info(&self) -> ImageInfo {
        ImageInfo::new(
            (self.width as i32, self.height as i32),
            self.color_type,
            AlphaType::Unpremul,
            self.color_space.clone(),
        )
    }

    /// Get the color type
    #[inline]
    pub fn color_type(&self) -> ColorType {
        self.color_type
    }

    /// Get the color space
    #[inline]
    pub fn color_space(&self) -> &ColorSpace {
        &self.color_space
    }

    /// Get the raw pixel data as a byte slice
    ///
    /// Returns the underlying pixel buffer data for direct access to RGBA values.
    /// Each pixel is represented as 4 consecutive bytes (R, G, B, A).
    #[inline]
    pub fn data(&self) -> &[u8] {
        self.buffer.as_bytes()
    }

    /// Set pixel data from a byte slice
    ///
    /// Replaces the entire buffer with new pixel data. The slice must be the correct size
    /// for the image dimensions and color type.
    #[inline]
    pub fn set_data(&mut self, data: &[u8]) {
        self.buffer = Data::new_copy(data);
    }

    /// Create a mutable copy of the pixel data
    ///
    /// Returns a Vec<u8> that can be modified. Use set_data() to apply changes back.
    #[inline]
    pub fn data_copy(&self) -> Vec<u8> {
        self.buffer.as_bytes().to_vec()
    }

    /// Get the number of bytes per pixel for this color type
    #[inline]
    pub fn bytes_per_pixel(&self) -> Result<usize, String> {
        pixel_size(self.color_type)
    }
}

/// Calculate the number of bytes per pixel for a given color type
#[inline]
fn pixel_size(color_type: ColorType) -> Result<usize, String> {
    use ColorType::*;
    let bpp = match color_type {
        Alpha8 | Gray8 | R8UNorm => 1,
        A16Float | A16UNorm | ARGB4444 | R8G8UNorm | RGB565 => 2,
        RGB888x | RGBA8888 | BGRA8888 | BGR101010x | BGRA1010102 | RGB101010x | RGBA1010102
        | SRGBA8888 | R16G16Float | R16G16UNorm => 4,
        R16G16B16A16UNorm | RGBAF16 | RGBAF16Norm => 8,
        RGBAF32 => 16,
        _ => return Err(format!("Unknown colorType: {:?}", color_type)),
    };
    Ok(bpp)
}
