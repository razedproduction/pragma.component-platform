//! [`PlatformError`]: every failure of the platform layer as a value (DECISIONS #6).

use std::path::PathBuf;

use crate::WindowId;

/// A failure of the platform layer. The library never panics: window creation, handles, the
/// event loop and the data directory report through this type, and a panic inside the backend is
/// caught at the boundary and reported as [`PlatformError::BackendPanicked`].
///
/// Every variant has a stable [`code`](PlatformError::code) for logs and crash reports; the
/// message may change, the code does not.
///
/// ```
/// use pragma_platform_core::{PlatformError, WindowId};
///
/// let err = PlatformError::UnknownWindow(WindowId::from_raw(7));
/// assert_eq!(err.code(), "platform.unknown_window");
/// assert_eq!(err.to_string(), "unknown or closed window #7");
/// ```
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum PlatformError {
    /// The platform was created outside the main thread. The OS event loops of Windows, X11 and
    /// Wayland belong to the main thread; tests may opt out with
    /// [`PlatformConfig::with_any_thread`](crate::PlatformConfig::with_any_thread).
    #[error("the platform must be created on the main thread")]
    NotMainThread,

    /// A platform already exists (or existed) in this process: the OS event loop can be created
    /// only once per process.
    #[error("the platform was already created in this process")]
    AlreadyCreated,

    /// No window system is reachable (no display server, no `DISPLAY` or `WAYLAND_DISPLAY`).
    #[error("no window system is available: {reason}")]
    NoWindowSystem {
        /// What the backend reported.
        reason: String,
    },

    /// The backend does not support the request on this OS or window system.
    #[error("not supported by the backend: {what}")]
    Unsupported {
        /// What was requested.
        what: String,
    },

    /// The window id does not name an open window (it was closed, or it never existed).
    #[error("unknown or closed window {0}")]
    UnknownWindow(WindowId),

    /// The OS refused to create a window.
    #[error("the window could not be created: {reason}")]
    WindowCreation {
        /// What the backend reported.
        reason: String,
    },

    /// A configuration value is invalid (an empty size, a size beyond the OS limits).
    #[error("invalid configuration: {reason}")]
    InvalidConfig {
        /// What is wrong.
        reason: String,
    },

    /// The window or display handle is unavailable (the window is not yet mapped, the scripted
    /// backend has no OS window).
    #[error("the window handle is unavailable: {reason}")]
    HandleUnavailable {
        /// What the backend reported.
        reason: String,
    },

    /// The event loop failed or exited.
    #[error("the event loop failed: {reason}")]
    EventLoop {
        /// What the backend reported.
        reason: String,
    },

    /// The platform was dropped: a [`Waker`](crate::Waker) has no loop to wake.
    #[error("the event loop is closed")]
    EventLoopClosed,

    /// The backend panicked. The panic was caught at the boundary; the platform is poisoned and
    /// every later call returns this error again.
    #[error("the platform backend panicked: {message}")]
    BackendPanicked {
        /// The panic message, when it was a string.
        message: String,
    },

    /// The application id for [`data_dir`](crate::data_dir) is empty or not a single plain path
    /// component.
    #[error("invalid application id {app_id:?}: {reason}")]
    InvalidAppId {
        /// The rejected id.
        app_id: String,
        /// Why it was rejected.
        reason: &'static str,
    },

    /// The per-user data directory is unknown: the environment variable it is derived from is
    /// missing or not absolute.
    #[error("the per-user data directory is unknown: {reason}")]
    DataDirUnknown {
        /// What is missing.
        reason: &'static str,
    },

    /// The per-user data directory could not be created.
    #[error("the data directory {path:?} could not be created: {source}")]
    DataDirIo {
        /// The directory.
        path: PathBuf,
        /// The OS error.
        #[source]
        source: std::io::Error,
    },
}

