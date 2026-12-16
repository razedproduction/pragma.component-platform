//! The winit backend of the pragma platform layer (DECISIONS #3): [`WinitPlatform`] implements
//! [`PlatformBackend`] over `winit` — Win32 on Windows, Wayland and X11 on Linux — and no
//! `winit` type appears in its API.
//!
//! The loop is runner-friendly (DECISIONS #4): the host calls
//! [`pump`](PlatformBackend::pump) once per frame on the main thread, winit runs one
//! iteration of the OS loop, and the events come back as data. Windows are created inside a
//! zero-timeout iteration, so [`create_window`](PlatformBackend::create_window) returns the
//! window at once. A panic inside winit is caught at the boundary and reported as
//! [`PlatformError::BackendPanicked`]; the platform is poisoned from then on (DECISIONS #6).
//!
//! ```no_run
//! use std::time::Duration;
//! use pragma_platform_core::{PlatformBackend, PlatformConfig, PlatformEvent, WindowConfig};
//! use pragma_platform_winit::WinitPlatform;
//!
//! let mut platform = WinitPlatform::new(&PlatformConfig::default())?;
//! let window = platform.create_window(&WindowConfig::new("pragma"))?;
//! 'frames: loop {
//!     for event in platform.pump(Duration::from_millis(16))?.iter() {
//!         if let PlatformEvent::CloseRequested { .. } = event {
//!             platform.close_window(window)?;
//!             break 'frames;
//!         }
//!     }
//! }
//! # Ok::<(), pragma_platform_core::PlatformError>(())
//! ```

#![forbid(unsafe_code)]

mod thread;
mod translate;

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub use pragma_platform_core;
use pragma_platform_core::{
    CursorGrab, LogicalSize, PhysicalSize, PlatformBackend, PlatformConfig, PlatformError,
    PlatformEvent, PlatformEvents, PlatformResult, Timestamp, Waker, WindowConfig, WindowHandles,
    WindowId, WindowInfo, validate_size,
};
use winit::application::ApplicationHandler;
use winit::dpi;
use winit::error::{EventLoopError, ExternalError};
use winit::event::{DeviceEvent, DeviceId, StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, DeviceEvents, EventLoop, EventLoopProxy};
use winit::platform::pump_events::{EventLoopExtPumpEvents, PumpStatus};
use winit::window::{Window, WindowAttributes};

/// The user event that wakes the loop.
#[derive(Debug, Clone, Copy)]
struct WakeUp;

/// The winit platform: windows and the OS event loop. Create one per process, on the main
/// thread (see [`WinitPlatform::new`]).
pub struct WinitPlatform {
    event_loop: EventLoop<WakeUp>,
    proxy: EventLoopProxy<WakeUp>,
    app: App,
    poisoned: Option<String>,
}

impl fmt::Debug for WinitPlatform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WinitPlatform")
            .field("windows", &self.app.windows.keys().collect::<Vec<_>>())
            .field("pending_events", &self.app.queue.len())
            .field("poisoned", &self.poisoned)
            .finish_non_exhaustive()
    }
}

