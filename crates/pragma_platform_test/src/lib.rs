//! [`ScriptedPlatform`]: the headless backend of the pragma platform layer (DECISIONS #8).
//!
//! It implements the same [`PlatformBackend`] API as the winit backend, with windows that
//! exist only in memory: tests create windows, inject what the user and the OS would do
//! (resize, close, focus, keys, the mouse) and check what the code under test makes of the
//! events. No display, no main thread, any number of platforms per process; time is a
//! simulated clock, so event streams are deterministic.
//!
//! Its [`WindowHandles`] are null: pragma_rhi's null surface stands in for the window's
//! swapchain.
//!
//! ```
//! use std::time::Duration;
//! use pragma_platform_core::{PhysicalSize, PlatformBackend, PlatformEvent, WindowConfig};
//! use pragma_platform_test::ScriptedPlatform;
//!
//! let mut platform = ScriptedPlatform::new();
//! let window = platform.create_window(&WindowConfig::new("test"))?;
//! platform.pump(Duration::ZERO)?; // the initial Resized
//!
//! // What the user does:
//! platform.resize(window, PhysicalSize::new(800, 600))?;
//! platform.request_close(window)?;
//!
//! // What the code under test sees:
//! let events = platform.pump(Duration::from_millis(16))?;
//! assert_eq!(
//!     events.iter().cloned().collect::<Vec<_>>(),
//!     [
//!         PlatformEvent::Resized { window, size: PhysicalSize::new(800, 600) },
//!         PlatformEvent::CloseRequested { window },
//!     ]
//! );
//! # Ok::<(), pragma_platform_core::PlatformError>(())
//! ```

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

pub use pragma_platform_core;
use pragma_platform_core::{
    ButtonState, CursorGrab, KeyEvent, LogicalSize, Modifiers, MouseButton, PhysicalPosition,
    PhysicalSize, PlatformBackend, PlatformError, PlatformEvent, PlatformEvents, PlatformResult,
    ScrollDelta, TimedEvent, Timestamp, Waker, WindowConfig, WindowHandles, WindowId, WindowInfo,
    validate_size,
};

/// A headless platform for tests: the [`PlatformBackend`] API over in-memory windows, plus
/// methods that script what the user and the OS do. See the [crate docs](crate).
///
/// Script methods change the window's state the way the OS would and queue the events the
/// winit backend would deliver; [`push_event`](ScriptedPlatform::push_event) queues any event
/// verbatim, for testing how consumers handle odd streams.
#[derive(Debug)]
pub struct ScriptedPlatform {
    windows: BTreeMap<WindowId, WindowInfo>,
    next_id: u64,
    queue: Vec<TimedEvent>,
    clock: Duration,
    wakes: Arc<AtomicUsize>,
    scale_factor: f64,
    locked_grab_supported: bool,
    next_creation_failure: Option<String>,
    pumps: u64,
}

impl Default for ScriptedPlatform {
    fn default() -> Self {
        Self::new()
    }
}

impl ScriptedPlatform {
    /// A platform without windows, on a display with scale factor 1, whose OS can lock the
    /// cursor.
    #[must_use]
    pub fn new() -> Self {
        Self {
            windows: BTreeMap::new(),
            next_id: 1,
            queue: Vec::new(),
            clock: Duration::ZERO,
            wakes: Arc::new(AtomicUsize::new(0)),
            scale_factor: 1.0,
            locked_grab_supported: true,
            next_creation_failure: None,
            pumps: 0,
        }
    }

    /// Sets the scale factor new windows open with (a 200% display: 2.0). Non-finite or
    /// non-positive values are rejected.
    ///
    /// # Errors
    ///
    /// [`PlatformError::InvalidConfig`].
    ///
    /// ```
    /// use pragma_platform_core::{PhysicalSize, PlatformBackend, WindowConfig};
    /// use pragma_platform_test::ScriptedPlatform;
    ///
    /// let mut platform = ScriptedPlatform::new().with_scale_factor(2.0)?;
    /// let window = platform.create_window(&WindowConfig::new("hi-dpi"))?;
    /// assert_eq!(platform.window_info(window)?.inner_size, PhysicalSize::new(2560, 1440));
    /// # Ok::<(), pragma_platform_core::PlatformError>(())
    /// ```
    pub fn with_scale_factor(mut self, scale_factor: f64) -> PlatformResult<Self> {
        check_scale(scale_factor)?;
        self.scale_factor = scale_factor;
        Ok(self)
    }

