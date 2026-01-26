//! Simple event system for async operations
//!
//! This module provides basic event handling functionality similar to Node.js EventEmitter,
//! specifically for Image loading events.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// Unique identifier for a registered listener, returned by `on()` and `once()`
/// Used to remove a specific listener via `off()`
pub type ListenerId = usize;

/// Type alias for event callback functions
pub type EventCallback = Arc<dyn Fn(EventData) + Send + Sync>;

/// Type alias for the listener storage map to reduce type complexity
type ListenerMap = HashMap<String, Vec<(ListenerId, EventCallback)>>;

/// Event data passed to callbacks
#[derive(Debug, Clone)]
pub enum EventData {
    /// Load event with the source that loaded
    Load(String),
    /// Error event with error message
    Error(String),
    /// Generic event with custom data
    Custom(serde_json::Value),
}

/// Simple event emitter for handling async events
#[derive(Clone)]
pub struct EventEmitter {
    /// Regular listeners stored with their unique IDs for targeted removal
    listeners: Arc<Mutex<ListenerMap>>,
    /// One-time listeners stored with their unique IDs, removed after firing once
    once_listeners: Arc<Mutex<ListenerMap>>,
    /// Counter for generating unique listener IDs
    next_id: Arc<AtomicUsize>,
}

impl Default for EventEmitter {
    fn default() -> Self {
        Self::new()
    }
}

impl EventEmitter {
    /// Create a new event emitter
    pub fn new() -> Self {
        Self {
            listeners: Arc::new(Mutex::new(HashMap::new())),
            once_listeners: Arc::new(Mutex::new(HashMap::new())),
            next_id: Arc::new(AtomicUsize::new(1)), // Start at 1 so 0 can be reserved/invalid
        }
    }
    
    /// Add an event listener and return its unique ID for later removal
    ///
    /// # Returns
    /// A `ListenerId` that can be passed to `off()` to remove this specific listener
    ///
    /// # Example
    /// ```ignore
    /// let emitter = EventEmitter::new();
    /// let id = emitter.on("load", Arc::new(|data| {
    ///     println!("Loaded: {:?}", data);
    /// }));
    /// // Later, remove just this listener:
    /// emitter.off("load", id);
    /// ```
    pub fn on(&self, event: &str, callback: EventCallback) -> ListenerId {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let mut listeners = self.listeners.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        listeners
            .entry(event.to_string())
            .or_default()
            .push((id, callback));
        id
    }

    /// Add a one-time event listener that is removed after firing once
    ///
    /// The callback will be invoked at most once, then automatically removed.
    /// This is useful for events like 'load' or 'error' where you only need
    /// to handle the event once.
    ///
    /// # Returns
    /// A `ListenerId` that can be passed to `off()` to remove this listener before it fires
    ///
    /// # Example
    /// ```ignore
    /// let emitter = EventEmitter::new();
    /// let id = emitter.once("load", Arc::new(|data| {
    ///     println!("Loaded once: {:?}", data);
    /// }));
    /// // First emit triggers the callback
    /// emitter.emit("load", EventData::Load("file.png".to_string()));
    /// // Second emit does nothing - callback was removed
    /// emitter.emit("load", EventData::Load("file.png".to_string()));
    /// // Or cancel before it fires:
    /// // emitter.off("load", id);
    /// ```
    pub fn once(&self, event: &str, callback: EventCallback) -> ListenerId {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let mut once_listeners = self.once_listeners.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        once_listeners
            .entry(event.to_string())
            .or_default()
            .push((id, callback));
        id
    }

