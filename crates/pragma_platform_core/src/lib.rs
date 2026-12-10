//! The data of the pragma platform layer: window ids, [`PlatformEvent`]s, configs,
//! [`PlatformError`], [`WindowHandles`] for GPU surfaces, the per-user [`data_dir`] and the
//! [`PlatformBackend`] trait the backends implement.
//!
//! This crate opens no windows: the winit backend (`pragma_platform_winit`) and the headless
//! scripted backend (`pragma_platform_test`) do, behind the same trait. Applications use the
//! `pragma_platform` facade.
//!
//! ```
//! use pragma_platform_core::{PhysicalSize, PlatformEvent, PlatformEvents, Timestamp, WindowId};
//!
//! // Events are plain data: they can be built, compared, stored and replayed.
//! let window = WindowId::from_raw(1);
//! let mut events = PlatformEvents::new();
//! let size = PhysicalSize::new(640, 480);
//! events.push(Timestamp::ZERO, PlatformEvent::Resized { window, size });
//! assert_eq!(events.for_window(window).count(), 1);
//! ```

#![forbid(unsafe_code)]

mod backend;
mod config;
mod data_dir;
mod error;
mod event;
mod geometry;
mod handles;
mod keyboard;
mod waker;

pub use backend::{PlatformBackend, run_frames};
pub use config::{
    CursorGrab, LinuxBackend, PlatformConfig, WindowConfig, WindowInfo, validate_size,
};
pub use data_dir::{DataDirConvention, create_data_dir, data_dir, data_dir_in, validate_app_id};
pub use error::{PlatformError, PlatformResult};
pub use event::{MouseButton, PlatformEvent, PlatformEvents, ScrollDelta, TimedEvent, Timestamp};
pub use geometry::{LogicalSize, PhysicalPosition, PhysicalSize, WindowId};
pub use handles::{HandleSource, WindowHandles};
pub use keyboard::{
    ButtonState, KeyCode, KeyEvent, LogicalKey, Modifiers, NamedKey, NativeKeyCode, PhysicalKey,
};
pub use waker::Waker;

/// The `raw-window-handle` crate the handles implement (0.6), for consumers that need its
/// traits without a direct dependency.
pub use raw_window_handle;
