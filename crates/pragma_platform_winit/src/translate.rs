//! Translation of winit's values into the platform's data. Pure functions, one per backend
//! value kind, so every kind is tested without a display (winit's `KeyEvent` and device ids
//! cannot be built outside winit; their fields go through these functions).

use pragma_platform_core::{
    ButtonState, CursorGrab, KeyCode, LogicalKey, Modifiers, MouseButton, NamedKey, NativeKeyCode,
    PhysicalKey, PhysicalPosition, PhysicalSize, ScrollDelta,
};
use winit::dpi;
use winit::event::{ElementState, MouseButton as WMouseButton, MouseScrollDelta};
use winit::keyboard::{
    Key as WKey, KeyCode as WKeyCode, ModifiersState, NamedKey as WNamedKey,
    NativeKeyCode as WNativeKeyCode, PhysicalKey as WPhysicalKey,
};
use winit::window::CursorGrabMode;

macro_rules! map_key_codes {
    ($($name:ident),* $(,)?) => {
        /// The platform's key code for a winit key code; `None` for codes the platform does not
        /// name.
        pub(crate) fn key_code(code: WKeyCode) -> Option<KeyCode> {
            match code {
                $(WKeyCode::$name => Some(KeyCode::$name),)*
                _ => None,
            }
        }

        #[cfg(test)]
        pub(crate) const WINIT_KEY_CODES: &[WKeyCode] = &[$(WKeyCode::$name),*];
    };
}

pragma_platform_core::__for_each_key_code!(map_key_codes);

macro_rules! map_named_keys {
    ($($name:ident),* $(,)?) => {
        /// The platform's named key for a winit named key.
        pub(crate) fn named_key(key: WNamedKey) -> Option<NamedKey> {
            match key {
                $(WNamedKey::$name => Some(NamedKey::$name),)*
                _ => None,
            }
        }

        #[cfg(test)]
        pub(crate) const WINIT_NAMED_KEYS: &[WNamedKey] = &[$(WNamedKey::$name),*];
    };
}

pragma_platform_core::__for_each_named_key!(map_named_keys);

/// The OS's own key code.
pub(crate) fn native_key_code(code: WNativeKeyCode) -> NativeKeyCode {
    match code {
        WNativeKeyCode::Windows(scancode) => NativeKeyCode::Windows(scancode),
        WNativeKeyCode::Xkb(keycode) => NativeKeyCode::Xkb(keycode),
        _ => NativeKeyCode::Unidentified,
    }
}

/// The physical key.
pub(crate) fn physical_key(key: WPhysicalKey) -> PhysicalKey {
    match key {
        WPhysicalKey::Code(code) => key_code(code).map_or(
            PhysicalKey::Unidentified(NativeKeyCode::Unidentified),
            PhysicalKey::Code,
        ),
        WPhysicalKey::Unidentified(native) => PhysicalKey::Unidentified(native_key_code(native)),
    }
}

/// The logical key.
pub(crate) fn logical_key(key: &WKey) -> LogicalKey {
    match key {
        WKey::Named(named) => named_key(*named).map_or(LogicalKey::Unidentified, LogicalKey::Named),
        WKey::Character(text) => LogicalKey::Character(text.as_str().to_owned()),
        WKey::Dead(accent) => LogicalKey::Dead(*accent),
        WKey::Unidentified(_) => LogicalKey::Unidentified,
    }
}

/// Pressed or released.
pub(crate) fn button_state(state: ElementState) -> ButtonState {
    match state {
        ElementState::Pressed => ButtonState::Pressed,
        ElementState::Released => ButtonState::Released,
    }
}

/// The held modifiers.
pub(crate) fn modifiers(state: ModifiersState) -> Modifiers {
    Modifiers::from_flags(
        state.shift_key(),
        state.control_key(),
        state.alt_key(),
        state.super_key(),
    )
}

