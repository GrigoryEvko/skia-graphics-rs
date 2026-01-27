use std::borrow::Cow;
use std::fs;
use std::path::Path as FilePath;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};
use rayon::prelude::*;
use skia_safe::{
  svg::{self, canvas::Flags},
  image::{BitDepth, CachingHint}, images, pdf,
  Canvas as SkCanvas, ClipOp, Color, ColorSpace, ColorType, AlphaType, Document, Surface,
  Image as SkImage, ImageInfo, Matrix, Path, Picture, PictureRecorder, Rect, IRect, Size, ISize,
  SurfaceProps, SurfacePropsFlags, PixelGeometry, jpeg_encoder, png_encoder, webp_encoder
};
use dashmap::DashMap;
use little_exif::{metadata::Metadata, exif_tag::ExifTag, filetype::FileExtension};
use crc::{Crc, CRC_32_ISO_HDLC};
const CRC32: Crc<u32> = Crc::<u32>::new(&CRC_32_ISO_HDLC);

use crate::buffer_pool::acquire_buffer;
use crate::gpu::RenderingEngine;

static CACHE: OnceLock<Arc<DashMap<usize, PageCache>>> = OnceLock::new();


//
// Deferred canvas (records drawing commands for later replay on an output surface)
//

/// Records drawing commands for later replay on an output surface
pub struct PageRecorder{
  current: PictureRecorder,
  layers: Vec<Picture>,
  bounds: Rect,
  matrix: Matrix,
  clip: Option<Path>,
  surface: RecordingSurface,
  changed: bool,
  id: usize,
}

impl PageRecorder{
  /// Create a new page recorder with the given bounds
  #[inline]
  pub fn new(bounds:Rect) -> Self {
    static COUNTER:AtomicUsize = AtomicUsize::new(1);
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    PageCache::add(id);

    let mut rec = PictureRecorder::new();
    rec.begin_recording(bounds, true);
    rec.recording_canvas().unwrap().save(); // start at depth 2

    PageRecorder{
      current:rec, layers:vec![], changed:false, matrix:Matrix::default(), clip:None, bounds, id,
      surface:RecordingSurface::default(),
    }
  }

  /// Append a drawing command to the current page
  #[inline]
  pub fn append<F>(&mut self, f:F)
    where F:FnOnce(&SkCanvas)
  {
    if let Some(canvas) = self.current.recording_canvas() {
      f(canvas);
      self.changed = true;
    }
  }

  /// Set new bounds and reset the page content
  #[inline]
  pub fn set_bounds(&mut self, bounds:Rect){
    *self = PageRecorder::new(bounds);
  }

  /// Update bounds without clearing content
  #[inline(always)]
  pub fn update_bounds(&mut self, bounds:Rect){
    self.bounds = bounds; // non-destructively update the size
  }

  /// Set the transformation matrix
  #[inline]
  pub fn set_matrix(&mut self, matrix:Matrix){
    self.matrix = matrix;
    if let Some(canvas) = self.current.recording_canvas() {
      canvas.set_matrix(&matrix.into());
    }
  }

  /// Set the clipping path
  #[inline]
  pub fn set_clip(&mut self, clip:&Option<Path>){
    self.clip = clip.clone();
    self.restore();
  }

  /// Restore the graphics state to the base level
  #[inline]
  pub fn restore(&mut self){
    if let Some(canvas) = self.current.recording_canvas() {
      canvas.restore_to_count(1);
      canvas.save();
      if let Some(clip) = &self.clip{
        canvas.clip_path(clip, ClipOp::Intersect, true /* antialias */);
      }
      canvas.set_matrix(&self.matrix.into());
    }
  }

  /// Get pixel data from a cropped region
  #[inline]
  pub fn get_pixels(&mut self, crop:IRect, opts:ExportOptions, engine:RenderingEngine) -> Result<Vec<u8>, String>{
    // return an empty buffer if the requested rect is entirely outside the canvas
    let dst_info = ImageInfo::new((crop.width(), crop.height()), opts.color_type, AlphaType::Unpremul, opts.color_space.clone());
    // Use pooled buffer to reduce allocation overhead on repeated calls.
    // Callers can use release_buffer() when done for maximum benefit.
    let mut dst_buffer = acquire_buffer(dst_info.compute_min_byte_size());
    if !self.bounds.intersects(Rect::from_irect(crop)){
      return Ok(dst_buffer)
    }

    let page = self.get_page();
    self.surface.update(&page, &opts, &engine);

    match self.surface.copy_pixels(&dst_info, crop, &mut dst_buffer){
      true => Ok(dst_buffer),
      false => Err(format!("Could not get image data (format: {:?})", dst_info.color_type()))
    }
  }

