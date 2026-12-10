//! [`PlatformConfig`] and [`WindowConfig`]: what the host asks of the platform and its windows.

use crate::{LogicalSize, PhysicalSize, PlatformError, PlatformResult};

/// Which window system the platform uses on Linux. Ignored on Windows.
///
/// ```
/// use pragma_platform_core::LinuxBackend;
///
/// assert_eq!(LinuxBackend::default(), LinuxBackend::Auto);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum LinuxBackend {
    /// Wayland when `WAYLAND_DISPLAY` is set, X11 otherwise.
    #[default]
    Auto,
    /// X11 only (also under XWayland).
    X11,
    /// Wayland only.
    Wayland,
}

/// The configuration of a platform.
///
/// ```
/// use pragma_platform_core::{LinuxBackend, PlatformConfig};
///
/// let config = PlatformConfig::default()
///     .with_app_id("pragma-editor")
///     .with_linux_backend(LinuxBackend::X11);
/// assert_eq!(config.app_id.as_deref(), Some("pragma-editor"));
/// assert!(!config.any_thread);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct PlatformConfig {
    /// The application id the window system groups windows by (the Wayland `app_id`, the X11
    /// `WM_CLASS`, the Win32 window class name). `None` leaves the backend's default. It must
    /// be a plain name ([`validate_app_id`](crate::validate_app_id)), so it can also name the
    /// [`data_dir`](crate::data_dir).
    pub app_id: Option<String>,
    /// Allow creating the platform outside the main thread (Windows and Linux allow it; the
    /// headless window tests use it). Off by default: on the main thread only, as the OS event
    /// loops expect.
    pub any_thread: bool,
    /// The window system on Linux.
    pub linux_backend: LinuxBackend,
}

impl PlatformConfig {
    /// Sets the application id.
    #[must_use]
    pub fn with_app_id(mut self, app_id: impl Into<String>) -> Self {
        self.app_id = Some(app_id.into());
        self
    }

    /// Allows (or forbids) creating the platform outside the main thread.
    #[must_use]
    pub fn with_any_thread(mut self, any_thread: bool) -> Self {
        self.any_thread = any_thread;
        self
    }

    /// Sets the window system on Linux.
    #[must_use]
    pub fn with_linux_backend(mut self, backend: LinuxBackend) -> Self {
        self.linux_backend = backend;
        self
    }
}

/// The configuration of a window: title, size in logical pixels, whether it is resizable,
/// decorated and visible.
///
/// ```
/// use pragma_platform_core::{LogicalSize, WindowConfig};
///
/// let config = WindowConfig::new("pragma")
///     .with_inner_size(LogicalSize::new(1280.0, 720.0))
///     .with_resizable(false);
/// assert_eq!(config.title, "pragma");
/// assert!(config.validate().is_ok());
/// assert!(WindowConfig::new("x").with_inner_size(LogicalSize::new(0.0, 1.0)).validate().is_err());
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct WindowConfig {
    /// The title.
    pub title: String,
    /// The size of the client area in logical pixels.
    pub inner_size: LogicalSize,
    /// The smallest size the user can resize the client area to; `None` for the OS minimum.
    pub min_inner_size: Option<LogicalSize>,
    /// Whether the user can resize the window.
    pub resizable: bool,
    /// Whether the window has the OS title bar and borders.
    pub decorations: bool,
    /// Whether the window is shown when created. A hidden window can be shown later
    /// ([`PlatformBackend::set_visible`](crate::PlatformBackend::set_visible)).
    pub visible: bool,
}

impl WindowConfig {
    /// The default size of a window: 1280 × 720 logical pixels.
    pub const DEFAULT_SIZE: LogicalSize = LogicalSize::new(1280.0, 720.0);

    /// The largest side, in logical pixels, a config may ask for.
    pub const MAX_SIDE: f64 = 32_768.0;

    /// A resizable, decorated, visible window of [`WindowConfig::DEFAULT_SIZE`] titled `title`.
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            inner_size: Self::DEFAULT_SIZE,
            min_inner_size: None,
            resizable: true,
            decorations: true,
            visible: true,
        }
    }

    /// Sets the size of the client area.
    #[must_use]
    pub fn with_inner_size(mut self, size: LogicalSize) -> Self {
        self.inner_size = size;
        self
    }

    /// Sets the smallest size of the client area.
    #[must_use]
    pub fn with_min_inner_size(mut self, size: LogicalSize) -> Self {
        self.min_inner_size = Some(size);
        self
    }

    /// Sets whether the window is resizable.
    #[must_use]
    pub fn with_resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// Sets whether the window is decorated.
    #[must_use]
    pub fn with_decorations(mut self, decorations: bool) -> Self {
        self.decorations = decorations;
        self
    }

    /// Sets whether the window is shown when created.
    #[must_use]
    pub fn with_visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// Checks the sizes: finite, positive, at most [`WindowConfig::MAX_SIDE`], the minimum not
    /// above the size.
    ///
    /// # Errors
    ///
    /// [`PlatformError::InvalidConfig`] naming the bad value.
    pub fn validate(&self) -> PlatformResult<()> {
        validate_size("inner_size", self.inner_size)?;
        if let Some(min) = self.min_inner_size {
            validate_size("min_inner_size", min)?;
            if min.width > self.inner_size.width || min.height > self.inner_size.height {
                return Err(PlatformError::InvalidConfig {
                    reason: format!(
                        "min_inner_size {min:?} is larger than inner_size {:?}",
                        self.inner_size
                    ),
                });
            }
        }
        Ok(())
    }
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self::new("pragma")
    }
}