impl WinitPlatform {
    /// Creates the platform: connects to the window system and sets up the OS event loop.
    ///
    /// # Errors
    ///
    /// - [`PlatformError::NotMainThread`] outside the main thread (unless
    ///   `config.any_thread`);
    /// - [`PlatformError::AlreadyCreated`] when a platform was created in this process before
    ///   (the OS loop exists once per process, even after the platform is dropped);
    /// - [`PlatformError::NoWindowSystem`] when no display server is reachable;
    /// - [`PlatformError::InvalidAppId`] for an `app_id` that is not a plain name;
    /// - [`PlatformError::BackendPanicked`] when winit panicked.
    ///
    /// ```no_run
    /// use pragma_platform_core::{LinuxBackend, PlatformConfig, PlatformError};
    /// use pragma_platform_winit::WinitPlatform;
    ///
    /// let config = PlatformConfig::default()
    ///     .with_app_id("pragma-editor")
    ///     .with_linux_backend(LinuxBackend::Auto);
    /// match WinitPlatform::new(&config) {
    ///     Ok(platform) => drop(platform),
    ///     Err(PlatformError::NoWindowSystem { reason }) => eprintln!("headless: {reason}"),
    ///     Err(other) => return Err(other),
    /// }
    /// # Ok::<(), PlatformError>(())
    /// ```
    pub fn new(config: &PlatformConfig) -> PlatformResult<Self> {
        if let Some(app_id) = &config.app_id {
            pragma_platform_core::validate_app_id(app_id)?;
        }
        if !config.any_thread && thread::is_main_thread() == Some(false) {
            return Err(PlatformError::NotMainThread);
        }
        let built = catch_unwind(AssertUnwindSafe(|| build_event_loop(config)));
        let event_loop = match built {
            Ok(result) => result.map_err(event_loop_error)?,
            Err(payload) => {
                let err = PlatformError::from_panic(payload.as_ref());
                return Err(match &err {
                    PlatformError::BackendPanicked { message }
                        if message.contains("main thread") =>
                    {
                        PlatformError::NotMainThread
                    }
                    _ => err,
                });
            }
        };
        event_loop.listen_device_events(DeviceEvents::WhenFocused);
        let proxy = event_loop.create_proxy();
        Ok(Self {
            event_loop,
            proxy,
            app: App::new(config.app_id.clone()),
            poisoned: None,
        })
    }

    /// Runs `body` with the panic boundary: a panic poisons the platform and becomes
    /// [`PlatformError::BackendPanicked`].
    fn guarded<R>(
        &mut self,
        body: impl FnOnce(&mut Self) -> PlatformResult<R>,
    ) -> PlatformResult<R> {
        if let Some(message) = &self.poisoned {
            return Err(PlatformError::BackendPanicked {
                message: message.clone(),
            });
        }
        match catch_unwind(AssertUnwindSafe(|| body(self))) {
            Ok(result) => result,
            Err(payload) => {
                let err = PlatformError::from_panic(payload.as_ref());
                if let PlatformError::BackendPanicked { message } = &err {
                    self.poisoned = Some(message.clone());
                }
                Err(err)
            }
        }
    }

    /// Runs one iteration of the OS loop.
    fn run_iteration(&mut self, timeout: Duration) -> PlatformResult<()> {
        match self
            .event_loop
            .pump_app_events(Some(timeout), &mut self.app)
        {
            PumpStatus::Continue => Ok(()),
            PumpStatus::Exit(code) => Err(PlatformError::EventLoop {
                reason: format!("the OS event loop exited with code {code}"),
            }),
        }
    }

    fn entry(&self, window: WindowId) -> PlatformResult<&Entry> {
        self.app
            .windows
            .get(&window)
            .ok_or(PlatformError::UnknownWindow(window))
    }

    /// Runs `body` on an open window inside the panic boundary.
    fn with_window<R>(
        &mut self,
        window: WindowId,
        body: impl FnOnce(&mut App, WindowId) -> PlatformResult<R>,
    ) -> PlatformResult<R> {
        self.guarded(|platform| {
            platform.entry(window)?;
            body(&mut platform.app, window)
        })
    }
}

impl PlatformBackend for WinitPlatform {
    fn create_window(&mut self, config: &WindowConfig) -> PlatformResult<WindowId> {
        config.validate()?;
        let attributes = self.app.attributes(config);
        self.guarded(|platform| {
            platform.app.pending = Pending::Requested {
                attributes: Box::new(attributes),
                visible: config.visible,
                title: config.title.clone(),
            };
            let ran = platform.run_iteration(Duration::ZERO);
            match std::mem::replace(&mut platform.app.pending, Pending::None) {
                Pending::Done(result) => result,
                _ => {
                    ran?;
                    Err(PlatformError::WindowCreation {
                        reason: "the OS event loop did not run".to_owned(),
                    })
                }
            }
        })
    }

    fn close_window(&mut self, window: WindowId) -> PlatformResult<()> {
        self.with_window(window, |app, window| {
            if let Some(entry) = app.windows.remove(&window) {
                app.by_os.remove(&entry.window.id());
            }
            app.queue.retain(|event| event.window() != Some(window));
            Ok(())
        })
    }