  /// Get the current page
  #[inline]
  pub fn get_page(&mut self) -> Page{
    if self.changed {
      // stop and restart the recorder while adding its content as a new layer
      if let Some(palimpsest) = self.current.finish_recording_as_picture(Some(&self.bounds)) {
        self.layers.push(palimpsest);
      }
      self.current.begin_recording(self.bounds, true);
      self.changed = false;
      self.restore();
    }

    Page{
      layers: self.layers.clone(),
      bounds: self.bounds,
      id: self.id,
    }
  }

  /// Get the current page configured for export
  #[inline]
  pub fn get_page_for_export(&mut self, opts:&ExportOptions, engine:&RenderingEngine) -> Page{
    // update the PageCache with the surface bitmap (if it's valid for this export)
    let page = self.get_page();
    if opts.is_raster(){
      if let Some(image) = self.surface.snapshot_if_valid(&page, opts, engine){
        PageCache::set(self.id, image, opts, self.surface.depth);
      }
    }
    page
  }

  /// Get the rendered content as a Skia image
  #[inline]
  pub fn get_image(&mut self) -> Option<SkImage>{
    let size = self.bounds.size().to_floor();
    self
      .get_page()
      .get_picture(None)
      .and_then(|pict| {
        images::deferred_from_picture(
          pict, size, None, None, BitDepth::U8, Some(ColorSpace::new_srgb()), None
        )
      })
  }
}

impl Clone for PageRecorder {
  fn clone(&self) -> Self {
    // Create a new PageRecorder with the same bounds
    let mut new_recorder = PageRecorder::new(self.bounds);

    // Clone all committed drawing layers - this is the critical fix!
    // Picture uses internal reference counting, so cloning is efficient.
    // This preserves all drawing content that has been flushed to layers.
    new_recorder.layers = self.layers.clone();

    // Restore the same transformation matrix
    new_recorder.set_matrix(self.matrix);

    // Restore the same clipping path
    new_recorder.set_clip(&self.clip);

    // Note: Any uncommitted drawing operations still in self.current cannot
    // be cloned without mutation (Clone trait requires &self). In practice
    // this is rarely an issue since operations that read canvas content
    // (get_pixels, get_image, exports) call get_page() which flushes the
    // current recording to layers first.
    new_recorder
  }
}

impl Drop for PageRecorder{
  fn drop(&mut self) {
    PageCache::drop(self.id);
  }
}


//
// Persistent GPU/CPU surface for caching intermediate results of getImageData()
//

/// Persistent GPU/CPU surface for caching intermediate results
pub struct RecordingSurface{
  surface: Option<Surface>,
  depth: usize,
  matte: Option<Color>,
  msaa: Option<usize>,
  gpu: Option<bool>,
  color_space: ColorSpace,
  density: f32,
}

impl Default for RecordingSurface{
  #[inline]
  fn default() -> Self {
      Self{surface:None, depth:0, matte:None, msaa:None, gpu:None, color_space:ColorSpace::new_srgb(), density:0.0}
  }
}

impl RecordingSurface{

  #[inline]
  fn is_surface_stale(&mut self, page:&Page, opts:&ExportOptions, engine:&RenderingEngine) -> bool{
    let gpu_toggled = self.gpu != Some(matches!(engine, RenderingEngine::GPU));
    let page_size = page.scaled_dimensions(opts.density);
    let resized = self.surface.as_mut().map(|surface|{
      surface.image_info().dimensions() != page_size
    }).unwrap_or(true);

    gpu_toggled || resized
  }

  #[inline(always)]
  fn is_config_stale(&self, opts:&ExportOptions) -> bool{
    self.density != opts.density ||
    self.matte != opts.matte ||
    self.msaa != opts.msaa ||
    self.color_space != opts.color_space
  }

