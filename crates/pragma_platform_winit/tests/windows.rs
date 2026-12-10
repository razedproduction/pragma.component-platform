//! Window lifecycle on a real window system: Xvfb and a headless Wayland compositor on Linux,
//! the desktop of the Windows CI runner.
//!
//! The OS event loop exists once per process and belongs to the main thread, so this test runs
//! without the libtest harness: `main` owns the main thread and runs the checks in order.
//!
//! Without a window system (no `DISPLAY` or `WAYLAND_DISPLAY` on Linux) the test is skipped,
//! unless `PRAGMA_PLATFORM_REQUIRE_DISPLAY=1` (set in CI) makes that a failure.
//! `PRAGMA_PLATFORM_BACKEND=x11|wayland` forces the Linux backend.

use std::process::ExitCode;
use std::time::{Duration, Instant};

use pragma_platform_core::raw_window_handle::{
    HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle,
};
use pragma_platform_core::{
    CursorGrab, LinuxBackend, LogicalSize, PlatformBackend, PlatformConfig, PlatformError,
    PlatformEvent, PlatformEvents, PlatformResult, WindowConfig, WindowId,
};
use pragma_platform_winit::WinitPlatform;

type Check = Result<(), String>;

fn main() -> ExitCode {
    if std::env::var_os(CHILD).is_some_and(|v| v == "no_display") {
        return no_display_child();
    }
    let required = std::env::var_os("PRAGMA_PLATFORM_REQUIRE_DISPLAY").is_some_and(|v| v == "1");
    if cfg!(target_os = "linux") && !has_display() {
        if required {
            eprintln!("windows: no DISPLAY or WAYLAND_DISPLAY, but a display is required");
            return ExitCode::FAILURE;
        }
        println!("windows: skipped (no DISPLAY or WAYLAND_DISPLAY)");
        return ExitCode::SUCCESS;
    }
    match run() {
        Ok(()) => {
            println!("windows: ok");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("windows: FAILED: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The variable that runs this binary as a child process for one check.
const CHILD: &str = "PRAGMA_PLATFORM_TEST_CHILD";

/// In a child process without any display variable: `new` must report `NoWindowSystem`.
fn no_display_child() -> ExitCode {
    match WinitPlatform::new(&PlatformConfig::default()) {
        Err(err) => {
            println!("{}", err.code());
            ExitCode::SUCCESS
        }
        Ok(_) => {
            println!("created");
            ExitCode::FAILURE
        }
    }
}

fn has_display() -> bool {
    ["DISPLAY", "WAYLAND_DISPLAY"]
        .iter()
        .any(|name| std::env::var_os(name).is_some_and(|value| !value.is_empty()))
}

fn backend() -> LinuxBackend {
    match std::env::var("PRAGMA_PLATFORM_BACKEND").as_deref() {
        Ok("x11") => LinuxBackend::X11,
        Ok("wayland") => LinuxBackend::Wayland,
        _ => LinuxBackend::Auto,
    }
}

fn step(name: &str, check: impl FnOnce() -> Check) -> Check {
    let started = Instant::now();
    check().map_err(|err| format!("{name}: {err}"))?;
    println!("  {name} ... ok ({} ms)", started.elapsed().as_millis());
    Ok(())
}

fn fail<T>(what: impl std::fmt::Display) -> Result<T, String> {
    Err(what.to_string())
}

fn ok<T>(result: PlatformResult<T>, what: &str) -> Result<T, String> {
    result.map_err(|err| format!("{what}: [{}] {err}", err.code()))
}

/// Pumps until `found` matches an event or `limit` passes; returns every event seen.
fn pump_until(
    platform: &mut WinitPlatform,
    limit: Duration,
    mut found: impl FnMut(&PlatformEvent) -> bool,
) -> Result<(bool, Vec<PlatformEvent>), String> {
    let started = Instant::now();
    let mut seen = Vec::new();
    while started.elapsed() < limit {
        let events: PlatformEvents = ok(platform.pump(Duration::from_millis(20)), "pump")?;
        for event in events.iter() {
            let hit = found(event);
            seen.push(event.clone());
            if hit {
                return Ok((true, seen));
            }
        }
    }
    Ok((false, seen))
}

fn expect_unknown<T: std::fmt::Debug>(
    result: PlatformResult<T>,
    window: WindowId,
    what: &str,
) -> Check {
    match result {
        Err(PlatformError::UnknownWindow(id)) if id == window => Ok(()),
        other => fail(format!(
            "{what} on a closed window: expected UnknownWindow, got {other:?}"
        )),
    }
}

fn run() -> Check {
    step(
        "invalid app id is rejected before the OS is touched",
        || match WinitPlatform::new(&PlatformConfig::default().with_app_id("../x")) {
            Err(PlatformError::InvalidAppId { .. }) => Ok(()),
            other => fail(format!("{other:?}")),
        },
    )?;

    #[cfg(target_os = "linux")]
    step("no window system: NoWindowSystem, not a panic", || {
        let exe = std::env::current_exe().map_err(|err| err.to_string())?;
        let output = std::process::Command::new(exe)
            .env(CHILD, "no_display")
            .env_remove("DISPLAY")
            .env_remove("WAYLAND_DISPLAY")
            .env_remove("WAYLAND_SOCKET")
            .output()
            .map_err(|err| err.to_string())?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        if output.status.success() && stdout.trim() == "platform.no_window_system" {
            Ok(())
        } else {
            fail(format!("{:?}: {stdout}", output.status))
        }
    })?;

    let config = PlatformConfig::default()
        .with_app_id("pragma-platform-test")
        .with_linux_backend(backend());
    let mut platform = ok(WinitPlatform::new(&config), "WinitPlatform::new")?;

    step(
        "a second platform is AlreadyCreated",
        || match WinitPlatform::new(&config) {
            Err(PlatformError::AlreadyCreated) => Ok(()),
            other => fail(format!("{other:?}")),
        },
    )?;

    let config = WindowConfig::new("pragma_platform test")
        .with_inner_size(LogicalSize::new(320.0, 240.0))
        .with_min_inner_size(LogicalSize::new(100.0, 100.0));
    let window = ok(platform.create_window(&config), "create_window")?;

    step(
        "create: the window, its scale factor and the initial size",
        || {
            if platform.windows() != [window] {
                return fail(format!("windows() = {:?}", platform.windows()));
            }
            let info = ok(platform.window_info(window), "window_info")?;
            if !(info.scale_factor.is_finite() && info.scale_factor > 0.0) {
                return fail(format!("scale factor {}", info.scale_factor));
            }
            if info.inner_size.is_empty() || info.title != "pragma_platform test" {
                return fail(format!("{info:?}"));
            }
            let (found, seen) = pump_until(
                &mut platform,
                Duration::from_secs(5),
                |event| matches!(event, PlatformEvent::Resized { window: w, .. } if *w == window),
            )?;
            if !found {
                return fail(format!("no initial Resized; saw {seen:?}"));
            }
            println!("    {info:?}");
            Ok(())
        },
    )?;

    step(
        "handles: raw-window-handle window and display handles",
        || {
            let handles = ok(platform.window_handles(window), "window_handles")?;
            let raw_window = handles
                .window_handle()
                .map_err(|err| format!("window_handle: {err}"))?
                .as_raw();
            let raw_display = handles
                .display_handle()
                .map_err(|err| format!("display_handle: {err}"))?
                .as_raw();
            let expected = match (raw_window, raw_display) {
                (RawWindowHandle::Win32(_), RawDisplayHandle::Windows(_)) => cfg!(windows),
                (RawWindowHandle::Xlib(_), RawDisplayHandle::Xlib(_))
                | (RawWindowHandle::Xcb(_), RawDisplayHandle::Xcb(_))
                | (RawWindowHandle::Wayland(_), RawDisplayHandle::Wayland(_)) => {
                    cfg!(target_os = "linux")
                }
                _ => false,
            };
            if !expected || handles.is_null() || handles.window() != window {
                return fail(format!("{raw_window:?} / {raw_display:?}"));
            }
            Ok(())
        },
    )?;

    step("resize: request_inner_size arrives as Resized", || {
        let scale = ok(platform.window_info(window), "window_info")?.scale_factor;
        let target = LogicalSize::new(400.0, 300.0).to_physical(scale);
        ok(
            platform.request_inner_size(window, LogicalSize::new(400.0, 300.0)),
            "request_inner_size",
        )?;
        let (found, seen) = pump_until(&mut platform, Duration::from_secs(5), |event| {
            *event
                == PlatformEvent::Resized {
                    window,
                    size: target,
                }
        })?;
        let info = ok(platform.window_info(window), "window_info")?;
        if !found && info.inner_size != target {
            return fail(format!("expected {target:?}; info {info:?}; saw {seen:?}"));
        }
        match platform.request_inner_size(window, LogicalSize::new(f64::NAN, 1.0)) {
            Err(PlatformError::InvalidConfig { .. }) => Ok(()),
            other => fail(format!("NaN size: {other:?}")),
        }
    })?;

    step("title, visibility, focus and the cursor", || {
        ok(platform.set_title(window, "renamed"), "set_title")?;
        if ok(platform.window_info(window), "window_info")?.title != "renamed" {
            return fail("title not recorded");
        }
        ok(platform.set_visible(window, false), "hide")?;
        ok(platform.pump(Duration::from_millis(20)), "pump")?;
        ok(platform.set_visible(window, true), "show")?;
        ok(platform.focus_window(window), "focus_window")?;
        ok(platform.set_cursor_visible(window, false), "hide cursor")?;
        ok(platform.set_cursor_visible(window, true), "show cursor")?;
        // A window system without a window manager may refuse grabs; refusal is a value.
        for grab in [CursorGrab::Confined, CursorGrab::Locked] {
            match platform.set_cursor_grab(window, grab) {
                Ok(applied) => println!("    grab {grab:?} -> {applied:?}"),
                Err(PlatformError::Unsupported { what }) => println!("    grab {grab:?}: {what}"),
                Err(other) => return fail(format!("grab {grab:?}: {other:?}")),
            }
        }
        let released = ok(
            platform.set_cursor_grab(window, CursorGrab::None),
            "release grab",
        )?;
        if released != CursorGrab::None {
            return fail(format!("release -> {released:?}"));
        }
        ok(platform.pump(Duration::from_millis(20)), "pump").map(drop)
    })?;

    step(
        "minimize and restore (reported where the window system applies them)",
        || {
            ok(platform.set_minimized(window, true), "minimize")?;
            let (minimized, _) = pump_until(&mut platform, Duration::from_secs(2), |event| {
                *event == PlatformEvent::Minimized { window }
            })?;
            ok(platform.set_minimized(window, false), "restore")?;
            let (restored, _) = if minimized {
                pump_until(&mut platform, Duration::from_secs(2), |event| {
                    *event == PlatformEvent::Restored { window }
                })?
            } else {
                (false, Vec::new())
            };
            println!("    minimized reported: {minimized}, restored reported: {restored}");
            if cfg!(windows) && !(minimized && restored) {
                return fail("Windows applies minimize: both events are expected");
            }
            Ok(())
        },
    )?;

    step("pump waits at most its timeout", || {
        let started = Instant::now();
        ok(platform.pump(Duration::from_millis(50)), "pump")?;
        if started.elapsed() > Duration::from_secs(2) {
            return fail(format!("pump(50 ms) took {:?}", started.elapsed()));
        }
        ok(platform.pump(Duration::ZERO), "poll").map(drop)
    })?;

    step("a waker on another thread ends the wait", || {
        let waker = platform.waker();
        let thread = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(50));
            waker.wake()
        });
        let started = Instant::now();
        let (woken, seen) = pump_until(&mut platform, Duration::from_secs(10), |event| {
            *event == PlatformEvent::WakeRequested
        })?;
        let woke = thread
            .join()
            .map_err(|_| "the waking thread panicked".to_owned())?;
        ok(woke, "wake")?;
        if !woken {
            return fail(format!("no WakeRequested; saw {seen:?}"));
        }
        println!("    woken after {} ms", started.elapsed().as_millis());
        Ok(())
    })?;

    step(
        "close: the id is unknown afterwards, nothing panics",
        || {
            let handles = ok(platform.window_handles(window), "window_handles")?;
            ok(platform.close_window(window), "close_window")?;
            if !platform.windows().is_empty() {
                return fail(format!("windows() = {:?}", platform.windows()));
            }
            // The handles keep the OS window alive for a surface that still uses it.
            handles
                .window_handle()
                .map_err(|err| format!("handles after close: {err}"))?;
            drop(handles);
            expect_unknown(platform.close_window(window), window, "close_window")?;
            expect_unknown(platform.window_info(window), window, "window_info")?;
            expect_unknown(platform.set_title(window, "x"), window, "set_title")?;
            expect_unknown(
                platform.request_inner_size(window, LogicalSize::new(10.0, 10.0)),
                window,
                "request_inner_size",
            )?;
            expect_unknown(
                platform.set_minimized(window, true),
                window,
                "set_minimized",
            )?;
            expect_unknown(platform.set_visible(window, true), window, "set_visible")?;
            expect_unknown(platform.focus_window(window), window, "focus_window")?;
            expect_unknown(
                platform.set_cursor_visible(window, true),
                window,
                "set_cursor_visible",
            )?;
            expect_unknown(
                platform.set_cursor_grab(window, CursorGrab::Locked),
                window,
                "set_cursor_grab",
            )?;
            expect_unknown(platform.window_handles(window), window, "window_handles")?;
            let (_, seen) = pump_until(&mut platform, Duration::from_millis(200), |_| false)?;
            if seen.iter().any(|event| event.window() == Some(window)) {
                return fail(format!("events of the closed window: {seen:?}"));
            }
            Ok(())
        },
    )?;

    step("a new window after close gets a new id", || {
        let again = ok(
            platform.create_window(&WindowConfig::new("again").with_visible(false)),
            "create_window",
        )?;
        if again == window || platform.windows() != [again] {
            return fail(format!("{again:?} vs {window:?}"));
        }
        if ok(platform.window_info(again), "window_info")?.visible {
            return fail("the hidden window is recorded as visible");
        }
        ok(platform.close_window(again), "close_window")
    })?;

    let waker = platform.waker();
    drop(platform);
    step(
        "a waker of a dropped platform reports EventLoopClosed",
        || match waker.wake() {
            Err(PlatformError::EventLoopClosed) => Ok(()),
            other => fail(format!("{other:?}")),
        },
    )?;

    step(
        "outside the main thread: NotMainThread (or AlreadyCreated)",
        || {
            let result =
                std::thread::spawn(|| WinitPlatform::new(&PlatformConfig::default()).map(drop))
                    .join()
                    .map_err(|_| "the thread panicked".to_owned())?;
            match result {
                Err(PlatformError::NotMainThread) => Ok(()),
                // Where the thread cannot be told without FFI (Windows), winit's process-wide
                // "created once" check answers first.
                Err(PlatformError::AlreadyCreated) if !cfg!(target_os = "linux") => Ok(()),
                other => fail(format!("{other:?}")),
            }
        },
    )
}
