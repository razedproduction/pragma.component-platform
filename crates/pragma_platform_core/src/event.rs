//! [`PlatformEvent`]: OS events as plain data (DECISIONS #5).

use std::path::PathBuf;
use std::time::Duration;

use crate::{ButtonState, KeyEvent, Modifiers, PhysicalPosition, PhysicalSize, WindowId};

/// A mouse button.
///
/// ```
/// use pragma_platform_core::MouseButton;
///
/// assert_ne!(MouseButton::Left, MouseButton::Other(4));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MouseButton {
    /// The primary button.
    Left,
    /// The secondary button.
    Right,
    /// The wheel button.
    Middle,
    /// The "back" side button.
    Back,
    /// The "forward" side button.
    Forward,
    /// Another button, by the OS's number.
    Other(u16),
}

/// How far a wheel or a touchpad scrolled.
///
/// ```
/// use pragma_platform_core::ScrollDelta;
///
/// // One notch of a classic wheel, away from the user.
/// let delta = ScrollDelta::Lines { x: 0.0, y: 1.0 };
/// assert!(matches!(delta, ScrollDelta::Lines { .. }));
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum ScrollDelta {
    /// In lines (wheels with notches). Positive `y`: the wheel turned away from the user, the
    /// content should move down (revealing what is above); positive `x`: the content should
    /// move right.
    Lines {
        /// Horizontal lines.
        x: f32,
        /// Vertical lines.
        y: f32,
    },
    /// In physical pixels (touchpads, smooth wheels), with the same signs as `Lines`.
    Pixels {
        /// Horizontal pixels.
        x: f64,
        /// Vertical pixels.
        y: f64,
    },
}

/// An event of the OS, as data: no references into the backend, so events can be stored,
/// compared, recorded and replayed (DECISIONS #5). Window events carry the [`WindowId`] they
/// belong to; device events (raw mouse motion) carry none.
///
/// The events are raw: keys are not mapped to actions, motion is not smoothed (the input
/// component does that).
///
/// ```
/// use pragma_platform_core::{PhysicalSize, PlatformEvent, WindowId};
///
/// let window = WindowId::from_raw(1);
/// let event = PlatformEvent::Resized { window, size: PhysicalSize::new(800, 600) };
/// assert_eq!(event.window(), Some(window));
/// assert_eq!(PlatformEvent::WakeRequested.window(), None);
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum PlatformEvent {
    /// One file is hovering over the window. A drag can include several files.
    FileHovered {
        /// The target window.
        window: WindowId,
        /// The native path as delivered by the backend.
        path: PathBuf,
    },
    /// One file was dropped. A prior hover is not required.
    FileDropped {
        /// The target window.
        window: WindowId,
        /// The native path as delivered by the backend.
        path: PathBuf,
    },
    /// The drag left the window. Clear all hovered files for this window together.
    FileHoverCancelled {
        /// The window the drag left.
        window: WindowId,
    },
    /// The user asked to close the window (the close button, Alt+F4). The window stays open
    /// until the host closes it.
    CloseRequested {
        /// The window.
        window: WindowId,
    },
    /// The client area changed size, in physical pixels. A minimized window does not report an
    /// empty size; it reports [`PlatformEvent::Minimized`].
    Resized {
        /// The window.
        window: WindowId,
        /// The new size of the client area.
        size: PhysicalSize,
    },
    /// The window moved to a display with another scale factor, or the user changed the scale.
    /// A [`PlatformEvent::Resized`] with the new physical size follows when the size changes.
    ScaleFactorChanged {
        /// The window.
        window: WindowId,
        /// The new scale factor (physical pixels per logical pixel).
        scale_factor: f64,
    },
    /// The window gained or lost the keyboard focus.
    Focused {
        /// The window.
        window: WindowId,
        /// Whether it has the focus now.
        focused: bool,
    },
    /// The window was minimized (iconified): rendering to it can stop.
    Minimized {
        /// The window.
        window: WindowId,
    },
    /// The window was restored from the minimized state.
    Restored {
        /// The window.
        window: WindowId,
    },
    /// The window became fully hidden by other windows (or visible again), where the OS reports
    /// it.
    Occluded {
        /// The window.
        window: WindowId,
        /// Whether it is hidden now.
        occluded: bool,
    },
    /// A key went down or up.
    Key {
        /// The window with the keyboard focus.
        window: WindowId,
        /// The key.
        event: KeyEvent,
    },
    /// The held modifiers changed.
    ModifiersChanged {
        /// The window with the keyboard focus.
        window: WindowId,
        /// The modifiers held now.
        modifiers: Modifiers,
    },
    /// Text typed into the window (what a text field inserts), without control characters.
    TextInput {
        /// The window with the keyboard focus.
        window: WindowId,
        /// The text.
        text: String,
    },
    /// A mouse button went down or up over the window.
    MouseButton {
        /// The window.
        window: WindowId,
        /// The button.
        button: MouseButton,
        /// Down or up.
        state: ButtonState,
    },
    /// The cursor moved over the window (absolute, in the client area's physical pixels).
    CursorMoved {
        /// The window.
        window: WindowId,
        /// The new position.
        position: PhysicalPosition,
    },
    /// The cursor entered the window's client area.
    CursorEntered {
        /// The window.
        window: WindowId,
    },
    /// The cursor left the window's client area.
    CursorLeft {
        /// The window.
        window: WindowId,
    },
    /// The wheel or touchpad scrolled over the window.
    MouseWheel {
        /// The window.
        window: WindowId,
        /// How far.
        delta: ScrollDelta,
    },
    /// Raw relative mouse motion, unaccelerated where the OS allows: what a fly camera reads
    /// while the cursor is grabbed. Not tied to a window; delivered while a window of the
    /// platform has the focus.
    RawMouseMotion {
        /// Horizontal motion in device units.
        dx: f64,
        /// Vertical motion in device units.
        dy: f64,
    },
    /// A [`Waker`](crate::Waker) woke the loop.
    WakeRequested,
}