  /// Update the surface with new page content
  #[inline]
  pub fn update(&mut self, page:&Page, opts:&ExportOptions, engine:&RenderingEngine){
    // check for anything that would invalidate the previous contents
    let reconfigure = self.is_config_stale(opts);
    let recreate = self.is_surface_stale(page, opts, engine);

    // start from scratch if invalidated
    if reconfigure || recreate{
      self.gpu = Some(matches!(engine, RenderingEngine::GPU));
      self.color_space = opts.color_space.clone();
      self.density = opts.density;
      self.matte = opts.matte;
      self.msaa = opts.msaa;
      self.depth = 0;

      // only allocate a new surface if the dimensions (size * density) have changed or engine switched
      if recreate{
        let page_size = page.scaled_dimensions(opts.density);
        let img_info = ImageInfo::new_n32_premul(page_size, opts.color_space.clone());
        self.surface = engine.make_surface(&img_info, opts).ok();
      }
    }

    if let Some(surface) = self.surface.as_mut(){
      let canvas = surface.canvas();
      let (cache_image, cache_depth) = PageCache::get(page.id, opts, page.depth());

      if let Some(image) = cache_image{
        // use the cached bitmap as the background (if present)
        canvas.draw_image(image, (0,0), None);
        self.depth = cache_depth;
      }else if self.depth==0 {
        // otherwise, fill the canvas if requested
        canvas.clear(self.matte.unwrap_or(Color::TRANSPARENT));
      }


      // only add new layers to surface
      canvas.scale((self.density, self.density));

      // draw newly added layers
      for pict in page.layers.iter().skip(self.depth){
        pict.playback(canvas);
      }
      self.depth = page.layers.len();
    }
  }

  /// Take a snapshot if the surface is valid for the given options
  #[inline]
  pub fn snapshot_if_valid(&mut self, page:&Page, opts:&ExportOptions, engine:&RenderingEngine) -> Option<SkImage>{
    match !(self.is_config_stale(opts) || self.is_surface_stale(page, opts, engine) || self.depth==0){
      true => self.surface.as_mut().map(skia_safe::Surface::image_snapshot),
      false => None,
    }
  }

  /// Copy pixels from the surface to a buffer
  #[inline]
  pub fn copy_pixels(&mut self, dst_info: &ImageInfo, src: IRect, pixels: &mut [u8]) -> bool{
    self.surface.as_mut().map(|surface|{
      surface.read_pixels(dst_info, pixels, dst_info.min_row_bytes(), (src.x(), src.y()))
    }).unwrap_or(false)
  }
}


//
// Image generator for a single drawing context
//

#[derive(Debug, Clone)]
/// Image generator for a single drawing context
pub struct Page{
  /// Unique identifier for this page
  pub id: usize,
  /// Drawing bounds for this page
  pub bounds: Rect,
  /// Vector graphics layers
  pub layers: Vec<Picture>,
}

impl PartialEq for Page {
  #[inline]
  fn eq(&self, other: &Self) -> bool {
    self.id == other.id &&
    self.depth() == other.depth()
  }
}

impl Default for Page {
  #[inline]
  fn default() -> Self {
    Self{ id:0, bounds: skia_safe::Rect::new_empty(), layers:vec![] }
  }
}

impl Page{
  /// Get the number of layers in this page
  #[inline(always)]
  pub fn depth(&self) -> usize{
    self.layers.len()
  }

  /// Get dimensions scaled by the given density
  #[inline(always)]
  pub fn scaled_dimensions(&self, density:f32) -> ISize{
    Size::new(self.bounds.width() * density, self.bounds.height() * density).to_floor()
  }

  /// Combine all layers into a single picture
  #[inline]
  pub fn get_picture(&self, matte:Option<Color>) -> Option<Picture> {
    let mut compositor = PictureRecorder::new();
    compositor.begin_recording(self.bounds, true);
    if let Some(output) = compositor.recording_canvas() {
      matte.map(|c| output.clear(c));
      for pict in self.layers.iter(){
        pict.playback(output);
      }
    }
    compositor.finish_recording_as_picture(Some(&self.bounds))
  }

