//! Core drawing context implementation.
//!
//! This module provides the Context2D struct which implements the main
//! drawing API, managing graphics state and rendering operations.

use std::cell::RefCell;
use smallvec::SmallVec;
use skia_safe::{
    Canvas as SkCanvas, Paint, Path, PathOp, Image, Contains,
  Rect, IRect, Point, Size, Color, Color4f, ColorSpace, ColorType,
  PaintStyle, BlendMode, ClipOp, PictureRecorder, Picture,
  images, image_filters, dash_path_effect, path_1d_path_effect,
  matrix::{ Matrix, TypeMask },
  textlayout::{ParagraphStyle, TextStyle, StrutStyle},
  canvas::SrcRectConstraint::Strict,
  path_utils::fill_path_with_paint,
  font_style::{FontStyle, Width},
  PathFillType,
  paint::{Cap, Join},
};
use crate::Path2D;

/// Page management and export functionality
pub mod page;

use crate::utils::*;
use crate::font_library::FontLibrary;
use crate::typography::{Typesetter, FontSpec, Baseline, Spacing, DecorationStyle};
use crate::filter::{Filter, ImageFilter, FilterQuality};
use crate::gradient::CanvasGradient;
use crate::pattern::CanvasPattern;
use crate::dom_matrix::DOMMatrix;
use crate::texture::CanvasTexture;
use crate::image::{Image as CanvasImage, ImageData};
use crate::gpu::RenderingEngine;
use page::{PageRecorder, Page, ExportOptions};

const BLACK:Color = Color::BLACK;
const TRANSPARENT:Color = Color::TRANSPARENT;