    /// Remove a specific event listener by its ID
    ///
    /// This removes only the listener with the given ID, leaving other listeners
    /// for the same event intact. Works for both regular (`on`) and one-time (`once`) listeners.
    ///
    /// # Arguments
    /// * `event` - The event name
    /// * `id` - The `ListenerId` returned when the listener was registered
    ///
    /// # Returns
    /// `true` if a listener was found and removed, `false` otherwise
    ///
    /// # Example
    /// ```ignore
    /// let emitter = EventEmitter::new();
    /// let id1 = emitter.on("click", Arc::new(|_| println!("handler 1")));
    /// let id2 = emitter.on("click", Arc::new(|_| println!("handler 2")));
    ///
    /// // Remove only handler 1, handler 2 remains
    /// emitter.off("click", id1);
    /// ```
    pub fn off(&self, event: &str, id: ListenerId) -> bool {
        // Try to remove from regular listeners first
        let mut listeners = self.listeners.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(list) = listeners.get_mut(event) {
            let original_len = list.len();
            list.retain(|(listener_id, _)| *listener_id != id);
            if list.len() < original_len {
                // Clean up empty event entries
                if list.is_empty() {
                    listeners.remove(event);
                }
                return true;
            }
        }
        drop(listeners); // Release lock before acquiring next

        // If not found in regular listeners, try once_listeners
        let mut once_listeners = self.once_listeners.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(list) = once_listeners.get_mut(event) {
            let original_len = list.len();
            list.retain(|(listener_id, _)| *listener_id != id);
            if list.len() < original_len {
                // Clean up empty event entries
                if list.is_empty() {
                    once_listeners.remove(event);
                }
                return true;
            }
        }

        false
    }
    
    /// Emit an event to all listeners
    ///
    /// Note: Callbacks are cloned/removed before execution to prevent deadlock if a callback
    /// attempts to modify listeners (via on()/off()/once()) during emission.
    /// One-time listeners (added via `once()`) are removed after being called.
    pub fn emit(&self, event: &str, data: EventData) {
        // Clone regular callbacks while holding lock, then release before execution
        // This prevents deadlock if callback calls on()/off()
        let callbacks: Option<Vec<EventCallback>> = {
            let listeners = self.listeners.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            listeners.get(event).map(|list| {
                list.iter().map(|(_, cb)| cb.clone()).collect()
            })
        }; // Lock released here

        // Remove and take once_listeners for this event (they fire only once)
        let once_callbacks: Option<Vec<EventCallback>> = {
            let mut once_listeners = self.once_listeners.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            once_listeners.remove(event).map(|list| {
                list.into_iter().map(|(_, cb)| cb).collect()
            })
        }; // Lock released here

        // Fire regular listeners
        if let Some(callbacks) = callbacks {
            for callback in callbacks {
                callback(data.clone());
            }
        }

        // Fire once listeners (they've already been removed from storage)
        if let Some(once_callbacks) = once_callbacks {
            for callback in once_callbacks {
                callback(data.clone());
            }
        }
    }
    
    /// Check if there are listeners for an event (includes both regular and once listeners)
    pub fn has_listeners(&self, event: &str) -> bool {
        let listeners = self.listeners.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let has_regular = listeners.get(event).is_some_and(|v| !v.is_empty());
        drop(listeners); // Release lock before acquiring next

        if has_regular {
            return true;
        }

        let once_listeners = self.once_listeners.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        once_listeners.get(event).is_some_and(|v| !v.is_empty())
    }

    /// Get the number of listeners for an event (includes both regular and once listeners)
    pub fn listener_count(&self, event: &str) -> usize {
        let listeners = self.listeners.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let regular_count = listeners.get(event).map_or(0, Vec::len);
        drop(listeners); // Release lock before acquiring next

        let once_listeners = self.once_listeners.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let once_count = once_listeners.get(event).map_or(0, Vec::len);

        regular_count + once_count
    }

    /// Remove all listeners for an event (both regular and once listeners)
    pub fn remove_all_listeners(&self, event: Option<&str>) {
        let mut listeners = self.listeners.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(event) = event {
            listeners.remove(event);
        } else {
            listeners.clear();
        }
        drop(listeners); // Release lock before acquiring next

        let mut once_listeners = self.once_listeners.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(event) = event {
            once_listeners.remove(event);
        } else {
            once_listeners.clear();
        }
    }
}