impl PlatformEvent {
    /// The window the event belongs to; `None` for device and loop events.
    #[must_use]
    pub fn window(&self) -> Option<WindowId> {
        match self {
            Self::CloseRequested { window }
            | Self::FileHovered { window, .. }
            | Self::FileDropped { window, .. }
            | Self::FileHoverCancelled { window }
            | Self::Resized { window, .. }
            | Self::ScaleFactorChanged { window, .. }
            | Self::Focused { window, .. }
            | Self::Minimized { window }
            | Self::Restored { window }
            | Self::Occluded { window, .. }
            | Self::Key { window, .. }
            | Self::ModifiersChanged { window, .. }
            | Self::TextInput { window, .. }
            | Self::MouseButton { window, .. }
            | Self::CursorMoved { window, .. }
            | Self::CursorEntered { window }
            | Self::CursorLeft { window }
            | Self::MouseWheel { window, .. } => Some(*window),
            Self::RawMouseMotion { .. } | Self::WakeRequested => None,
        }
    }
}

/// When the platform received an event: the time since the platform was created. The backends
/// give no OS timestamps on every system, so the platform stamps events as it receives them;
/// the scripted backend uses its own clock, so recorded streams replay identically.
///
/// ```
/// use std::time::Duration;
/// use pragma_platform_core::Timestamp;
///
/// let t = Timestamp::from_duration(Duration::from_millis(16));
/// assert_eq!(t.as_duration().as_millis(), 16);
/// assert!(Timestamp::ZERO < t);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Timestamp(Duration);

impl Timestamp {
    /// The moment the platform was created.
    pub const ZERO: Self = Self(Duration::ZERO);

    /// A timestamp `since` the platform was created.
    #[must_use]
    pub const fn from_duration(since: Duration) -> Self {
        Self(since)
    }

    /// The time since the platform was created.
    #[must_use]
    pub const fn as_duration(self) -> Duration {
        self.0
    }
}

/// An event with the time it was received.
///
/// ```
/// use pragma_platform_core::{PlatformEvent, TimedEvent, Timestamp};
///
/// let timed = TimedEvent { time: Timestamp::ZERO, event: PlatformEvent::WakeRequested };
/// assert_eq!(timed.event, PlatformEvent::WakeRequested);
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct TimedEvent {
    /// When it was received.
    pub time: Timestamp,
    /// The event.
    pub event: PlatformEvent,
}

/// The events one [`pump`](crate::PlatformBackend::pump) returned, in the order the OS
/// delivered them.
///
/// ```
/// use pragma_platform_core::{PlatformEvent, PlatformEvents, Timestamp, WindowId};
///
/// let window = WindowId::from_raw(1);
/// let mut events = PlatformEvents::new();
/// events.push(Timestamp::ZERO, PlatformEvent::CloseRequested { window });
/// assert_eq!(events.len(), 1);
/// for event in events.iter() {
///     assert!(matches!(event, PlatformEvent::CloseRequested { .. }));
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PlatformEvents {
    events: Vec<TimedEvent>,
}

impl PlatformEvents {
    /// No events.
    #[must_use]
    pub const fn new() -> Self {
        Self { events: Vec::new() }
    }

    /// Appends an event (backends and tests build event lists with it).
    pub fn push(&mut self, time: Timestamp, event: PlatformEvent) {
        self.events.push(TimedEvent { time, event });
    }

    /// The number of events.
    #[must_use]
    pub fn len(&self) -> usize {
        self.events.len()
    }

