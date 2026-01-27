//! Font library management for the graphics system.
//!
//! This module provides the FontLibrary struct which manages system fonts,
//! dynamically loaded fonts, and font collections. It supports loading fonts
//! from files, querying available families, and managing variable fonts.

use std::sync::OnceLock;
use std::cell::RefCell;
use std::fs;
use std::path::Path;
use std::num::NonZeroUsize;
use std::collections::HashMap;
use lru::LruCache;

use skia_safe::{FontMgr, FontArguments, Typeface};
use skia_safe::font_style::{FontStyle, Slant};
use skia_safe::font_arguments::{VariationPosition, variation_position::Coordinate};
use skia_safe::textlayout::{FontCollection, TypefaceFontProvider, TextStyle};
use skia_safe::utils::OrderedFontMgr;

use crate::typography::{FontSpec, from_width, from_slant, typeface_wght_range};
use crate::error::{Result, SkiaGraphicsError};

use allsorts::{
  binary::read::ReadScope,
  subset::whole_font,
  tables::FontTableProvider,
  woff::WoffFont,
  woff2::Woff2Font,
};

thread_local!(static LIBRARY: OnceLock<RefCell<FontLibrary>> = const { OnceLock::new() };);

#[derive(PartialEq, Eq, Hash)]
/// Cache key for font collections based on font properties
/// 
/// Used to efficiently cache FontCollection instances by family names, weight, and slant
pub struct CollectionKey {
    families: String,
    weight: i32,
    slant: Slant,
}

impl CollectionKey {
  /// Create a new CollectionKey from a TextStyle
  #[inline]
  pub fn new(style: &TextStyle) -> Self {
    let families = style.font_families();
    let families = families.iter().collect::<Vec<&str>>().join(", ");
    let weight = *style.font_style().weight();
    let slant = style.font_style().slant();
    CollectionKey{ families, weight, slant }
  }
}

/// Maximum number of cached FontCollections for variable font instances.
/// Prevents unbounded memory growth in long-running applications.
const MAX_COLLECTION_CACHE_SIZE: usize = 100;

/// Central font management system
///
/// FontLibrary manages all available fonts including system fonts and dynamically
/// loaded fonts. It provides font collections for text layout and supports
/// variable fonts with weight axis interpolation.
pub struct FontLibrary {
    /// System font manager for accessing platform fonts
    mgr: FontMgr,
    /// Dynamically loaded fonts with optional aliases
    fonts: Vec<(Typeface, Option<String>)>,
    /// Generic font family mappings (serif, sans-serif, monospace, etc.)
    generics: Vec<(Typeface, Option<String>)>,
    /// Current font collection containing all available fonts
    collection: Option<FontCollection>,
    /// LRU cache for variable font collections with bounded size to prevent memory leaks
    collection_cache: LruCache<CollectionKey, FontCollection>,
    collection_hinted: bool,
}

impl FontLibrary {
    /// Execute a function with access to the shared FontLibrary instance
    ///
    /// This provides thread-local access to the global font library singleton.
    /// On Linux, automatically detects systems without fontconfig and sets up
    /// fallback to bundled fonts.
    pub fn with_shared<T, F>(f:F) -> T
      where F:FnOnce(&mut FontLibrary) -> T
    {
      LIBRARY.with(|lib_lock|{
        let shared_lib = lib_lock.get_or_init(||{
          // Detect Linux systems without a working fontconfig setup and use the
          // fallback config in `lib/fonts` instead. This is critical for minimal
          // Linux environments like Docker containers, AWS Lambda, etc.
          #[cfg(target_os = "linux")]
          {
            let has_config = fs::exists(Path::new("/etc/fonts/fonts.conf")).unwrap_or(false);
            let has_override = std::env::var_os("FONTCONFIG_PATH").is_some()
                            || std::env::var_os("FONTCONFIG_FILE").is_some();
            if !(has_config || has_override) {
              if let Some(mut fallback_config_path) = process_path::get_dylib_path() {
                fallback_config_path.set_file_name("fonts");
                std::env::set_var("FONTCONFIG_PATH", fallback_config_path);
              }
            }
          }

          RefCell::new(FontLibrary{
            mgr:FontMgr::default(), collection:None,
            collection_cache:LruCache::new(NonZeroUsize::new(MAX_COLLECTION_CACHE_SIZE).unwrap()),
            collection_hinted:false, fonts:vec![], generics:vec![]
          })
        });

        f(&mut shared_lib.borrow_mut())
      })
    }
    