    /// Sets whether the simulated OS can lock the cursor; when it cannot (as on Windows and
    /// X11), [`CursorGrab::Locked`] falls back to [`CursorGrab::Confined`].
    #[must_use]
    pub fn with_locked_grab_supported(mut self, supported: bool) -> Self {
        self.locked_grab_supported = supported;
        self
    }

    /// Makes the next [`create_window`](PlatformBackend::create_window) fail with
    /// [`PlatformError::WindowCreation`] and `reason`, as an OS out of resources would.
    ///
    /// ```
    /// use pragma_platform_core::{PlatformBackend, WindowConfig};
    /// use pragma_platform_test::ScriptedPlatform;
    ///
    /// let mut platform = ScriptedPlatform::new();
    /// platform.fail_next_window_creation("no more windows");
    /// let err = platform.create_window(&WindowConfig::default()).unwrap_err();
    /// assert_eq!(err.code(), "platform.window_creation");
    /// assert!(platform.create_window(&WindowConfig::default()).is_ok());
    /// ```
    pub fn fail_next_window_creation(&mut self, reason: impl Into<String>) {
        self.next_creation_failure = Some(reason.into());
    }

    /// The simulated time since the platform was created.
    #[must_use]
    pub fn now(&self) -> Timestamp {
        Timestamp::from_duration(self.clock)
    }

    /// Moves the simulated clock forward (an idle [`pump`](PlatformBackend::pump) also moves it
    /// by its timeout).
    pub fn advance(&mut self, by: Duration) {
        self.clock = self.clock.saturating_add(by);
    }

    /// How many times [`pump`](PlatformBackend::pump) was called.
    #[must_use]
    pub fn pump_count(&self) -> u64 {
        self.pumps
    }

    /// The number of events queued for the next pump.
    #[must_use]
    pub fn pending_events(&self) -> usize {
        self.queue.len()
    }

    /// Queues `event` verbatim, without checking its window or changing any state.
    ///
    /// ```
    /// use std::time::Duration;
    /// use pragma_platform_core::{PlatformBackend, PlatformEvent};
    /// use pragma_platform_test::ScriptedPlatform;
    ///
    /// let mut platform = ScriptedPlatform::new();
    /// platform.push_event(PlatformEvent::RawMouseMotion { dx: 3.0, dy: -1.0 });
    /// assert_eq!(platform.pump(Duration::ZERO)?.len(), 1);
    /// # Ok::<(), pragma_platform_core::PlatformError>(())
    /// ```
    pub fn push_event(&mut self, event: PlatformEvent) {
        let time = self.now();
        self.queue.push(TimedEvent { time, event });
    }

    /// The user clicked the close button.
    ///
    /// # Errors
    ///
    /// [`PlatformError::UnknownWindow`].
    pub fn request_close(&mut self, window: WindowId) -> PlatformResult<()> {
        self.info(window)?;
        self.push_event(PlatformEvent::CloseRequested { window });
        Ok(())
    }

    /// The user (or the window manager) resized the client area to `size` physical pixels. An
    /// empty size minimizes the window, as Windows reports minimizing.
    ///
    /// # Errors
    ///
    /// [`PlatformError::UnknownWindow`].
    pub fn resize(&mut self, window: WindowId, size: PhysicalSize) -> PlatformResult<()> {
        if size.is_empty() {
            return self.set_minimized_state(window, true);
        }
        let info = self.info_mut(window)?;
        if info.inner_size == size {
            return Ok(());
        }
        info.inner_size = size;
        self.push_event(PlatformEvent::Resized { window, size });
        Ok(())
    }

