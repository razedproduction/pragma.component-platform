use std::ops::ControlFlow;

use pragma_platform_core::{KeyCode, LogicalKey, PhysicalKey, run_frames};

use super::*;

fn events(platform: &mut ScriptedPlatform) -> Vec<PlatformEvent> {
    platform
        .pump(Duration::ZERO)
        .unwrap()
        .iter()
        .cloned()
        .collect()
}

fn open(platform: &mut ScriptedPlatform) -> WindowId {
    let window = platform.create_window(&WindowConfig::new("t")).unwrap();
    platform.pump(Duration::ZERO).unwrap();
    window
}

#[test]
fn lifecycle() {
    let mut platform = ScriptedPlatform::new();
    let config = WindowConfig::new("editor").with_inner_size(LogicalSize::new(640.0, 480.0));
    let window = platform.create_window(&config).unwrap();
    assert_eq!(platform.windows(), [window]);
    assert_eq!(
        events(&mut platform),
        [PlatformEvent::Resized {
            window,
            size: PhysicalSize::new(640, 480)
        }]
    );
    platform.set_title(window, "renamed").unwrap();
    assert_eq!(platform.window_info(window).unwrap().title, "renamed");
    platform
        .request_inner_size(window, LogicalSize::new(800.0, 600.0))
        .unwrap();
    assert_eq!(
        events(&mut platform),
        [PlatformEvent::Resized {
            window,
            size: PhysicalSize::new(800, 600)
        }]
    );
    platform.close_window(window).unwrap();
    assert!(platform.windows().is_empty());
    assert!(events(&mut platform).is_empty());
}

#[test]
fn ids_are_never_reused() {
    let mut platform = ScriptedPlatform::new();
    let a = open(&mut platform);
    platform.close_window(a).unwrap();
    let b = open(&mut platform);
    assert_ne!(a, b);
    assert!(matches!(platform.window_info(a), Err(PlatformError::UnknownWindow(id)) if id == a));
}

#[test]
fn closed_and_unknown_windows_are_errors_not_panics() {
    let mut platform = ScriptedPlatform::new();
    let closed = open(&mut platform);
    platform.close_window(closed).unwrap();
    for window in [closed, WindowId::from_raw(999)] {
        let unknown = |result: PlatformResult<()>| {
            assert!(matches!(result, Err(PlatformError::UnknownWindow(id)) if id == window));
        };
        unknown(platform.close_window(window));
        unknown(platform.window_info(window).map(drop));
        unknown(platform.set_title(window, "x"));
        unknown(platform.request_inner_size(window, LogicalSize::new(1.0, 1.0)));
        unknown(platform.set_minimized(window, true));
        unknown(platform.set_visible(window, true));
        unknown(platform.focus_window(window));
        unknown(platform.set_cursor_visible(window, false));
        unknown(
            platform
                .set_cursor_grab(window, CursorGrab::Locked)
                .map(drop),
        );
        unknown(platform.window_handles(window).map(drop));
        unknown(platform.request_close(window));
        unknown(platform.resize(window, PhysicalSize::new(1, 1)));
        unknown(platform.set_scale_factor(window, 2.0));
        unknown(platform.set_focus(window, true));
        unknown(platform.minimize(window));
        unknown(platform.restore(window));
        unknown(platform.occlude(window, true));
        unknown(platform.text(window, "a"));
        unknown(platform.modifiers(window, Modifiers::NONE));
        unknown(platform.mouse_button(window, MouseButton::Left, ButtonState::Pressed));
        unknown(platform.cursor_moved(window, PhysicalPosition::default()));
        unknown(platform.cursor_inside(window, true));
        unknown(platform.wheel(window, ScrollDelta::Lines { x: 0.0, y: 1.0 }));
        let key = KeyEvent::new(
            PhysicalKey::Code(KeyCode::KeyA),
            LogicalKey::Unidentified,
            ButtonState::Pressed,
        );
        unknown(platform.key(window, key));
    }
    assert!(events(&mut platform).is_empty());
}

#[test]
fn closing_drops_the_windows_queued_events() {
    let mut platform = ScriptedPlatform::new();
    let a = open(&mut platform);
    let b = open(&mut platform);
    platform.request_close(a).unwrap();
    platform.request_close(b).unwrap();
    platform.raw_mouse_motion(1.0, 1.0);
    platform.close_window(a).unwrap();
    assert_eq!(
        events(&mut platform),
        [
            PlatformEvent::CloseRequested { window: b },
            PlatformEvent::RawMouseMotion { dx: 1.0, dy: 1.0 },
        ]
    );
}