    /// Execute a function with exclusive access to the FontLibrary instance
    ///
    /// This is an alias for with_shared, provided for compatibility.
    #[inline]
    pub fn with_exclusive<T, F>(f:F) -> T
      where F:FnOnce(&mut FontLibrary) -> T
    {
      Self::with_shared(f)
    }

    #[inline]
    fn font_collection(&mut self) -> FontCollection{
      // lazily initialize font collection on first actual use
      if self.collection.is_none(){
        // set up generic font family mappings
        if self.generics.is_empty(){
          let mut generics = vec![];
          let mut font_stacks = HashMap::new();
          font_stacks.insert("serif", vec!["Times", "Nimbus Roman", "Times New Roman", "Tinos", "Noto Serif", "Liberation Serif", "DejaVu Serif", "Source Serif Pro"]);
          font_stacks.insert("sans-serif", vec!["Avenir Next", "Avenir", "Helvetica Neue", "Helvetica", "Arial Nova", "Arial", "Inter", "Arimo", "Roboto", "Noto Sans", "Liberation Sans", "DejaVu Sans", "Nimbus Sans", "Clear Sans", "Lato", "Cantarell", "Arimo", "Ubuntu"]);
          font_stacks.insert("monospace", vec!["Cascadia Code", "Source Code Pro", "Menlo", "Consolas", "Monaco", "Liberation Mono", "Ubuntu Mono", "Roboto Mono", "Lucida Console", "Monaco", "Courier New", "Courier"]);
          font_stacks.insert("system-ui", vec!["Helvetica Neue", "Ubuntu", "Segoe UI", "Fira Sans", "Roboto", "DroidSans", "Tahoma"]);
          // see also: https://modernfontstacks.com | https://systemfontstack.com | https://www.ctrl.blog/entry/font-stack-text.html

          // Set up mappings for generic font names based on the first match found on the system
          for (generic_name, families) in font_stacks.into_iter() {
            let best_match = families.iter().find_map(|fam| {
              let mut style_set = self.mgr.match_family(fam);
              match style_set.count() > 0{
                true => Some(style_set),
                false => None
              }
            });

            let alias = Some(generic_name.to_string());
            if let Some(mut style_set) = best_match{
              for style_index in 0..style_set.count() {
                if let Some(font) = style_set.new_typeface(style_index){
                  generics.push((font, alias.clone()));
                }
              }
            }
          }
          self.generics = generics;
        }

        self.rebuild_collection(); // assigns to self.collection
      };

      self.collection.as_ref()
        .cloned()
        .unwrap_or_else(|| {
          // Fallback: create a new collection if somehow none exists
          let mut collection = FontCollection::new();
          collection.set_default_font_manager(Some(self.mgr.clone()), None);
          collection
        })
    }