    fn windows(&self) -> Vec<WindowId> {
        self.app.windows.keys().copied().collect()
    }

    fn window_info(&self, window: WindowId) -> PlatformResult<WindowInfo> {
        self.entry(window).map(|entry| entry.info.clone())
    }

    fn set_title(&mut self, window: WindowId, title: &str) -> PlatformResult<()> {
        self.with_window(window, |app, window| {
            let entry = app.entry_mut(window)?;
            entry.window.set_title(title);
            title.clone_into(&mut entry.info.title);
            Ok(())
        })
    }

    fn request_inner_size(&mut self, window: WindowId, size: LogicalSize) -> PlatformResult<()> {
        validate_size("size", size)?;
        self.with_window(window, |app, window| {
            let entry = app.entry_mut(window)?;
            let requested = dpi::LogicalSize::new(size.width, size.height);
            // `Some` means the OS applied the size at once and sends no `Resized` for it.
            if let Some(applied) = entry.window.request_inner_size(requested) {
                app.observe_resize(window, translate::size(applied));
            }
            Ok(())
        })
    }

    fn set_minimized(&mut self, window: WindowId, minimized: bool) -> PlatformResult<()> {
        self.with_window(window, |app, window| {
            let entry = app.entry_mut(window)?;
            entry.window.set_minimized(minimized);
            entry.recheck_minimized = true;
            Ok(())
        })
    }

    fn set_visible(&mut self, window: WindowId, visible: bool) -> PlatformResult<()> {
        self.with_window(window, |app, window| {
            let entry = app.entry_mut(window)?;
            entry.window.set_visible(visible);
            entry.info.visible = visible;
            Ok(())
        })
    }

    fn focus_window(&mut self, window: WindowId) -> PlatformResult<()> {
        self.with_window(window, |app, window| {
            app.entry_mut(window)?.window.focus_window();
            Ok(())
        })
    }

    fn set_cursor_visible(&mut self, window: WindowId, visible: bool) -> PlatformResult<()> {
        self.with_window(window, |app, window| {
            let entry = app.entry_mut(window)?;
            entry.window.set_cursor_visible(visible);
            entry.info.cursor_visible = visible;
            Ok(())
        })
    }

    fn set_cursor_grab(
        &mut self,
        window: WindowId,
        grab: CursorGrab,
    ) -> PlatformResult<CursorGrab> {
        self.with_window(window, |app, window| {
            let entry = app.entry_mut(window)?;
            let applied = match entry
                .window
                .set_cursor_grab(translate::cursor_grab_mode(grab))
            {
                Ok(()) => grab,
                Err(ExternalError::NotSupported(_)) if grab == CursorGrab::Locked => {
                    entry
                        .window
                        .set_cursor_grab(translate::cursor_grab_mode(CursorGrab::Confined))
                        .map_err(|err| grab_error(CursorGrab::Confined, &err))?;
                    CursorGrab::Confined
                }
                Err(err) => return Err(grab_error(grab, &err)),
            };
            entry.info.cursor_grab = applied;
            Ok(applied)
        })
    }

    fn window_handles(&self, window: WindowId) -> PlatformResult<WindowHandles> {
        let entry = self.entry(window)?;
        let source: Arc<dyn pragma_platform_core::HandleSource> = Arc::clone(&entry.window) as _;
        Ok(WindowHandles::new(window, source))
    }

    fn pump(&mut self, timeout: Duration) -> PlatformResult<PlatformEvents> {
        self.guarded(|platform| {
            platform.run_iteration(timeout)?;
            Ok(platform.app.queue.take())
        })
    }

    fn waker(&self) -> Waker {
        let proxy = Mutex::new(self.proxy.clone());
        Waker::new(move || {
            let proxy = proxy.lock().map_err(|_| PlatformError::EventLoopClosed)?;
            proxy
                .send_event(WakeUp)
                .map_err(|_| PlatformError::EventLoopClosed)
        })
    }
}