#[test]
fn minimize_and_restore() {
    let mut platform = ScriptedPlatform::new();
    let window = open(&mut platform);
    platform.minimize(window).unwrap();
    platform.minimize(window).unwrap();
    assert!(platform.window_info(window).unwrap().minimized);
    platform.restore(window).unwrap();
    // Windows reports minimizing as a 0 × 0 resize.
    platform.resize(window, PhysicalSize::new(0, 0)).unwrap();
    platform.set_minimized(window, false).unwrap();
    assert_eq!(
        events(&mut platform),
        [
            PlatformEvent::Minimized { window },
            PlatformEvent::Restored { window },
            PlatformEvent::Minimized { window },
            PlatformEvent::Restored { window },
        ]
    );
    // The last real size is kept while minimized.
    assert_eq!(
        platform.window_info(window).unwrap().inner_size,
        PhysicalSize::new(1280, 720)
    );
}

#[test]
fn focus_moves_between_windows() {
    let mut platform = ScriptedPlatform::new();
    let a = open(&mut platform);
    let b = open(&mut platform);
    platform.focus_window(a).unwrap();
    platform.set_focus(b, true).unwrap();
    assert_eq!(
        events(&mut platform),
        [
            PlatformEvent::Focused {
                window: a,
                focused: true
            },
            PlatformEvent::Focused {
                window: a,
                focused: false
            },
            PlatformEvent::Focused {
                window: b,
                focused: true
            },
        ]
    );
    assert!(!platform.window_info(a).unwrap().focused);
    assert!(platform.window_info(b).unwrap().focused);
}

#[test]
fn scale_factor_changes() {
    let mut platform = ScriptedPlatform::new().with_scale_factor(1.25).unwrap();
    let window = open(&mut platform);
    assert_eq!(
        platform.window_info(window).unwrap().inner_size,
        PhysicalSize::new(1600, 900)
    );
    platform.set_scale_factor(window, 1.25).unwrap();
    assert!(events(&mut platform).is_empty());
    assert!(platform.set_scale_factor(window, 0.0).is_err());
    assert!(platform.set_scale_factor(window, f64::NAN).is_err());
    assert!(ScriptedPlatform::new().with_scale_factor(-1.0).is_err());
    platform.set_scale_factor(window, 2.0).unwrap();
    let info = platform.window_info(window).unwrap();
    assert_eq!(info.inner_size, PhysicalSize::new(2560, 1440));
    assert_eq!(info.logical_size(), LogicalSize::new(1280.0, 720.0));
}

#[test]
fn cursor_grab_falls_back_to_confined() {
    let mut platform = ScriptedPlatform::new().with_locked_grab_supported(false);
    let window = open(&mut platform);
    assert_eq!(
        platform
            .set_cursor_grab(window, CursorGrab::Locked)
            .unwrap(),
        CursorGrab::Confined
    );
    platform.set_cursor_visible(window, false).unwrap();
    let info = platform.window_info(window).unwrap();
    assert_eq!(info.cursor_grab, CursorGrab::Confined);
    assert!(!info.cursor_visible);
    assert_eq!(
        platform.set_cursor_grab(window, CursorGrab::None).unwrap(),
        CursorGrab::None
    );

    let mut locking = ScriptedPlatform::new();
    let window = open(&mut locking);
    assert_eq!(
        locking.set_cursor_grab(window, CursorGrab::Locked).unwrap(),
        CursorGrab::Locked
    );
}

#[test]
fn input_events_in_order() {
    let mut platform = ScriptedPlatform::new();
    let window = open(&mut platform);
    let key = KeyEvent::new(
        PhysicalKey::Code(KeyCode::KeyW),
        LogicalKey::Character("w".into()),
        ButtonState::Pressed,
    )
    .with_repeat(true);
    platform.cursor_inside(window, true).unwrap();
    platform.key(window, key.clone()).unwrap();
    platform.text(window, "w").unwrap();
    platform.modifiers(window, Modifiers::SHIFT).unwrap();
    platform
        .mouse_button(window, MouseButton::Right, ButtonState::Released)
        .unwrap();
    platform
        .cursor_moved(window, PhysicalPosition::new(3.0, 4.0))
        .unwrap();
    platform
        .wheel(window, ScrollDelta::Pixels { x: 0.0, y: -2.0 })
        .unwrap();
    platform.occlude(window, true).unwrap();
    platform.cursor_inside(window, false).unwrap();
    assert_eq!(
        events(&mut platform),
        [
            PlatformEvent::CursorEntered { window },
            PlatformEvent::Key { window, event: key },
            PlatformEvent::TextInput {
                window,
                text: "w".into()
            },
            PlatformEvent::ModifiersChanged {
                window,
                modifiers: Modifiers::SHIFT
            },
            PlatformEvent::MouseButton {
                window,
                button: MouseButton::Right,
                state: ButtonState::Released,
            },
            PlatformEvent::CursorMoved {
                window,
                position: PhysicalPosition::new(3.0, 4.0)
            },
            PlatformEvent::MouseWheel {
                window,
                delta: ScrollDelta::Pixels { x: 0.0, y: -2.0 }
            },
            PlatformEvent::Occluded {
                window,
                occluded: true
            },
            PlatformEvent::CursorLeft { window },
        ]
    );
}

