#![allow(clippy::upper_case_acronyms)]
use skia_safe::{gpu::DirectContext, ImageInfo, Image, Rect, Matrix, Color, Surface, surfaces};
use serde_json::{json, Value};
use crate::context::page::{Page, ExportOptions};

// Metal backend - only on Apple platforms
#[cfg(all(feature = "metal", any(target_os = "macos", target_os = "ios")))]
mod metal;
#[cfg(all(feature = "metal", any(target_os = "macos", target_os = "ios")))]
use crate::gpu::metal::MetalEngine as Engine;
#[cfg(all(feature = "metal", feature = "window", any(target_os = "macos", target_os = "ios")))]
pub use crate::gpu::metal::MetalRenderer as Renderer;

// Vulkan backend - on non-Apple platforms when Metal is not available
#[cfg(all(feature = "vulkan", not(all(feature = "metal", any(target_os = "macos", target_os = "ios")))))]
mod vulkan;
#[cfg(all(feature = "vulkan", not(all(feature = "metal", any(target_os = "macos", target_os = "ios")))))]
use crate::gpu::vulkan::engine::VulkanEngine as Engine;
#[cfg(all(feature = "vulkan", feature = "window", not(all(feature = "metal", any(target_os = "macos", target_os = "ios")))))]
pub use crate::gpu::vulkan::renderer::VulkanRenderer as Renderer;

// CPU-only fallback when no GPU backend is available
#[cfg(not(any(
    all(feature = "metal", any(target_os = "macos", target_os = "ios")),
    all(feature = "vulkan", not(all(feature = "metal", any(target_os = "macos", target_os = "ios"))))
)))]
struct Engine { }
#[cfg(not(any(
    all(feature = "metal", any(target_os = "macos", target_os = "ios")),
    all(feature = "vulkan", not(all(feature = "metal", any(target_os = "macos", target_os = "ios"))))
)))]
#[allow(dead_code)]
impl Engine {
    pub fn supported() -> bool { false }
    pub fn status() -> Value { serde_json::json!({
        "renderer": "CPU",
        "api": Value::Null,
        "device": "CPU-based renderer (compiled without GPU support)",
        "error": Value::Null,
    })}
    pub fn api() -> Option<String> { None }
    // placeholders that match the GPU signatures (for the type-checker) but will never be called
    // (see the RenderingEngine methods for their inline implementation when in CPU mode)
    pub fn make_surface(_info: &ImageInfo, _opts:&ExportOptions) -> Result<Surface, String>{ panic!() }
    pub fn with_direct_context(_f:impl FnOnce(Option<&mut DirectContext>)){ panic!() }
}

#[derive(Copy, Clone, Debug)]
/// Available rendering backends
pub enum RenderingEngine{
    /// CPU-based software rendering
    CPU,
    /// GPU-accelerated rendering (Metal/Vulkan)
    GPU,
}

impl Default for RenderingEngine {
    fn default() -> Self {
        if Engine::supported() { Self::GPU } else { Self::CPU }
    }
}

#[allow(dead_code)]
impl RenderingEngine{
    /// Check if this rendering engine is available on the current platform
    pub fn selectable(&self) -> bool {
        match self {
            Self::GPU => Engine::supported(),
            Self::CPU => true
        }
    }

    /// Create a surface using this rendering engine
    pub fn make_surface(&self, image_info: &ImageInfo, opts:&ExportOptions) -> Result<Surface, String>{
        match self {
            Self::GPU => Engine::make_surface(image_info, opts),
            Self::CPU => surfaces::raster(image_info, None, Some(&opts.surface_props()))
                .ok_or(format!("Could not allocate new {}×{} bitmap", image_info.width(), image_info.height()))
        }
    }

    /// Execute a function with access to the GPU context
    pub fn with_direct_context(&self, f:impl FnOnce(Option<&mut DirectContext>)){
        match self {
            Self::GPU => Engine::with_direct_context(f),
            Self::CPU => f(None)
        }
    }

    /// Get detailed status information about this rendering engine
    ///
    /// When `is_manually_disabled` is true, returns CPU status with GPU info (driver, threads)
    /// to indicate that GPU was available but manually disabled by the user.
    pub fn status(&self, is_manually_disabled: bool) -> serde_json::Value {
        match is_manually_disabled {
            true => json!({
                "renderer": "CPU",
                "api": Engine::api(),
                "device": "CPU-based renderer (GPU manually disabled)",
                "driver": "N/A",
                "threads": rayon::current_num_threads()
            }),
            false => Engine::status(),
        }
    }

    /// Get a human-readable description of any GPU support issues
    pub fn lacks_gpu_support(&self) -> Option<String> {
        match Engine::supported(){
            true => None,
            false => {
                let mut msg = vec!["No windowing support".to_string()];
                if let Some(Value::String(error)) = Engine::status().get("error"){
                    msg.push(error.to_string());
                }
                Some(msg.join(": "))
            }
        }
    }
}

#[allow(dead_code)]
/// Cache for rendered content to improve performance
pub struct RenderCache {
    image: Option<Image>,
    content: Rect,
    page: Page,
    matte: Color,
    dpr: f32,
    state: RenderState,
}

impl Default for RenderCache{
    fn default() -> Self {
        Self{image:None, content:Rect::new_empty(), page:Page::default(), dpr:0.0, matte:Color::TRANSPARENT, state:RenderState::Clean}
    }
}

#[allow(dead_code)]
impl RenderCache{
    /// Check if cached content is still valid and return it
    pub fn validate(&mut self, page:&Page, matte:Color, dpr:f32, clip:Rect) -> Option<(&Image, &Rect, Rect)>{
        if
            self.state == RenderState::Dirty ||
            self.page.id != page.id ||
            self.matte != matte ||
            self.dpr != dpr
        {
            *self = Self::default();
        }

        self.image.as_ref().map(|img| {
            let (dst, _) = Matrix::scale((dpr, dpr)).map_rect(clip);
            (img, &self.content, dst)
        })
    }

    /// Get the number of cached layers
    pub fn depth(&self) -> usize {
        self.page.layers.len()
    }

    /// Update the cache with new rendered content
    pub fn update(&mut self, image:Image, page:&Page, matte:Color, dpr:f32, content:Rect){
        if self.state==RenderState::Resizing{
            // mark the framebuffer as needing a full redraw and skip updating cached image during resize
            self.state = RenderState::Dirty;
        }else{
            let state = RenderState::Clean;
            let (content, _) = skia_safe::Matrix::scale((dpr, dpr)).map_rect(content);
            *self = Self{image: Some(image), page:page.clone(), matte, dpr, content, state};
        }
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
/// State of a render cache
pub enum RenderState{
    /// Cache is up to date
    Clean,
    /// Cache needs to be redrawn
    Dirty,
    /// Cache is being resized
    Resizing
}