    /// Get a font manager that includes both system and dynamically loaded fonts
    ///
    /// Returns a merged FontMgr containing system fonts, generic family mappings,
    /// and any fonts that have been dynamically loaded.
    #[inline]
    pub fn font_mgr(&mut self) -> FontMgr {
      // collect non-system fonts in a provider
      let mut dyn_mgr = TypefaceFontProvider::new();

      // add a sensible fallback as the first font so the default isn't just whatever is alphabetically first
      if let Some(fallback) = self.font_collection()
        .find_typefaces(&["system-ui", "sans-serif", "serif"], FontStyle::normal())
        .into_iter().nth(0){ dyn_mgr.register_typeface(fallback, None); }

      // add generic mappings & user-loaded fonts
      for (font, alias) in &self.generics{
        dyn_mgr.register_typeface(font.clone(), alias.as_deref());
      }
      for (font, alias) in &self.fonts{
        dyn_mgr.register_typeface(font.clone(), alias.as_deref());
      }

      // merge system & non-system fonts into single FontMgr
      let mut union_mgr = OrderedFontMgr::new();
      union_mgr.append(dyn_mgr); // generics & user-loaded fonts
      union_mgr.append(self.mgr.clone()); // system fonts
      union_mgr.into()
    }

    /// Get all available font family names
    #[inline]
    pub fn families(&self) -> Vec<String>{
      let mut names:Vec<String> = self.mgr.family_names().collect();
      for (font, alias) in &self.fonts {
        names.push(match alias{
          Some(name) => name.clone(),
          None => font.family_name()
        })
      }
      names.sort();
      names.dedup();
      names
    }

    fn family_details(&self, family:&str) -> (Vec<f32>, Vec<String>, Vec<String>){
      // merge the system fonts and our dynamically added fonts into one list of FontStyles
      let mut dynamic = TypefaceFontProvider::new();
      for (font, alias) in &self.fonts{
        dynamic.register_typeface(font.clone(), alias.as_deref());
      }
      let std_mgr = self.mgr.clone();
      let dyn_mgr:FontMgr = dynamic.into();
      let mut std_set = std_mgr.match_family(family);
      let mut dyn_set = dyn_mgr.match_family(family);
      let std_styles = (0..std_set.count()).map(|i| std_set.style(i));
      let dyn_styles = (0..dyn_set.count()).map(|i| dyn_set.style(i));
      let all_styles = std_styles.chain(dyn_styles);

      // set up a collection to query for variable fonts who specify their weights
      // via the 'wght' axis rather than through distinct files with different FontStyles
      let mut var_fc = FontCollection::new();
      var_fc.set_default_font_manager(self.mgr.clone(), None);
      var_fc.set_asset_font_manager(Some(dyn_mgr));

      // pull style values out of each matching font
      let mut weights:Vec<i32> = vec![];
      let mut widths:Vec<String> = vec![];
      let mut styles:Vec<String> = vec![];
      all_styles.for_each(|(style, _name)| {
        widths.push(from_width(style.width()));
        styles.push(from_slant(style.slant()));
        weights.push(*style.weight());
        if let Some(font) = var_fc.find_typefaces(&[&family], style).first(){
          // for variable fonts, report all the 100× sizes they support within their wght range
          weights.append(&mut typeface_wght_range(font));
        }
      });

      // repackage collected values
      widths.sort_by_key(|a| a.replace("normal", "_"));
      widths.dedup();
      styles.sort_by_key(|a| a.replace("normal", "_"));
      styles.dedup();
      weights.sort_unstable();
      weights.dedup();
      let weights = weights.iter().map(|w| *w as f32 ).collect();
      (weights, widths, styles)
    }

    fn add_typeface(&mut self, font:Typeface, alias:Option<String>){
      // make sure the collection & generics have been initialized before starting
      self.font_collection();

      // replace any previously added font with the same metadata/alias
      if let Some(idx) = self.fonts.iter().position(|(old_font, old_alias)|
        match alias.is_some(){
          true => old_alias == &alias,
          false => old_font.family_name() == font.family_name()
        } && old_font.font_style() == font.font_style()
      ){
        self.fonts.remove(idx);
      }

      // add the new typeface/alias and recreate the FontCollection to include it
      self.fonts.push((font, alias));
      self.rebuild_collection();
    }