    /// The window moved to a display with `scale_factor`: queues
    /// [`ScaleFactorChanged`](PlatformEvent::ScaleFactorChanged) and, when the physical size
    /// changes (the logical size is kept), [`Resized`](PlatformEvent::Resized).
    ///
    /// # Errors
    ///
    /// [`PlatformError::UnknownWindow`], [`PlatformError::InvalidConfig`] for a non-finite or
    /// non-positive factor.
    ///
    /// ```
    /// use std::time::Duration;
    /// use pragma_platform_core::{PhysicalSize, PlatformBackend, PlatformEvent, WindowConfig};
    /// use pragma_platform_test::ScriptedPlatform;
    ///
    /// let mut platform = ScriptedPlatform::new();
    /// let window = platform.create_window(&WindowConfig::new("dpi"))?;
    /// platform.pump(Duration::ZERO)?;
    /// platform.set_scale_factor(window, 1.5)?;
    /// let events: Vec<_> = platform.pump(Duration::ZERO)?.iter().cloned().collect();
    /// assert_eq!(events, [
    ///     PlatformEvent::ScaleFactorChanged { window, scale_factor: 1.5 },
    ///     PlatformEvent::Resized { window, size: PhysicalSize::new(1920, 1080) },
    /// ]);
    /// # Ok::<(), pragma_platform_core::PlatformError>(())
    /// ```
    pub fn set_scale_factor(&mut self, window: WindowId, scale_factor: f64) -> PlatformResult<()> {
        check_scale(scale_factor)?;
        let info = self.info_mut(window)?;
        if info.scale_factor == scale_factor {
            return Ok(());
        }
        let logical = info.logical_size();
        info.scale_factor = scale_factor;
        let size = logical.to_physical(scale_factor);
        let resized = info.inner_size != size;
        info.inner_size = size;
        self.push_event(PlatformEvent::ScaleFactorChanged {
            window,
            scale_factor,
        });
        if resized {
            self.push_event(PlatformEvent::Resized { window, size });
        }
        Ok(())
    }

    /// The window gained or lost the keyboard focus; gaining it takes it from the other
    /// windows.
    ///
    /// # Errors
    ///
    /// [`PlatformError::UnknownWindow`].
    pub fn set_focus(&mut self, window: WindowId, focused: bool) -> PlatformResult<()> {
        self.info(window)?;
        if focused {
            let others: Vec<_> = self
                .windows
                .iter()
                .filter(|(id, info)| **id != window && info.focused)
                .map(|(id, _)| *id)
                .collect();
            for other in others {
                self.set_focus_state(other, false)?;
            }
        }
        self.set_focus_state(window, focused)
    }

    /// The user minimized the window (no-op when it already is).
    ///
    /// # Errors
    ///
    /// [`PlatformError::UnknownWindow`].
    pub fn minimize(&mut self, window: WindowId) -> PlatformResult<()> {
        self.set_minimized_state(window, true)
    }

    /// The user restored the window from the taskbar (no-op when it is not minimized).
    ///
    /// # Errors
    ///
    /// [`PlatformError::UnknownWindow`].
    pub fn restore(&mut self, window: WindowId) -> PlatformResult<()> {
        self.set_minimized_state(window, false)
    }

    /// Other windows fully covered the window, or uncovered it.
    ///
    /// # Errors
    ///
    /// [`PlatformError::UnknownWindow`].
    pub fn occlude(&mut self, window: WindowId, occluded: bool) -> PlatformResult<()> {
        let info = self.info_mut(window)?;
        if info.occluded == occluded {
            return Ok(());
        }
        info.occluded = occluded;
        self.push_event(PlatformEvent::Occluded { window, occluded });
        Ok(())
    }

    /// A key went down or up in the window.
    ///
    /// # Errors
    ///
    /// [`PlatformError::UnknownWindow`].
    pub fn key(&mut self, window: WindowId, event: KeyEvent) -> PlatformResult<()> {
        self.window_event(window, PlatformEvent::Key { window, event })
    }

    /// The held modifiers changed.
    ///
    /// # Errors
    ///
    /// [`PlatformError::UnknownWindow`].
    pub fn modifiers(&mut self, window: WindowId, modifiers: Modifiers) -> PlatformResult<()> {
        self.window_event(
            window,
            PlatformEvent::ModifiersChanged { window, modifiers },
        )
    }

    /// Text was typed into the window.
    ///
    /// # Errors
    ///
    /// [`PlatformError::UnknownWindow`].
    pub fn text(&mut self, window: WindowId, text: &str) -> PlatformResult<()> {
        let text = text.to_owned();
        self.window_event(window, PlatformEvent::TextInput { window, text })
    }