  /// Encode the page in the specified format
  pub fn encoded_as(&self, options:ExportOptions, engine:RenderingEngine) -> Result<Vec<u8>, String> {
    if self.bounds.is_empty(){
      return Err("Width and height must be non-zero to generate an image".to_string())
    }

    let ExportOptions{ ref format, quality, density, matte, color_type, .. } = options;
    let size = self.bounds.size();
    let img_dims = self.scaled_dimensions(density);
    let img_info = ImageInfo::new_n32_premul(img_dims, Some(ColorSpace::new_srgb()));
    let img_quality = ((quality*100.0) as u32).clamp(0, 100);
    let img_scale = Matrix::scale((density, density)).into();

    match &**format{
      "pdf" => {
        let mut pdf_bytes = Vec::new();
        let mut document = pdf_document(&mut pdf_bytes, quality, density).begin_page(size, None);
        let canvas = document.canvas();
        let picture = self.get_picture(matte).ok_or("Could not generate an image")?;
        canvas.draw_picture(&picture, None, None);
        document.end_page().close();
        Ok(pdf_bytes)
      }

      "svg" => {
        let canvas = svg::Canvas::new(Rect::from_size(size), options.svg_flags());
        let picture = self.get_picture(matte).ok_or("Could not generate an image")?;
        canvas.draw_picture(&picture, None, None);
        Ok(canvas.end().as_bytes().to_vec())
      }

      // handle bitmap formats using (potentially gpu-backed) rasterizer
      _ => {
        let mut surface = engine.make_surface(&img_info, &options)?;
        let canvas = surface.canvas();

        let (cache_image, cache_depth) = PageCache::get(self.id, &options, self.depth());
        if let Some(image) = cache_image{
          // use the cached bitmap as the background
          canvas.draw_image(image, (0,0), None);
        }else if let Some(color) = options.matte{
          // otherwise, fill the canvas if requested
          canvas.clear(color);
        }

        // draw newly added layers and cache the full-canvas bitmap
        canvas.set_matrix(&img_scale);
        for pict in self.layers.iter().skip(cache_depth){
          pict.playback(canvas);
        }

        // extract the results
        let context = &mut surface.direct_context();
        let image = surface.make_temporary_image().unwrap_or_else(|| surface.image_snapshot());

        // update cache
        if self.depth() > cache_depth{
          if rayon::current_thread_index().is_some(){
            // move bitmap off GPU if we're in a background thread and need to share
            if let Some(raster) = image.make_non_texture_image(&mut surface.direct_context()) { PageCache::set(self.id, raster, &options, self.depth()) }
          }else{
            PageCache::set(self.id, image.clone(), &options, self.depth());
          }
        }

        // handle image encoding
        match &**format{
          "raw" => {
            let dst_info = ImageInfo::new(img_dims, color_type, AlphaType::Unpremul, Some(ColorSpace::new_srgb()));
            // Use pooled buffer to reduce allocation overhead.
            // Callers can use release_buffer() when done for maximum benefit.
            let mut buffer = acquire_buffer(dst_info.compute_min_byte_size());
            match surface.read_pixels(&dst_info, &mut buffer, dst_info.min_row_bytes(), (0,0)){
              true => Some(buffer),
              false => return Err(format!("Could not encode as {} ({:?})", format, color_type))
            }
          }

          "jpg" | "jpeg" => {
            let jpg_opts = jpeg_encoder::Options {
                quality: img_quality,
                downsample: match options.jpeg_downsample{
                  true => jpeg_encoder::Downsample::BothDirections,
                  false => jpeg_encoder::Downsample::No,
                },
                ..jpeg_encoder::Options::default()
            };

            jpeg_encoder::encode_image(context, &image, &jpg_opts).map(|data|{
              let mut bytes = data.as_bytes().to_vec();
              let [l, r] = (72 * density as u16).to_be_bytes();
              bytes.splice(13..18, [1, l, r, l, r].iter().cloned());
              bytes
            })
          }

          "png" => {
            let png_opts = png_encoder::Options::default();

            png_encoder::encode_image(context, &image, &png_opts).map(|data|{
              let mut bytes = data.as_bytes().to_vec();
              let mut digest = CRC32.digest();
              let [a, b, c, d] = ((72.0 * density * 39.3701) as u32).to_be_bytes();
              let phys = vec![
                b'p', b'H', b'Y', b's',
                a, b, c, d, // x-dpi
                a, b, c, d, // y-dpi
                1, // dots per meter
              ];
              digest.update(&phys);

              let length = 9u32.to_be_bytes().to_vec();
              let checksum = digest.finalize().to_be_bytes().to_vec();
              bytes.splice(33..33, [length, phys, checksum].concat());
              bytes
            })
          }

          "webp" => {
            let mut webp_opts = webp_encoder::Options::default();
            if img_quality == 100 {
                webp_opts.compression = webp_encoder::Compression::Lossless;
                webp_opts.quality = 75.0;
            } else {
                webp_opts.compression = webp_encoder::Compression::Lossy;
                webp_opts.quality = img_quality as _;
            }

            webp_encoder::encode_image(context, &image, &webp_opts).map(|data|{
              let mut bytes = data.as_bytes().to_vec();

              // toggle EXIF flag in VP8X chunk
              bytes[20] |= 1 << 3;

              // append EXIF chunk with DPI
              let dpi = (72.0 * density) as f64;
              let mut exif = Metadata::new();
              exif.set_tag( ExifTag::XResolution(vec![dpi.into()]) );
              exif.set_tag( ExifTag::YResolution(vec![dpi.into()]) );
              if let Ok(mut exif_bytes) = exif.as_u8_vec(FileExtension::WEBP){
                bytes.append(&mut exif_bytes);
              }

              // update file-length field in RIFF header
              let file_size = ((bytes.len() - 8) as u32).to_le_bytes();
              bytes.splice(4..8, file_size.iter().cloned());

              bytes
            })
          }
          _ => return Err(format!("Unsupported file format {}", format))
        }.ok_or(format!("Could not encode as {}", format))
      }
    }
  }