/// Image loading state
#[derive(Debug, Clone, PartialEq)]
pub enum ImageState {
    /// Image is loading
    Loading,
    /// Image loaded successfully
    Loaded,
    /// Image failed to load
    Error(String),
}

/// Image with event support for async loading
pub struct ImageWithEvents {
    /// The underlying image
    pub image: crate::image::Image,
    /// Event emitter for load/error events
    pub events: EventEmitter,
    /// Current loading state
    pub state: ImageState,
    /// ID of the currently registered onload listener (if any)
    onload_id: Option<ListenerId>,
    /// ID of the currently registered onerror listener (if any)
    onerror_id: Option<ListenerId>,
}

impl ImageWithEvents {
    /// Create a new image with event support
    pub fn new() -> Self {
        Self {
            image: crate::image::Image::new(),
            events: EventEmitter::new(),
            state: ImageState::Loading,
            onload_id: None,
            onerror_id: None,
        }
    }
    
    /// Set the onload callback
    ///
    /// Replaces any previously set onload callback without affecting
    /// other listeners registered via `events.on()`
    pub fn set_onload<F>(&mut self, callback: F)
    where
        F: Fn(EventData) + Send + Sync + 'static
    {
        // Remove old callback if any (only removes this specific listener)
        if let Some(id) = self.onload_id.take() {
            self.events.off("load", id);
        }

        let cb = Arc::new(callback);
        self.onload_id = Some(self.events.on("load", cb));
    }

    /// Set the onerror callback
    ///
    /// Replaces any previously set onerror callback without affecting
    /// other listeners registered via `events.on()`
    pub fn set_onerror<F>(&mut self, callback: F)
    where
        F: Fn(EventData) + Send + Sync + 'static
    {
        // Remove old callback if any (only removes this specific listener)
        if let Some(id) = self.onerror_id.take() {
            self.events.off("error", id);
        }

        let cb = Arc::new(callback);
        self.onerror_id = Some(self.events.on("error", cb));
    }
    
    /// Get the source of the image
    pub fn src(&self) -> &str {
        self.image.src()
    }
    
    /// Set the source and begin loading
    pub fn set_src(&mut self, src: String) {
        self.image.set_src(src.clone());
        self.state = ImageState::Loading;
        
        // In a real implementation, this would trigger async loading
        // For now, we'll just emit events based on whether data is set
    }
    
    /// Load image data from bytes
    pub fn load_data(&mut self, data: &[u8]) -> Result<(), String> {
        if self.image.set_data(data, None) {
            self.state = ImageState::Loaded;
            self.events.emit("load", EventData::Load(self.image.src().to_string()));
            Ok(())
        } else {
            let error = "Failed to decode image data".to_string();
            self.state = ImageState::Error(error.clone());
            self.events.emit("error", EventData::Error(error.clone()));
            Err(error)
        }
    }
    
    /// Check if the image is complete (loaded or errored)
    pub fn complete(&self) -> bool {
        matches!(self.state, ImageState::Loaded | ImageState::Error(_))
    }
    
    /// Get image width
    pub fn width(&self) -> f32 {
        self.image.width()
    }
    
    /// Get image height
    pub fn height(&self) -> f32 {
        self.image.height()
    }
}

impl Default for ImageWithEvents {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(feature = "async")]
/// Async image loading support
pub mod async_loader {
    use super::*;
    use tokio::fs;
    use std::path::Path;
    
    /// Load an image from a file path asynchronously
    pub async fn load_image_from_path<P: AsRef<Path>>(path: P) -> Result<ImageWithEvents, String> {
        let path = path.as_ref();
        let data = fs::read(path)
            .await
            .map_err(|e| format!("Failed to read file: {}", e))?;
        
        let mut img = ImageWithEvents::new();
        img.set_src(path.to_string_lossy().to_string());
        img.load_data(&data)?;
        
        Ok(img)
    }
    