/// The mouse button.
pub(crate) fn mouse_button(button: WMouseButton) -> MouseButton {
    match button {
        WMouseButton::Left => MouseButton::Left,
        WMouseButton::Right => MouseButton::Right,
        WMouseButton::Middle => MouseButton::Middle,
        WMouseButton::Back => MouseButton::Back,
        WMouseButton::Forward => MouseButton::Forward,
        WMouseButton::Other(number) => MouseButton::Other(number),
    }
}

/// The scroll delta.
pub(crate) fn scroll_delta(delta: MouseScrollDelta) -> ScrollDelta {
    match delta {
        MouseScrollDelta::LineDelta(x, y) => ScrollDelta::Lines { x, y },
        MouseScrollDelta::PixelDelta(position) => ScrollDelta::Pixels {
            x: position.x,
            y: position.y,
        },
    }
}

/// The text a key press inserts into a text field: `None` for releases, synthetic events and
/// text made only of control characters (Backspace, Enter, Escape produce those).
pub(crate) fn text_input(
    text: Option<&str>,
    state: ElementState,
    synthetic: bool,
) -> Option<String> {
    if synthetic || state == ElementState::Released {
        return None;
    }
    let text: String = text?.chars().filter(|c| !c.is_control()).collect();
    (!text.is_empty()).then_some(text)
}

/// A physical size.
pub(crate) fn size(size: dpi::PhysicalSize<u32>) -> PhysicalSize {
    PhysicalSize::new(size.width, size.height)
}

/// A physical position.
pub(crate) fn position(position: dpi::PhysicalPosition<f64>) -> PhysicalPosition {
    PhysicalPosition::new(position.x, position.y)
}

/// The winit grab mode for a grab.
pub(crate) fn cursor_grab_mode(grab: CursorGrab) -> CursorGrabMode {
    match grab {
        CursorGrab::Confined => CursorGrabMode::Confined,
        CursorGrab::Locked => CursorGrabMode::Locked,
        _ => CursorGrabMode::None,
    }
}

