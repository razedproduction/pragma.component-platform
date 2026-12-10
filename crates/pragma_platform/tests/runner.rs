//! A miniature of the engine's runner, written against `PlatformBackend` and driven by the
//! scripted backend: the editor slice's behaviour (resize, DPI, minimize, focus, close) checked
//! without a display.

use std::time::Duration;

use pragma_platform::prelude::*;
use pragma_platform::{ScriptedPlatform, TimedEvent};

/// What the runner did in a frame.
#[derive(Debug, Default, PartialEq)]
struct Frame {
    rendered: bool,
    surface_size: Option<PhysicalSize>,
    quit: bool,
}

/// The runner: renders while the window is visible, resizes the surface, quits on close.
#[derive(Debug)]
struct Runner {
    window: WindowId,
    surface: PhysicalSize,
    suspended: bool,
    focused: bool,
}

impl Runner {
    fn new(platform: &mut impl PlatformBackend) -> PlatformResult<Self> {
        let window = platform.create_window(&WindowConfig::new("runner"))?;
        let surface = platform.window_info(window)?.inner_size;
        Ok(Self {
            window,
            surface,
            suspended: false,
            focused: false,
        })
    }

    fn frame(&mut self, platform: &mut impl PlatformBackend) -> PlatformResult<Frame> {
        let mut frame = Frame::default();
        for event in platform.pump(Duration::from_millis(16))?.iter() {
            match event {
                PlatformEvent::CloseRequested { window } if *window == self.window => {
                    platform.close_window(*window)?;
                    frame.quit = true;
                    return Ok(frame);
                }
                PlatformEvent::Resized { size, .. } => {
                    self.surface = *size;
                    frame.surface_size = Some(*size);
                }
                PlatformEvent::Minimized { .. } => self.suspended = true,
                PlatformEvent::Restored { .. } => self.suspended = false,
                PlatformEvent::Focused { focused, .. } => self.focused = *focused,
                _ => {}
            }
        }
        frame.rendered = !self.suspended && !self.surface.is_empty();
        Ok(frame)
    }
}

#[test]
fn the_editor_slice() {
    let mut platform = ScriptedPlatform::new();
    let mut runner = Runner::new(&mut platform).unwrap();
    let window = runner.window;

    let first = runner.frame(&mut platform).unwrap();
    assert!(first.rendered);
    assert_eq!(first.surface_size, Some(PhysicalSize::new(1280, 720)));

    platform.set_focus(window, true).unwrap();
    platform
        .resize(window, PhysicalSize::new(1024, 768))
        .unwrap();
    let resized = runner.frame(&mut platform).unwrap();
    assert_eq!(resized.surface_size, Some(PhysicalSize::new(1024, 768)));
    assert!(runner.focused);

    // Moving to a 200% display keeps the logical size and doubles the surface.
    platform.set_scale_factor(window, 2.0).unwrap();
    let dpi = runner.frame(&mut platform).unwrap();
    assert_eq!(dpi.surface_size, Some(PhysicalSize::new(2048, 1536)));

    // Minimized: no rendering until restored.
    platform.minimize(window).unwrap();
    assert!(!runner.frame(&mut platform).unwrap().rendered);
    assert!(!runner.frame(&mut platform).unwrap().rendered);
    platform.restore(window).unwrap();
    assert!(runner.frame(&mut platform).unwrap().rendered);

    platform.request_close(window).unwrap();
    assert!(runner.frame(&mut platform).unwrap().quit);
    assert!(platform.windows().is_empty());
    assert_eq!(
        platform.window_info(window).unwrap_err().code(),
        "platform.unknown_window"
    );
}

/// Records every event stream of a scripted session.
fn session(platform: &mut ScriptedPlatform) -> PlatformResult<Vec<TimedEvent>> {
    let window = platform.create_window(&WindowConfig::new("rec"))?;
    let mut recorded = Vec::new();
    platform.cursor_inside(window, true)?;
    platform.raw_mouse_motion(4.0, -2.0);
    recorded.extend(platform.pump(Duration::from_millis(16))?);
    recorded.extend(platform.pump(Duration::from_millis(16))?);
    platform.resize(window, PhysicalSize::new(640, 480))?;
    platform.request_close(window)?;
    recorded.extend(platform.pump(Duration::from_millis(16))?);
    Ok(recorded)
}

#[test]
fn event_streams_are_deterministic_data() {
    let first = session(&mut ScriptedPlatform::new()).unwrap();
    let second = session(&mut ScriptedPlatform::new()).unwrap();
    assert_eq!(first, second);
    assert_eq!(first.len(), 5);
    // Timestamps come from the simulated clock: only the idle second frame waited (16 ms).
    let last = first.last().unwrap();
    assert_eq!(last.time.as_duration(), Duration::from_millis(16));
}

#[test]
fn a_runner_generic_over_the_backend_compiles_for_the_os_platform() {
    fn assert_backend<P: PlatformBackend>() {}
    assert_backend::<pragma_platform::Platform>();
    assert_backend::<ScriptedPlatform>();
}