/// Checks a requested window size (for creation and resizes).
///
/// # Errors
///
/// [`PlatformError::InvalidConfig`] when a side is not finite, not positive or above
/// [`WindowConfig::MAX_SIDE`].
pub fn validate_size(what: &str, size: LogicalSize) -> PlatformResult<()> {
    if !size.is_valid()
        || size.width > WindowConfig::MAX_SIDE
        || size.height > WindowConfig::MAX_SIDE
    {
        return Err(PlatformError::InvalidConfig {
            reason: format!(
                "{what} {size:?} must be finite, positive and at most {} per side",
                WindowConfig::MAX_SIDE
            ),
        });
    }
    Ok(())
}

/// How the cursor is held by a window (the editor's fly camera grabs it).
///
/// ```
/// use pragma_platform_core::CursorGrab;
///
/// assert_eq!(CursorGrab::default(), CursorGrab::None);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum CursorGrab {
    /// The cursor moves freely.
    #[default]
    None,
    /// The cursor cannot leave the window's client area.
    Confined,
    /// The cursor stays where it is; only [`RawMouseMotion`](crate::PlatformEvent::RawMouseMotion)
    /// reports movement. Where the OS cannot lock (Windows, X11), the backend confines instead
    /// and says so in its result.
    Locked,
}

/// The state of an open window, as the platform last saw it.
///
/// ```
/// use pragma_platform_core::{PhysicalSize, WindowInfo};
///
/// let info = WindowInfo::new(PhysicalSize::new(2560, 1440), 2.0);
/// assert_eq!(info.logical_size().width, 1280.0);
/// assert!(!info.minimized);
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct WindowInfo {
    /// The title.
    pub title: String,
    /// The size of the client area in physical pixels (the last non-empty size while
    /// minimized).
    pub inner_size: PhysicalSize,
    /// Physical pixels per logical pixel.
    pub scale_factor: f64,
    /// Whether the window has the keyboard focus.
    pub focused: bool,
    /// Whether the window is minimized.
    pub minimized: bool,
    /// Whether the window is fully hidden by others, where the OS reports it.
    pub occluded: bool,
    /// Whether the window is shown.
    pub visible: bool,
    /// Whether the cursor is visible over the window.
    pub cursor_visible: bool,
    /// The cursor grab in effect.
    pub cursor_grab: CursorGrab,
}

impl WindowInfo {
    /// A visible, unfocused window of `inner_size` at `scale_factor`.
    #[must_use]
    pub fn new(inner_size: PhysicalSize, scale_factor: f64) -> Self {
        Self {
            title: String::new(),
            inner_size,
            scale_factor,
            focused: false,
            minimized: false,
            occluded: false,
            visible: true,
            cursor_visible: true,
            cursor_grab: CursorGrab::None,
        }
    }

    /// The size of the client area in logical pixels.
    #[must_use]
    pub fn logical_size(&self) -> LogicalSize {
        self.inner_size.to_logical(self.scale_factor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_config_validation() {
        assert!(WindowConfig::default().validate().is_ok());
        let too_big = WindowConfig::new("x").with_inner_size(LogicalSize::new(40_000.0, 10.0));
        assert!(matches!(
            too_big.validate(),
            Err(PlatformError::InvalidConfig { .. })
        ));
        let nan = WindowConfig::new("x").with_inner_size(LogicalSize::new(f64::NAN, 10.0));
        assert!(nan.validate().is_err());
        let min_above = WindowConfig::new("x")
            .with_inner_size(LogicalSize::new(100.0, 100.0))
            .with_min_inner_size(LogicalSize::new(200.0, 50.0));
        assert!(min_above.validate().is_err());
        let ok = WindowConfig::new("x")
            .with_min_inner_size(LogicalSize::new(200.0, 50.0))
            .with_decorations(false)
            .with_visible(false);
        assert!(ok.validate().is_ok());
        assert!(!ok.decorations && !ok.visible);
    }
}