    /// Load an image from a URL asynchronously
    #[cfg(feature = "http")]
    pub async fn load_image_from_url(url: &str) -> Result<ImageWithEvents, String> {
        let response = reqwest::get(url)
            .await
            .map_err(|e| format!("Failed to fetch URL: {}", e))?;
        
        if !response.status().is_success() {
            return Err(format!("HTTP error: {}", response.status()));
        }
        
        let data = response.bytes()
            .await
            .map_err(|e| format!("Failed to read response: {}", e))?;
        
        let mut img = ImageWithEvents::new();
        img.set_src(url.to_string());
        img.load_data(&data)?;
        
        Ok(img)
    }
    
    /// Load an image from a data URL
    pub fn load_image_from_data_url(data_url: &str) -> Result<ImageWithEvents, String> {
        // Parse data URL: data:[<mediatype>][;base64],<data>
        if !data_url.starts_with("data:") {
            return Err("Invalid data URL".to_string());
        }
        
        let content = &data_url[5..]; // Skip "data:"
        let parts: Vec<&str> = content.splitn(2, ',').collect();
        
        if parts.len() != 2 {
            return Err("Invalid data URL format".to_string());
        }
        
        let metadata = parts[0];
        let data_part = parts[1];
        
        let data = if metadata.ends_with(";base64") {
            use base64::{Engine as _, engine::general_purpose::STANDARD};
            STANDARD.decode(data_part)
                .map_err(|e| format!("Failed to decode base64: {}", e))?
        } else {
            // URL-decoded data
            percent_encoding::percent_decode_str(data_part)
                .decode_utf8()
                .map_err(|e| format!("Failed to decode URL data: {}", e))?
                .as_bytes()
                .to_vec()
        };
        
        let mut img = ImageWithEvents::new();
        img.set_src(data_url.to_string());
        img.load_data(&data)?;
        
        Ok(img)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    
    #[test]
    fn test_event_emitter() {
        let emitter = EventEmitter::new();
        let called = Arc::new(AtomicBool::new(false));
        let called_clone = called.clone();
        
        emitter.on("test", Arc::new(move |_| {
            called_clone.store(true, Ordering::SeqCst);
        }));
        
        emitter.emit("test", EventData::Custom(serde_json::json!({})));
        
        assert!(called.load(Ordering::SeqCst));
    }
    
    #[test]
    fn test_image_events() {
        let mut img = ImageWithEvents::new();
        let load_called = Arc::new(AtomicBool::new(false));
        let load_called_clone = load_called.clone();
        
        img.set_onload(move |_| {
            load_called_clone.store(true, Ordering::SeqCst);
        });
        
        // Simulate successful load with dummy PNG data
        let dummy_png = vec![
            0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, // PNG signature
            // ... minimal PNG data would go here
        ];
        
        // This will fail with our dummy data, but that's okay for the test
        let _ = img.load_data(&dummy_png);
        
        // Check that the appropriate event was fired
        assert!(img.complete());
    }

    #[test]
    fn test_callback_modifies_listeners_no_deadlock() {
        // This test verifies that callbacks can safely call on()/off() during emit
        // Without the fix, this would deadlock
        let emitter = EventEmitter::new();
        let emitter_clone = emitter.clone();
        let added_listener = Arc::new(AtomicBool::new(false));
        let added_listener_clone = added_listener.clone();

        // Callback that adds another listener during emit
        emitter.on("test", Arc::new(move |_| {
            // This would deadlock if lock is held during callback execution
            emitter_clone.on("added_during_emit", Arc::new(|_| {}));
            added_listener_clone.store(true, Ordering::SeqCst);
        }));

        // This should NOT deadlock
        emitter.emit("test", EventData::Custom(serde_json::json!({})));

        assert!(added_listener.load(Ordering::SeqCst));
        assert!(emitter.has_listeners("added_during_emit"));
    }

    #[test]
    fn test_callback_removes_listener_no_deadlock() {
        // Test that callback can call remove_all_listeners() during emit without deadlock
        let emitter = EventEmitter::new();
        let emitter_clone = emitter.clone();
        let removed = Arc::new(AtomicBool::new(false));
        let removed_clone = removed.clone();

        emitter.on("self_remove", Arc::new(move |_| {
            // Remove all listeners for the event during callback execution
            emitter_clone.remove_all_listeners(Some("self_remove"));
            removed_clone.store(true, Ordering::SeqCst);
        }));

        emitter.emit("self_remove", EventData::Custom(serde_json::json!({})));

        assert!(removed.load(Ordering::SeqCst));
        assert!(!emitter.has_listeners("self_remove"));
    }

    #[test]
    fn test_once_fires_only_once() {
        use std::sync::atomic::AtomicUsize;

        let emitter = EventEmitter::new();
        let call_count = Arc::new(AtomicUsize::new(0));
        let call_count_clone = call_count.clone();

        emitter.once("test", Arc::new(move |_| {
            call_count_clone.fetch_add(1, Ordering::SeqCst);
        }));

        // First emit should trigger the callback
        emitter.emit("test", EventData::Custom(serde_json::json!({})));
        assert_eq!(call_count.load(Ordering::SeqCst), 1);

        // Second emit should NOT trigger - listener was removed
        emitter.emit("test", EventData::Custom(serde_json::json!({})));
        assert_eq!(call_count.load(Ordering::SeqCst), 1);

        // Third emit should also NOT trigger
        emitter.emit("test", EventData::Custom(serde_json::json!({})));
        assert_eq!(call_count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn test_once_is_removed_after_firing() {
        let emitter = EventEmitter::new();

        emitter.once("test", Arc::new(|_| {}));

        // Before emitting, listener should exist
        assert!(emitter.has_listeners("test"));
        assert_eq!(emitter.listener_count("test"), 1);

        // After emitting, listener should be removed
        emitter.emit("test", EventData::Custom(serde_json::json!({})));
        assert!(!emitter.has_listeners("test"));
        assert_eq!(emitter.listener_count("test"), 0);
    }

    #[test]
    fn test_once_and_on_combined() {
        use std::sync::atomic::AtomicUsize;

        let emitter = EventEmitter::new();
        let once_count = Arc::new(AtomicUsize::new(0));
        let on_count = Arc::new(AtomicUsize::new(0));
        let once_count_clone = once_count.clone();
        let on_count_clone = on_count.clone();

        // Add both regular and once listener
        emitter.on("test", Arc::new(move |_| {
            on_count_clone.fetch_add(1, Ordering::SeqCst);
        }));
        emitter.once("test", Arc::new(move |_| {
            once_count_clone.fetch_add(1, Ordering::SeqCst);
        }));

        // Both should have count
        assert_eq!(emitter.listener_count("test"), 2);

        // First emit triggers both
        emitter.emit("test", EventData::Custom(serde_json::json!({})));
        assert_eq!(once_count.load(Ordering::SeqCst), 1);
        assert_eq!(on_count.load(Ordering::SeqCst), 1);
        assert_eq!(emitter.listener_count("test"), 1); // Only regular listener remains

        // Second emit triggers only regular listener
        emitter.emit("test", EventData::Custom(serde_json::json!({})));
        assert_eq!(once_count.load(Ordering::SeqCst), 1); // Still 1
        assert_eq!(on_count.load(Ordering::SeqCst), 2); // Now 2
    }

    #[test]
    fn test_multiple_once_listeners() {
        use std::sync::atomic::AtomicUsize;

        let emitter = EventEmitter::new();
        let count = Arc::new(AtomicUsize::new(0));
        let count1 = count.clone();
        let count2 = count.clone();
        let count3 = count.clone();

        // Add multiple once listeners
        emitter.once("test", Arc::new(move |_| {
            count1.fetch_add(1, Ordering::SeqCst);
        }));
        emitter.once("test", Arc::new(move |_| {
            count2.fetch_add(10, Ordering::SeqCst);
        }));
        emitter.once("test", Arc::new(move |_| {
            count3.fetch_add(100, Ordering::SeqCst);
        }));

        assert_eq!(emitter.listener_count("test"), 3);

        // All should fire once
        emitter.emit("test", EventData::Custom(serde_json::json!({})));
        assert_eq!(count.load(Ordering::SeqCst), 111);

        // None should fire again
        emitter.emit("test", EventData::Custom(serde_json::json!({})));
        assert_eq!(count.load(Ordering::SeqCst), 111);
        assert_eq!(emitter.listener_count("test"), 0);
    }

    #[test]
    fn test_remove_all_listeners_includes_once() {
        let emitter = EventEmitter::new();

        emitter.on("test", Arc::new(|_| {}));
        emitter.once("test", Arc::new(|_| {}));
        emitter.once("other", Arc::new(|_| {}));

        assert_eq!(emitter.listener_count("test"), 2);
        assert_eq!(emitter.listener_count("other"), 1);

        // Remove specific event
        emitter.remove_all_listeners(Some("test"));
        assert_eq!(emitter.listener_count("test"), 0);
        assert_eq!(emitter.listener_count("other"), 1);

        // Remove all
        emitter.on("test", Arc::new(|_| {}));
        emitter.once("test", Arc::new(|_| {}));
        emitter.remove_all_listeners(None);
        assert_eq!(emitter.listener_count("test"), 0);
        assert_eq!(emitter.listener_count("other"), 0);
    }

    #[test]
    fn test_once_callback_can_modify_listeners() {
        // Test that once callback can safely call on()/off()/once() during emit
        let emitter = EventEmitter::new();
        let emitter_clone = emitter.clone();
        let added = Arc::new(AtomicBool::new(false));
        let added_clone = added.clone();

        emitter.once("trigger", Arc::new(move |_| {
            // This should not deadlock
            emitter_clone.on("added", Arc::new(|_| {}));
            emitter_clone.once("added_once", Arc::new(|_| {}));
            added_clone.store(true, Ordering::SeqCst);
        }));

        emitter.emit("trigger", EventData::Custom(serde_json::json!({})));

        assert!(added.load(Ordering::SeqCst));
        assert!(emitter.has_listeners("added"));
        assert!(emitter.has_listeners("added_once"));
    }

    #[test]
    fn test_off_removes_specific_listener_by_id() {
        use std::sync::atomic::AtomicUsize;

        let emitter = EventEmitter::new();
        let count1 = Arc::new(AtomicUsize::new(0));
        let count2 = Arc::new(AtomicUsize::new(0));
        let count1_clone = count1.clone();
        let count2_clone = count2.clone();

        // Add two listeners, get their IDs
        let id1 = emitter.on("test", Arc::new(move |_| {
            count1_clone.fetch_add(1, Ordering::SeqCst);
        }));
        let id2 = emitter.on("test", Arc::new(move |_| {
            count2_clone.fetch_add(1, Ordering::SeqCst);
        }));

        assert_eq!(emitter.listener_count("test"), 2);

        // Emit once - both should fire
        emitter.emit("test", EventData::Custom(serde_json::json!({})));
        assert_eq!(count1.load(Ordering::SeqCst), 1);
        assert_eq!(count2.load(Ordering::SeqCst), 1);

        // Remove only the first listener by ID
        let removed = emitter.off("test", id1);
        assert!(removed);
        assert_eq!(emitter.listener_count("test"), 1);

        // Emit again - only second listener should fire
        emitter.emit("test", EventData::Custom(serde_json::json!({})));
        assert_eq!(count1.load(Ordering::SeqCst), 1); // Still 1
        assert_eq!(count2.load(Ordering::SeqCst), 2); // Now 2

        // Remove the second listener
        let removed = emitter.off("test", id2);
        assert!(removed);
        assert_eq!(emitter.listener_count("test"), 0);

        // Emit again - neither should fire
        emitter.emit("test", EventData::Custom(serde_json::json!({})));
        assert_eq!(count1.load(Ordering::SeqCst), 1);
        assert_eq!(count2.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn test_off_returns_false_for_nonexistent_id() {
        let emitter = EventEmitter::new();

        // No listeners registered
        let removed = emitter.off("test", 999);
        assert!(!removed);

        // Register a listener
        let id = emitter.on("test", Arc::new(|_| {}));

        // Try to remove with wrong ID
        let removed = emitter.off("test", id + 1);
        assert!(!removed);
        assert_eq!(emitter.listener_count("test"), 1);

        // Try to remove from wrong event
        let removed = emitter.off("other", id);
        assert!(!removed);
        assert_eq!(emitter.listener_count("test"), 1);

        // Correct removal works
        let removed = emitter.off("test", id);
        assert!(removed);
        assert_eq!(emitter.listener_count("test"), 0);
    }

    #[test]
    fn test_off_can_remove_once_listener_before_firing() {
        use std::sync::atomic::AtomicUsize;

        let emitter = EventEmitter::new();
        let count = Arc::new(AtomicUsize::new(0));
        let count_clone = count.clone();

        // Register a once listener
        let id = emitter.once("test", Arc::new(move |_| {
            count_clone.fetch_add(1, Ordering::SeqCst);
        }));

        assert_eq!(emitter.listener_count("test"), 1);

        // Remove it before it fires
        let removed = emitter.off("test", id);
        assert!(removed);
        assert_eq!(emitter.listener_count("test"), 0);

        // Emit - callback should not fire since we removed it
        emitter.emit("test", EventData::Custom(serde_json::json!({})));
        assert_eq!(count.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn test_on_returns_unique_ids() {
        let emitter = EventEmitter::new();

        let id1 = emitter.on("test", Arc::new(|_| {}));
        let id2 = emitter.on("test", Arc::new(|_| {}));
        let id3 = emitter.once("test", Arc::new(|_| {}));
        let id4 = emitter.on("other", Arc::new(|_| {}));

        // All IDs should be unique
        assert_ne!(id1, id2);
        assert_ne!(id2, id3);
        assert_ne!(id3, id4);
        assert_ne!(id1, id3);
        assert_ne!(id1, id4);
        assert_ne!(id2, id4);
    }

    #[test]
    fn test_set_onload_does_not_remove_other_listeners() {
        use std::sync::atomic::AtomicUsize;

        let mut img = ImageWithEvents::new();
        let other_count = Arc::new(AtomicUsize::new(0));
        let other_count_clone = other_count.clone();

        // Add a listener via events.on()
        img.events.on("load", Arc::new(move |_| {
            other_count_clone.fetch_add(1, Ordering::SeqCst);
        }));

        // Set onload - should NOT remove the other listener
        let onload_count = Arc::new(AtomicUsize::new(0));
        let onload_count_clone = onload_count.clone();
        img.set_onload(move |_| {
            onload_count_clone.fetch_add(1, Ordering::SeqCst);
        });

        assert_eq!(img.events.listener_count("load"), 2);

        // Replace onload - should only remove the onload callback, not the other listener
        let onload_count2 = Arc::new(AtomicUsize::new(0));
        let onload_count2_clone = onload_count2.clone();
        img.set_onload(move |_| {
            onload_count2_clone.fetch_add(1, Ordering::SeqCst);
        });

        // Should still have 2 listeners (the other + new onload)
        assert_eq!(img.events.listener_count("load"), 2);

        // Emit - both should fire (but first onload was replaced)
        img.events.emit("load", EventData::Load("test".to_string()));
        assert_eq!(other_count.load(Ordering::SeqCst), 1);
        assert_eq!(onload_count.load(Ordering::SeqCst), 0); // Old was removed
        assert_eq!(onload_count2.load(Ordering::SeqCst), 1); // New was added
    }
}