#[test]
fn wakers_wake_once_per_pump_and_fail_after_drop() {
    let mut platform = ScriptedPlatform::new();
    let waker = platform.waker();
    let threads: Vec<_> = (0..4)
        .map(|_| {
            let waker = waker.clone();
            std::thread::spawn(move || waker.wake())
        })
        .collect();
    for thread in threads {
        thread.join().unwrap().unwrap();
    }
    assert_eq!(events(&mut platform), [PlatformEvent::WakeRequested]);
    assert!(events(&mut platform).is_empty());
    drop(platform);
    assert!(matches!(waker.wake(), Err(PlatformError::EventLoopClosed)));
}

#[test]
fn the_clock_advances_only_when_idle() {
    let mut platform = ScriptedPlatform::new();
    let window = open(&mut platform);
    assert_eq!(platform.now(), Timestamp::ZERO);
    platform.pump(Duration::from_millis(16)).unwrap();
    assert_eq!(platform.now().as_duration(), Duration::from_millis(16));
    platform.request_close(window).unwrap();
    let batch = platform.pump(Duration::from_millis(16)).unwrap();
    assert_eq!(platform.now().as_duration(), Duration::from_millis(16));
    assert_eq!(
        batch.timed()[0].time.as_duration(),
        Duration::from_millis(16)
    );
    platform.advance(Duration::from_secs(1));
    assert_eq!(platform.now().as_duration(), Duration::from_millis(1016));
    assert_eq!(platform.pump_count(), 3);
}

#[test]
fn creation_validates_and_can_fail() {
    let mut platform = ScriptedPlatform::new();
    let bad = WindowConfig::new("x").with_inner_size(LogicalSize::new(-1.0, 10.0));
    assert_eq!(
        platform.create_window(&bad).unwrap_err().code(),
        "platform.invalid_config"
    );
    platform.fail_next_window_creation("out of handles");
    assert!(matches!(
        platform.create_window(&WindowConfig::default()),
        Err(PlatformError::WindowCreation { reason }) if reason == "out of handles"
    ));
    let hidden = platform
        .create_window(&WindowConfig::new("h").with_visible(false))
        .unwrap();
    assert!(!platform.window_info(hidden).unwrap().visible);
    platform.set_visible(hidden, true).unwrap();
    assert!(platform.window_info(hidden).unwrap().visible);
    assert!(
        platform
            .request_inner_size(hidden, LogicalSize::new(f64::NAN, 1.0))
            .is_err()
    );
    assert!(platform.window_handles(hidden).unwrap().is_null());
    assert_eq!(platform.pending_events(), 1);
}

#[test]
fn run_frames_stops_on_close() {
    let mut platform = ScriptedPlatform::new();
    let window = open(&mut platform);
    let mut frames = 0;
    let result: Result<(), PlatformError> = run_frames(
        &mut platform,
        Duration::from_millis(16),
        |platform, events| {
            frames += 1;
            if frames == 3 {
                platform.request_close(window)?;
            }
            if events.close_requested(window) {
                platform.close_window(window)?;
                return Ok(ControlFlow::Break(()));
            }
            Ok(ControlFlow::Continue(()))
        },
    );
    result.unwrap();
    assert_eq!(frames, 4);
    assert!(platform.windows().is_empty());
}

#[test]
fn file_drags_are_ordered_and_scoped_to_live_windows() {
    let mut platform = ScriptedPlatform::new();
    let window = open(&mut platform);
    let other = open(&mut platform);
    platform.hover_file(window, "a").unwrap();
    platform.drop_file(other, "ignored").unwrap();
    platform.hover_file(window, "b").unwrap();
    platform.cancel_file_hover(window).unwrap();
    platform.close_window(other).unwrap();
    assert!(
        matches!(platform.drop_file(other, "late"), Err(PlatformError::UnknownWindow(id)) if id == other)
    );
    platform.drop_file(window, "models/木.glb").unwrap();
    assert_eq!(
        events(&mut platform),
        [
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
                path: "models/木.glb".into()
            },
        ]
    );
}