fn build_event_loop(config: &PlatformConfig) -> Result<EventLoop<WakeUp>, EventLoopError> {
    let mut builder = EventLoop::<WakeUp>::with_user_event();
    #[cfg(target_os = "linux")]
    {
        use winit::platform::wayland::EventLoopBuilderExtWayland;
        use winit::platform::x11::EventLoopBuilderExtX11;
        EventLoopBuilderExtX11::with_any_thread(&mut builder, config.any_thread);
        match config.linux_backend {
            pragma_platform_core::LinuxBackend::X11 => {
                builder.with_x11();
            }
            pragma_platform_core::LinuxBackend::Wayland => {
                builder.with_wayland();
            }
            _ => {}
        }
    }
    #[cfg(windows)]
    {
        use winit::platform::windows::EventLoopBuilderExtWindows;
        builder.with_any_thread(config.any_thread);
        let _ = config.linux_backend;
    }
    #[cfg(not(any(target_os = "linux", windows)))]
    let _ = (config.any_thread, config.linux_backend);
    builder.build()
}

/// The application id the window system groups windows by: the Wayland `app_id` and the X11
/// `WM_CLASS` on Linux, the window class name on Windows.
#[cfg(target_os = "linux")]
fn with_app_id(attributes: WindowAttributes, app_id: &str) -> WindowAttributes {
    use winit::platform::wayland::WindowAttributesExtWayland;
    use winit::platform::x11::WindowAttributesExtX11;
    let attributes = WindowAttributesExtX11::with_name(attributes, app_id, app_id);
    WindowAttributesExtWayland::with_name(attributes, app_id, app_id)
}

#[cfg(windows)]
fn with_app_id(attributes: WindowAttributes, app_id: &str) -> WindowAttributes {
    use winit::platform::windows::WindowAttributesExtWindows;
    attributes.with_class_name(app_id)
}

#[cfg(not(any(target_os = "linux", windows)))]
fn with_app_id(attributes: WindowAttributes, _app_id: &str) -> WindowAttributes {
    attributes
}

fn event_loop_error(err: EventLoopError) -> PlatformError {
    match err {
        EventLoopError::RecreationAttempt => PlatformError::AlreadyCreated,
        EventLoopError::NotSupported(err) => PlatformError::NoWindowSystem {
            reason: err.to_string(),
        },
        EventLoopError::Os(err) => PlatformError::NoWindowSystem {
            reason: err.to_string(),
        },
        other => PlatformError::EventLoop {
            reason: other.to_string(),
        },
    }
}

fn grab_error(grab: CursorGrab, err: &ExternalError) -> PlatformError {
    PlatformError::Unsupported {
        what: format!("cursor grab {grab:?}: {err}"),
    }
}

/// An open window.
struct Entry {
    window: Arc<Window>,
    info: WindowInfo,
    /// The host asked to minimize or restore: ask the OS for the state after the next
    /// iteration.
    recheck_minimized: bool,
}

/// A window creation requested by `create_window`, served inside the next loop iteration.
enum Pending {
    None,
    Requested {
        attributes: Box<WindowAttributes>,
        visible: bool,
        title: String,
    },
    Done(PlatformResult<WindowId>),
}

/// The state the OS loop's callbacks fill: windows, the event queue.
struct App {
    start: Instant,
    app_id: Option<String>,
    windows: BTreeMap<WindowId, Entry>,
    by_os: HashMap<winit::window::WindowId, WindowId>,
    next_id: u64,
    queue: PlatformEvents,
    pending: Pending,
}

impl App {
    fn new(app_id: Option<String>) -> Self {
        Self {
            start: Instant::now(),
            app_id,
            windows: BTreeMap::new(),
            by_os: HashMap::new(),
            next_id: 1,
            queue: PlatformEvents::new(),
            pending: Pending::None,
        }
    }

    fn now(&self) -> Timestamp {
        Timestamp::from_duration(self.start.elapsed())
    }

    fn push(&mut self, event: PlatformEvent) {
        let time = self.now();
        self.queue.push(time, event);
    }

    fn entry_mut(&mut self, window: WindowId) -> PlatformResult<&mut Entry> {
        self.windows
            .get_mut(&window)
            .ok_or(PlatformError::UnknownWindow(window))
    }