impl PlatformError {
    /// The stable code of the error, `platform.<snake_case>`.
    ///
    /// ```
    /// use pragma_platform_core::PlatformError;
    ///
    /// assert_eq!(PlatformError::NotMainThread.code(), "platform.not_main_thread");
    /// assert_eq!(PlatformError::EventLoopClosed.code(), "platform.event_loop_closed");
    /// ```
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotMainThread => "platform.not_main_thread",
            Self::AlreadyCreated => "platform.already_created",
            Self::NoWindowSystem { .. } => "platform.no_window_system",
            Self::Unsupported { .. } => "platform.unsupported",
            Self::UnknownWindow(_) => "platform.unknown_window",
            Self::WindowCreation { .. } => "platform.window_creation",
            Self::InvalidConfig { .. } => "platform.invalid_config",
            Self::HandleUnavailable { .. } => "platform.handle_unavailable",
            Self::EventLoop { .. } => "platform.event_loop",
            Self::EventLoopClosed => "platform.event_loop_closed",
            Self::BackendPanicked { .. } => "platform.backend_panicked",
            Self::InvalidAppId { .. } => "platform.invalid_app_id",
            Self::DataDirUnknown { .. } => "platform.data_dir_unknown",
            Self::DataDirIo { .. } => "platform.data_dir_io",
        }
    }

    /// Builds [`PlatformError::BackendPanicked`] from the payload of a caught panic.
    ///
    /// ```
    /// use pragma_platform_core::PlatformError;
    ///
    /// let payload = std::panic::catch_unwind(|| std::panic::panic_any("boom")).unwrap_err();
    /// let err = PlatformError::from_panic(payload.as_ref());
    /// assert_eq!(err.to_string(), "the platform backend panicked: boom");
    /// ```
    #[must_use]
    pub fn from_panic(payload: &(dyn std::any::Any + Send)) -> Self {
        let message = if let Some(text) = payload.downcast_ref::<&'static str>() {
            (*text).to_owned()
        } else if let Some(text) = payload.downcast_ref::<String>() {
            text.clone()
        } else {
            "a non-string panic payload".to_owned()
        };
        Self::BackendPanicked { message }
    }

    /// Whether the error is [`PlatformError::BackendPanicked`].
    #[must_use]
    pub fn is_panic(&self) -> bool {
        matches!(self, Self::BackendPanicked { .. })
    }
}

/// The result type of the platform layer.
pub type PlatformResult<T> = Result<T, PlatformError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_unique_and_prefixed() {
        let errors = [
            PlatformError::NotMainThread,
            PlatformError::AlreadyCreated,
            PlatformError::NoWindowSystem {
                reason: String::new(),
            },
            PlatformError::Unsupported {
                what: String::new(),
            },
            PlatformError::UnknownWindow(WindowId::from_raw(1)),
            PlatformError::WindowCreation {
                reason: String::new(),
            },
            PlatformError::InvalidConfig {
                reason: String::new(),
            },
            PlatformError::HandleUnavailable {
                reason: String::new(),
            },
            PlatformError::EventLoop {
                reason: String::new(),
            },
            PlatformError::EventLoopClosed,
            PlatformError::BackendPanicked {
                message: String::new(),
            },
            PlatformError::InvalidAppId {
                app_id: String::new(),
                reason: "",
            },
            PlatformError::DataDirUnknown { reason: "" },
            PlatformError::DataDirIo {
                path: PathBuf::new(),
                source: std::io::Error::other("x"),
            },
        ];
        let mut codes: Vec<_> = errors.iter().map(PlatformError::code).collect();
        assert!(codes.iter().all(|code| code.starts_with("platform.")));
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), errors.len());
    }

    #[test]
    fn panic_payloads() {
        let owned = std::panic::catch_unwind(|| std::panic::panic_any(String::from("owned")));
        let err = PlatformError::from_panic(owned.unwrap_err().as_ref());
        assert!(err.is_panic());
        assert_eq!(err.to_string(), "the platform backend panicked: owned");
        let other = std::panic::catch_unwind(|| std::panic::panic_any(42_u32));
        let err = PlatformError::from_panic(other.unwrap_err().as_ref());
        assert_eq!(
            err.to_string(),
            "the platform backend panicked: a non-string panic payload"
        );
    }
}
