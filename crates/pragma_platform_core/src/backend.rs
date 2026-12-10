//! [`PlatformBackend`]: the API every backend implements (the winit backend and the scripted
//! one, DECISIONS #3, #8), and [`run_frames`], the per-frame callback form of the loop.

use std::ops::ControlFlow;
use std::time::Duration;

use crate::{
    CursorGrab, LogicalSize, PlatformError, PlatformEvents, PlatformResult, Waker, WindowConfig,
    WindowHandles, WindowId, WindowInfo,
};

/// The platform API: windows, the runner-friendly event loop, handles and the cursor. The
/// engine's runner is written against this trait, so the same code drives the OS
/// (`pragma_platform::Platform`) and the headless `ScriptedPlatform` in tests.
///
/// Every call that names a window returns [`PlatformError::UnknownWindow`] for a closed or
/// unknown window; none panics.
pub trait PlatformBackend {
    /// Opens a window. It is shown (unless `config.visible` is false) and its first events —
    /// the initial size, the focus — arrive through [`pump`](PlatformBackend::pump).
    ///
    /// # Errors
    ///
    /// [`PlatformError::InvalidConfig`] for a bad size, [`PlatformError::WindowCreation`] when
    /// the OS refuses.
    fn create_window(&mut self, config: &WindowConfig) -> PlatformResult<WindowId>;

    /// Closes a window. Its id stays unknown from now on; events of it still queued are
    /// dropped. The OS window lives on while [`WindowHandles`] of it exist.
    ///
    /// # Errors
    ///
    /// [`PlatformError::UnknownWindow`].
    fn close_window(&mut self, window: WindowId) -> PlatformResult<()>;

    /// The open windows, in creation order.
    fn windows(&self) -> Vec<WindowId>;

    /// The state of a window as the platform last saw it.
    ///
    /// # Errors
    ///
    /// [`PlatformError::UnknownWindow`].
    fn window_info(&self, window: WindowId) -> PlatformResult<WindowInfo>;

    /// Sets a window's title.
    ///
    /// # Errors
    ///
    /// [`PlatformError::UnknownWindow`].
    fn set_title(&mut self, window: WindowId, title: &str) -> PlatformResult<()>;

    /// Asks the OS to resize the client area; the new size arrives as
    /// [`Resized`](crate::PlatformEvent::Resized) (the OS or the user may pick another size).
    ///
    /// # Errors
    ///
    /// [`PlatformError::UnknownWindow`], [`PlatformError::InvalidConfig`].
    fn request_inner_size(&mut self, window: WindowId, size: LogicalSize) -> PlatformResult<()>;

    /// Minimizes or restores a window. The change arrives as
    /// [`Minimized`](crate::PlatformEvent::Minimized) or
    /// [`Restored`](crate::PlatformEvent::Restored) once the OS has applied it (a window system
    /// without a window manager may ignore the request).
    ///
    /// # Errors
    ///
    /// [`PlatformError::UnknownWindow`].
    fn set_minimized(&mut self, window: WindowId, minimized: bool) -> PlatformResult<()>;

    /// Shows or hides a window.
    ///
    /// # Errors
    ///
    /// [`PlatformError::UnknownWindow`].
    fn set_visible(&mut self, window: WindowId, visible: bool) -> PlatformResult<()>;

    /// Asks the OS to give a window the keyboard focus (the OS may refuse to steal it).
    ///
    /// # Errors
    ///
    /// [`PlatformError::UnknownWindow`].
    fn focus_window(&mut self, window: WindowId) -> PlatformResult<()>;

    /// Shows or hides the cursor over a window.
    ///
    /// # Errors
    ///
    /// [`PlatformError::UnknownWindow`].
    fn set_cursor_visible(&mut self, window: WindowId, visible: bool) -> PlatformResult<()>;

    /// Grabs the cursor in a window (the fly camera) or releases it. Returns the grab in
    /// effect: [`CursorGrab::Locked`] falls back to [`CursorGrab::Confined`] where the OS
    /// cannot lock.
    ///
    /// # Errors
    ///
    /// [`PlatformError::UnknownWindow`]; [`PlatformError::Unsupported`] when the OS can neither
    /// lock nor confine.
    fn set_cursor_grab(&mut self, window: WindowId, grab: CursorGrab)
    -> PlatformResult<CursorGrab>;

    /// The window and display handles of a window, for a GPU surface.
    ///
    /// # Errors
    ///
    /// [`PlatformError::UnknownWindow`].
    fn window_handles(&self, window: WindowId) -> PlatformResult<WindowHandles>;

    /// Runs the OS event loop once and returns the pending events as data (DECISIONS #4).
    /// Waits at most `timeout` for the first event — [`Duration::ZERO`] only polls — and returns
    /// early when a [`Waker`] wakes it. Call it on the platform's thread, once per frame.
    ///
    /// # Errors
    ///
    /// [`PlatformError::EventLoop`] when the OS loop fails;
    /// [`PlatformError::BackendPanicked`] when the backend panicked (the platform is poisoned).
    fn pump(&mut self, timeout: Duration) -> PlatformResult<PlatformEvents>;

    /// A handle that wakes [`pump`](PlatformBackend::pump) from any thread.
    fn waker(&self) -> Waker;
}

/// The per-frame callback form of the loop: pumps `platform` with `timeout` and calls `frame`
/// with the events until it returns [`ControlFlow::Break`] or an error. A host that owns its
/// loop (the engine's runner) calls [`pump`](PlatformBackend::pump) itself instead.
///
/// # Errors
///
/// The first error of `pump` (converted into `E`) or of `frame`.
///
/// ```
/// use std::ops::ControlFlow;
/// use std::time::Duration;
/// use pragma_platform_core::{run_frames, PlatformBackend, PlatformError};
///
/// fn run(platform: &mut impl PlatformBackend) -> Result<u32, PlatformError> {
///     let mut frames = 0;
///     run_frames(platform, Duration::from_millis(16), |_platform, events| {
///         frames += 1;
///         let quit = events.iter().any(|e| matches!(e, pragma_platform_core::PlatformEvent::CloseRequested { .. }));
///         Ok(if quit { ControlFlow::Break(()) } else { ControlFlow::Continue(()) })
///     })?;
///     Ok(frames)
/// }
/// ```
pub fn run_frames<P, E, F>(platform: &mut P, timeout: Duration, mut frame: F) -> Result<(), E>
where
    P: PlatformBackend + ?Sized,
    E: From<PlatformError>,
    F: FnMut(&mut P, &PlatformEvents) -> Result<ControlFlow<()>, E>,
{
    loop {
        let events = platform.pump(timeout)?;
        if frame(platform, &events)?.is_break() {
            return Ok(());
        }
    }
}