    fn attributes(&self, config: &WindowConfig) -> WindowAttributes {
        let size = |size: LogicalSize| dpi::LogicalSize::new(size.width, size.height);
        let mut attributes = Window::default_attributes()
            .with_title(config.title.clone())
            .with_inner_size(size(config.inner_size))
            .with_resizable(config.resizable)
            .with_decorations(config.decorations)
            .with_visible(config.visible);
        if let Some(min) = config.min_inner_size {
            attributes = attributes.with_min_inner_size(size(min));
        }
        if let Some(app_id) = &self.app_id {
            attributes = with_app_id(attributes, app_id);
        }
        attributes
    }

    /// Serves a pending `create_window` with the loop's window factory.
    fn create_pending(&mut self, event_loop: &ActiveEventLoop) {
        if !matches!(self.pending, Pending::Requested { .. }) {
            return;
        }
        let Pending::Requested {
            attributes,
            visible,
            title,
        } = std::mem::replace(&mut self.pending, Pending::None)
        else {
            return;
        };
        let result = match event_loop.create_window(*attributes) {
            Ok(window) => Ok(self.register(window, visible, title)),
            Err(err) => Err(PlatformError::WindowCreation {
                reason: err.to_string(),
            }),
        };
        self.pending = Pending::Done(result);
    }

    fn register(&mut self, window: Window, visible: bool, title: String) -> WindowId {
        let id = WindowId::from_raw(self.next_id);
        self.next_id = self.next_id.saturating_add(1);
        let size = translate::size(window.inner_size());
        let mut info = WindowInfo::new(size, window.scale_factor());
        info.title = title;
        info.visible = visible;
        info.focused = window.has_focus();
        self.by_os.insert(window.id(), id);
        self.windows.insert(
            id,
            Entry {
                window: Arc::new(window),
                info,
                recheck_minimized: false,
            },
        );
        // The initial size, as the scripted backend reports it; winit's own first `Resized`
        // with the same size is folded into it.
        if !size.is_empty() {
            self.push(PlatformEvent::Resized { window: id, size });
        }
        id
    }

    /// Records a new client-area size: minimize tracking first (an empty size is how Windows
    /// reports minimizing), then `Resized` when a real size changed.
    fn observe_resize(&mut self, window: WindowId, size: PhysicalSize) {
        self.observe_minimized(window, Some(size));
        let Ok(entry) = self.entry_mut(window) else {
            return;
        };
        if size.is_empty() || entry.info.inner_size == size {
            return;
        }
        entry.info.inner_size = size;
        self.push(PlatformEvent::Resized { window, size });
    }

    /// Asks the OS whether the window is minimized and reports a change.
    fn observe_minimized(&mut self, window: WindowId, resized_to: Option<PhysicalSize>) {
        let Ok(entry) = self.entry_mut(window) else {
            return;
        };
        let was = entry.info.minimized;
        let now = translate::minimized_after(was, entry.window.is_minimized(), resized_to);
        if now == was {
            return;
        }
        entry.info.minimized = now;
        self.push(if now {
            PlatformEvent::Minimized { window }
        } else {
            PlatformEvent::Restored { window }
        });
    }

