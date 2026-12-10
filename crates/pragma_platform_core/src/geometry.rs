//! Window ids, sizes and positions in physical and logical pixels.

use std::fmt;

/// The id of a window of a platform. Ids are never reused within one platform: a closed window's
/// id stays unknown forever, so a stale id is an error, not another window.
///
/// ```
/// use pragma_platform_core::WindowId;
///
/// let id = WindowId::from_raw(3);
/// assert_eq!(id.to_raw(), 3);
/// assert_eq!(id.to_string(), "#3");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WindowId(u64);

impl WindowId {
    /// A window id from its raw value (for recorded event streams and tests).
    #[must_use]
    pub const fn from_raw(raw: u64) -> Self {
        Self(raw)
    }

    /// The raw value of the id.
    #[must_use]
    pub const fn to_raw(self) -> u64 {
        self.0
    }
}

impl fmt::Display for WindowId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{}", self.0)
    }
}

/// A size in physical pixels: the size of the surface the renderer draws into.
///
/// ```
/// use pragma_platform_core::PhysicalSize;
///
/// let size = PhysicalSize::new(1920, 1080);
/// assert!(!size.is_empty());
/// assert_eq!(size.to_logical(2.0).width, 960.0);
/// assert!(PhysicalSize::new(0, 1080).is_empty());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct PhysicalSize {
    /// The width in pixels.
    pub width: u32,
    /// The height in pixels.
    pub height: u32,
}

impl PhysicalSize {
    /// A size of `width` × `height` pixels.
    #[must_use]
    pub const fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    /// Whether the size has no area (a minimized window on Windows reports 0 × 0): a surface
    /// cannot be configured with it.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.width == 0 || self.height == 0
    }

    /// The size in logical pixels at `scale_factor` (a non-positive or non-finite factor is
    /// treated as 1).
    #[must_use]
    pub fn to_logical(self, scale_factor: f64) -> LogicalSize {
        let scale = sanitize_scale(scale_factor);
        LogicalSize::new(
            f64::from(self.width) / scale,
            f64::from(self.height) / scale,
        )
    }
}

/// A size in logical pixels: physical pixels divided by the window's scale factor. Window sizes
/// in configs are logical, so a window looks the same on a 100% and a 200% display.
///
/// ```
/// use pragma_platform_core::{LogicalSize, PhysicalSize};
///
/// let size = LogicalSize::new(800.0, 600.0);
/// assert_eq!(size.to_physical(1.5), PhysicalSize::new(1200, 900));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LogicalSize {
    /// The width in logical pixels.
    pub width: f64,
    /// The height in logical pixels.
    pub height: f64,
}

impl LogicalSize {
    /// A size of `width` × `height` logical pixels.
    #[must_use]
    pub const fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }

    /// The size in physical pixels at `scale_factor`, rounded to the nearest pixel and clamped
    /// to `0..=u32::MAX` (a non-positive or non-finite factor is treated as 1).
    #[must_use]
    pub fn to_physical(self, scale_factor: f64) -> PhysicalSize {
        let scale = sanitize_scale(scale_factor);
        PhysicalSize::new(
            to_pixels(self.width * scale),
            to_pixels(self.height * scale),
        )
    }

    /// Whether both sides are finite and positive.
    #[must_use]
    pub fn is_valid(self) -> bool {
        self.width.is_finite() && self.height.is_finite() && self.width > 0.0 && self.height > 0.0
    }
}

/// A position in physical pixels relative to the top-left corner of a window's client area
/// (the cursor can be outside it while a button is held).
///
/// ```
/// use pragma_platform_core::PhysicalPosition;
///
/// let p = PhysicalPosition::new(10.5, -2.0);
/// assert_eq!((p.x, p.y), (10.5, -2.0));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PhysicalPosition {
    /// Pixels to the right.
    pub x: f64,
    /// Pixels down.
    pub y: f64,
}

impl PhysicalPosition {
    /// A position at (`x`, `y`).
    #[must_use]
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

fn sanitize_scale(scale_factor: f64) -> f64 {
    if scale_factor.is_finite() && scale_factor > 0.0 {
        scale_factor
    } else {
        1.0
    }
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is rounded and clamped to the u32 range first"
)]
fn to_pixels(value: f64) -> u32 {
    if value.is_nan() {
        return 0;
    }
    value.round().clamp(0.0, f64::from(u32::MAX)) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversions_round_and_clamp() {
        assert_eq!(
            LogicalSize::new(100.4, 100.6).to_physical(1.0),
            PhysicalSize::new(100, 101)
        );
        assert_eq!(
            LogicalSize::new(-5.0, f64::NAN).to_physical(1.0),
            PhysicalSize::new(0, 0)
        );
        assert_eq!(
            LogicalSize::new(f64::INFINITY, 1e300).to_physical(2.0),
            PhysicalSize::new(u32::MAX, u32::MAX)
        );
        assert_eq!(
            PhysicalSize::new(300, 150).to_logical(f64::NAN),
            LogicalSize::new(300.0, 150.0)
        );
        assert_eq!(
            LogicalSize::new(640.0, 480.0).to_physical(0.0),
            PhysicalSize::new(640, 480)
        );
    }

    #[test]
    fn round_trip_at_common_scales() {
        for scale in [1.0, 1.25, 1.5, 1.75, 2.0, 3.0] {
            let physical = PhysicalSize::new(1920, 1080);
            assert_eq!(physical.to_logical(scale).to_physical(scale), physical);
        }
    }

    #[test]
    fn validity() {
        assert!(LogicalSize::new(1.0, 1.0).is_valid());
        assert!(!LogicalSize::new(0.0, 1.0).is_valid());
        assert!(!LogicalSize::new(1.0, f64::INFINITY).is_valid());
    }
}