    /// Whether there are no events.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    /// The events, in order.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = &PlatformEvent> + '_ {
        self.events.iter().map(|timed| &timed.event)
    }

    /// Keeps only the events for which `keep` returns true (a backend drops a closed window's
    /// queued events with it).
    pub fn retain(&mut self, mut keep: impl FnMut(&PlatformEvent) -> bool) {
        self.events.retain(|timed| keep(&timed.event));
    }

    /// Moves the events out, leaving the batch empty (its allocation is kept).
    #[must_use]
    pub fn take(&mut self) -> Self {
        Self {
            events: std::mem::take(&mut self.events),
        }
    }

    /// The events with their timestamps, in order.
    #[must_use]
    pub fn timed(&self) -> &[TimedEvent] {
        &self.events
    }

    /// The events of one window, in order.
    pub fn for_window(&self, window: WindowId) -> impl Iterator<Item = &PlatformEvent> + '_ {
        self.iter()
            .filter(move |event| event.window() == Some(window))
    }

    /// Whether the user asked to close `window` in this batch.
    #[must_use]
    pub fn close_requested(&self, window: WindowId) -> bool {
        self.iter()
            .any(|event| *event == PlatformEvent::CloseRequested { window })
    }
}

impl IntoIterator for PlatformEvents {
    type Item = TimedEvent;
    type IntoIter = std::vec::IntoIter<TimedEvent>;

    fn into_iter(self) -> Self::IntoIter {
        self.events.into_iter()
    }
}

impl<'a> IntoIterator for &'a PlatformEvents {
    type Item = &'a TimedEvent;
    type IntoIter = std::slice::Iter<'a, TimedEvent>;

    fn into_iter(self) -> Self::IntoIter {
        self.events.iter()
    }
}

impl Extend<TimedEvent> for PlatformEvents {
    fn extend<I: IntoIterator<Item = TimedEvent>>(&mut self, iter: I) {
        self.events.extend(iter);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{KeyCode, LogicalKey, PhysicalKey};

    #[test]
    fn every_window_event_names_its_window() {
        let window = WindowId::from_raw(9);
        let key = KeyEvent::new(
            PhysicalKey::Code(KeyCode::KeyA),
            LogicalKey::Unidentified,
            ButtonState::Pressed,
        );
        let events = [
            PlatformEvent::CloseRequested { window },
            PlatformEvent::FileHovered {
                window,
                path: "a".into(),
            },
            PlatformEvent::FileDropped {
                window,
                path: "a".into(),
            },
            PlatformEvent::FileHoverCancelled { window },
            PlatformEvent::Resized {
                window,
                size: PhysicalSize::new(1, 1),
            },
            PlatformEvent::ScaleFactorChanged {
                window,
                scale_factor: 2.0,
            },
            PlatformEvent::Focused {
                window,
                focused: true,
            },
            PlatformEvent::Minimized { window },
            PlatformEvent::Restored { window },
            PlatformEvent::Occluded {
                window,
                occluded: true,
            },
            PlatformEvent::Key { window, event: key },
            PlatformEvent::ModifiersChanged {
                window,
                modifiers: Modifiers::SHIFT,
            },
            PlatformEvent::TextInput {
                window,
                text: "a".into(),
            },
            PlatformEvent::MouseButton {
                window,
                button: MouseButton::Left,
                state: ButtonState::Released,
            },
            PlatformEvent::CursorMoved {
                window,
                position: PhysicalPosition::new(1.0, 2.0),
            },
            PlatformEvent::CursorEntered { window },
            PlatformEvent::CursorLeft { window },
            PlatformEvent::MouseWheel {
                window,
                delta: ScrollDelta::Pixels { x: 0.0, y: 3.0 },
            },
        ];
        for event in &events {
            assert_eq!(event.window(), Some(window), "{event:?}");
        }
        assert_eq!(
            PlatformEvent::RawMouseMotion { dx: 1.0, dy: 0.0 }.window(),
            None
        );
    }

    #[test]
    fn batches_filter_and_iterate() {
        let a = WindowId::from_raw(1);
        let b = WindowId::from_raw(2);
        let mut events = PlatformEvents::new();
        assert!(events.is_empty());
        events.push(Timestamp::ZERO, PlatformEvent::CursorEntered { window: a });
        events.push(Timestamp::ZERO, PlatformEvent::CloseRequested { window: b });
        events.extend([TimedEvent {
            time: Timestamp::from_duration(Duration::from_millis(1)),
            event: PlatformEvent::WakeRequested,
        }]);
        assert_eq!(events.for_window(a).count(), 1);
        assert!(events.close_requested(b) && !events.close_requested(a));
        assert_eq!((&events).into_iter().count(), 3);
        assert_eq!(events.timed().len(), 3);
        let mut copy = events.clone();
        copy.retain(|event| event.window() != Some(b));
        assert_eq!(copy.len(), 2);
        let taken = copy.take();
        assert!(copy.is_empty() && taken.len() == 2);
        let owned: Vec<_> = events.into_iter().map(|timed| timed.event).collect();
        assert_eq!(owned.last(), Some(&PlatformEvent::WakeRequested));
    }
}