    fn rebuild_collection(&mut self){
      let mut assets = TypefaceFontProvider::new();
      for (font, alias) in &self.generics {
        assets.register_typeface(font.clone(), alias.as_deref());
      }
      for (font, alias) in &self.fonts {
        assets.register_typeface(font.clone(), alias.as_deref());
      }

      let mut style_set = assets.match_family("system-ui");
      let default_fam = match style_set.count() > 1{
        true => style_set.match_style(FontStyle::default()),
        false => self.mgr.legacy_make_typeface(None, FontStyle::default())
      }.map(|f| f.family_name());

      let mut collection = FontCollection::new();
      collection.set_default_font_manager(self.mgr.clone(), default_fam.as_deref());
      collection.set_asset_font_manager(Some(assets.into()));
      self.collection = Some(collection);
      self.collection_cache.clear();
    }

    /// Update a TextStyle with a new font specification
    ///
    /// Returns a new TextStyle with the specified font family, size, weight, and features,
    /// or None if the requested font family is not available.
    #[inline]
    pub fn update_style(&mut self, orig_style:&TextStyle, spec: &FontSpec) -> Option<TextStyle>{
      let mut style = orig_style.clone();

      // only update the style if a usable family name was specified
      self.font_collection()
        .find_typefaces(&spec.families, spec.style())
        .into_iter().nth(0)
        .map(|typeface| {
          style.set_typeface(typeface);
          style.set_font_families(&spec.families);
          style.set_font_style(spec.style());
          style.set_font_size(spec.size);
          style.reset_font_features();
          for (feat, val) in &spec.features{
            style.add_font_feature(feat, *val);
          }
          style
        })
    }

    /// Enable or disable font hinting and clear caches if changed
    ///
    /// Font hinting improves text clarity at small sizes but may affect rendering performance.
    #[inline]
    pub fn set_hinting(&mut self, hinting:bool) -> &mut Self{
      // skia's rasterizer cache doesn't take hinting into account, so manually invalidate if changed
      if hinting != self.collection_hinted{
        self.collection_hinted = hinting;
        self.collection_cache.iter_mut().for_each(|(_, fc)| fc.clear_caches());
        self.font_collection().clear_caches();
      }
      self
    }