  /// Write the page to a file
  #[inline]
  pub fn write(&self, filename: &str, options:ExportOptions, engine:RenderingEngine) -> Result<(), String> {
    let path = FilePath::new(&filename);
    let data = self.encoded_as(options, engine)?;
    fs::write(path, data).map_err(|why|
      format!("{}: \"{}\"", why, path.display())
    )
  }

  #[inline]
  fn append_to<'a>(&self, doc:Document<'a>, matte:Option<Color>) -> Result<Document<'a>, String>{
    if !self.bounds.is_empty(){
      let mut doc = doc.begin_page(self.bounds.size(), None);
      let canvas = doc.canvas();
      if let Some(picture) = self.get_picture(matte){
        canvas.draw_picture(&picture, None, None);
      }
      Ok(doc.end_page())
    }else{
      Err("Width and height must be non-zero to generate a PDF page".to_string())
    }
  }
}

//
// Container for a canvas's entire stack of page contexts
//

/// Container for a canvas's entire stack of page contexts
pub struct PageSequence{
  /// Vector of pages in this sequence
  pub pages: Vec<Page>,
  /// Rendering engine used for this sequence
  pub engine: RenderingEngine
}

impl PageSequence{
  /// Create a new page sequence
  #[inline]
  pub fn from(pages:Vec<Page>, engine:RenderingEngine) -> Self{
    PageSequence { pages, engine }
  }

  /// Get the first page in the sequence
  #[inline]
  pub fn first(&self) -> &Page {
    if self.pages.is_empty() {
      // Return a default empty page instead of panicking
      static EMPTY_PAGE: std::sync::OnceLock<Page> = std::sync::OnceLock::new();
      return EMPTY_PAGE.get_or_init(Page::default);
    }
    &self.pages[0]
  }

  /// Get the number of pages in the sequence
  #[inline(always)]
  pub fn len(&self) -> usize{
    self.pages.len()
  }

  /// Check if the sequence has no pages
  #[inline(always)]
  pub fn is_empty(&self) -> bool{
    self.pages.is_empty()
  }

  /// Pre-render pages for faster export
  #[inline]
  pub fn materialize(&mut self, engine:&RenderingEngine, options:&ExportOptions){
    if !options.is_raster(){ return }
    for page in self.pages.iter_mut(){
      PageCache::materialize(page.id, engine, options);
    }
  }