    /// Hovers one file over an open window.
    ///
    /// ```
    /// use pragma_platform_core::{PlatformBackend, WindowConfig};
    /// use pragma_platform_test::ScriptedPlatform;
    /// let mut platform = ScriptedPlatform::new();
    /// let window = platform.create_window(&WindowConfig::new("editor"))?;
    /// platform.hover_file(window, "scene.glb")?;
    /// platform.cancel_file_hover(window)?;
    /// platform.drop_file(window, "other.glb")?;
    /// # Ok::<(), pragma_platform_core::PlatformError>(())
    /// ```
    pub fn hover_file(
        &mut self,
        window: WindowId,
        path: impl Into<std::path::PathBuf>,
    ) -> PlatformResult<()> {
        self.window_event(
            window,
            PlatformEvent::FileHovered {
                window,
                path: path.into(),
            },
        )
    }

    /// Drops one file on an open window, with or without a preceding hover.
    pub fn drop_file(
        &mut self,
        window: WindowId,
        path: impl Into<std::path::PathBuf>,
    ) -> PlatformResult<()> {
        self.window_event(
            window,
            PlatformEvent::FileDropped {
                window,
                path: path.into(),
            },
        )
    }

    /// Cancels the entire file hover for an open window.
    pub fn cancel_file_hover(&mut self, window: WindowId) -> PlatformResult<()> {
        self.window_event(window, PlatformEvent::FileHoverCancelled { window })
    }

    /// A mouse button went down or up over the window.
    ///
    /// # Errors
    ///
    /// [`PlatformError::UnknownWindow`].
    pub fn mouse_button(
        &mut self,
        window: WindowId,
        button: MouseButton,
        state: ButtonState,
    ) -> PlatformResult<()> {
        self.window_event(
            window,
            PlatformEvent::MouseButton {
                window,
                button,
                state,
            },
        )
    }

    /// The cursor moved to `position` over the window.
    ///
    /// # Errors
    ///
    /// [`PlatformError::UnknownWindow`].
    pub fn cursor_moved(
        &mut self,
        window: WindowId,
        position: PhysicalPosition,
    ) -> PlatformResult<()> {
        self.window_event(window, PlatformEvent::CursorMoved { window, position })
    }

    /// The cursor entered (`true`) or left the window.
    ///
    /// # Errors
    ///
    /// [`PlatformError::UnknownWindow`].
    pub fn cursor_inside(&mut self, window: WindowId, inside: bool) -> PlatformResult<()> {
        let event = if inside {
            PlatformEvent::CursorEntered { window }
        } else {
            PlatformEvent::CursorLeft { window }
        };
        self.window_event(window, event)
    }

    /// The wheel or touchpad scrolled over the window.
    ///
    /// # Errors
    ///
    /// [`PlatformError::UnknownWindow`].
    pub fn wheel(&mut self, window: WindowId, delta: ScrollDelta) -> PlatformResult<()> {
        self.window_event(window, PlatformEvent::MouseWheel { window, delta })
    }

    /// Raw mouse motion (the fly camera's input).
    pub fn raw_mouse_motion(&mut self, dx: f64, dy: f64) {
        self.push_event(PlatformEvent::RawMouseMotion { dx, dy });
    }

    fn window_event(&mut self, window: WindowId, event: PlatformEvent) -> PlatformResult<()> {
        self.info(window)?;
        self.push_event(event);
        Ok(())
    }

    fn info(&self, window: WindowId) -> PlatformResult<&WindowInfo> {
        self.windows
            .get(&window)
            .ok_or(PlatformError::UnknownWindow(window))
    }

    fn info_mut(&mut self, window: WindowId) -> PlatformResult<&mut WindowInfo> {
        self.windows
            .get_mut(&window)
            .ok_or(PlatformError::UnknownWindow(window))
    }

    fn set_focus_state(&mut self, window: WindowId, focused: bool) -> PlatformResult<()> {
        let info = self.info_mut(window)?;
        if info.focused == focused {
            return Ok(());
        }
        info.focused = focused;
        self.push_event(PlatformEvent::Focused { window, focused });
        Ok(())
    }

    fn set_minimized_state(&mut self, window: WindowId, minimized: bool) -> PlatformResult<()> {
        let info = self.info_mut(window)?;
        if info.minimized == minimized {
            return Ok(());
        }
        info.minimized = minimized;
        let event = if minimized {
            PlatformEvent::Minimized { window }
        } else {
            PlatformEvent::Restored { window }
        };
        self.push_event(event);
        Ok(())
    }
}