    /// Get a font collection optimized for the given text style
    ///
    /// For variable fonts, this creates a specialized FontCollection with the exact
    /// weight instance for ALL matching variable fonts. For regular fonts, returns
    /// the standard collection.
    #[inline]
    pub fn collect_fonts(&mut self, style: &TextStyle) -> FontCollection {
      let families = style.font_families();
      let families:Vec<&str> = families.iter().collect();
      let matches = self.font_collection().find_typefaces(&families, style.font_style());

      // if any of the matched typefaces is a variable font, create an instance that
      // matches the current weight settings and add it to a dynamic font mgr
      if matches.iter().any(|font| font.variation_design_parameters().is_some()) {
        // memoize the generation of FontCollections for instanced variable fonts
        let key = CollectionKey::new(style);
        if let Some(collection) = self.collection_cache.get(&key) {
          return collection.clone()
        }

        // collect any instantiated variable fonts in a TFP to be used as the 'dynamic'
        // font mgr (which is searched before the 'asset' or the 'default' mgr)
        let mut dynamic = TypefaceFontProvider::new();

        for font in matches.iter() {
          if let Some(params) = font.variation_design_parameters() {
            // find the weight axis
            let weight_param = params.into_iter().find(|param| {
              let chars = vec![param.tag.a(), param.tag.b(), param.tag.c(), param.tag.d()];
              let tag = String::from_utf8(chars).unwrap_or_default();
              tag == "wght"
            });

            if let Some(param) = weight_param {
              // create an instance at the proper 'wght' for this weight
              // NB: currently setting the value to *one less* than what was requested
              //     to work around weird Skia behavior that returns something nonlinearly
              //     weighted in many cases (but not for ±1 of that value). This makes it so
              //     that n × 100 values will render correctly (and the bug will manifest at
              //     n × 100 + 1 instead)
              let weight = *style.font_style().weight() - 1;
              let value = (weight as f32).max(param.min).min(param.max);
              let coords = [ Coordinate { axis: param.tag, value } ];
              let v_pos = VariationPosition { coordinates: &coords };
              let args = FontArguments::new().set_variation_design_position(v_pos);

              if let Some(face) = font.clone_with_arguments(&args) {
                // maintain the user-defined family alias (if applicable)
                let alias = self.fonts.iter().find_map(|(orig, alias)|
                  if Typeface::equal(font, orig) { alias.clone() } else { None }
                );

                // add the font to the dynamic font mgr
                dynamic.register_typeface(face, alias.as_deref());
              }
            }
          }
        }

        // Build a new collection with all fonts (generics + user fonts) as assets,
        // and the instantiated variable fonts as the dynamic layer
        let mut assets = TypefaceFontProvider::new();
        for (font, alias) in &self.generics {
          assets.register_typeface(font.clone(), alias.as_deref());
        }
        for (font, alias) in &self.fonts {
          assets.register_typeface(font.clone(), alias.as_deref());
        }

        let mut style_set = assets.match_family("system-ui");
        let default_fam = match style_set.count() > 1 {
          true => style_set.match_style(FontStyle::default()),
          false => self.mgr.legacy_make_typeface(None, FontStyle::default())
        }.map(|f| f.family_name());

        let mut collection = FontCollection::new();
        collection.set_default_font_manager(self.mgr.clone(), default_fam.as_deref());
        collection.set_asset_font_manager(Some(assets.into()));
        collection.set_dynamic_font_manager(Some(dynamic.into()));
        self.collection_cache.put(key, collection.clone());
        collection
      } else {
        // if the matched font wasn't variable, then just return the standard collection
        self.font_collection()
      }
    }

    /// Add a font from a file path
    /// 
    /// Loads a font file and registers it with the library. Returns information
    /// about the loaded font including family name, weight, width, and style.
    pub fn add_font_file(&mut self, path: &Path, alias: Option<String>) -> Result<FontInfo> {
        let bytes = fs::read(path)
            .map_err(|e| SkiaGraphicsError::font_error(format!("{}: \"{}\"", e, path.display())))?;

        // Decode WOFF/WOFF2 compressed fonts to raw TrueType/OpenType format
        // that Skia can understand. This uses allsorts for cross-platform support.
        let bytes = {
            fn decode_woff(bytes: &[u8]) -> Option<Vec<u8>> {
                let woff = ReadScope::new(bytes).read::<WoffFont>().ok()?;
                let tags = woff.table_tags()?;
                whole_font(&woff, &tags).ok()
            }

            fn decode_woff2(bytes: &[u8]) -> Option<Vec<u8>> {
                let woff2 = ReadScope::new(bytes).read::<Woff2Font>().ok()?;
                let tables = woff2.table_provider(0).ok()?;
                let tags = tables.table_tags()?;
                whole_font(&tables, &tags).ok()
            }

            match path.to_string_lossy().to_ascii_lowercase() {
                name if name.ends_with(".woff") => decode_woff(&bytes),
                name if name.ends_with(".woff2") => decode_woff2(&bytes),
                _ => None
            }
        }.unwrap_or(bytes);

        let typeface = self.mgr.new_from_data(&bytes, None)
            .ok_or_else(|| SkiaGraphicsError::font_error(format!("Could not decode font data in {}", path.display())))?;

        let info = FontInfo::from_typeface(&typeface, path.to_string_lossy().to_string(), alias.clone());
        self.add_typeface(typeface, alias);
        Ok(info)
    }

    /// Check if a font family is available
    #[inline]
    pub fn has_family(&self, family: &str) -> bool {
        self.families().contains(&family.to_string())
    }