  /// Export all pages as a PDF document
  pub fn as_pdf(&self, options:ExportOptions) -> Result<Vec<u8>, String>{
    let ExportOptions{ quality, density, matte, .. } = options;
    let mut pdf_bytes = Vec::new();
    self.pages
      .iter()
      .try_fold(pdf_document(&mut pdf_bytes, quality, density), |doc, page| page.append_to(doc, matte))
      .map(skia_safe::Document::close)?;
    Ok(pdf_bytes)
  }

  /// Write the first page as an image file
  #[inline]
  pub fn write_image(&self, pattern:&str, options:ExportOptions) -> Result<(), String>{
    self.first().write(pattern, options, self.engine)
  }

  #[allow(clippy::too_many_arguments)]
  /// Write all pages as numbered image files
  pub fn write_sequence(&self, pattern:&str, padding:f32, options:ExportOptions) -> Result<(), String>{
    let padding = match padding as i32{
      -1 => (1.0 + (self.pages.len() as f32).log10().floor()) as usize,
      pad => pad as usize
    };

    self.pages
      .par_iter()
      .enumerate()
      .try_for_each(|(pp, page)|{
        let folio = format!("{:0width$}", pp+1, width=padding);
        let filename = pattern.replace("{}", folio.as_str());
        page.write(&filename, options.clone(), self.engine)
      })
  }

  /// Write all pages as a PDF file
  pub fn write_pdf(&self, path:&str, options:ExportOptions) -> Result<(), String>{
    let path = FilePath::new(&path);
    match self.as_pdf(options){
      Ok(document) => fs::write(path, document).map_err(|why|
        format!("{}: \"{}\"", why, path.display())
      ),
      Err(msg) => Err(msg)
    }
  }
}

//
// Cache for the last bitmap generated by a given Page
//

#[derive(Debug, Clone)]
struct PageCache{
  image: Option<SkImage>,
  density: f32,
  matte: Option<Color>,
  msaa: Option<usize>,
  depth: usize,
}

impl Default for PageCache{
  #[inline]
  fn default() -> Self {
    Self{image:None, depth:0, density:1.0, matte:None, msaa:None}
  }
}

impl PageCache{
  #[inline]
  pub fn shared<'a>() -> &'a Arc<DashMap<usize, PageCache>>{
    CACHE.get_or_init(|| Arc::new(DashMap::new()))
  }

  #[inline]
  pub fn add(id:usize){
    Self::shared().insert(id, PageCache::default());
  }

  #[inline]
  pub fn drop(id:usize){
    Self::shared().remove(&id).unwrap();
  }

  #[inline]
  pub fn get(id:usize, opts:&ExportOptions, depth:usize) -> (Option<SkImage>, usize){
    Self::shared().get(&id).map(|cache|{
      match cache.is_valid(opts) && depth >= cache.depth{
        true => (cache.image.clone(), cache.depth),
        false => (None, 0)
      }
    })
    .unwrap_or((None, 0))
  }

  #[inline]
  pub fn set(id:usize, image:SkImage, opts:&ExportOptions, depth:usize){
    if let Some(mut cache) = Self::shared().get_mut(&id) {
      // save the bitmap if it's newer than the cached version, or is replacing an invalidated cache
      if !cache.is_valid(opts) || depth > cache.depth{
        *cache = Self{ image:Some(image), density:opts.density, matte:opts.matte, msaa:opts.msaa, depth}
      }
    }
  }

  #[inline]
  pub fn materialize(id:usize, engine:&RenderingEngine, options:&ExportOptions){
    if let Some(mut cache) = Self::shared().get_mut(&id) {
      // nothing to be done if the image isn't currently in GPU memory
      // or if the options have changed (so the cache is invalid anyway)
      if let Some(ref img) = cache.image{
        if !cache.is_valid(options) || !img.is_texture_backed(){ return }
      }

      // otherwise move the image to main memory
      engine.with_direct_context(|context|
        cache.image = cache.image.as_ref().and_then(|img|
          img.make_non_texture_image(context)
        )
      );
    }
  }

