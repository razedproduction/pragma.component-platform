//! The pure-Rust platform layer of the pragma engine: windows, the OS event loop, DPI and scale
//! factors, `raw-window-handle` handles for pragma_rhi's surfaces, cursor grab, focus and
//! minimize, the per-user data directory — on Windows (Win32) and Linux (Wayland and X11).
//!
//! It turns OS events into plain data and does nothing else: no rendering, no input mapping,
//! no game loop.
//!
//! - [`Platform`] (feature `winit`, on by default): the OS backend. One per process, created
//!   on the main thread.
//! - [`ScriptedPlatform`] (feature `scripted`): the headless backend with the same API, for
//!   tests and CI without a display.
//! - [`PlatformBackend`]: the API both implement; write the runner against it.
//!
//! # The loop
//!
//! The host owns the loop (DECISIONS #4): once per frame it calls
//! [`pump`](PlatformBackend::pump), which runs one iteration of the OS loop, waits at most the
//! given timeout and returns the pending [`PlatformEvent`]s. Nothing blocks indefinitely and
//! no thread is hidden; a [`Waker`] cuts the wait short from another thread.
//!
//! ```no_run
//! use std::time::Duration;
//! use pragma_platform::prelude::*;
//! use pragma_platform::{Platform, PlatformConfig};
//!
//! let mut platform = Platform::new(&PlatformConfig::default())?;   // main thread only
//! let window = platform.create_window(&WindowConfig::new("pragma"))?;
//! let handles = platform.window_handles(window)?;                  // -> pragma_rhi surface
//! # drop(handles);
//! loop {
//!     let events = platform.pump(Duration::from_millis(16))?;      // non-blocking, data only
//!     for event in events.iter() {
//!         match event {
//!             PlatformEvent::CloseRequested { .. } => return Ok(()),
//!             PlatformEvent::Resized { size, .. } => { /* surface.resize(*size) */ let _ = size; }
//!             PlatformEvent::Minimized { .. } => { /* stop rendering */ }
//!             _ => {}
//!         }
//!     }
//!     // the engine's frame
//! }
//! # Ok::<(), pragma_platform::PlatformError>(())
//! ```
//!
//! # Testing without a display
//!
//! ```
//! # #[cfg(feature = "scripted")] {
//! use std::time::Duration;
//! use pragma_platform::prelude::*;
//! use pragma_platform::ScriptedPlatform;
//!
//! /// The code under test: generic over the backend.
//! fn frame(platform: &mut impl PlatformBackend) -> PlatformResult<bool> {
//!     let events = platform.pump(Duration::ZERO)?;
//!     Ok(events.iter().any(|e| matches!(e, PlatformEvent::CloseRequested { .. })))
//! }
//!
//! let mut platform = ScriptedPlatform::new();
//! let window = platform.create_window(&WindowConfig::new("test"))?;
//! assert!(!frame(&mut platform)?);
//! platform.request_close(window)?;
//! assert!(frame(&mut platform)?);
//! # }
//! # Ok::<(), pragma_platform::PlatformError>(())
//! ```

#![forbid(unsafe_code)]

pub use pragma_platform_core::*;

/// The OS platform: the winit backend (DECISIONS #3). See
/// [`WinitPlatform`](pragma_platform_winit::WinitPlatform).
#[cfg(feature = "winit")]
pub use pragma_platform_winit::WinitPlatform as Platform;

/// The headless platform for tests (DECISIONS #8).
#[cfg(feature = "scripted")]
pub use pragma_platform_test::ScriptedPlatform;

/// The traits and types a frame loop needs.
///
/// ```
/// use pragma_platform::prelude::*;
///
/// let config = WindowConfig::new("pragma").with_inner_size(LogicalSize::new(800.0, 600.0));
/// assert!(config.validate().is_ok());
/// ```
pub mod prelude {
    pub use pragma_platform_core::{
        CursorGrab, LogicalSize, PhysicalSize, PlatformBackend, PlatformError, PlatformEvent,
        PlatformEvents, PlatformResult, WindowConfig, WindowId,
    };
}