    /// Get details about a font family
    ///
    /// Returns weights, widths, and styles available for the family,
    /// or None if the family is not found.
    #[inline]
    pub fn get_family_details(&self, family: &str) -> Option<FamilyDetails> {
        let (weights, widths, styles) = self.family_details(family);
        if weights.is_empty() {
            None
        } else {
            Some(FamilyDetails {
                family: family.to_string(),
                weights,
                widths,
                styles,
            })
        }
    }


    /// Clear all dynamically loaded fonts and reset generic font family mappings
    pub fn reset(&mut self) {
        self.fonts.clear();
        self.generics.clear();
        self.collection = None;
        self.collection_cache.clear();
    }

    /// Get the number of dynamically loaded fonts
    ///
    /// Returns the count of fonts that have been loaded via add_font_file,
    /// use_font, or use_font_as methods.
    #[inline]
    pub fn font_count(&self) -> usize {
        self.fonts.len()
    }

    /// Get the number of generic font family mappings
    ///
    /// Returns the count of typefaces mapped to generic family names
    /// (serif, sans-serif, monospace, system-ui).
    #[inline]
    pub fn generic_count(&self) -> usize {
        self.generics.len()
    }

    /// Check if the font collection has been initialized
    ///
    /// Returns true if the internal FontCollection has been created,
    /// which happens lazily on first font operation.
    #[inline]
    pub fn is_collection_initialized(&self) -> bool {
        self.collection.is_some()
    }

    // Additional methods for compatibility with original API
    
    /// Get details about a font family (compatibility method)
    #[inline]
    pub fn describe_family(&self, family: &str) -> Option<FamilyDetails> {
        let (weights, widths, styles) = self.family_details(family);
        if weights.is_empty() {
            None
        } else {
            Some(FamilyDetails {
                family: family.to_string(),
                weights,
                widths,
                styles,
            })
        }
    }
    
    /// Load a font from file data
    pub fn use_font(&mut self, data: &[u8]) -> Result<FontInfo> {
        let typeface = self.mgr.new_from_data(data, None)
            .ok_or_else(|| SkiaGraphicsError::font_error("Could not decode font data".to_string()))?;
        
        let info = FontInfo::from_typeface(&typeface, String::new(), None);
        self.add_typeface(typeface, None);
        Ok(info)
    }
    
    /// Load a font from file data with an alias
    pub fn use_font_as(&mut self, alias: &str, data: &[u8]) -> Result<FontInfo> {
        let typeface = self.mgr.new_from_data(data, None)
            .ok_or_else(|| SkiaGraphicsError::font_error("Could not decode font data".to_string()))?;
        
        let mut info = FontInfo::from_typeface(&typeface, String::new(), Some(alias.to_string()));
        info.family = alias.to_string(); // Use alias as the family name for compatibility
        self.add_typeface(typeface, Some(alias.to_string()));
        Ok(info)
    }
}

/// Information about a loaded font
#[derive(Debug, Clone)]
pub struct FontInfo {
    /// Font family name
    pub family: String,
    /// Font weight (100-900)
    pub weight: i32,
    /// Font width name
    pub width: String,
    /// Font style (normal, italic, oblique)
    pub style: String,
    /// File path
    pub file: String,
    /// Optional alias
    pub alias: Option<String>,
}

impl FontInfo {
    #[inline]
    fn from_typeface(typeface: &Typeface, file: String, alias: Option<String>) -> Self {
        let family = typeface.family_name();
        let style = typeface.font_style();
        
        FontInfo {
            family,
            weight: *style.weight(),
            width: from_width(style.width()),
            style: from_slant(style.slant()),
            file,
            alias,
        }
    }
}

/// Details about a font family
#[derive(Debug, Clone)]
pub struct FamilyDetails {
    /// Family name
    pub family: String,
    /// Available weights
    pub weights: Vec<f32>,
    /// Available widths
    pub widths: Vec<String>,
    /// Available styles
    pub styles: Vec<String>,
}