/// Whether the window is minimized after an observation: what the OS reports when it reports
/// it; otherwise a resize to an empty size (how Windows reports minimizing) or to a real size;
/// otherwise unchanged.
pub(crate) fn minimized_after(
    was_minimized: bool,
    os_report: Option<bool>,
    resized_to: Option<PhysicalSize>,
) -> bool {
    match (os_report, resized_to) {
        (Some(minimized), _) => minimized,
        (None, Some(size)) => size.is_empty(),
        (None, None) => was_minimized,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_listed_winit_key_code_maps_by_name() {
        assert_eq!(WINIT_KEY_CODES.len(), KeyCode::ALL.len());
        for code in WINIT_KEY_CODES {
            let mapped = key_code(*code).unwrap();
            assert_eq!(mapped.name(), format!("{code:?}"));
            assert_eq!(
                physical_key(WPhysicalKey::Code(*code)),
                PhysicalKey::Code(mapped)
            );
        }
    }

    #[test]
    fn every_listed_winit_named_key_maps_by_name() {
        assert_eq!(WINIT_NAMED_KEYS.len(), NamedKey::ALL.len());
        for key in WINIT_NAMED_KEYS {
            let mapped = named_key(*key).unwrap();
            assert_eq!(mapped.name(), format!("{key:?}"));
            assert_eq!(logical_key(&WKey::Named(*key)), LogicalKey::Named(mapped));
        }
    }

    #[test]
    fn native_codes() {
        assert_eq!(
            physical_key(WPhysicalKey::Unidentified(WNativeKeyCode::Xkb(300))),
            PhysicalKey::Unidentified(NativeKeyCode::Xkb(300))
        );
        assert_eq!(
            native_key_code(WNativeKeyCode::Windows(0x5b)),
            NativeKeyCode::Windows(0x5b)
        );
        assert_eq!(
            native_key_code(WNativeKeyCode::MacOS(1)),
            NativeKeyCode::Unidentified
        );
        assert_eq!(
            native_key_code(WNativeKeyCode::Unidentified),
            NativeKeyCode::Unidentified
        );
    }

    #[test]
    fn logical_keys() {
        assert_eq!(
            logical_key(&WKey::Character("ü".into())),
            LogicalKey::Character("ü".into())
        );
        assert_eq!(
            logical_key(&WKey::Dead(Some('^'))),
            LogicalKey::Dead(Some('^'))
        );
        assert_eq!(
            logical_key(&WKey::Unidentified(winit::keyboard::NativeKey::Xkb(5))),
            LogicalKey::Unidentified
        );
    }

    #[test]
    fn buttons_states_and_modifiers() {
        assert_eq!(button_state(ElementState::Pressed), ButtonState::Pressed);
        assert_eq!(button_state(ElementState::Released), ButtonState::Released);
        let pairs = [
            (WMouseButton::Left, MouseButton::Left),
            (WMouseButton::Right, MouseButton::Right),
            (WMouseButton::Middle, MouseButton::Middle),
            (WMouseButton::Back, MouseButton::Back),
            (WMouseButton::Forward, MouseButton::Forward),
            (WMouseButton::Other(9), MouseButton::Other(9)),
        ];
        for (winit, ours) in pairs {
            assert_eq!(mouse_button(winit), ours);
        }
        assert_eq!(modifiers(ModifiersState::empty()), Modifiers::NONE);
        assert_eq!(
            modifiers(ModifiersState::SHIFT | ModifiersState::SUPER),
            Modifiers::SHIFT | Modifiers::SUPER
        );
        assert_eq!(
            modifiers(ModifiersState::CONTROL | ModifiersState::ALT),
            Modifiers::CONTROL | Modifiers::ALT
        );
    }

    #[test]
    fn scroll_deltas() {
        assert_eq!(
            scroll_delta(MouseScrollDelta::LineDelta(0.0, 1.0)),
            ScrollDelta::Lines { x: 0.0, y: 1.0 }
        );
        assert_eq!(
            scroll_delta(MouseScrollDelta::PixelDelta(dpi::PhysicalPosition::new(
                2.0, -3.5
            ))),
            ScrollDelta::Pixels { x: 2.0, y: -3.5 }
        );
    }

    #[test]
    fn text_from_keys() {
        assert_eq!(
            text_input(Some("a"), ElementState::Pressed, false),
            Some("a".into())
        );
        assert_eq!(text_input(Some("a"), ElementState::Released, false), None);
        assert_eq!(text_input(Some("a"), ElementState::Pressed, true), None);
        assert_eq!(text_input(Some("\r"), ElementState::Pressed, false), None);
        assert_eq!(
            text_input(Some("\u{8}"), ElementState::Pressed, false),
            None
        );
        assert_eq!(text_input(None, ElementState::Pressed, false), None);
        assert_eq!(
            text_input(Some("é\u{7f}"), ElementState::Pressed, false),
            Some("é".into())
        );
    }

    #[test]
    fn geometry_and_grabs() {
        assert_eq!(size(dpi::PhysicalSize::new(3, 4)), PhysicalSize::new(3, 4));
        assert_eq!(
            position(dpi::PhysicalPosition::new(1.5, 2.5)),
            PhysicalPosition::new(1.5, 2.5)
        );
        assert_eq!(cursor_grab_mode(CursorGrab::None), CursorGrabMode::None);
        assert_eq!(
            cursor_grab_mode(CursorGrab::Confined),
            CursorGrabMode::Confined
        );
        assert_eq!(cursor_grab_mode(CursorGrab::Locked), CursorGrabMode::Locked);
    }

    #[test]
    fn minimize_tracking() {
        let empty = Some(PhysicalSize::new(0, 0));
        let real = Some(PhysicalSize::new(800, 600));
        // The OS report wins.
        assert!(minimized_after(false, Some(true), real));
        assert!(!minimized_after(true, Some(false), empty));
        // Windows: a resize to 0 × 0 minimizes, a real size restores.
        assert!(minimized_after(false, None, empty));
        assert!(!minimized_after(true, None, real));
        // Nothing observed: unchanged.
        assert!(minimized_after(true, None, None));
        assert!(!minimized_after(false, None, None));
    }
}