  #[cfg(not(any(feature="metal", feature="vulkan")))]
  #[inline]
  fn _blit( &self, _surface: &mut Surface, dst_info: &ImageInfo, src: IRect, pixels: &mut [u8], ) -> Option<bool>{
    self.image.as_ref().map(|image| image.read_pixels(
      dst_info, pixels, dst_info.min_row_bytes(), (src.x(), src.y()), CachingHint::Allow
    ))
  }

  #[cfg(any(feature="metal", feature="vulkan"))]
  #[inline]
  fn _blit( &self, surface: &mut Surface, dst_info: &ImageInfo, src: IRect, pixels: &mut [u8], ) -> Option<bool>{
    let context = &mut surface.direct_context();
    self.image.as_ref().map(|image| image.read_pixels_with_context(
      context, &dst_info, pixels, dst_info.min_row_bytes(), (src.x(), src.y()), CachingHint::Allow
    ))
  }

  #[inline(always)]
  pub fn is_valid(&self, opts:&ExportOptions) -> bool{
    self.density == opts.density &&
    self.matte == opts.matte &&
    self.msaa == opts.msaa &&
    self.image.is_some() &&
    opts.is_raster()
  }
}

//
// Helpers
//

// Note: pages_arg function removed as it was specific to Neon bindings

fn pdf_document(buffer:&mut impl std::io::Write, quality:f32, density:f32) -> Document<'_>{
  pdf::new_document(buffer, Some(&pdf::Metadata {
    producer: "Skia Canvas <https://skia-canvas.org>".to_string(),
    encoding_quality: Some((quality*100.0) as i32),
    raster_dpi: Some(density * 72.0),
    ..Default::default()
  }))
}

#[derive(Clone, Debug, PartialEq)]
/// Options for exporting graphics content
pub struct ExportOptions{
  /// Output format (png, jpeg, pdf, svg, webp)
  /// Uses Cow to avoid heap allocation for static format strings
  pub format: Cow<'static, str>,
  /// Image quality (0.0 to 1.0)
  pub quality: f32,
  /// Pixel density / scale factor
  pub density: f32,
  /// Convert text to paths in SVG output
  pub outline: bool,
  /// Background color for transparent content
  pub matte: Option<Color>,
  /// Multi-sample anti-aliasing level
  pub msaa: Option<usize>,
  /// Color channel format
  pub color_type: ColorType,
  /// Color space for output
  pub color_space: ColorSpace,
  /// Use JPEG chroma downsampling
  pub jpeg_downsample: bool,
  /// Text contrast level for font rendering
  pub text_contrast: f32,
  /// Text gamma correction for font rendering
  pub text_gamma: f32,
}

impl Default for ExportOptions{
  #[inline]
  fn default() -> Self {
    Self{
      format: Cow::Borrowed("raw"), quality:0.92, density:1.0, matte:None,
      jpeg_downsample:false, text_contrast:0.0, text_gamma:1.4, msaa:None,
      color_type:ColorType::RGBA8888, color_space:ColorSpace::new_srgb(), outline:true,
    }
  }
}

impl ExportOptions{
  /// Get surface properties for font rendering
  #[inline]
  pub fn surface_props(&self) -> SurfaceProps{
    SurfaceProps::new_with_text_properties(
      SurfacePropsFlags::default(),
      PixelGeometry::Unknown,
      self.text_contrast,
      self.text_gamma,
    )
  }

  /// Get SVG export flags
  #[inline(always)]
  pub fn svg_flags(&self) -> Option<skia_safe::svg::canvas::Flags>{
    match self.outline{
      true => Some(Flags::CONVERT_TEXT_TO_PATHS),
      _ => None
    }
  }

  /// Get the best MSAA setting from available options
  #[inline]
  pub fn msaa_from(&self, valid_msaa:&Vec<usize>) -> Result<usize, String>{
    let samples = self.msaa.unwrap_or_else(||
      if valid_msaa.contains(&4){ 4 } // 4x is a good default if available
      else{ *valid_msaa.last().unwrap() }
    );
    match valid_msaa.contains(&samples){
      true => Ok(samples),
      false => Err(format!("{}x MSAA not supported by GPU (options: {:?})", samples, valid_msaa))
    }
  }

  /// Check if this format produces raster output
  #[inline(always)]
  pub fn is_raster(&self) -> bool{
    self.format!="pdf" && self.format!="svg"
  }
}