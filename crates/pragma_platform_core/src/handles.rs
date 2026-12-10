//! [`WindowHandles`]: `raw-window-handle` window and display handles for pragma_rhi's surfaces.

use std::fmt;
use std::sync::Arc;

use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle,
};

use crate::WindowId;

/// What a backend hands out as a window's handles: anything with a window and a display
/// handle that can be shared across threads. Implemented for every such type.
pub trait HandleSource: HasWindowHandle + HasDisplayHandle + Send + Sync + fmt::Debug {}

impl<T> HandleSource for T where T: HasWindowHandle + HasDisplayHandle + Send + Sync + fmt::Debug {}

/// The window and display handles of a window, for a GPU surface
/// (`pragma_rhi::Instance::create_surface` takes them as they are: `HasWindowHandle +
/// HasDisplayHandle + Send + Sync + 'static`).
///
/// The handles keep the OS window alive: a window closed through the platform is destroyed
/// when the last `WindowHandles` of it (and so the surface made from it) is dropped. The
/// scripted backend's handles are [null](WindowHandles::null): they report
/// [`HandleError::Unavailable`], and tests use pragma_rhi's null surface instead.
///
/// ```
/// use raw_window_handle::{HandleError, HasWindowHandle};
/// use pragma_platform_core::{WindowHandles, WindowId};
///
/// let handles = WindowHandles::null(WindowId::from_raw(1));
/// assert!(handles.is_null());
/// assert!(matches!(handles.window_handle(), Err(HandleError::Unavailable)));
/// ```
#[derive(Clone)]
pub struct WindowHandles {
    window: WindowId,
    source: Option<Arc<dyn HandleSource>>,
}

impl WindowHandles {
    /// The handles of `window`, served by `source` (a backend's OS window).
    #[must_use]
    pub fn new(window: WindowId, source: Arc<dyn HandleSource>) -> Self {
        Self {
            window,
            source: Some(source),
        }
    }

    /// Handles of a window without an OS window (the scripted backend).
    #[must_use]
    pub const fn null(window: WindowId) -> Self {
        Self {
            window,
            source: None,
        }
    }

    /// The window the handles belong to.
    #[must_use]
    pub const fn window(&self) -> WindowId {
        self.window
    }

    /// Whether these are null handles (no OS window behind them).
    #[must_use]
    pub const fn is_null(&self) -> bool {
        self.source.is_none()
    }
}

impl fmt::Debug for WindowHandles {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WindowHandles")
            .field("window", &self.window)
            .field("null", &self.is_null())
            .finish()
    }
}

impl HasWindowHandle for WindowHandles {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        match &self.source {
            Some(source) => source.window_handle(),
            None => Err(HandleError::Unavailable),
        }
    }
}

impl HasDisplayHandle for WindowHandles {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        match &self.source {
            Some(source) => source.display_handle(),
            None => Err(HandleError::Unavailable),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_surface_target<T: HasWindowHandle + HasDisplayHandle + Send + Sync + 'static>() {}

    #[test]
    fn handles_fit_pragma_rhi() {
        assert_surface_target::<WindowHandles>();
        let handles = WindowHandles::null(WindowId::from_raw(4));
        assert!(matches!(
            handles.display_handle(),
            Err(HandleError::Unavailable)
        ));
        assert_eq!(handles.window(), WindowId::from_raw(4));
        assert!(format!("{handles:?}").contains("null: true"));
    }
}