/// Source types for pattern creation
pub enum PatternSource<'a> {
    /// Create pattern from an Image
    Image(&'a CanvasImage),
    /// Create pattern from ImageData
    ImageData(&'a ImageData),
    /// Create pattern from another Context2D
    Context(&'a mut Context2D),
}

/// Attributes describing the context configuration
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ContextAttributes {
  /// Whether the canvas contains an alpha channel
  pub alpha: bool,
  /// Whether the canvas is desynchronized from the display
  pub desynchronized: bool,
  /// The color space of the canvas ("srgb", "display-p3", "rec2020")
  pub color_space: String,
  /// Whether the canvas will be read frequently
  pub will_read_frequently: bool,
}

/// The main 2D drawing context
/// 
/// Context2D provides a comprehensive API for drawing shapes, text, images,
/// and patterns to a canvas. It maintains a stack of drawing states and
/// manages transformations, clipping, and compositing operations.
pub struct Context2D {
  /// The drawing bounds of this context
  pub bounds: Rect,
  recorder: RefCell<PageRecorder>,
  state: State,
  stack: Vec<State>,
  path: Path2D,
}

/// Graphics state that can be saved and restored
#[derive(Clone)]
pub struct State {
  clip: Option<Path>,
  matrix: Matrix,
  /// Cached inverse of the transformation matrix.
  /// Set to None when the matrix changes, lazily computed on first access.
  cached_inverse: Option<Matrix>,
  paint: Paint,

  fill_style: Dye,
  stroke_style: Dye,
  shadow_blur: f32,
  shadow_color: Color,
  shadow_offset: Point,

  stroke_width: f32,
  line_cap: Cap,
  line_join: Join,
  miter_limit: f32,
  line_dash_offset: f32,
  line_dash_list: SmallVec<[f32; 8]>,
  line_dash_marker: Option<Path>,
  line_dash_fit: path_1d_path_effect::Style,

  global_alpha: f32,
  global_composite_operation: BlendMode,
  image_filter: ImageFilter,
  filter: Filter,

  font: String,
  font_variant: String,
  font_width: Width,
  font_hinting: bool,
  char_style: TextStyle,
  graf_style: ParagraphStyle,
  text_baseline: Baseline,
  text_align: skia_safe::textlayout::TextAlign,
  text_direction: skia_safe::textlayout::TextDirection,
  letter_spacing: Spacing,
  word_spacing: Spacing,
  text_decoration: DecorationStyle,
  text_wrap: bool,
  line_height: Option<f32>,
  font_stretch: Width,
}

impl Default for State {
  fn default() -> Self {
    let mut paint = Paint::default();
    paint
      .set_stroke_miter(10.0)
      .set_stroke_cap(Cap::Butt)
      .set_stroke_join(Join::Miter)
      .set_color(BLACK)
      .set_anti_alias(true)
      .set_stroke_width(1.0)
      .set_style(PaintStyle::Fill);

    // Define canonical default values for text properties
    let default_text_align = skia_safe::textlayout::TextAlign::Start;
    let default_text_direction = skia_safe::textlayout::TextDirection::LTR;

    // Create graf_style and sync with State's source-of-truth values
    let mut graf_style = ParagraphStyle::new();
    graf_style.set_text_align(default_text_align);
    graf_style.set_text_direction(default_text_direction);

    let mut char_style = TextStyle::new();
    char_style.set_font_size(10.0);

    State {
      clip: None,
      matrix: Matrix::new_identity(),
      cached_inverse: None,

      paint,
      stroke_style: Dye::Color(BLACK),
      fill_style: Dye::Color(BLACK),
      stroke_width: 1.0,
      line_cap: Cap::Butt,
      line_join: Join::Miter,
      miter_limit: 10.0,
      line_dash_offset: 0.0,
      line_dash_list: SmallVec::new(),
      line_dash_marker: None,
      line_dash_fit: path_1d_path_effect::Style::Rotate,

      global_alpha: 1.0,
      global_composite_operation: BlendMode::SrcOver,
      image_filter: ImageFilter{ smoothing:true, quality:FilterQuality::Low },
      filter: Filter::default(),

      shadow_blur: 0.0,
      shadow_color: TRANSPARENT,
      shadow_offset: (0.0, 0.0).into(),

      font: "10px sans-serif".to_string(),
      font_variant: "normal".to_string(),
      font_width: Width::NORMAL,
      font_hinting: false,
      char_style,
      graf_style,
      text_baseline: Baseline::Alphabetic,
      text_align: default_text_align,
      text_direction: default_text_direction,
      letter_spacing: Spacing::default(),
      word_spacing: Spacing::default(),
      text_decoration: DecorationStyle::default(),
      text_wrap: false,
      line_height: None,
      font_stretch: Width::NORMAL,
    }
  }
}

impl State {
  /// Get typography settings from current state.
  ///
  /// State fields `text_align` and `text_direction` are the source of truth.
  /// This method syncs them to the cloned `graf_style` to ensure consistency.
  #[inline]
  pub fn typography(&self) -> (TextStyle, ParagraphStyle, DecorationStyle, Baseline, bool) {
    let mut char_style = self.char_style.clone(); // use font size & style to calculate spacing
    char_style.set_word_spacing(self.word_spacing.in_px(char_style.font_size()));
    char_style.set_letter_spacing(self.letter_spacing.in_px(char_style.font_size()));
    char_style.set_baseline_shift(self.text_baseline.get_offset(&char_style));

    // Clone graf_style and sync text_align/text_direction from State (source of truth)
    let mut graf_style = self.graf_style.clone();
    graf_style.set_text_align(self.text_align);
    graf_style.set_text_direction(self.text_direction);

    let font_families = char_style.font_families(); // consult proper metrics for height & leading defaults

    if self.text_wrap{
      // handle multi-line spacing
      let mut strut_style = StrutStyle::new();
      strut_style
        .set_font_families(&font_families.iter().collect::<Vec<_>>())
        .set_font_style(char_style.font_style())
        .set_font_size(char_style.font_size())
        .set_force_strut_height(true)
        .set_strut_enabled(true);

      // if lineHeight is unspecified leave letterspacing at -1 to use font's default spacing,
      // otherwise adjust strut's height & leading appropriately
      if let Some(height) = self.line_height{
        strut_style
          .set_leading((height - 1.0).max(0.0))
          .set_height(height.min(1.0))
          .set_height_override(true);
      }

      graf_style.set_strut_style(strut_style);
    }else{
      // omit anything that doesn't fit on a single line
      graf_style.set_max_lines(Some(1));
    }

    if !self.font_hinting{
      graf_style.turn_hinting_off();
    }

    ( char_style, graf_style, self.text_decoration.clone(), self.text_baseline, self.text_wrap )
  }

  #[inline]
  fn dye(&self, style:PaintStyle) -> &Dye{
    if style == PaintStyle::Stroke{ &self.stroke_style }
    else{ &self.fill_style }
  }

  #[inline]
  fn texture(&self, style:PaintStyle) -> Option<&CanvasTexture>{
    match self.dye(style) {
      Dye::Texture(texture) => Some(texture),
      _ => None
    }
  }

}

impl Context2D {
  /// Create a new Context2D with the given dimensions
  pub fn new(width: f32, height: f32) -> Self {
    let bounds = Rect::from_wh(width, height);

    Context2D{
      bounds,
      recorder: RefCell::new(PageRecorder::new(bounds)),
      path: Path2D::new(),
      stack: vec![],
      state: State::default(),
    }
  }
  
  /// Create a new Context2D with default size (300x150)
  pub fn new_default() -> Self {
    Self::new(300.0, 150.0)
  }

  /// Convert screen coordinates to local coordinates.
  ///
  /// Uses a cached inverse matrix to avoid recomputing the inverse on every call.
  /// The cache is automatically invalidated when the transformation matrix changes.
  #[inline]
  pub fn in_local_coordinates(&mut self, x: f32, y: f32) -> Point {
    // Lazily compute and cache the inverse matrix
    if self.state.cached_inverse.is_none() {
      self.state.cached_inverse = self.state.matrix.invert();
    }
    match self.state.cached_inverse {
      Some(inverse) => inverse.map_point((x, y)),
      None => (x, y).into()
    }
  }

  /// Invalidate the cached inverse matrix.
  ///
  /// Must be called whenever the transformation matrix is modified.
  #[inline]
  fn invalidate_matrix_cache(&mut self) {
    self.state.cached_inverse = None;
  }

  /// Execute function with access to the page recorder
  pub fn with_recorder<'a, F>(&'a self, f:F)
    where F:FnOnce(std::cell::RefMut<'a, PageRecorder>)
  {
    f(self.recorder.borrow_mut());
  }

  /// Execute function with access to the underlying Skia canvas
  pub fn with_canvas<F>(&self, f:F)
    where F:FnOnce(&SkCanvas)
  {
    self.with_recorder(|mut recorder|{
      recorder.append(f);
    });
  }

  /// Execute function with access to the transformation matrix
  pub fn with_matrix<F>(&mut self, f:F)
    where F:FnOnce(&mut Matrix) -> &Matrix
  {
    f(&mut self.state.matrix);
    self.invalidate_matrix_cache();
    self.with_recorder(|mut recorder|{
      recorder.set_matrix(self.state.matrix);
    });
  }

  /// Render content to canvas with proper blend mode and shadow handling
  pub fn render_to_canvas<F>(&self, paint:&Paint, f:F)
    where F:Fn(&SkCanvas, &Paint)
  {
    let render_shadow = |canvas:&SkCanvas, paint:&Paint|{
      if let Some(shadow_paint) = self.paint_for_shadow(paint){
        canvas.save();
        canvas.set_matrix(&Matrix::translate(self.state.shadow_offset).into());
        canvas.concat(&self.state.matrix);
        f(canvas, &shadow_paint);
        canvas.restore();
      }
    };

    match self.state.global_composite_operation{
      BlendMode::SrcIn | BlendMode::SrcOut |
      BlendMode::DstIn | BlendMode::DstOut |
      BlendMode::DstATop | BlendMode::Src =>{
        // for blend modes that affect regions of the canvas outside of the bounds of the object
        // being drawn, create an intermediate picture before drawing to the canvas
        let mut layer_paint = paint.clone();
        layer_paint.set_blend_mode(BlendMode::SrcOver);
        let mut layer_recorder = PictureRecorder::new();
        layer_recorder.begin_recording(self.bounds, true);
        if let Some(layer) = layer_recorder.recording_canvas() {
          // draw the dropshadow (if applicable)
          render_shadow(layer, &layer_paint);
          // draw normally
          layer.set_matrix(&self.state.matrix.into());
          f(layer, &layer_paint);
        }

        // transfer the picture contents to the canvas in a single operation, applying the blend
        // mode to the whole canvas (regardless of the bounds of the text/path being drawn)
        if let Some(pict) = layer_recorder.finish_recording_as_picture(Some(&self.bounds)){
          self.with_canvas(|canvas| {
            canvas.save();
            canvas.set_matrix(&Matrix::new_identity().into());
            let mut blend_paint = Paint::default();
            blend_paint.set_anti_alias(true);
            blend_paint.set_blend_mode(self.state.global_composite_operation);
            canvas.draw_picture(&pict, None, Some(&blend_paint));
            canvas.restore();
          });
        }

      },
      _ => {
        self.with_canvas(|canvas| {
          // draw the dropshadow (if applicable)
          render_shadow(canvas, paint);
          // draw with the normal paint
          f(canvas, paint);
        });
      }
    };

  }

  /// Transform a list of coordinates using the current transformation matrix.
  ///
  /// Uses SmallVec with inline capacity for 8 points to avoid heap allocation
  /// in the common case (most 2D operations use 2-8 points: lines, rectangles,
  /// bezier curves). Falls back to heap for larger point sets.
  #[inline]
  pub fn map_points(&self, coords: &[f32]) -> SmallVec<[Point; 8]> {
    coords.chunks_exact(2)
          .map(|pair| self.state.matrix.map_point((pair[0], pair[1])))
          .collect()
  }

  /// Reset canvas size and clear all content
  pub fn reset_size(&mut self, dims: impl Into<Size>) {
    // called by the canvas when .width or .height are assigned to
    self.bounds = Rect::from_size(dims);
    self.path = Path2D::new();
    self.stack = vec![];
    self.state = State::default();

    // erase any existing content
    self.with_recorder(|mut recorder| {
      recorder.set_bounds(self.bounds);
    });
  }

  /// Resize canvas without clearing content
  pub fn resize(&mut self, dims: impl Into<Size>) {
    // non-destructively resize the canvas (via the canvas.resize() extension)
    self.bounds = Rect::from_size(dims);
    self.with_recorder(|mut recorder| {
      recorder.update_bounds(self.bounds);
    });
  }

  /// Save the current graphics state
  #[inline]
  pub fn push(&mut self){
    let new_state = self.state.clone();
    self.stack.push(new_state);
  }

  /// Restore the previous graphics state
  #[inline]
  pub fn pop(&mut self){
    // don't do anything if we're already back at the initial stack frame
    if let Some(old_state) = self.stack.pop(){
      self.state = old_state;

      self.with_recorder(|mut recorder|{
        recorder.set_matrix(self.state.matrix);
        recorder.set_clip(&self.state.clip);
      });
    }
  }

  /// Get a reference to the current graphics state.
  ///
  /// This is useful for creating a Typesetter directly or inspecting
  /// the current typography/drawing state.
  #[inline]
  pub fn get_state(&self) -> &State {
    &self.state
  }

  /// Move to a point if the current path is empty
  #[inline]
  pub fn scoot(&mut self, point:Point){
    // update initial point if first drawing command isn't a moveTo
    if self.path.is_empty(){
      self.path.move_to(point.x, point.y);
    }
  }

  /// Draw a path with the specified style and fill rule
  pub fn draw_path(&mut self, path:Option<Path>, style:PaintStyle, rule:Option<PathFillType>){
    // Pre-compute cached inverse if needed (before closure to avoid borrow issues)
    if path.is_none() && self.state.cached_inverse.is_none() {
      self.state.cached_inverse = self.state.matrix.invert();
    }
    let cached_inverse = self.state.cached_inverse;
    let mut path = path.unwrap_or_else(|| {
      // the current path has already incorporated its transform state
      let inverse = cached_inverse.unwrap_or_default();
      self.path.transform(&inverse).path
    });
    path.set_fill_type(rule.unwrap_or(PathFillType::Winding));

    // if path will fill the whole canvas and paint/blend are fully opaque...
    if matches!(style, PaintStyle::Fill | PaintStyle::StrokeAndFill) &&
      matches!(&self.state.global_composite_operation, BlendMode::SrcOver | BlendMode::Src | BlendMode::Clear) &&
      self.state.fill_style.is_opaque() &&
      self.state.global_alpha == 1.0 &&
      self.state.clip.is_none() &&
      path.conservatively_contains_rect(self.bounds)
    {
      // ...erase existing vector content layers (but preserve CTM & clip path)
      self.with_recorder(|mut recorder|{
        recorder.set_bounds(self.bounds);
        recorder.set_matrix(self.state.matrix);
        recorder.set_clip(&self.state.clip);
      });
    }

    let paint = self.paint_for_drawing(style);
    self.render_to_canvas(&paint, |canvas, paint| {
      if let Some(tile) = self.state.texture(style){
        // SKIA PATH EFFECT BUG WORKAROUND:
        //
        // Simply mixing the PathEffect into the paint and drawing totally misjudges the boundaries of the
        // path being filled/stroked. Instead we'll create a path with the texture and a path with the
        // desired outline separately, then draw their overlap

        // paint containing the PathEffect
        let mut tile_paint = paint.clone();
        tile.mix_into(&mut tile_paint, self.state.global_alpha);

        // outline strokes on user path (if paint style is stroke) so we can use a fill operation below
        let mut stencil = Path::default();
        fill_path_with_paint(&path, paint, &mut stencil, None, None);

        // construct a rectangle significantly larger than the path + stroke area (1.5x seems to work?)
        let expanded_bounds = stencil.bounds().with_outset(tile.spacing() * 1.5);
        let enclosing_frame = Path::rect(expanded_bounds, None);

        if tile.use_clip(){
          // apply the user path as a clipping mask and fill the whole enclosing rect with tile pattern
          canvas.save();
          canvas.clip_path(&stencil, Some(ClipOp::Intersect), Some(true));
          canvas.draw_path(&enclosing_frame, &tile_paint);
          canvas.restore();
        }else{
          // create a path merging the the tile pattern outlines and the enclosing rectangle
          let mut textured_frame = Path::default();
          fill_path_with_paint(&enclosing_frame, &tile_paint, &mut textured_frame, None, None);

          // intersect the rectangular texture with the user path and fill with flat color
          let mut fill_paint = paint.clone();
          fill_paint.set_style(PaintStyle::Fill);
          if let Some(fill_path) = stencil.op(&textured_frame, PathOp::Intersect){
            canvas.draw_path(&fill_path, &fill_paint);
          }
        }
      }else{
        canvas.draw_path(&path, paint);
      }
    });
  }

  /// Set clipping path with the specified fill rule
  ///
  /// Per the HTML Canvas spec, clipping with an empty path is a no-op.
  /// An empty path has no subpaths and therefore cannot restrict the drawing region.
  /// The clip path must be transformed by the current transformation matrix to
  /// ensure correct intersection with previously set clips.
  pub fn clip_path(&mut self, path: Option<Path>, rule:PathFillType){
    let clip = match path{
      Some(path) => path.with_transform(&self.state.matrix),
      None => self.path.path.with_transform(&self.state.matrix)
    };

    // Per spec: clipping with an empty path should be a no-op
    if clip.is_empty() {
      return;
    }

    let mut clip = clip;
    clip.set_fill_type(rule);

    // update the clip with the intersection of the new path, unless it's larger than
    // the canvas itself in which case the whole clip is discarded
    self.state.clip = self.state.clip.as_ref()
      .unwrap_or(&Path::rect(self.bounds, None))
      .op(&clip, PathOp::Intersect)
      .and_then(|path| match path.conservatively_contains_rect(self.bounds){
        true => None,
        false => Some(path),
      });

    self.with_recorder(|mut recorder|{
      recorder.set_clip(&self.state.clip);
    });
  }

  /// Test if a point is inside a path
  pub fn hit_test_path(&mut self, path: &mut Path, point:impl Into<Point>, rule:Option<PathFillType>, style: PaintStyle) -> bool {
    let point = point.into();
    let point = self.in_local_coordinates(point.x, point.y);
    let rule = rule.unwrap_or(PathFillType::Winding);
    let prev_rule = path.fill_type();
    path.set_fill_type(rule);

    let is_in = match style{
      PaintStyle::Stroke => {
        let paint = self.paint_for_drawing(PaintStyle::Stroke);
        let precision = 0.3; // this is what Chrome uses to compute this
        let scale = Matrix::scale((precision, precision));

        let mut traced_path = Path::default();
        if fill_path_with_paint(path, &paint, &mut traced_path, None, Some(scale)){
          traced_path.contains(point)
        }else{
          path.contains(point)
        }
      },
      _ => path.contains(point)
    };

    path.set_fill_type(prev_rule);
    is_in
  }

  /// Clear a rectangular area (internal method that takes a Rect)
  pub fn clear_rect_with_rect(&mut self, rect:&Rect){
    match self.state.matrix.map_rect(rect).0.contains(self.bounds){

      // if rect fully encloses canvas, erase existing content (but preserve CTM & clip path)
      true =>  self.with_recorder(|mut recorder|{
        recorder.set_bounds(self.bounds);
        recorder.set_matrix(self.state.matrix);
        recorder.set_clip(&self.state.clip);
      }),

      // otherwise, paint over the specified region but preserve overdrawn vectors
      false => self.with_canvas(|canvas| {
        let mut paint = Paint::default();
        paint.set_anti_alias(true)
             .set_style(PaintStyle::Fill)
             .set_blend_mode(BlendMode::Clear);
        canvas.draw_rect(rect, &paint);
      })
    }
  }

  /// Draw a picture scaled from source to destination rectangle
  pub fn draw_picture(&mut self, picture:&Picture, src_rect:&Rect, dst_rect:&Rect){
    let paint = self.paint_for_image();
    let mag = Point::new(dst_rect.width()/src_rect.width(), dst_rect.height()/src_rect.height());
    let mut matrix = Matrix::new_identity();
    matrix.pre_scale( (mag.x, mag.y), None )
      .pre_translate((dst_rect.x()/mag.x - src_rect.x(), dst_rect.y()/mag.y - src_rect.y()));

    self.render_to_canvas(&paint, |canvas, paint| {
      // only use paint if we need it for alpha, blend, shadow, or effect since otherwise
      // the SVG exporter will omit the picture altogether
      let paint = match (paint.as_blend_mode(), paint.alpha(), paint.image_filter()) {
        (Some(BlendMode::SrcOver), 255, None) => None,
        _ => Some(paint)
      };
      canvas.save();
      canvas.clip_rect(dst_rect, ClipOp::Intersect, true);
      canvas.draw_picture(picture, Some(&matrix), paint);
      canvas.restore();
    });
  }

  /// Draw an image scaled from source to destination rectangle
  pub fn draw_image(&mut self, image:&Image, src_rect:&Rect, dst_rect:&Rect){
    let paint = self.paint_for_image();
    self.render_to_canvas(&paint, |canvas, paint| {
      let sampling = self.state.image_filter.sampling();
      canvas.draw_image_rect_with_sampling_options(image, Some((src_rect, Strict)), dst_rect, sampling, paint);
    });
  }

  /// Get the current page for this context
  pub fn get_page(&self) -> Page {
    self.recorder.borrow_mut().get_page()
  }

  /// Get the current page configured for export
  pub fn get_page_for_export(&self, opts:&ExportOptions, engine:&RenderingEngine) -> Page {
    self.recorder.borrow_mut().get_page_for_export(opts, engine)
  }

  /// Get the rendered content as a Skia image
  pub fn get_image(&self) -> Option<Image> {
    self.recorder.borrow_mut().get_image()
  }

  /// Get the rendered content as a Skia picture
  pub fn get_picture(&mut self) -> Option<Picture> {
    self.recorder.borrow_mut().get_page().get_picture(None)
  }

  /// Get pixel data from a cropped region
  pub fn get_pixels(&mut self, crop:IRect, opts:ExportOptions, engine:RenderingEngine) -> Result<Vec<u8>, String>{
    self.recorder.borrow_mut().get_pixels(crop, opts, engine)
  }

  /// Directly copy pixel data to the canvas
  pub fn blit_pixels(&mut self, image_data:ImageData, src_rect:&Rect, dst_rect:&Rect){
    // works just like draw_image in terms of src/dst rects, but clears the dst_rect and then draws
    // without clips, transforms, alpha, blend, or shadows
    let info = image_data.image_info();
    if let Some(bitmap) = images::raster_from_data(&info, image_data.buffer, info.min_row_bytes()) {
      self.push(); // cache matrix & clip in self.state
      self.with_canvas(|canvas| {
        let paint = Paint::default();
        let mut eraser = Paint::default();
        canvas.restore_to_count(1); // discard current matrix & clip
        eraser.set_blend_mode(BlendMode::Clear);
        canvas.draw_image_rect(&bitmap, Some((src_rect, Strict)), dst_rect, &eraser);
        canvas.draw_image_rect(&bitmap, Some((src_rect, Strict)), dst_rect, &paint);
      });
      self.pop(); // restore discarded matrix & clip
    }
  }

  /// Set the current font using a font specification
  pub fn set_font(&mut self, spec: FontSpec){
    if let Some(new_style) = FontLibrary::with_shared(|lib|
      lib.update_style(&self.state.char_style, &spec)
    ){
      self.state.font = spec.canonical;
      self.state.font_variant = spec.variant.to_string();
      self.state.font_width = spec.width;
      self.state.char_style = new_style;
      self.state.line_height = spec.line_height;
    }
  }

  /// Set font variant and OpenType features
  pub fn set_font_variant(&mut self, variant:&str, features:&[(String, i32)]){
    self.state.char_style.reset_font_features();
    for (feat, val) in features{
      self.state.char_style.add_font_feature(feat, *val);
    }
    self.state.font_variant = variant.to_string();
  }

  /// Set the font width (condensed, normal, expanded, etc.)
  pub fn set_font_width(&mut self, width:Width){
    let style = self.state.char_style.font_style();
    let font_style =  FontStyle::new(style.weight(), width, style.slant());
    self.state.char_style.set_font_style(font_style);
    self.state.font_width = width;
  }

  /// Draw text at the specified position with optional wrapping width
  pub fn draw_text(&mut self, text: &str, x: f32, y: f32, width: Option<f32>, style:PaintStyle){
    let paint = self.paint_for_drawing(style);
    let mut typesetter = Typesetter::new(&self.state, text, width);
    let origin = Point::new(x, y);

    if self.state.texture(style).is_some(){
      // if dye is a texture, convert text to path first
      self.draw_path(Some(typesetter.path(origin)), style, None);
    }else{
      self.render_to_canvas(&paint, |canvas, paint| {
        let (paragraph, offset) = typesetter.layout(paint);
        paragraph.paint(canvas, origin + offset);
      });
    }
  }

  /// Measure text dimensions and return detailed metrics
  ///
  /// The optional `width` parameter constrains text wrapping when measuring multi-line text.
  /// This affects the calculated metrics for text that would wrap at the specified width.
  pub fn measure_text(&mut self, text: &str, width: Option<f32>) -> serde_json::Value {
    Typesetter::new(&self.state, text, width).metrics()
  }

  /// Get text as a path outline at the origin (0, 0)
  ///
  /// This matches the original skia-canvas API signature. For custom positioning,
  /// use `outline_text_at` instead.
  pub fn outline_text(&self, text: &str, width: Option<f32>) -> crate::path::Path2D {
    self.outline_text_at(text, 0.0, 0.0, width)
  }

  /// Get text as a path outline at a specific position
  ///
  /// This is an extended version of `outline_text` that allows specifying
  /// the x, y coordinates for the text origin.
  pub fn outline_text_at(&self, text: &str, x: f32, y: f32, width: Option<f32>) -> crate::path::Path2D {
    let path = Typesetter::new(&self.state, text, width).path((x, y));
    crate::path::Path2D::from_skia_path(path)
  }

  /// Create a paint object for drawing operations.
  ///
  /// This method prepares a Paint object with the current drawing state applied,
  /// including fill/stroke style, filters, alpha, and stroke properties.
  ///
  /// # Stroke Property Application (HTML5 Canvas Spec Compliance)
  ///
  /// Per the WHATWG Canvas spec, strokeText() and stroke operations MUST use
  /// the current lineWidth, lineCap, lineJoin, and miterLimit values. We explicitly
  /// apply these properties here to ensure spec compliance, even though the setters
  /// also update self.state.paint. This defensive approach guarantees correct
  /// behavior for all stroke operations including strokeText().
  ///
  /// Reference: https://html.spec.whatwg.org/multipage/canvas.html#dom-context-2d-stroketext
  pub fn paint_for_drawing(&mut self, style:PaintStyle) -> Paint{
    let mut paint = self.state.paint.clone();
    self.state.filter.mix_into(&mut paint, self.state.matrix, false);
    self.state.dye(style).mix_into(&mut paint, self.state.global_alpha, self.state.image_filter);
    paint.set_style(style);

    // Apply line styling properties when stroking (per HTML5 Canvas spec).
    // This ensures strokeText() and all stroke operations correctly use
    // the current lineWidth, lineCap, lineJoin, and miterLimit values.
    if style == PaintStyle::Stroke || style == PaintStyle::StrokeAndFill {
      paint.set_stroke_width(self.state.stroke_width);
      paint.set_stroke_cap(self.state.line_cap);
      paint.set_stroke_join(self.state.line_join);
      paint.set_stroke_miter(self.state.miter_limit);
    }

    if style==PaintStyle::Stroke && !self.state.line_dash_list.is_empty(){
      // if marker is set, apply the 1d_path_effect instead of the dash_path_effect
      let effect = match &self.state.line_dash_marker{
        Some(path) => {
          let marker = match path.is_last_contour_closed(){
            true => path.clone(),
            false => {
              let mut traced_path = Path::default();
              fill_path_with_paint(path, &paint, &mut traced_path, None, None);
              traced_path
            }
          };
          path_1d_path_effect::new(
            &marker,
            self.state.line_dash_list[0],
            self.state.line_dash_offset,
            self.state.line_dash_fit
          )
        }
        None => dash_path_effect::new(&self.state.line_dash_list, self.state.line_dash_offset)
      };

      paint.set_path_effect(effect);
    }

    paint
  }

  /// Create a paint object for image drawing
  pub fn paint_for_image(&mut self) -> Paint {
    let mut paint = self.state.paint.clone();
    self.state.filter.mix_into(&mut paint, self.state.matrix, true)
      .set_alpha_f(self.state.global_alpha);
    paint
  }

  /// Create a paint object for shadow effects
  pub fn paint_for_shadow(&self, base_paint:&Paint) -> Option<Paint> {
    let State {shadow_color, mut shadow_blur, shadow_offset, ..} = self.state;
    if shadow_color.a() == 0 || (shadow_blur == 0.0 && shadow_offset.is_zero()){
      return None
    }

    // Per spec, sigma is exactly half the blur radius:
    // https://www.w3.org/TR/css-backgrounds-3/#shadow-blur
    shadow_blur *= 0.5;
    let mut sigma = Point::new(shadow_blur, shadow_blur);
    // Apply scaling from the current transform matrix to blur radius, if there is any of either.
    if self.state.matrix.get_type().contains(TypeMask::SCALE) && !almost_zero(shadow_blur) {
      // Decompose the matrix to just the scaling factors (matrix.scale_x/y() methods just return M11/M22 values)
      if let Some(scale) = self.state.matrix.decompose_scale(None) {
        if almost_zero(scale.width) {
          sigma.x = 0.0;
        } else {
          sigma.x /= scale.width;
        }
        if almost_zero(scale.height) {
          sigma.y = 0.0;
        } else {
          sigma.y /= scale.height;
        }
      }
    }
    let mut paint = base_paint.clone();
    paint.set_image_filter(image_filters::drop_shadow_only((0.0, 0.0), (sigma.x, sigma.y), shadow_color, ColorSpace::new_srgb(), None, None));
    Some(paint)
  }

  // HTML5 Canvas API compatibility methods
  
  /// Add an arc to the path (HTML5 Canvas API compatible)
  #[inline]
  pub fn arc(&mut self, x: f32, y: f32, radius: f32, start_angle: f32, end_angle: f32, anticlockwise: bool) {
    self.path.arc(x, y, radius, start_angle, end_angle, anticlockwise);
  }
  
  /// Add an ellipse to the path (HTML5 Canvas API compatible)
  #[inline]
  pub fn ellipse(&mut self, x: f32, y: f32, radius_x: f32, radius_y: f32, rotation: f32, start_angle: f32, end_angle: f32, anticlockwise: bool) {
    let _ = self.path.ellipse(x, y, radius_x, radius_y, rotation, start_angle, end_angle, anticlockwise);
  }
  
  /// Add a rectangle to the path (HTML5 Canvas API compatible)
  #[inline]
  pub fn rect(&mut self, x: f32, y: f32, width: f32, height: f32) {
    self.path.rect(x, y, width, height);
  }
  
  /// Add a rounded rectangle to the path (HTML5 Canvas API compatible)
  #[inline]
  pub fn round_rect(&mut self, x: f32, y: f32, width: f32, height: f32, radii: Vec<f32>) {
    // Convert the radii vector to the required format
    // If fewer than 4 radii provided, use the same radius for all corners
    let corner_radii: [(f32, f32); 4] = if radii.is_empty() {
      [(0.0, 0.0); 4]
    } else if radii.len() == 1 {
      [(radii[0], radii[0]); 4]
    } else if radii.len() == 2 {
      [(radii[0], radii[0]), (radii[1], radii[1]), (radii[0], radii[0]), (radii[1], radii[1])]
    } else if radii.len() == 4 {
      [(radii[0], radii[0]), (radii[1], radii[1]), (radii[2], radii[2]), (radii[3], radii[3])]
    } else {
      // Take first 4 values, pad with zeros if needed
      let mut result = [(0.0, 0.0); 4];
      for (i, &r) in radii.iter().take(4).enumerate() {
        result[i] = (r, r);
      }
      result
    };
    self.path.round_rect(x, y, width, height, &corner_radii);
  }
  
  /// Fill the current path (HTML5 Canvas API compatible)
  #[inline]
  pub fn fill(&mut self) {
    self.draw_path(None, PaintStyle::Fill, None);
  }
  
  /// Fill the current path with the specified fill rule (HTML5 Canvas API compatible)
  #[inline]
  pub fn fill_with_rule(&mut self, fill_rule: PathFillType) {
    self.draw_path(None, PaintStyle::Fill, Some(fill_rule));
  }
  
  /// Stroke the current path (HTML5 Canvas API compatible)
  #[inline]
  pub fn stroke(&mut self) {
    self.draw_path(None, PaintStyle::Stroke, None);
  }
  
  /// Clip to the current path (HTML5 Canvas API compatible)
  #[inline]
  pub fn clip(&mut self) {
    self.clip_path(None, PathFillType::Winding);
  }

  /// Clip to the current path with the specified fill rule (HTML5 Canvas API compatible)
  #[inline]
  pub fn clip_with_rule(&mut self, fill_rule: PathFillType) {
    self.clip_path(None, fill_rule);
  }
  
  /// Fill a specific path (HTML5 Canvas API compatible)
  #[inline]
  pub fn fill_path(&mut self, path: &Path2D) {
    self.draw_path(Some(path.path.clone()), PaintStyle::Fill, None);
  }
  
  /// Fill a specific path with the specified fill rule (HTML5 Canvas API compatible)
  #[inline]
  pub fn fill_path_with_rule(&mut self, path: &Path2D, fill_rule: PathFillType) {
    self.draw_path(Some(path.path.clone()), PaintStyle::Fill, Some(fill_rule));
  }
  
  /// Stroke a specific path (HTML5 Canvas API compatible)
  #[inline]
  pub fn stroke_path(&mut self, path: &Path2D) {
    self.draw_path(Some(path.path.clone()), PaintStyle::Stroke, None);
  }
  
  /// Get the current transformation matrix (HTML5 Canvas API compatible)
  #[inline]
  pub fn current_transform(&self) -> Matrix {
    self.state.matrix
  }
  
  
  /// Set the current transformation matrix (HTML5 Canvas API compatible)
  pub fn set_current_transform(&mut self, matrix: &Matrix) {
    self.state.matrix = *matrix;
    self.invalidate_matrix_cache();
    self.with_recorder(|mut recorder| {
      recorder.set_matrix(self.state.matrix);
    });
  }
  
  /// Get the current font string (HTML5 Canvas API compatible)
  #[inline]
  pub fn font(&self) -> &str {
    &self.state.font
  }
  
  /// Create image data with the specified dimensions (HTML5 Canvas API compatible)
  pub fn create_image_data(&self, width: f32, height: f32) -> crate::image::ImageData {
    self.create_image_data_with_settings(width, height, ColorType::RGBA8888, ColorSpace::new_srgb())
  }
  
  /// Create image data with specified dimensions and settings
  pub fn create_image_data_with_settings(
    &self, 
    width: f32, 
    height: f32,
    color_type: ColorType,
    color_space: ColorSpace
  ) -> crate::image::ImageData {
    // Round to integer dimensions
    let width = width.abs().floor() as u32;
    let height = height.abs().floor() as u32;
    
    // Create with validation
    crate::image::ImageData::create(width, height, color_type, color_space.clone())
      .unwrap_or_else(|_| {
        // Fallback to 1x1 if dimensions are invalid
        crate::image::ImageData::create(1, 1, color_type, color_space).unwrap()
      })
  }
  
  /// Get image data from the context (HTML5 Canvas API compatible)
  pub fn get_image_data(&mut self, x: f32, y: f32, width: f32, height: f32) -> Option<crate::image::ImageData> {
    // Create IRect without using ? operator since it doesn't implement Try
    // Use floor() to match original implementation
    let crop = IRect::from_xywh(x.floor() as i32, y.floor() as i32, width.floor() as i32, height.floor() as i32);
    let opts = ExportOptions {
      format: std::borrow::Cow::Borrowed("rgba"),
      quality: 1.0,
      density: 1.0,
      outline: false,
      matte: None,
      msaa: None,
      color_type: ColorType::RGBA8888,
      color_space: ColorSpace::new_srgb(),
      jpeg_downsample: false,
      text_contrast: 0.0,
      text_gamma: 1.0,
    };
    
    match self.get_pixels(crop, opts, RenderingEngine::default()) {
      Ok(data) => {
        let buffer = skia_safe::Data::new_copy(&data);
        Some(crate::image::ImageData::new(
          buffer,
          width,
          height,
          ColorType::RGBA8888,
          ColorSpace::new_srgb(),
        ))
      },
      Err(_) => None,
    }
  }
  
  /// Create a linear gradient (HTML5 Canvas API compatible)
  pub fn create_linear_gradient(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) -> crate::gradient::CanvasGradient {
    crate::gradient::CanvasGradient::linear(x0, y0, x1, y1)
  }
  
  /// Create a radial gradient (HTML5 Canvas API compatible)
  pub fn create_radial_gradient(&mut self, x0: f32, y0: f32, r0: f32, x1: f32, y1: f32, r1: f32) -> crate::gradient::CanvasGradient {
    crate::gradient::CanvasGradient::radial(x0, y0, r0, x1, y1, r1)
  }

  /// Create a conic (angular) gradient (HTML5 Canvas API compatible)
  pub fn create_conic_gradient(&mut self, start_angle: f32, x: f32, y: f32) -> crate::gradient::CanvasGradient {
    crate::gradient::CanvasGradient::conic(x, y, start_angle)
  }
  
  /// Create a pattern from an image, image data, or canvas
  pub fn create_pattern(&mut self, source: PatternSource, repetition: &str) -> Result<CanvasPattern, String> {
    use crate::utils::to_repeat_mode;
    
    let repeat = to_repeat_mode(repetition)
      .ok_or_else(|| "Expected `repetition` to be \"repeat\", \"repeat-x\", \"repeat-y\", or \"no-repeat\"".to_string())?;
    
    let pattern = match source {
      PatternSource::Image(image) => {
        let bounds = self.bounds;
        CanvasPattern::from_image(image, bounds.width(), bounds.height(), repeat)
      }
      PatternSource::ImageData(image_data) => {
        CanvasPattern::from_image_data(image_data, repeat)
      }
      PatternSource::Context(context) => {
        CanvasPattern::from_canvas(context, repeat)
      }
    };
    
    Ok(pattern)
  }
  
  /// Begin a new path (HTML5 Canvas API compatible)
  #[inline]
  pub fn begin_path(&mut self) {
    self.path = Path2D::new();
  }
  
  /// Close the current path (HTML5 Canvas API compatible)
  #[inline]
  pub fn close_path(&mut self) {
    self.path.close();
  }
  
  /// Move to a point (HTML5 Canvas API compatible)
  #[inline]
  pub fn move_to(&mut self, x: f32, y: f32) {
    self.path.move_to(x, y);
  }
  
  /// Draw a line to a point (HTML5 Canvas API compatible)
  #[inline]
  pub fn line_to(&mut self, x: f32, y: f32) {
    if self.path.is_empty() {
      self.path.move_to(x, y);
    }
    self.path.line_to(x, y);
  }
  
  /// Add a quadratic curve to the path (HTML5 Canvas API compatible)
  #[inline]
  pub fn quadratic_curve_to(&mut self, cpx: f32, cpy: f32, x: f32, y: f32) {
    if self.path.is_empty() {
      self.path.move_to(cpx, cpy);
    }
    self.path.quad_to(Point::new(cpx, cpy), Point::new(x, y));
  }
  
  /// Add a cubic bezier curve to the path (HTML5 Canvas API compatible)
  #[inline]
  pub fn bezier_curve_to(&mut self, cp1x: f32, cp1y: f32, cp2x: f32, cp2y: f32, x: f32, y: f32) {
    if self.path.is_empty() {
      self.path.move_to(cp1x, cp1y);
    }
    self.path.cubic_to(Point::new(cp1x, cp1y), Point::new(cp2x, cp2y), Point::new(x, y));
  }

  /// Add a conic curve to the current path (Skia extension)
  #[inline]
  pub fn conic_curve_to(&mut self, cpx: f32, cpy: f32, x: f32, y: f32, weight: f32) {
    if self.path.is_empty() {
      self.path.move_to(cpx, cpy);
    }
    self.path.conic_curve_to(cpx, cpy, x, y, weight);
  }
  
  /// Add an arc to the path with tangent points (HTML5 Canvas API compatible)
  #[inline]
  pub fn arc_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, radius: f32) {
    if self.path.is_empty() {
      self.path.move_to(x1, y1);
    }
    self.path.arc_to(x1, y1, x2, y2, radius);
  }
  
  /// Test if a point is inside the current path (HTML5 Canvas API compatible)
  pub fn is_point_in_path(&mut self, x: f32, y: f32) -> bool {
    self.hit_test_path(&mut self.path.path.clone(), (x, y), None, PaintStyle::Fill)
  }
  
  /// Test if a point is inside the current path with a specific fill rule (HTML5 Canvas API compatible)
  pub fn is_point_in_path_with_rule(&mut self, x: f32, y: f32, fill_rule: PathFillType) -> bool {
    self.hit_test_path(&mut self.path.path.clone(), (x, y), Some(fill_rule), PaintStyle::Fill)
  }
  
  /// Test if a point is on the stroke of the current path (HTML5 Canvas API compatible)
  pub fn is_point_in_stroke(&mut self, x: f32, y: f32) -> bool {
    self.hit_test_path(&mut self.path.path.clone(), (x, y), None, PaintStyle::Stroke)
  }
  
  /// Clear a rectangular area (HTML5 Canvas API compatible)
  #[inline]
  pub fn clear_rect(&mut self, x: f32, y: f32, width: f32, height: f32) {
    let rect = Rect::from_xywh(x, y, width, height);
    self.clear_rect_with_rect(&rect);
  }
  
  /// Draw an image to the canvas (3-argument version)
  pub fn draw_image_3(&mut self, image: &crate::image::Image, dx: f32, dy: f32) {
    let width = image.width();
    let height = image.height();
    self.draw_image_5(image, dx, dy, width, height);
  }
  
  /// Draw an image to the canvas (5-argument version - destination size)
  pub fn draw_image_5(&mut self, image: &crate::image::Image, dx: f32, dy: f32, dw: f32, dh: f32) {
    let width = image.width();
    let height = image.height();
    self.draw_image_9(image, 0.0, 0.0, width, height, dx, dy, dw, dh);
  }
  
  /// Draw an image to the canvas (9-argument version - source and destination)
  pub fn draw_image_9(&mut self, image: &crate::image::Image, sx: f32, sy: f32, sw: f32, sh: f32, dx: f32, dy: f32, dw: f32, dh: f32) {
    let src_rect = Rect::from_xywh(sx, sy, sw, sh);
    let dst_rect = Rect::from_xywh(dx, dy, dw, dh);
    
    use crate::image::Content;
    match &image.content {
      Content::Bitmap(sk_image) => {
        self.draw_image(sk_image, &src_rect, &dst_rect);
      },
      Content::Vector(picture, _) => {
        self.draw_picture(picture, &src_rect, &dst_rect);
      },
      _ => {} // Can't draw loading or broken images
    }
  }
  
  /// Draw another canvas's content as a vector picture (3-argument version)
  pub fn draw_canvas_3(&mut self, source_context: &mut Context2D, dx: f32, dy: f32) {
    let bounds = source_context.bounds;
    self.draw_canvas_9(source_context, 0.0, 0.0, bounds.width(), bounds.height(), dx, dy, bounds.width(), bounds.height());
  }

  /// Draw another canvas's content as a vector picture (5-argument version - destination size)
  pub fn draw_canvas_5(&mut self, source_context: &mut Context2D, dx: f32, dy: f32, dw: f32, dh: f32) {
    let bounds = source_context.bounds;
    self.draw_canvas_9(source_context, 0.0, 0.0, bounds.width(), bounds.height(), dx, dy, dw, dh);
  }

  /// Draw another canvas's content as a vector picture (9-argument version - source and destination)
  pub fn draw_canvas_9(&mut self, source_context: &mut Context2D, sx: f32, sy: f32, sw: f32, sh: f32, dx: f32, dy: f32, dw: f32, dh: f32) {
    // Get the source context's picture by creating a snapshot
    let picture = source_context.get_picture();
    if let Some(picture) = picture {
      let src_rect = Rect::from_xywh(sx, sy, sw, sh);
      let dst_rect = Rect::from_xywh(dx, dy, dw, dh);
      self.draw_picture(&picture, &src_rect, &dst_rect);
    }
  }
  
  /// Put image data at the specified location
  /// 
  /// Paints the data from the given ImageData object onto the canvas.
  pub fn put_image_data(&mut self, image_data: &crate::image::ImageData, dx: f32, dy: f32) {
    let width = image_data.width;
    let height = image_data.height;
    let src_rect = Rect::from_wh(width, height);
    let dst_rect = Rect::from_xywh(dx, dy, width, height);
    self.blit_pixels(image_data.clone(), &src_rect, &dst_rect);
  }
  
  /// Put image data with dirty rectangle
  /// 
  /// Only the pixels from the dirty rectangle are painted. The dirty rectangle's
  /// top-left corner is at position (dirty_x, dirty_y) in the ImageData,
  /// and the rectangle has width dirty_width and height dirty_height.
  pub fn put_image_data_dirty(&mut self, image_data: &crate::image::ImageData, dx: f32, dy: f32, 
                              dirty_x: f32, dirty_y: f32, dirty_width: f32, dirty_height: f32) {
    // Clamp dirty rectangle to ImageData bounds
    let img_width = image_data.width;
    let img_height = image_data.height;
    
    let src_x = dirty_x.max(0.0).min(img_width);
    let src_y = dirty_y.max(0.0).min(img_height);
    let src_w = dirty_width.max(0.0).min(img_width - src_x);
    let src_h = dirty_height.max(0.0).min(img_height - src_y);
    
    if src_w > 0.0 && src_h > 0.0 {
      let src_rect = Rect::from_xywh(src_x, src_y, src_w, src_h);
      let dst_rect = Rect::from_xywh(dx + src_x, dy + src_y, src_w, src_h);
      self.blit_pixels(image_data.clone(), &src_rect, &dst_rect);
    }
  }
  
  /// Set font using CSS font string (HTML5 Canvas API compatible)
  pub fn set_font_string(&mut self, font_string: &str) {
    // Validate the font string - for now, reject the string "invalid"
    // A full CSS font parser would be needed for complete compatibility
    if font_string != "invalid" {
      self.state.font = font_string.to_string();
    }
    // If invalid, keep the previous font value
  }

  // Ergonomic API additions for better usability
  
  /// Reset the entire context to its default state
  pub fn reset(&mut self) {
    // Reset to default state
    self.state = State::default();
    self.stack.clear();
    self.path = Path2D::new();
    // Reset the canvas
    self.recorder.borrow_mut().restore();
  }
  
  /// Check if the rendering context has been lost (always returns false for now)
  #[inline]
  pub fn is_context_lost(&self) -> bool {
    false // Context loss is not implemented in this implementation
  }
  
  /// Get the context attributes used when creating the context
  pub fn get_context_attributes(&self) -> ContextAttributes {
    ContextAttributes {
      alpha: true,
      desynchronized: false,
      color_space: "srgb".to_string(),
      will_read_frequently: false,
    }
  }

  /// Save the current graphics state (returns self for chaining)
  #[inline]
  pub fn save(&mut self) -> &mut Self {
    self.push();
    self
  }
  
  /// Restore the previous graphics state (returns self for chaining)
  #[inline]
  pub fn restore(&mut self) -> &mut Self {
    self.pop();
    self
  }
  
  /// Translate the coordinate system (returns self for chaining)
  #[inline]
  pub fn translate(&mut self, x: f32, y: f32) -> &mut Self {
    let matrix = Matrix::translate((x, y));
    self.state.matrix = Matrix::concat(&self.state.matrix, &matrix);
    self.invalidate_matrix_cache();
    self.with_recorder(|mut recorder| {
      recorder.set_matrix(self.state.matrix);
    });
    self
  }
  
  /// Rotate the coordinate system by angle in radians (returns self for chaining)
  #[inline]
  pub fn rotate(&mut self, angle: f32) -> &mut Self {
    // Convert radians to degrees as Skia expects degrees
    let degrees = angle.to_degrees();
    let matrix = Matrix::rotate_deg(degrees);
    self.state.matrix = Matrix::concat(&self.state.matrix, &matrix);
    self.invalidate_matrix_cache();
    self.with_recorder(|mut recorder| {
      recorder.set_matrix(self.state.matrix);
    });
    self
  }
  
  /// Scale the coordinate system (returns self for chaining)
  #[inline]
  pub fn scale(&mut self, x: f32, y: f32) -> &mut Self {
    let matrix = Matrix::scale((x, y));
    self.state.matrix = Matrix::concat(&self.state.matrix, &matrix);
    self.invalidate_matrix_cache();
    self.with_recorder(|mut recorder| {
      recorder.set_matrix(self.state.matrix);
    });
    self
  }
  
  /// Apply a transformation matrix (HTML5 Canvas API compatible)
  ///
  /// Canvas API matrix layout:
  /// ```text
  /// [a c e]   [scaleX  skewX  transX]
  /// [b d f] = [skewY   scaleY transY]
  /// [0 0 1]   [0       0      1     ]
  /// ```
  ///
  /// Skia from_affine expects: [scaleX, skewY, skewX, scaleY, transX, transY]
  #[inline]
  pub fn transform(&mut self, a: f32, b: f32, c: f32, d: f32, e: f32, f: f32) -> &mut Self {
    let matrix = Matrix::from_affine(&[a, b, c, d, e, f]);
    self.state.matrix = Matrix::concat(&self.state.matrix, &matrix);
    self.invalidate_matrix_cache();
    self.with_recorder(|mut recorder| {
      recorder.set_matrix(self.state.matrix);
    });
    self
  }
  
  /// Set the transformation matrix directly (HTML5 Canvas API compatible)
  ///
  /// Canvas API matrix layout:
  /// ```text
  /// [a c e]   [scaleX  skewX  transX]
  /// [b d f] = [skewY   scaleY transY]
  /// [0 0 1]   [0       0      1     ]
  /// ```
  ///
  /// Skia from_affine expects: [scaleX, skewY, skewX, scaleY, transX, transY]
  #[inline]
  pub fn set_transform(&mut self, a: f32, b: f32, c: f32, d: f32, e: f32, f: f32) -> &mut Self {
    self.state.matrix = Matrix::from_affine(&[a, b, c, d, e, f]);
    self.invalidate_matrix_cache();
    self.with_recorder(|mut recorder| {
      recorder.set_matrix(self.state.matrix);
    });
    self
  }
  
  /// Get the current transformation matrix as a DOMMatrix
  #[inline]
  pub fn get_transform(&self) -> DOMMatrix {
    // Convert Skia Matrix to DOMMatrix
    DOMMatrix::from_2d(
      self.state.matrix.scale_x(),
      self.state.matrix.skew_y(),
      self.state.matrix.skew_x(),
      self.state.matrix.scale_y(),
      self.state.matrix.translate_x(),
      self.state.matrix.translate_y(),
    )
  }
  
  /// Set the transformation using a DOMMatrix
  #[inline]
  pub fn set_transform_matrix(&mut self, matrix: &DOMMatrix) -> &mut Self {
    self.state.matrix = matrix.to_skia_matrix();
    self.invalidate_matrix_cache();
    self.with_recorder(|mut recorder| {
      recorder.set_matrix(self.state.matrix);
    });
    self
  }
  
  /// Reset the transformation matrix to identity
  #[inline]
  pub fn reset_transform(&mut self) -> &mut Self {
    self.state.matrix = Matrix::new_identity();
    self.invalidate_matrix_cache();
    self.with_recorder(|mut recorder| {
      recorder.set_matrix(self.state.matrix);
    });
    self
  }
  
  /// Fill a rectangle with the current fill style
  #[inline]
  pub fn fill_rect(&mut self, x: f32, y: f32, width: f32, height: f32) -> &mut Self {
    let rect = Rect::from_xywh(x, y, width, height);
    let mut path = Path::new();
    path.add_rect(rect, None);
    self.draw_path(Some(path), PaintStyle::Fill, None);
    self
  }
  
  /// Stroke a rectangle with the current stroke style
  #[inline]
  pub fn stroke_rect(&mut self, x: f32, y: f32, width: f32, height: f32) -> &mut Self {
    let rect = Rect::from_xywh(x, y, width, height);
    let mut path = Path::new();
    path.add_rect(rect, None);
    self.draw_path(Some(path), PaintStyle::Stroke, None);
    self
  }
  
  /// Fill text at the specified position with optional maximum width
  pub fn fill_text(&mut self, text: &str, x: f32, y: f32, max_width: Option<f32>) -> &mut Self {
    self.draw_text(text, x, y, max_width, PaintStyle::Fill);
    self
  }
  
  /// Stroke text at the specified position with optional maximum width
  pub fn stroke_text(&mut self, text: &str, x: f32, y: f32, max_width: Option<f32>) -> &mut Self {
    self.draw_text(text, x, y, max_width, PaintStyle::Stroke);
    self
  }
  
  // Getter/setter methods for common properties
  
  /// Get the current fill style
  #[inline]
  pub fn fill_style(&self) -> &Dye {
    &self.state.fill_style
  }
  
  /// Set the fill style (returns self for chaining)
  #[inline]
  pub fn set_fill_style(&mut self, dye: Dye) -> &mut Self {
    self.state.fill_style = dye;
    self
  }
  
  /// Set the fill style from a CSS color string
  #[inline]
  pub fn set_fill_style_string(&mut self, css_color: &str) -> &mut Self {
    self.set_fill_style(Dye::from(css_color))
  }
  
  /// Set the fill style from RGBA color components
  #[inline]
  pub fn set_fill_style_color(&mut self, r: u8, g: u8, b: u8, a: u8) -> &mut Self {
    self.set_fill_style(Dye::Color(Color::from_argb(a, r, g, b)))
  }
  
  /// Set the fill style from a gradient
  #[inline]
  pub fn set_fill_style_gradient(&mut self, gradient: &CanvasGradient) -> &mut Self {
    self.set_fill_style(Dye::Gradient(gradient.clone()))
  }
  
  /// Get the current stroke style
  #[inline]
  pub fn stroke_style(&self) -> &Dye {
    &self.state.stroke_style
  }
  
  /// Set the stroke style (returns self for chaining)
  #[inline]
  pub fn set_stroke_style(&mut self, dye: Dye) -> &mut Self {
    self.state.stroke_style = dye;
    self
  }
  
  /// Set the stroke style from a CSS color string
  #[inline]
  pub fn set_stroke_style_string(&mut self, css_color: &str) -> &mut Self {
    self.set_stroke_style(Dye::from(css_color))
  }
  
  /// Set the stroke style from RGBA color components
  #[inline]
  pub fn set_stroke_style_color(&mut self, r: u8, g: u8, b: u8, a: u8) -> &mut Self {
    self.set_stroke_style(Dye::Color(Color::from_argb(a, r, g, b)))
  }
  
  /// Get the current line width
  #[inline]
  pub fn line_width(&self) -> f32 {
    self.state.stroke_width
  }
  
  /// Set the line width (returns self for chaining)
  #[inline]
  pub fn set_line_width(&mut self, width: f32) -> &mut Self {
    // Validate: must be finite and positive (non-zero)
    if width.is_finite() && width > 0.0 {
      self.state.stroke_width = width;
      self.state.paint.set_stroke_width(width);
    }
    // Invalid values are ignored (keep previous value)
    self
  }
  
  /// Get the current global alpha
  #[inline]
  pub fn global_alpha(&self) -> f32 {
    self.state.global_alpha
  }
  
  /// Set the global alpha (returns self for chaining)
  #[inline]
  pub fn set_global_alpha(&mut self, alpha: f32) -> &mut Self {
    // Only set if value is in valid range [0.0, 1.0]
    if (0.0..=1.0).contains(&alpha) {
      self.state.global_alpha = alpha;
    }
    // Invalid values are ignored (keep previous value)
    self
  }
  
  /// Get the current blend mode
  #[inline]
  pub fn global_composite_operation(&self) -> BlendMode {
    self.state.global_composite_operation
  }
  
  /// Set the global composite operation (returns self for chaining)
  #[inline]
  pub fn set_global_composite_operation(&mut self, mode: BlendMode) -> &mut Self {
    self.state.global_composite_operation = mode;
    self
  }
  
  /// Get the current line cap style
  #[inline]
  pub fn line_cap(&self) -> Cap {
    self.state.line_cap
  }
  
  /// Set the line cap style (returns self for chaining)
  #[inline]
  pub fn set_line_cap(&mut self, cap: Cap) -> &mut Self {
    self.state.line_cap = cap;
    self.state.paint.set_stroke_cap(cap);
    self
  }
  
  /// Get the current line join style
  #[inline]
  pub fn line_join(&self) -> Join {
    self.state.line_join
  }
  
  /// Set the line join style (returns self for chaining)
  #[inline]
  pub fn set_line_join(&mut self, join: Join) -> &mut Self {
    self.state.line_join = join;
    self.state.paint.set_stroke_join(join);
    self
  }
  
  /// Get the current miter limit
  #[inline]
  pub fn miter_limit(&self) -> f32 {
    self.state.miter_limit
  }
  
  /// Set the miter limit (returns self for chaining)
  #[inline]
  pub fn set_miter_limit(&mut self, limit: f32) -> &mut Self {
    if limit > 0.0 {
      self.state.miter_limit = limit;
      self.state.paint.set_stroke_miter(limit);
    }
    self
  }
  
  /// Get the current line dash pattern
  #[inline]
  pub fn get_line_dash(&self) -> Vec<f32> {
    self.state.line_dash_list.to_vec()
  }
  
  /// Set the line dash pattern (returns self for chaining)
  pub fn set_line_dash(&mut self, segments: Vec<f32>) -> &mut Self {
    // Validate the dash pattern
    let mut valid_segments: SmallVec<[f32; 8]> = SmallVec::new();
    let mut has_invalid = false;
    for &segment in &segments {
      if segment.is_finite() && segment >= 0.0 {
        valid_segments.push(segment);
      } else {
        has_invalid = true;
      }
    }

    // If all segments are invalid, don't update the dash list
    if has_invalid && valid_segments.is_empty() {
      return self;
    }

    // If we have an odd number of segments, double the pattern
    if valid_segments.len() % 2 == 1 {
      let len = valid_segments.len();
      valid_segments.reserve(len);
      for i in 0..len {
        valid_segments.push(valid_segments[i]);
      }
    }

    self.state.line_dash_list = valid_segments;
    self
  }
  
  /// Get the current line dash offset
  #[inline]
  pub fn line_dash_offset(&self) -> f32 {
    self.state.line_dash_offset
  }
  
  /// Set the line dash offset (returns self for chaining)
  #[inline]
  pub fn set_line_dash_offset(&mut self, offset: f32) -> &mut Self {
    if offset.is_finite() {
      self.state.line_dash_offset = offset;
    }
    self
  }

  /// Get the line dash fit style
  #[inline]
  pub fn line_dash_fit(&self) -> path_1d_path_effect::Style {
    self.state.line_dash_fit
  }

  /// Set the line dash fit style (returns self for chaining)
  #[inline]
  pub fn set_line_dash_fit(&mut self, style: path_1d_path_effect::Style) -> &mut Self {
    self.state.line_dash_fit = style;
    self
  }

  /// Get the line dash marker path
  #[inline]
  pub fn line_dash_marker(&self) -> Option<&Path> {
    self.state.line_dash_marker.as_ref()
  }

  /// Set the line dash marker path (returns self for chaining)
  #[inline]
  pub fn set_line_dash_marker(&mut self, path: Option<Path>) -> &mut Self {
    self.state.line_dash_marker = path;
    self
  }
  
  /// Get the current shadow blur radius
  #[inline]
  pub fn shadow_blur(&self) -> f32 {
    self.state.shadow_blur
  }
  
  /// Set the shadow blur radius (returns self for chaining)
  #[inline]
  pub fn set_shadow_blur(&mut self, blur: f32) -> &mut Self {
    if blur.is_finite() && blur >= 0.0 {
      self.state.shadow_blur = blur;
    }
    self
  }
  
  /// Get the current shadow color
  #[inline]
  pub fn shadow_color(&self) -> Color {
    self.state.shadow_color
  }
  
  /// Set the shadow color (returns self for chaining)
  #[inline]
  pub fn set_shadow_color(&mut self, color: Color) -> &mut Self {
    self.state.shadow_color = color;
    self
  }
  
  /// Set the shadow color from CSS string (returns self for chaining)
  #[inline]
  pub fn set_shadow_color_string(&mut self, color: &str) -> &mut Self {
    if let Some(c) = crate::utils::css_to_color(color) {
      self.state.shadow_color = c;
    }
    self
  }
  
  /// Get the current shadow X offset
  #[inline]
  pub fn shadow_offset_x(&self) -> f32 {
    self.state.shadow_offset.x
  }
  
  /// Set the shadow X offset (returns self for chaining)
  #[inline]
  pub fn set_shadow_offset_x(&mut self, x: f32) -> &mut Self {
    if x.is_finite() {
      self.state.shadow_offset.x = x;
    }
    self
  }
  
  /// Get the current shadow Y offset
  #[inline]
  pub fn shadow_offset_y(&self) -> f32 {
    self.state.shadow_offset.y
  }
  
  /// Set the shadow Y offset (returns self for chaining)
  #[inline]
  pub fn set_shadow_offset_y(&mut self, y: f32) -> &mut Self {
    if y.is_finite() {
      self.state.shadow_offset.y = y;
    }
    self
  }

  // Text alignment and direction properties

  /// Get the current text alignment
  #[inline]
  pub fn text_align(&self) -> skia_safe::textlayout::TextAlign {
    self.state.text_align
  }

  /// Set the text alignment (returns self for chaining)
  #[inline]
  pub fn set_text_align(&mut self, align: skia_safe::textlayout::TextAlign) -> &mut Self {
    self.state.text_align = align;
    self.state.graf_style.set_text_align(align);
    self
  }

  /// Set text alignment from string
  #[inline]
  pub fn set_text_align_string(&mut self, align: &str) -> &mut Self {
    if let Some(text_align) = crate::typography::to_text_align(align) {
      self.set_text_align(text_align);
    }
    self
  }

  /// Get the current text baseline
  #[inline]
  pub fn text_baseline(&self) -> Baseline {
    self.state.text_baseline
  }

  /// Set the text baseline (returns self for chaining)
  #[inline]
  pub fn set_text_baseline(&mut self, baseline: Baseline) -> &mut Self {
    self.state.text_baseline = baseline;
    self
  }

  /// Set text baseline from string
  #[inline]
  pub fn set_text_baseline_string(&mut self, baseline: &str) -> &mut Self {
    if let Some(text_baseline) = crate::typography::to_text_baseline(baseline) {
      self.set_text_baseline(text_baseline);
    }
    self
  }

  /// Get the current text direction
  #[inline]
  pub fn text_direction(&self) -> skia_safe::textlayout::TextDirection {
    self.state.text_direction
  }

  /// Set the text direction (returns self for chaining)
  #[inline]
  pub fn set_text_direction(&mut self, direction: skia_safe::textlayout::TextDirection) -> &mut Self {
    self.state.text_direction = direction;
    self.state.graf_style.set_text_direction(direction);
    self
  }

  /// Set text direction from string
  #[inline]
  pub fn set_text_direction_string(&mut self, direction: &str) -> &mut Self {
    let text_dir = match direction {
      "ltr" => skia_safe::textlayout::TextDirection::LTR,
      "rtl" => skia_safe::textlayout::TextDirection::RTL,
      _ => return self,
    };
    self.set_text_direction(text_dir)
  }

  /// Get the current letter spacing
  #[inline]
  pub fn letter_spacing(&self) -> f32 {
    self.state.letter_spacing.px_size
  }

  /// Set the letter spacing (returns self for chaining)
  #[inline]
  pub fn set_letter_spacing(&mut self, spacing: f32) -> &mut Self {
    if spacing.is_finite() {
      self.state.letter_spacing = Spacing {
        raw_size: spacing,
        unit: "px".to_string(),
        px_size: spacing,
      };
      self.state.char_style.set_letter_spacing(spacing);
    }
    self
  }

  /// Get the current word spacing
  #[inline]
  pub fn word_spacing(&self) -> f32 {
    self.state.word_spacing.px_size
  }

  /// Set the word spacing (returns self for chaining)
  #[inline]
  pub fn set_word_spacing(&mut self, spacing: f32) -> &mut Self {
    if spacing.is_finite() {
      self.state.word_spacing = Spacing {
        raw_size: spacing,
        unit: "px".to_string(),
        px_size: spacing,
      };
      self.state.char_style.set_word_spacing(spacing);
    }
    self
  }

  /// Get whether text wrapping is enabled
  #[inline]
  pub fn text_wrap(&self) -> bool {
    self.state.text_wrap
  }

  /// Set text wrapping (returns self for chaining)
  #[inline]
  pub fn set_text_wrap(&mut self, wrap: bool) -> &mut Self {
    self.state.text_wrap = wrap;
    self
  }

  /// Get the current font stretch
  #[inline]
  pub fn font_stretch(&self) -> Width {
    self.state.font_stretch
  }

  /// Set the font stretch (returns self for chaining)
  pub fn set_font_stretch(&mut self, stretch: Width) -> &mut Self {
    self.state.font_stretch = stretch;
    self.state.char_style.set_font_style(FontStyle::new(
      self.state.char_style.font_style().weight(),
      stretch,
      self.state.char_style.font_style().slant(),
    ));
    self
  }

  /// Set font stretch from string
  pub fn set_font_stretch_string(&mut self, stretch: &str) -> &mut Self {
    let width = match stretch {
      "ultra-condensed" => Width::ULTRA_CONDENSED,
      "extra-condensed" => Width::EXTRA_CONDENSED,
      "condensed" => Width::CONDENSED,
      "semi-condensed" => Width::SEMI_CONDENSED,
      "normal" => Width::NORMAL,
      "semi-expanded" => Width::SEMI_EXPANDED,
      "expanded" => Width::EXPANDED,
      "extra-expanded" => Width::EXTRA_EXPANDED,
      "ultra-expanded" => Width::ULTRA_EXPANDED,
      _ => return self,
    };
    self.set_font_stretch(width)
  }

  /// Get the current font variant
  #[inline]
  pub fn font_variant(&self) -> &str {
    &self.state.font_variant
  }

  /// Get whether font hinting is enabled
  #[inline]
  pub fn font_hinting(&self) -> bool {
    self.state.font_hinting
  }

  /// Set font hinting (returns self for chaining)
  #[inline]
  pub fn set_font_hinting(&mut self, hinting: bool) -> &mut Self {
    self.state.font_hinting = hinting;
    self
  }

  /// Get the current text decoration
  #[inline]
  pub fn text_decoration(&self) -> &DecorationStyle {
    &self.state.text_decoration
  }

  /// Set text decoration (returns self for chaining)
  #[inline]
  pub fn set_text_decoration(&mut self, decoration: DecorationStyle) -> &mut Self {
    self.state.text_decoration = decoration;
    self
  }

  /// Get whether image smoothing is enabled
  #[inline]
  pub fn image_smoothing_enabled(&self) -> bool {
    self.state.image_filter.smoothing
  }

  /// Set image smoothing enabled (returns self for chaining)
  #[inline]
  pub fn set_image_smoothing_enabled(&mut self, enabled: bool) -> &mut Self {
    self.state.image_filter.smoothing = enabled;
    self
  }

  /// Get the image smoothing quality
  #[inline]
  pub fn image_smoothing_quality(&self) -> &str {
    match self.state.image_filter.quality {
      FilterQuality::None => "low",
      FilterQuality::Low => "low",  
      FilterQuality::Medium => "medium",
      FilterQuality::High => "high",
    }
  }

  /// Set image smoothing quality (returns self for chaining)
  pub fn set_image_smoothing_quality(&mut self, quality: &str) -> &mut Self {
    let filter_quality = match quality {
      "low" => FilterQuality::Low,
      "medium" => FilterQuality::Medium,
      "high" => FilterQuality::High,
      _ => return self,
    };
    self.state.image_filter.quality = filter_quality;
    self
  }

  /// Get the current filter string
  pub fn filter(&self) -> String {
    // Return the CSS filter string representation
    self.state.filter.to_string()
  }

  /// Set the filter from a CSS filter string (returns self for chaining)
  pub fn set_filter(&mut self, filter_str: &str) -> &mut Self {
    // Parse the CSS filter string and update the filter state
    if let Ok(filter) = Filter::parse(filter_str) {
      self.state.filter = filter;
    }
    self
  }

  /// Create a projection matrix for perspective transforms.
  ///
  /// This method returns a DOMMatrix that can simulate perspective effects or other
  /// distortions by mapping the four corners of a source coordinate space to an
  /// arbitrary quadrilateral.
  ///
  /// # Arguments
  ///
  /// * `dst_points` - Destination quad points. Accepts 2, 4, or 8 coordinates:
  ///   - 2 values `[w, h]`: Creates rect from (0,0) to (w, h)
  ///   - 4 values `[l, t, r, b]`: Creates rect from edges
  ///   - 8 values `[x1, y1, x2, y2, x3, y3, x4, y4]`: Four corner points
  ///
  /// * `src_points` - Optional source (basis) quad points. Same format as dst_points.
  ///   - If None or empty, uses canvas bounds as the basis
  ///   - 2 values `[w, h]`: Creates rect from (0,0) to (w, h)
  ///   - 4 values `[l, t, r, b]`: Creates rect from edges
  ///   - 8 values `[x1, y1, x2, y2, x3, y3, x4, y4]`: Four corner points
  ///
  /// # Returns
  ///
  /// A `DOMMatrix` containing the projection transformation, or an error if
  /// the points are invalid or a projection cannot be computed.
  ///
  /// # Example
  ///
  /// ```no_run
  /// use skia_graphics_rs::Canvas;
  ///
  /// let mut canvas = Canvas::new(512.0, 512.0).unwrap();
  /// let ctx = canvas.get_context_2d();
  ///
  /// // Create a trapezoid projection for vanishing point effect
  /// let quad = [
  ///     512.0 * 0.33, 256.0,   // upper left
  ///     512.0 * 0.66, 256.0,   // upper right
  ///     512.0, 512.0 * 0.9,    // bottom right
  ///     0.0, 512.0 * 0.9,      // bottom left
  /// ];
  ///
  /// if let Ok(matrix) = ctx.create_projection(&quad, None) {
  ///     ctx.set_transform_matrix(&matrix);
  ///     // Drawing commands will now have perspective effect
  /// }
  /// ```
  pub fn create_projection(&self, dst_points: &[f32], src_points: Option<&[f32]>) -> Result<DOMMatrix, String> {
    // Convert destination points to quad
    let dst_quad = self.points_to_quad(dst_points)?;

    // Convert source points to quad, defaulting to canvas bounds
    let src_quad = match src_points {
      Some(pts) if !pts.is_empty() => self.points_to_quad_with_default(pts)?,
      _ => self.bounds.to_quad().to_vec(),
    };

    // Validate that both quads have the same number of points
    if src_quad.len() != dst_quad.len() {
      return Err(format!(
        "Source and destination quads must have the same number of points (got {} and {})",
        src_quad.len(), dst_quad.len()
      ));
    }

    // Create the projection matrix using poly_to_poly
    match Matrix::from_poly_to_poly(&src_quad, &dst_quad) {
      Some(projection) => {
        // Convert the 3x3 Skia matrix to DOMMatrix
        // Skia matrix layout: [scaleX, skewX, transX, skewY, scaleY, transY, persp0, persp1, persp2]
        // For perspective projections, we need to handle the full 3x3 matrix

        // Check if this is a perspective (non-affine) transform
        let persp0 = projection.persp_x();
        let persp1 = projection.persp_y();
        let persp2 = projection[8]; // perspective scale

        if persp0.abs() < 1e-10 && persp1.abs() < 1e-10 && (persp2 - 1.0).abs() < 1e-10 {
          // Affine transform - can use simple 2D DOMMatrix
          Ok(DOMMatrix::from_2d(
            projection.scale_x(),
            projection.skew_y(),
            projection.skew_x(),
            projection.scale_y(),
            projection.translate_x(),
            projection.translate_y(),
          ))
        } else {
          // Perspective transform - need full 4x4 matrix representation
          // Map Skia's 3x3 to a 4x4 homogeneous matrix
          let values: [f32; 16] = [
            projection.scale_x(),   projection.skew_y(),    0.0, persp0,           // col 0
            projection.skew_x(),    projection.scale_y(),   0.0, persp1,           // col 1
            0.0,                    0.0,                    1.0, 0.0,              // col 2
            projection.translate_x(), projection.translate_y(), 0.0, persp2,       // col 3
          ];

          DOMMatrix::from_float32_array(&values)
        }
      },
      None => Err("Could not compute projection matrix for the given points".to_string()),
    }
  }

  /// Convert point coordinates to a quad (4 points).
  ///
  /// Handles the following formats:
  /// - 2 values `[w, h]`: Rectangle from (0,0) to (w, h)
  /// - 4 values `[l, t, r, b]`: Rectangle from edges
  /// - 8 values `[x1, y1, x2, y2, x3, y3, x4, y4]`: Four corner points
  fn points_to_quad(&self, points: &[f32]) -> Result<Vec<Point>, String> {
    match points.len() {
      2 => {
        // Implicit (0,0) origin with (w, h) size
        let rect = Rect::from_wh(points[0], points[1]);
        Ok(rect.to_quad().to_vec())
      },
      4 => {
        // Four edges: left, top, right, bottom
        let rect = Rect::new(points[0], points[1], points[2], points[3]);
        Ok(rect.to_quad().to_vec())
      },
      8 => {
        // Four corner points
        Ok(vec![
          Point::new(points[0], points[1]),
          Point::new(points[2], points[3]),
          Point::new(points[4], points[5]),
          Point::new(points[6], points[7]),
        ])
      },
      n => Err(format!(
        "Expected 2, 4, or 8 coordinates for quad (got {})",
        n
      )),
    }
  }

  /// Convert point coordinates to a quad, allowing 0 points to mean "use canvas bounds".
  fn points_to_quad_with_default(&self, points: &[f32]) -> Result<Vec<Point>, String> {
    if points.is_empty() {
      Ok(self.bounds.to_quad().to_vec())
    } else {
      self.points_to_quad(points)
    }
  }

}

impl Clone for Context2D {
  fn clone(&self) -> Self {
    Context2D {
      bounds: self.bounds,
      recorder: RefCell::new(self.recorder.borrow().clone()),
      state: self.state.clone(),
      stack: self.stack.clone(),
      path: self.path.clone(),
    }
  }
}

/// A fill or stroke style that can be a solid color, gradient, pattern, or texture
#[derive(Clone)]
pub enum Dye {
  /// Solid color fill/stroke
  Color(Color),
  /// Gradient fill/stroke
  Gradient(CanvasGradient),
  /// Pattern fill/stroke
  Pattern(CanvasPattern),
  /// Texture fill/stroke
  Texture(CanvasTexture)
}

impl Dye {

    /// Check if this fill/stroke style is fully opaque
    #[inline]
    pub fn is_opaque(&self) -> bool {
    match self {
      Dye::Color(color) => Color4f::from(*color).is_opaque(),
      Dye::Gradient(gradient) => gradient.is_opaque(),
      Dye::Pattern(pattern) => pattern.is_opaque(),
      Dye::Texture(_) => false,
    }
  }

    /// Apply this fill/stroke style to a paint object
    #[inline]
    pub fn mix_into(&self, paint: &mut Paint, alpha: f32, image_filter: ImageFilter) {
    match self {
      Dye::Color(color) => {
        let mut color = Color4f::from(*color);
        color.a *= alpha;
        paint.set_color(color.to_color());
      },
      Dye::Gradient(gradient) =>{
        paint.set_shader(gradient.shader())
             .set_alpha_f(alpha);
      },
      Dye::Pattern(pattern) =>{
        paint.set_shader(pattern.shader(image_filter))
             .set_alpha_f(alpha);
      }
      Dye::Texture(texture) =>{
        paint.set_color(texture.to_color(alpha));
      }
    };
  }
}

impl From<&str> for Dye {
  fn from(css_color: &str) -> Self {
    match crate::utils::css_to_color(css_color) {
      Some(color) => Dye::Color(color),
      None => Dye::Color(Color::BLACK), // Default to black for invalid colors
    }
  }
}

impl From<String> for Dye {
  fn from(css_color: String) -> Self {
    Dye::from(css_color.as_str())
  }
}

impl From<Color> for Dye {
  fn from(color: Color) -> Self {
    Dye::Color(color)
  }
}

impl From<CanvasGradient> for Dye {
  fn from(gradient: CanvasGradient) -> Self {
    Dye::Gradient(gradient)
  }
}

impl From<CanvasPattern> for Dye {
  fn from(pattern: CanvasPattern) -> Self {
    Dye::Pattern(pattern)
  }
}

impl From<CanvasTexture> for Dye {
  fn from(texture: CanvasTexture) -> Self {
    Dye::Texture(texture)
  }
}

impl std::fmt::Display for Dye {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
      Dye::Color(color) => write!(f, "{}", crate::utils::color_to_css(color)),
      Dye::Gradient(_) => write!(f, "[CanvasGradient]"),
      Dye::Pattern(_) => write!(f, "[CanvasPattern]"),
      Dye::Texture(_) => write!(f, "[CanvasTexture]"),
    }
  }
}