impl PlatformBackend for ScriptedPlatform {
    fn create_window(&mut self, config: &WindowConfig) -> PlatformResult<WindowId> {
        config.validate()?;
        if let Some(reason) = self.next_creation_failure.take() {
            return Err(PlatformError::WindowCreation { reason });
        }
        let window = WindowId::from_raw(self.next_id);
        self.next_id = self.next_id.saturating_add(1);
        let size = config.inner_size.to_physical(self.scale_factor);
        let mut info = WindowInfo::new(size, self.scale_factor);
        info.title.clone_from(&config.title);
        info.visible = config.visible;
        self.windows.insert(window, info);
        self.push_event(PlatformEvent::Resized { window, size });
        Ok(window)
    }

    fn close_window(&mut self, window: WindowId) -> PlatformResult<()> {
        self.windows
            .remove(&window)
            .ok_or(PlatformError::UnknownWindow(window))?;
        self.queue
            .retain(|timed| timed.event.window() != Some(window));
        Ok(())
    }

    fn windows(&self) -> Vec<WindowId> {
        self.windows.keys().copied().collect()
    }

    fn window_info(&self, window: WindowId) -> PlatformResult<WindowInfo> {
        self.info(window).cloned()
    }

    fn set_title(&mut self, window: WindowId, title: &str) -> PlatformResult<()> {
        title.clone_into(&mut self.info_mut(window)?.title);
        Ok(())
    }

    fn request_inner_size(&mut self, window: WindowId, size: LogicalSize) -> PlatformResult<()> {
        validate_size("size", size)?;
        let scale = self.info(window)?.scale_factor;
        self.resize(window, size.to_physical(scale))
    }

    fn set_minimized(&mut self, window: WindowId, minimized: bool) -> PlatformResult<()> {
        self.set_minimized_state(window, minimized)
    }

    fn set_visible(&mut self, window: WindowId, visible: bool) -> PlatformResult<()> {
        self.info_mut(window)?.visible = visible;
        Ok(())
    }

    fn focus_window(&mut self, window: WindowId) -> PlatformResult<()> {
        self.set_focus(window, true)
    }

    fn set_cursor_visible(&mut self, window: WindowId, visible: bool) -> PlatformResult<()> {
        self.info_mut(window)?.cursor_visible = visible;
        Ok(())
    }

    fn set_cursor_grab(
        &mut self,
        window: WindowId,
        grab: CursorGrab,
    ) -> PlatformResult<CursorGrab> {
        let locked_supported = self.locked_grab_supported;
        let info = self.info_mut(window)?;
        let applied = match grab {
            CursorGrab::Locked if !locked_supported => CursorGrab::Confined,
            other => other,
        };
        info.cursor_grab = applied;
        Ok(applied)
    }

    fn window_handles(&self, window: WindowId) -> PlatformResult<WindowHandles> {
        self.info(window)?;
        Ok(WindowHandles::null(window))
    }

    fn pump(&mut self, timeout: Duration) -> PlatformResult<PlatformEvents> {
        self.pumps = self.pumps.saturating_add(1);
        if self.wakes.swap(0, Ordering::AcqRel) > 0 {
            self.push_event(PlatformEvent::WakeRequested);
        }
        if self.queue.is_empty() {
            // Nothing happened: the OS loop would have waited the whole timeout.
            self.advance(timeout);
        }
        let mut events = PlatformEvents::new();
        events.extend(self.queue.drain(..));
        Ok(events)
    }

    fn waker(&self) -> Waker {
        let wakes = Arc::downgrade(&self.wakes);
        Waker::new(move || {
            let wakes = wakes.upgrade().ok_or(PlatformError::EventLoopClosed)?;
            wakes.fetch_add(1, Ordering::AcqRel);
            Ok(())
        })
    }
}

fn check_scale(scale_factor: f64) -> PlatformResult<()> {
    if scale_factor.is_finite() && scale_factor > 0.0 {
        Ok(())
    } else {
        Err(PlatformError::InvalidConfig {
            reason: format!("scale factor {scale_factor} must be finite and positive"),
        })
    }
}

#[cfg(test)]
mod tests;