    fn translate_window_event(&mut self, window: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::HoveredFile(path) => {
                self.push(PlatformEvent::FileHovered { window, path })
            }
            WindowEvent::DroppedFile(path) => {
                self.push(PlatformEvent::FileDropped { window, path })
            }
            WindowEvent::HoveredFileCancelled => {
                self.push(PlatformEvent::FileHoverCancelled { window })
            }
            WindowEvent::CloseRequested => self.push(PlatformEvent::CloseRequested { window }),
            WindowEvent::Resized(size) => self.observe_resize(window, translate::size(size)),
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                if let Ok(entry) = self.entry_mut(window) {
                    entry.info.scale_factor = scale_factor;
                }
                self.push(PlatformEvent::ScaleFactorChanged {
                    window,
                    scale_factor,
                });
            }
            WindowEvent::Focused(focused) => {
                if let Ok(entry) = self.entry_mut(window) {
                    entry.info.focused = focused;
                }
                self.push(PlatformEvent::Focused { window, focused });
                self.observe_minimized(window, None);
            }
            WindowEvent::Occluded(occluded) => {
                if let Ok(entry) = self.entry_mut(window) {
                    entry.info.occluded = occluded;
                }
                self.push(PlatformEvent::Occluded { window, occluded });
                self.observe_minimized(window, None);
            }
            WindowEvent::KeyboardInput {
                event,
                is_synthetic,
                ..
            } => {
                let text = translate::text_input(event.text.as_deref(), event.state, is_synthetic);
                let key = pragma_platform_core::KeyEvent::new(
                    translate::physical_key(event.physical_key),
                    translate::logical_key(&event.logical_key),
                    translate::button_state(event.state),
                )
                .with_repeat(event.repeat);
                self.push(PlatformEvent::Key { window, event: key });
                if let Some(text) = text {
                    self.push(PlatformEvent::TextInput { window, text });
                }
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                self.push(PlatformEvent::ModifiersChanged {
                    window,
                    modifiers: translate::modifiers(modifiers.state()),
                })
            }
            WindowEvent::MouseInput { state, button, .. } => {
                self.push(PlatformEvent::MouseButton {
                    window,
                    button: translate::mouse_button(button),
                    state: translate::button_state(state),
                })
            }
            WindowEvent::CursorMoved { position, .. } => self.push(PlatformEvent::CursorMoved {
                window,
                position: translate::position(position),
            }),
            WindowEvent::CursorEntered { .. } => self.push(PlatformEvent::CursorEntered { window }),
            WindowEvent::CursorLeft { .. } => self.push(PlatformEvent::CursorLeft { window }),
            WindowEvent::MouseWheel { delta, .. } => self.push(PlatformEvent::MouseWheel {
                window,
                delta: translate::scroll_delta(delta),
            }),
            // The engine renders every frame (no redraw requests); IME, touch and
            // the rest arrive with M2.
            _ => {}
        }
    }
}

impl ApplicationHandler<WakeUp> for App {
    fn new_events(&mut self, event_loop: &ActiveEventLoop, _cause: StartCause) {
        self.create_pending(event_loop);
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.create_pending(event_loop);
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, _event: WakeUp) {
        self.push(PlatformEvent::WakeRequested);
    }

    fn window_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        os_window: winit::window::WindowId,
        event: WindowEvent,
    ) {
        // Events of windows closed in the meantime are dropped.
        if let Some(window) = self.by_os.get(&os_window).copied() {
            self.translate_window_event(window, event);
        }
    }

    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device: DeviceId,
        event: DeviceEvent,
    ) {
        if let DeviceEvent::MouseMotion { delta: (dx, dy) } = event {
            self.push(PlatformEvent::RawMouseMotion { dx, dy });
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.create_pending(event_loop);
        let recheck: Vec<_> = self
            .windows
            .iter_mut()
            .filter(|(_, entry)| entry.recheck_minimized)
            .map(|(id, entry)| {
                entry.recheck_minimized = false;
                *id
            })
            .collect();
        for window in recheck {
            self.observe_minimized(window, None);
        }
    }
}

#[cfg(test)]
mod file_tests {
    use super::*;

    #[test]
    fn one_cancel_for_the_whole_drag() {
        let mut app = App::new(None);
        let window = WindowId::from_raw(1);
        for event in [
            WindowEvent::HoveredFile("a".into()),
            WindowEvent::HoveredFile("b".into()),
            WindowEvent::HoveredFileCancelled,
            WindowEvent::DroppedFile("c".into()),
        ] {
            app.translate_window_event(window, event);
        }
        assert!(app.queue.iter().eq(&[
            PlatformEvent::FileHovered {
                window,
                path: "a".into()
            },
            PlatformEvent::FileHovered {
                window,
                path: "b".into()
            },
            PlatformEvent::FileHoverCancelled { window },
            PlatformEvent::FileDropped {
                window,
                path: "c".into()
            },
        ]));
    }
}
